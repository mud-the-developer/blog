import { safeUrl } from './safe-url.mjs';
import { createV3State, filterCommandItems, findShortcutItem, v3Reducer } from './v3-interactive-state.mjs';

function isEditableTarget(target) {
  if (!(target instanceof Element)) return false;
  if (target.closest('input, textarea, select, [contenteditable]')) return true;
  return target.isContentEditable === true;
}
function parseJsonScript(id, fallback) {
  const el = document.getElementById(id);
  if (!el) return fallback;
  try {
    return JSON.parse(el.textContent || '');
  } catch {
    return fallback;
  }
}

function setupBio() {
  const wrap = document.querySelector('[data-pretext-bio-wrap]');
  const bio = wrap?.querySelector('[data-pretext-bio-source]');
  if (!bio) return;

  const desktop = matchMedia('(min-width: 900px)');
  let requested = false;
  let layout;
  let prepared;
  let cachedFont;

  function reflow() {
    const width = wrap.clientWidth;
    if (!desktop.matches || width < 240) {
      bio.style.removeProperty('max-width');
      wrap.dataset.pretextMode = 'native';
      delete wrap.dataset.pretextEngine;
      return;
    }
    if (!layout) {
      if (!requested) {
        requested = true;
        // Keep the original paragraph readable while both resources load.
        Promise.all([import('./pretext/layout.js'), document.fonts.ready]).then(
          ([engine]) => {
            layout = engine;
            reflow();
          },
          () => { wrap.dataset.pretextMode = 'native'; },
        );
      }
      return;
    }

    const cs = getComputedStyle(bio);
    const font = `${cs.fontStyle} ${cs.fontWeight} ${cs.fontSize} ${cs.fontFamily}`;
    if (font !== cachedFont) {
      prepared = layout.prepareWithSegments(bio.textContent.trim(), font);
      cachedFont = font;
    }
    // Shorten ragged lines without adding a line or splitting selectable text.
    const { lineCount } = layout.measureLineStats(prepared, width);
    let high = width;
    if (lineCount >= 3) {
      let low = Math.floor(width * 0.86);
      while (low < high) {
        const mid = Math.floor((low + high) / 2);
        if (layout.measureLineStats(prepared, mid).lineCount <= lineCount) high = mid;
        else low = mid + 1;
      }
    }
    bio.style.maxWidth = `${Math.min(width, high + 4)}px`;
    wrap.dataset.pretextMode = 'active';
    wrap.dataset.pretextEngine = 'chenglou-pretext';
  }

  let lastWidth;
  new ResizeObserver(([entry]) => {
    if (entry.contentRect.width === lastWidth) return;
    lastWidth = entry.contentRect.width;
    reflow();
  }).observe(wrap);
  desktop.addEventListener('change', reflow);
  window.addEventListener('pageshow', (event) => {
    if (event.persisted) reflow();
  });
}
function setupCommandPalette() {
  const commandItems = [];
  for (const item of parseJsonScript('command-index-data', [])) {
    const url = safeUrl(item.url);
    if (url) commandItems.push({ ...item, url });
  }
  let state = createV3State({ commandItems });
  const cmdBackdrop = document.querySelector('[data-cmd-backdrop]');
  const cmdInput = document.querySelector('[data-cmd-input]');
  const cmdResults = document.querySelector('[data-cmd-results]');
  const cmdOpenBtns = document.querySelectorAll('[data-cmd-open]');
  const cmdCloseBtn = document.querySelector('[data-cmd-close]');
  if (!cmdBackdrop || !cmdInput || !cmdResults || !cmdCloseBtn) return;

  // Results are links, not listbox options. Announce the input's arrow selection
  // separately so links still work with normal Tab, Enter, and modified clicks.
  cmdResults.setAttribute('role', 'region');
  cmdCloseBtn.setAttribute('aria-label', 'Close command palette');
  const status = document.createElement('p');
  status.setAttribute('role', 'status');
  cmdResults.append(status);
  let resultLinks = [];
  let activeLink = null;
  let opener = null;
  let background = [];

  const updateSelection = (scroll = false) => {
    activeLink?.removeAttribute('data-cmd-active');
    const index = state.commandActiveIndex;
    activeLink = resultLinks[index] ?? null;
    if (activeLink) {
      activeLink.setAttribute('data-cmd-active', '');
      if (scroll) activeLink.scrollIntoView({ block: 'nearest' });
    }
    status.className = activeLink ? 'sr-only' : 'v3-cmd-empty';
    const message = activeLink
      ? `${activeLink.firstElementChild.textContent}. Result ${index + 1} of ${resultLinks.length}.`
      : 'No matching pages, papers, or projects.';
    if (status.textContent !== message) status.textContent = message;
  };

  const renderResults = () => {
    if (cmdInput.value !== state.commandQuery) cmdInput.value = state.commandQuery;
    if (cmdResults.contains(document.activeElement)) cmdInput.focus();
    for (const link of resultLinks) link.remove();
    const fragment = document.createDocumentFragment();
    resultLinks = filterCommandItems(state.commandItems, state.commandQuery).map((item) => {
      const row = document.createElement('a');
      row.className = 'v3-cmd-item';
      row.href = item.url;

      const left = document.createElement('span');
      left.className = 'v3-cmd-label';
      left.textContent = item.label;

      const right = document.createElement('span');
      right.className = 'v3-cmd-meta';
      right.textContent = item.shortcut ? `${item.section} · [${item.shortcut}]` : item.section;

      row.append(left, right);
      fragment.append(row);
      return row;
    });
    cmdResults.append(fragment);
    cmdResults.scrollTop = 0;
    updateSelection();
  };

  const dispatch = (event, destination = null) => {
    const step = v3Reducer(state, event);
    state = step.state;
    for (const effect of step.effects) {
      if (effect.type !== 'render-command') continue;
      if (!state.commandOpen) {
        cmdBackdrop.hidden = true;
        for (const element of background) element.inert = false;
        background = [];
        const restore = destination ?? (opener?.isConnected ? opener : cmdOpenBtns[0]);
        restore?.focus({ preventScroll: true });
        opener = null;
      } else if (event.type === 'cmd.move') {
        updateSelection(true);
      } else {
        renderResults();
        if (effect.focusInput) cmdInput.focus();
      }
    }
  };

  const openCommand = (trigger) => {
    if (state.commandOpen) return;
    opener = trigger === document.body ? cmdOpenBtns[0] : trigger;
    cmdBackdrop.hidden = false;
    background = [...cmdBackdrop.parentElement.children].filter(
      (element) => element instanceof HTMLElement && element !== cmdBackdrop && !element.inert,
    );
    for (const element of background) element.inert = true;
    dispatch({ type: 'cmd.open' });
  };
  const closeCommand = () => dispatch({ type: 'cmd.close' });

  cmdOpenBtns.forEach((btn) => {
    btn.setAttribute('aria-haspopup', 'dialog');
    btn.addEventListener('click', () => openCommand(btn));
  });
  cmdCloseBtn.addEventListener('click', closeCommand);
  cmdBackdrop.addEventListener('click', (evt) => {
    if (evt.target === cmdBackdrop) closeCommand();
  });
  cmdResults.addEventListener('click', (evt) => {
    if (evt.defaultPrevented || evt.button !== 0 || evt.metaKey || evt.ctrlKey || evt.altKey || evt.shiftKey) return;
    const link = evt.target.closest('a[href]');
    if (!link) return;
    const samePage = link.origin === location.origin && link.pathname === location.pathname && link.search === location.search;
    const destination = samePage && link.hash ? document.getElementById(link.hash.slice(1)) : null;
    // Keep native fragment navigation and history, after releasing the inert background.
    dispatch({ type: 'cmd.close' }, destination);
  });
  cmdInput.addEventListener('input', () => {
    dispatch({ type: 'cmd.query', query: cmdInput.value });
  });
  cmdInput.addEventListener('keydown', (evt) => {
    if (evt.defaultPrevented || evt.isComposing || evt.ctrlKey || evt.metaKey || evt.altKey || evt.shiftKey) return;
    if (evt.key === 'ArrowDown' || evt.key === 'ArrowUp') {
      evt.preventDefault();
      dispatch({ type: 'cmd.move', delta: evt.key === 'ArrowDown' ? 1 : -1 });
    } else if (evt.key === 'Enter' && activeLink) {
      evt.preventDefault();
      activeLink.click();
    }
  });

  const handleModalKey = (evt) => {
    if (evt.key === 'Escape') {
      evt.preventDefault();
      closeCommand();
    } else if (evt.key === 'Tab' && !evt.ctrlKey && !evt.metaKey && !evt.altKey) {
      const last = resultLinks.at(-1) ?? cmdCloseBtn;
      const focused = document.activeElement;
      if (!cmdBackdrop.contains(focused) || focused === (evt.shiftKey ? cmdInput : last)) {
        evt.preventDefault();
        (evt.shiftKey ? last : cmdInput).focus();
      }
    }
  };

  document.addEventListener('keydown', (evt) => {
    if (evt.defaultPrevented || evt.isComposing) return;
    if ((evt.metaKey || evt.ctrlKey) && !evt.altKey && !evt.shiftKey && evt.key.toLowerCase() === 'k') {
      evt.preventDefault();
      if (!evt.repeat) {
        if (state.commandOpen) closeCommand();
        else openCommand(document.activeElement);
      }
      return;
    }
    if (state.commandOpen) {
      handleModalKey(evt);
      return;
    }
    if (!evt.metaKey && !evt.ctrlKey && !evt.altKey && !evt.repeat && !isEditableTarget(evt.target)) {
      const hit = findShortcutItem(state.commandItems, evt.key);
      const href = hit?.url;
      if (href && href !== window.location.pathname) {
        evt.preventDefault();
        window.location.assign(href);
      }
    }
  });
  window.addEventListener('pageshow', (evt) => {
    if (evt.persisted) closeCommand();
  });
}

function setupInteractiveV3() {
  setupBio();
  setupCommandPalette();

  document.querySelectorAll('[data-copy-bibtex]').forEach((btn) => {
    btn.addEventListener('click', async () => {
      const bib = btn.getAttribute('data-copy-bibtex') || '';
      if (!bib) return;
      const labelEl = btn.querySelector('[data-copy-label]') || btn;
      const original = labelEl.textContent;
      try {
        await navigator.clipboard.writeText(bib);
        labelEl.textContent = 'Copied BibTeX';
      } catch {
        labelEl.textContent = 'Copy failed; use .bib link';
      }
      setTimeout(() => {
        labelEl.textContent = original;
      }, 1600);
    });
  });

  document.querySelectorAll('[data-copy-code]').forEach((btn) => {
    btn.addEventListener('click', async () => {
      const block = btn.closest('.code-block');
      const code = block?.querySelector('pre code')?.textContent || '';
      if (!code) return;
      const original = btn.textContent;
      try {
        await navigator.clipboard.writeText(code);
        btn.textContent = 'Copied';
      } catch {
        btn.textContent = 'Ready';
      }
      setTimeout(() => {
        btn.textContent = original;
      }, 1500);
    });
  });

  document.querySelector('[data-cv-print]')?.addEventListener('click', () => {
    window.print();
  });

  document.body.dataset.v3StageReady = 'true';
}

setupInteractiveV3();
