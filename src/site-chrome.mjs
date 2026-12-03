import { applyThemeEffect, readStoredTheme, THEME_STORAGE_KEY } from './site-chrome-effects.mjs';
import { createThemeState, themeReducer } from './site-chrome-state.mjs';

const iconPaths = {
  // Lucide-style 24x24 geometric stroke icons (ISC)
  home: '<path d="M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8"/><path d="M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>',
  layers: '<path d="M12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83z"/><path d="M2 12a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9A1 1 0 0 0 22 12"/><path d="M2 17a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9A1 1 0 0 0 22 17"/>',
  'file-text': '<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M10 9H8"/><path d="M16 13H8"/><path d="M16 17H8"/>',
  'pen-line': '<path d="M12 20h9"/><path d="M16.376 3.622a1 1 0 0 1 3.002 3.002L7.368 18.635a2 2 0 0 1-.855.506l-2.872.838a.5.5 0 0 1-.62-.62l.838-2.872a2 2 0 0 1 .506-.854z"/>',
  'calendar-days': '<path d="M8 2v4"/><path d="M16 2v4"/><rect width="18" height="18" x="3" y="4" rx="2"/><path d="M3 10h18"/><path d="M8 14h.01"/><path d="M12 14h.01"/><path d="M16 14h.01"/><path d="M8 18h.01"/><path d="M12 18h.01"/><path d="M16 18h.01"/>',
  calendar: '<path d="M8 2v4"/><path d="M16 2v4"/><rect width="18" height="18" x="3" y="4" rx="2"/><path d="M3 10h18"/>',
  'calendar-plus': '<path d="M8 2v4"/><path d="M16 2v4"/><path d="M21 13V6a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8"/><path d="M3 10h18"/><path d="M16 19h6"/><path d="M19 16v6"/>',
  newspaper: '<path d="M4 22h16a2 2 0 0 0 2-2V4a2 2 0 0 0-2-2H8a2 2 0 0 0-2 2v16a2 2 0 0 1-2 2Zm0 0a2 2 0 0 1-2-2v-9c0-1.1.9-2 2-2h2"/><path d="M18 14h-8"/><path d="M15 18h-5"/><path d="M10 6h8v4h-8V6Z"/>',
  search: '<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/>',
  moon: '<path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/>',
  workflow: '<rect width="8" height="8" x="3" y="3" rx="2"/><path d="M7 11v4a2 2 0 0 0 2 2h4"/><rect width="8" height="8" x="13" y="13" rx="2"/>',
  'radio-tower': '<path d="M4.9 16.1C1 12.2 1 5.8 4.9 1.9"/><path d="M7.8 4.7a6.14 6.14 0 0 0-.8 7.5"/><circle cx="12" cy="9" r="2"/><path d="M16.2 4.8c2 2 2.26 5.11.8 7.47"/><path d="M19.1 1.9a9.96 9.96 0 0 1 0 14.1"/><path d="M9.5 18h5"/><path d="m8 22 4-11 4 11"/>',
  radio: '<path d="M4.9 19.1C1 15.2 1 8.8 4.9 4.9"/><path d="M7.8 16.2c-2.3-2.3-2.3-6.1 0-8.5"/><circle cx="12" cy="12" r="2"/><path d="M16.2 7.8c2.3 2.3 2.3 6.1 0 8.5"/><path d="M19.1 4.9C23 8.8 23 15.1 19.1 19"/>',
  'book-open': '<path d="M12 7v14"/><path d="M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z"/>',
  'graduation-cap': '<path d="M21.42 10.922a1 1 0 0 0-.019-1.838L12.83 5.18a2 2 0 0 0-1.66 0L2.6 9.08a1 1 0 0 0 0 1.832l8.57 3.908a2 2 0 0 0 1.66 0z"/><path d="M22 10v6"/><path d="M6 12.5V16a6 3 0 0 0 12 0v-3.5"/>',
  briefcase: '<path d="M16 20V4a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v16"/><rect width="20" height="14" x="2" y="6" rx="2"/>',
  user: '<path d="M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2"/><circle cx="12" cy="7" r="4"/>',
  mail: '<rect width="20" height="16" x="2" y="4" rx="2"/><path d="m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7"/>',
  github: '<path d="M15 22v-4a4.8 4.8 0 0 0-1-3.5c3 0 6-2 6-5.5.08-1.25-.27-2.48-1-3.5.28-1.15.28-2.35 0-3.5 0 0-1 0-3 1.5-2.64-.5-5.36-.5-8 0C6 2 5 2 5 2c-.3 1.15-.3 2.35 0 3.5A5.403 5.403 0 0 0 4 9c0 3.5 3 5.5 6 5.5-.39.49-.68 1.05-.85 1.65-.17.6-.22 1.23-.15 1.85v4"/><path d="M9 18c-4.51 2-5-2-7-2"/>',
  linkedin: '<path d="M16 8a6 6 0 0 1 6 6v7h-4v-7a2 2 0 0 0-2-2 2 2 0 0 0-2 2v7h-4v-7a6 6 0 0 1 6-6z"/><rect width="4" height="12" x="2" y="9"/><circle cx="4" cy="4" r="2"/>',
  download: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" x2="12" y1="15" y2="3"/>',
  printer: '<path d="M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"/><path d="M6 9V3a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v6"/><rect x="6" y="14" width="12" height="8" rx="1"/>',
  copy: '<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>',
  'external-link': '<path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>',
  'arrow-left': '<path d="m12 19-7-7 7-7"/><path d="M19 12H5"/>',
  'folder-root': '<path d="m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2"/>',
  folder: '<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>',
  'list-tree': '<path d="M21 12h-8"/><path d="M21 6H8"/><path d="M21 18h-8"/><path d="M3 6v4c0 1.1.9 2 2 2h3"/><path d="M3 10v6c0 1.1.9 2 2 2h3"/>',
  sparkles: '<path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"/><path d="M20 3v4"/><path d="M22 5h-4"/>',
  rss: '<path d="M4 11a9 9 0 0 1 9 9"/><path d="M4 4a16 16 0 0 1 16 16"/><circle cx="5" cy="19" r="1"/>',
  zap: '<path d="M4 14a1 1 0 0 1-.78-1.63l9.9-10.2a.5.5 0 0 1 .86.46l-1.92 6.02A1 1 0 0 0 13 10h7a1 1 0 0 1 .78 1.63l-9.9 10.2a.5.5 0 0 1-.86-.46l1.92-6.02A1 1 0 0 0 11 14z"/>',
  clock: '<circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/>',
  filter: '<polygon points="22 3 2 3 10 12.46 10 19 14 21 14 12.46 22 3"/>',
  'check-circle': '<path d="M21.801 10A10 10 0 1 1 17 3.335"/><path d="m9 11 3 3L22 4"/>',
};

function hydrateIcons() {
  document.querySelectorAll('.ui-icon[data-icon]').forEach((slot) => {
    if (slot.querySelector('svg')) return;
    const name = slot.getAttribute('data-icon') || '';
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('aria-hidden', 'true');
    svg.setAttribute('focusable', 'false');
    svg.innerHTML = iconPaths[name] || iconPaths.sparkles;
    slot.append(svg);
  });
}

function getSafeStorage() {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

function mountProjectDemo(fallback, getPreferences) {
  const base = `/assets/media/${encodeURIComponent(fallback.dataset.projectDemo)}`;
  const film = fallback.parentElement;
  const form = film.closest('figure')?.querySelector('[data-hwp-form]');
  let updateForm;
  // Fetch the poster and movie from the same published cut.
  const revision = `?cut=${encodeURIComponent(fallback.dataset.cut ?? '3')}`;
  const video = document.createElement('video');
  video.controls = video.playsInline = video.loop = true;
  video.defaultMuted = video.muted = true;
  const play = document.createElement('button');
  play.type = 'button';
  play.className = 'v3-demo-play';
  play.textContent = 'Play video';
  play.hidden = true;
  const download = document.createElement('a');
  download.hidden = true;
  fallback.replaceWith(video, play, download);

  let selected = '';
  let canFetch = false;
  let installed = '';
  let loading;
  let activated = false;
  let startPlayback = false;

  // A second switch before metadata arrives must not replace the saved time with zero.
  let pendingTime = 0;
  video.addEventListener('loadedmetadata', () => {
    if (pendingTime) {
      video.currentTime = pendingTime;
      pendingTime = 0;
    }
  });

  const handOffPlay = (target) => {
    const focused = document.activeElement === play;
    play.hidden = true;
    if (focused) target.focus({ preventScroll: true });
  };

  const cancelLoad = () => {
    loading?.controller.abort();
    loading = undefined;
  };

  const load = async (src, theme) => {
    // Pages can send 200 for Range requests. A complete local Blob is seekable
    // even then; keep the current player usable while the new edition downloads.
    const controller = new AbortController();
    loading = { src, controller };
    let file;
    try {
      const response = await fetch(src, { signal: controller.signal });
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      file = await response.blob();
    } catch {
      if (!controller.signal.aborted && src === selected) {
        download.href = src;
        download.textContent = `Could not load the ${theme} video. Open the MP4 directly.`;
        download.hidden = false;
        handOffPlay(download);
        startPlayback = false;
      }
      return;
    } finally {
      if (loading?.controller === controller) loading = undefined;
    }
    if (controller.signal.aborted || src !== selected) return;

    pendingTime ||= video.currentTime;
    const { paused, playbackRate } = video;
    const previous = video.getAttribute('src');
    video.src = URL.createObjectURL(file);
    installed = src;
    if (previous) URL.revokeObjectURL(previous);
    video.playbackRate = playbackRate;
    video.controls = true;
    handOffPlay(video);
    if (startPlayback || !paused) {
      startPlayback = false;
      // A later swap can abort play(); if the browser blocks it, native play remains available.
      video.play().catch(() => {});
    }
  };

  let formSession = 0;
  const render = () => {
    const { theme, compact, saveData } = getPreferences();
    if (form) {
      updateForm?.({ theme, compact, active: film.hidden, session: formSession });
      if (film.hidden) return;
    }
    const variant = `${base}${compact ? '-compact' : ''}${theme === 'dark' ? '-dark' : ''}`;
    const src = `${variant}.mp4${revision}`;
    const allowed = activated || (!form && !saveData);
    if (selected === src && canFetch === allowed) return;
    selected = src;
    canFetch = allowed;
    download.hidden = true;
    video.poster = `${variant}-poster.png${revision}`;
    video.preload = allowed ? 'metadata' : 'none';

    if (!allowed) {
      cancelLoad();
      if (installed === src) return; // No new transfer is needed for this player.
      if (installed) {
        // A preference enabled mid-page can leave a previously preloaded frame.
        // Clear that frame so the newly selected poster is shown without a movie.
        const previous = video.getAttribute('src');
        const { playbackRate } = video;
        pendingTime ||= video.currentTime;
        video.removeAttribute('src');
        video.load();
        video.playbackRate = playbackRate;
        URL.revokeObjectURL(previous);
        installed = '';
      }
      video.controls = false;
      play.hidden = false;
      return;
    }

    // Resolve synchronous theme/size changes before replacing a pending request.
    queueMicrotask(() => {
      if (!canFetch || src !== selected || loading?.src === src) return;
      cancelLoad();
      if (installed !== src) load(src, theme);
    });
  };

  play.addEventListener('click', () => {
    if (startPlayback) return;
    activated = startPlayback = true;
    play.setAttribute('aria-disabled', 'true');
    play.textContent = 'Loading video…';
    render();
  });
  video.addEventListener('play', () => { activated = true; }, { once: true });
  if (form) {
    const host = form.querySelector('[data-hwp-player]');
    const summary = form.querySelector('summary');
    form.hidden = false;
    form.addEventListener('toggle', async () => {
      film.hidden = form.open;
      summary.textContent = form.open ? 'Close interactive form' : 'Edit the sample form';
      if (form.open) {
        formSession++;
        // Cancel a pending native play before mounting the interactive timeline.
        selected = '';
        startPlayback = false;
        cancelLoad();
        video.pause();
        play.removeAttribute('aria-disabled');
        play.textContent = 'Play video';
        if (!updateForm) {
          host.textContent = 'Opening the interactive form…';
          try {
            const { mountFormPlayer } = await import(`/assets/media/hwp-form-player.mjs${revision}`);
            if (!form.open) return;
            updateForm ??= mountFormPlayer(host);
          } catch {
            host.textContent = 'The interactive form is unavailable. You can still play the walkthrough below.';
            film.hidden = false;
          }
        }
      }
      render();
    });
  }
  return render;
}

function setupThemeToggle() {
  const button = document.querySelector('[data-theme-toggle]');
  if (!button) return;
  const root = document.documentElement;
  const storage = getSafeStorage();
  const media = window.matchMedia('(prefers-color-scheme: dark)');
  const systemTheme = () => (media.matches ? 'dark' : 'light');
  const compact = window.matchMedia('(max-width: 600px)');
  const reducedData = window.matchMedia('(prefers-reduced-data: reduce)');
  const connection = navigator.connection;
  let state = createThemeState({
    systemTheme: systemTheme(),
    overrideTheme: readStoredTheme(storage),
  });
  const demoPreferences = () => ({
    theme: state.overrideTheme ?? systemTheme(),
    compact: compact.matches,
    saveData: reducedData.matches || connection?.saveData === true,
  });
  const demos = Array.from(document.querySelectorAll('noscript[data-project-demo]'), (fallback) => (
    mountProjectDemo(fallback, demoPreferences)
  ));

  const renderDemos = () => {
    for (const render of demos) render();
  };

  const dispatch = (event) => {
    const step = themeReducer(state, event);
    state = step.state;
    for (const effect of step.effects) {
      applyThemeEffect(effect, { root, button, storage });
      if (effect.type === 'render-theme') renderDemos();
    }
  };

  button.addEventListener('click', () => dispatch({ type: 'theme.toggle' }));
  media.addEventListener?.('change', () => dispatch({ type: 'system-theme.changed', theme: systemTheme() }));
  if (demos.length) {
    compact.addEventListener('change', renderDemos);
    reducedData.addEventListener?.('change', renderDemos);
    connection?.addEventListener?.('change', renderDemos);
  }
  window.addEventListener('pageshow', () => {
    dispatch({ type: 'theme.sync', systemTheme: systemTheme(), overrideTheme: readStoredTheme(storage) });
  });
  window.addEventListener('storage', (evt) => {
    if (evt.key && evt.key !== THEME_STORAGE_KEY) return;
    dispatch({ type: 'theme.sync', systemTheme: systemTheme(), overrideTheme: readStoredTheme(storage) });
  });
  dispatch({ type: 'chrome.mounted' });
}

hydrateIcons();
setupThemeToggle();
document.body.dataset.siteChromeReady = 'true';
