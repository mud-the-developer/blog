import { createNewsDeskState, newsDeskReducer, runNewsDeskEffect } from './blog-lab-machine.mjs';
import { NEWS_SNAPSHOT_PATH, SNAPSHOT_ONLY_SOURCES, snapshotCaptureTime, snapshotSourceItems } from './news-search-snapshot.mjs';
import { safeUrl } from './safe-url.mjs';

function setStatus(node, message, kind = '') {
  if (!node) return;
  node.replaceChildren();
  node.dataset.state = kind;
  if (kind === 'loading') {
    const pulse = document.createElement('span');
    pulse.className = 'status-pulse';
    pulse.setAttribute('aria-hidden', 'true');
    pulse.append(document.createElement('i'), document.createElement('i'), document.createElement('i'));
    node.append(pulse, document.createTextNode(` ${message}`));
    return;
  }
  node.textContent = message;
}

function fallbackThumbnail(source = {}) {
  const text = [source.source, source.type, source.url].join(' ').toLowerCase();
  if (text.includes('github') || text.includes('repo')) return '/assets/news/thumb-repo.svg';
  if (text.includes('arxiv') || text.includes('paper') || text.includes('huggingface')) return '/assets/news/thumb-paper.svg';
  if (text.includes('ran') || text.includes('vran') || text.includes('o-ran')) return '/assets/news/thumb-vran.svg';
  return '/assets/news/thumb-ai.svg';
}

function sourceKey(source = {}) {
  return (
    String(source.source || source.type || source.url || 'source')
      .toLowerCase()
      .replace(/https?:\/\//, '')
      .replace(/[^a-z0-9]+/g, '-')
      .replace(/^-+|-+$/g, '')
      .slice(0, 24) || 'source'
  );
}

function displaySourceName(value = '') {
  const source = String(value || '').trim();
  if (/^(hugging\s*face\s*papers|huggingface\.co)$/i.test(source)) return 'HF Papers';
  if (/^google scholar link$/i.test(source)) return 'Scholar';
  return source;
}

function displayMeta(parts = []) {
  return parts.map(displaySourceName).filter(Boolean).join(' · ');
}

function displayAiModel({ modelName, modelFallbackFrom }) {
  const model = modelName?.replace(/^models\//, '');
  const primary = modelFallbackFrom?.replace(/^models\//, '');
  return model && primary && model !== primary ? `${model} (fallback for ${primary})` : model || 'AI-assisted';
}

function appendInlineMarkdown(container, text = '') {
  const pattern = /(\*\*[^*]+\*\*|`[^`]+`|\[[^\]]+\]\([^)]+\))/g;
  let cursor = 0;
  for (const match of String(text).matchAll(pattern)) {
    if (match.index > cursor) container.append(document.createTextNode(String(text).slice(cursor, match.index)));
    const token = match[0];
    if (token.startsWith('**')) {
      const strong = document.createElement('strong');
      strong.textContent = token.slice(2, -2);
      container.append(strong);
    } else if (token.startsWith('`')) {
      const code = document.createElement('code');
      code.textContent = token.slice(1, -1);
      container.append(code);
    } else {
      const linkMatch = token.match(/^\[([^\]]+)\]\(([^)]+)\)$/);
      const href = safeUrl(linkMatch?.[2]);
      const anchor = document.createElement(href ? 'a' : 'span');
      anchor.textContent = linkMatch?.[1] || token;
      if (href) anchor.href = href;
      anchor.rel = 'noopener noreferrer';
      container.append(anchor);
    }
    cursor = match.index + token.length;
  }
  if (cursor < String(text).length) container.append(document.createTextNode(String(text).slice(cursor)));
}

function appendMarkdownBlocks(container, markdown = '') {
  const lines = String(markdown || '')
    .split(/\n+/)
    .map((line) => line.trim())
    .filter(Boolean);
  for (const line of lines) {
    const heading = line.match(/^(#{2,3})\s+(.+)/);
    const list = line.match(/^[-*]\s+(.+)/);
    const node = document.createElement(heading ? (heading[1].length === 2 ? 'h3' : 'h4') : 'p');
    if (list) node.className = 'generated-news-bullet';
    appendInlineMarkdown(node, heading ? heading[2] : list ? `• ${list[1]}` : line);
    container.append(node);
  }
}

function newsHeadline(tag, text) {
  const title = document.createElement(tag);
  title.textContent = text;
  // Keep Korean words together without suppressing Chinese or Japanese breaks.
  if (/\p{Script=Hangul}/u.test(text)) title.className = 'news-title-hangul';
  return title;
}

function renderFocusedIssue(output, data) {
  if (!output) return null;
  output.replaceChildren();
  if (!data?.ok) {
    output.textContent = data?.error || 'Focused issue draft failed.';
    return null;
  }
  const article = document.createElement('article');
  article.className = 'generated-news-card';
  const header = document.createElement('header');
  header.className = 'generated-news-cover';
  const eyebrow = document.createElement('p');
  eyebrow.className = 'eyebrow';
  eyebrow.textContent = 'Generated card news draft';
  const title = newsHeadline('h3', data.issue?.title || 'Generated news draft');
  const summary = document.createElement('p');
  summary.className = 'generated-news-summary';
  summary.textContent = data.issue?.summary || '';
  const metrics = document.createElement('div');
  metrics.className = 'generated-news-metrics';
  const modelLabel = data.usedGemma ? displayAiModel(data) : 'local fallback';
  const metricRows = [
    ['sources', String((data.sources || []).length)],
    ['model', modelLabel],
    ['mode', 'review'],
  ];
  for (const [label, value] of metricRows) {
    const chip = document.createElement('span');
    const chipLabel = document.createElement('em');
    chipLabel.textContent = label;
    const chipValue = document.createElement('strong');
    chipValue.textContent = value;
    chip.append(chipLabel, chipValue);
    metrics.append(chip);
  }
  const tape = document.createElement('div');
  tape.className = 'generated-news-tape';
  tape.textContent =
    (data.sources || [])
      .slice(0, 5)
      .map((source) => displaySourceName(source.source || source.title))
      .filter(Boolean)
      .join('  ·  ') || 'source context';
  const warning = document.createElement('p');
  warning.className = 'generated-news-warning';
  warning.textContent = data.warning || '';
  if (data.warning) header.append(eyebrow, title, summary, metrics, tape, warning);
  else header.append(eyebrow, title, summary, metrics, tape);

  const body = document.createElement('div');
  body.className = 'generated-news-body';
  appendMarkdownBlocks(body, data.issue?.markdown || '');

  const sources = document.createElement('section');
  sources.className = 'generated-news-sources';
  const sourcesTitle = document.createElement('h4');
  sourcesTitle.textContent = 'Selected source cards';
  sources.append(sourcesTitle);
  const sourceGrid = document.createElement('div');
  sourceGrid.className = 'generated-news-source-grid';
  for (const source of (data.sources || []).slice(0, 8)) {
    const href = safeUrl(source.url);
    const link = document.createElement(href ? 'a' : 'span');
    link.className = 'generated-news-source';
    if (href) link.href = href;
    const thumb = document.createElement('img');
    thumb.className = 'generated-news-thumbnail';
    thumb.src = safeUrl(source.thumbnail, fallbackThumbnail(source));
    thumb.alt = '';
    thumb.loading = 'lazy';
    const sourceBody = document.createElement('span');
    sourceBody.className = 'generated-news-source-body';
    const name = newsHeadline('strong', source.title || 'Untitled source');
    const meta = document.createElement('em');
    meta.textContent = displayMeta([source.source, source.publishedAt]);
    const deck = document.createElement('span');
    deck.textContent = source.summary || source.url || '';
    sourceBody.append(name, meta, deck);
    link.append(thumb, sourceBody);
    sourceGrid.append(link);
  }
  sources.append(sourceGrid);
  article.append(header, body, sources);
  output.append(article);
  return {
    title: data.issue?.title || 'generated-news-draft',
    summary: data.issue?.summary || '',
    markdown: data.issue?.markdown || '',
    sources: data.sources || [],
  };
}

async function postJson(path, body, signal) {
  const timeout = AbortSignal.timeout(60_000);
  try {
    const response = await fetch(path, {
      method: 'POST',
      signal: signal ? AbortSignal.any([signal, timeout]) : timeout,
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify(body),
    });
    const payload = await response.json();
    if (!response.ok || payload?.ok === false) throw new Error(payload?.error || `Request failed: ${response.status}`);
    return payload;
  } catch (error) {
    if (timeout.aborted) throw new Error('Request timed out. Please try again.', { cause: error });
    throw error;
  }
}

const SEARCH_SOURCE_NAMES = {
  gdelt: 'GDELT',
  'google-news-rss': 'Google News',
  'hacker-news': 'Hacker News',
  'github-repositories': 'GitHub',
  arxiv: 'arXiv',
  'huggingface-papers': 'HF Papers',
  openalex: 'OpenAlex',
  crossref: 'Crossref',
  'semantic-scholar': 'Semantic Scholar',
  'google-scholar': 'Google Scholar',
};
const SNAPSHOT_DATE_FORMAT = new Intl.DateTimeFormat('en-US', {
  year: 'numeric', month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit', second: '2-digit',
  hourCycle: 'h23', timeZone: 'UTC', timeZoneName: 'short',
});

function appendSnapshotCapture(container, value) {
  const capturedAt = snapshotCaptureTime(value);
  if (!capturedAt) {
    container.append('Capture time unknown.');
    return;
  }
  const time = document.createElement('time');
  time.dateTime = capturedAt;
  time.textContent = SNAPSHOT_DATE_FORMAT.format(new Date(capturedAt));
  container.append('Captured ', time, '.');
}

async function showSnapshotCoverage(node) {
  if (!node) return;
  try {
    const response = await fetch(NEWS_SNAPSHOT_PATH, { signal: AbortSignal.timeout(10_000) });
    if (!response.ok) throw new Error('Snapshot request failed');
    const feed = await response.json();
    if (!Array.isArray(feed?.all)) throw new Error('Snapshot items unavailable');
    node.replaceChildren();
    appendSnapshotCapture(node, feed.generatedAt);
    for (const [id, [, name]] of Object.entries(SNAPSHOT_ONLY_SOURCES)) {
      const count = snapshotSourceItems(feed, id).length;
      node.append(` ${name}: ${count ? `${count} indexed ${count === 1 ? 'entry' : 'entries'}` : 'no indexed entries'}.`);
    }
  } catch {
    node.textContent = 'Snapshot coverage and capture time unavailable.';
  }
}

function sourceOutcome(source) {
  switch (source.status) {
    case 'ok':
      return `${source.count} ${source.count === 1 ? 'candidate' : 'candidates'} returned.`;
    case 'no-matches':
      return 'No query matches.';
    case 'not-indexed':
      return 'No indexed entries.';
    case 'error':
      return source.provenance === 'snapshot' ? 'Snapshot could not be loaded.' : 'Live search failed.';
    case 'cooldown':
      return 'Temporarily skipped after a provider failure.';
    case 'link-only':
      return 'No candidate cards available.';
    default:
      return 'Search outcome unavailable.';
  }
}

function renderSourceDetails(container, sourceStatus, queryPlan) {
  if (queryPlan?.usedGemma) {
    const plan = document.createElement('p');
    plan.textContent = `AI-assisted query plan: ${displayAiModel(queryPlan)}.`;
    container.append(plan);
  }
  if (!sourceStatus?.length) return;
  const details = document.createElement('details');
  details.open = true;
  const summary = document.createElement('summary');
  summary.textContent = 'Source search details';
  details.append(summary);
  const snapshot = sourceStatus.find((source) => source.provenance === 'snapshot' && source.status !== 'error');
  if (snapshot) {
    const capture = document.createElement('p');
    capture.append('Snapshot used in this search: ');
    appendSnapshotCapture(capture, snapshot.capturedAt);
    details.append(capture);
  }
  const list = document.createElement('ul');
  for (const source of sourceStatus) {
    const item = document.createElement('li');
    const name = SEARCH_SOURCE_NAMES[source.id] || SNAPSHOT_ONLY_SOURCES[source.id]?.[1] || source.id;
    const provenance = { live: 'Live', snapshot: 'Snapshot', 'link-only': 'Link only' }[source.provenance] || 'Unknown provenance';
    item.textContent = `${name} — ${provenance}: ${sourceOutcome(source)}`;
    const liveFailure = {
      'no-matches': 'Live search returned no candidate cards.',
      error: 'Live search failed.',
      cooldown: 'Live search was temporarily skipped after a provider failure.',
    }[source.liveStatus];
    if (liveFailure) item.append(` ${liveFailure}`);
    const url = source.provenance === 'link-only' && safeUrl(source.url);
    if (url) {
      const link = document.createElement('a');
      link.href = url;
      link.target = '_blank';
      link.rel = 'noopener noreferrer';
      link.textContent = `Open ${name} search`;
      item.append(' ', link);
    }
    list.append(item);
  }
  details.append(list);
  container.append(details);
}

function renderSearchResults(container, { candidates, sourceStatus, queryPlan }) {
  if (!container) return;
  container.replaceChildren();
  if (!candidates.length) {
    renderSourceDetails(container, sourceStatus, queryPlan);
    return;
  }
  const sources = [
    ...new Set(candidates.map((candidate) => displaySourceName(candidate.source || candidate.type || 'source')).filter(Boolean)),
  ].slice(0, 8);
  const board = document.createElement('div');
  board.className = 'news-source-radar';
  const boardTitle = document.createElement('strong');
  boardTitle.textContent = `${candidates.length} source candidate${candidates.length === 1 ? '' : 's'}`;
  const boardRail = document.createElement('span');
  boardRail.textContent = sources.join(' · ');
  board.append(boardTitle, boardRail);

  const toolbar = document.createElement('div');
  toolbar.className = 'news-candidate-toolbar';
  toolbar.setAttribute('aria-label', 'Candidate selection controls');
  const selectAll = document.createElement('button');
  selectAll.type = 'button';
  selectAll.dataset.candidateAction = 'select-all';
  selectAll.textContent = 'Select all';
  const clearAll = document.createElement('button');
  clearAll.type = 'button';
  clearAll.dataset.candidateAction = 'clear-all';
  clearAll.textContent = 'Clear';
  toolbar.append(selectAll, clearAll);

  const list = document.createElement('div');
  list.className = 'news-candidate-list';
  candidates.forEach((candidate, index) => {
    const label = document.createElement('label');
    label.className = 'news-candidate-card';
    label.dataset.sourceKey = sourceKey(candidate);
    label.style.setProperty('--score', String(Math.max(4, Math.min(Number(candidate.score) || 6, 14))));
    const checkbox = document.createElement('input');
    checkbox.type = 'checkbox';
    checkbox.checked = index < 5;
    checkbox.dataset.candidateIndex = String(index);
    const thumb = document.createElement('img');
    thumb.className = 'news-candidate-thumbnail';
    thumb.src = safeUrl(candidate.thumbnail, fallbackThumbnail(candidate));
    thumb.alt = '';
    thumb.loading = 'lazy';
    const body = document.createElement('span');
    body.className = 'news-candidate-body';
    const title = newsHeadline('strong', candidate.title || 'Untitled candidate');
    const meta = document.createElement('em');
    const origin = { 'live-search': 'Live', 'digest-snapshot': 'Snapshot' }[candidate.origin];
    meta.textContent = displayMeta([origin, candidate.source, candidate.type, candidate.publishedAt]);
    if (candidate.score) meta.title = `Internal match signal ${candidate.score}`;
    const summary = document.createElement('span');
    const description = String(candidate.summary || candidate.url || '');
    if (/^https?:\/\/\S+$/i.test(description)) {
      // Snapshot cards may only have a URL. Keep the address copyable.
      let start = 0;
      for (const separator of description.matchAll(/[\w.-]\/|[?&#=]/g)) {
        const end = separator.index + separator[0].length;
        summary.append(description.slice(start, end), document.createElement('wbr'));
        start = end;
      }
      summary.append(description.slice(start));
    } else {
      summary.textContent = description;
    }
    const meter = document.createElement('span');
    meter.className = 'news-candidate-meter';
    meter.setAttribute('aria-hidden', 'true');
    body.append(title, meta, summary, meter);
    label.append(checkbox, thumb, body);
    list.append(label);
  });
  container.append(board, toolbar, list);
  renderSourceDetails(container, sourceStatus, queryPlan);
}

function slugify(value = 'generated-news-draft') {
  return (
    String(value)
      .toLowerCase()
      .replace(/[^a-z0-9가-힣]+/g, '-')
      .replace(/^-+|-+$/g, '')
      .slice(0, 80) || 'generated-news-draft'
  );
}

function draftMarkdown(draft) {
  const sourceLines = (draft.sources || [])
    .map(
      (source, index) =>
        `${index + 1}. [${source.title || 'Untitled source'}](${source.url || '#'}) — ${source.summary || source.source || ''}`,
    )
    .join('\n');
  return `# ${draft.title}\n\n${draft.summary}\n\n${draft.markdown}\n\n## Sources\n${sourceLines}\n`;
}

function escapeHtml(value = '') {
  return String(value).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;');
}

function inlineMarkdownHtml(text = '') {
  return escapeHtml(text)
    .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
    .replace(/`([^`]+)`/g, '<code>$1</code>')
    .replace(/\[([^\]]+)\]\((https?:[^)]+)\)/g, '<a href="$2" rel="noreferrer">$1</a>');
}

function markdownBlocksHtml(markdown = '') {
  return String(markdown || '')
    .split(/\n+/)
    .map((line) => line.trim())
    .filter(Boolean)
    .map((line) => {
      const heading = line.match(/^(#{2,3})\s+(.+)/);
      if (heading) return `<h${heading[1].length + 1}>${inlineMarkdownHtml(heading[2])}</h${heading[1].length + 1}>`;
      const list = line.match(/^[-*]\s+(.+)/);
      if (list) return `<p class="news-digest-list-line">• ${inlineMarkdownHtml(list[1])}</p>`;
      return `<p>${inlineMarkdownHtml(line)}</p>`;
    })
    .join('\n');
}

function buildPrintIssueHtml(draft) {
  const sources = (draft.sources || []).slice(0, 10);
  const sourceCards = sources
    .map(
      (source, index) => `
    <a class="news-digest-card generated-news-print-source" href="${escapeHtml(safeUrl(source.url, '#'))}">
      <span class="news-digest-card-index">${String(index + 1).padStart(2, '0')}</span>
      <span class="news-digest-card-copy">
        <strong>${escapeHtml(source.title || 'Untitled source')}</strong>
        <em>${escapeHtml(displayMeta([source.source, source.publishedAt]))}</em>
        <span>${escapeHtml(source.summary || source.url || '')}</span>
      </span>
    </a>`,
    )
    .join('\n');
  const generatedAt = new Date().toLocaleString('ko-KR', { timeZone: 'Asia/Seoul', dateStyle: 'medium', timeStyle: 'short' });
  const styleHref =
    (typeof document !== 'undefined'
      && document.querySelector('link[rel="stylesheet"][href^="/assets/style.css"]')?.getAttribute('href'))
    || '/assets/style.css';
  return `<!doctype html>
<html lang="ko">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>${escapeHtml(draft.title)} — Mud's Blog PDF</title>
  <link rel="stylesheet" href="${escapeHtml(styleHref)}" />
  <style>
    @page { size: A4; margin: 15mm; }
    body { background: #f7fbff; color: #0b1020; font-family: Inter, ui-sans-serif, system-ui, sans-serif; }
    a { color: inherit; text-decoration: none; }
    .generated-news-print { max-width: 860px; margin: 0 auto; }
    .generated-news-print .news-digest-hero { page-break-inside: avoid; }
    .generated-news-print .news-digest-hero-copy h1 { font-family: Georgia, serif; font-size: 2.6rem; line-height: 1.02; letter-spacing: -0.045em; margin: 0 0 12px; }
    .generated-news-print .news-digest-lead { font-size: 1.05rem; color: #30405b; }
    .generated-news-print .news-digest-meta-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px; margin-top: 18px; }
    .generated-news-print .news-digest-meta-card,
    .generated-news-print .news-digest-signal-brief,
    .generated-news-print .news-digest-card { border: 1px solid rgba(62,86,124,.22); background: rgba(255,255,255,.78); box-shadow: 0 12px 34px rgba(63,89,132,.12); }
    .generated-news-print .news-digest-meta-card { padding: 12px; }
    .generated-news-print .news-digest-signal-brief { padding: 20px; margin-top: 18px; }
    .generated-news-print .news-digest-signal-brief h2,
    .generated-news-print .news-digest-signal-brief h3 { font-family: Georgia, serif; letter-spacing: -0.025em; margin: 16px 0 8px; }
    .generated-news-print .news-digest-signal-brief p { margin: 0 0 11px; line-height: 1.72; }
    .generated-news-print .news-digest-card-grid { display: grid; gap: 10px; margin-top: 14px; }
    .generated-news-print .news-digest-card { display: grid; grid-template-columns: 42px minmax(0, 1fr); gap: 12px; padding: 13px; }
    .generated-news-print .news-digest-card-index { font-family: ui-monospace, monospace; color: #315ea8; font-weight: 800; }
    .generated-news-print .news-digest-card-copy { display: grid; gap: 4px; min-width: 0; }
    .generated-news-print .news-digest-card-copy em { color: #566274; font-size: .86rem; }
    .generated-news-print .news-digest-card-copy span { color: #30405b; overflow-wrap: anywhere; }
    .section-kicker, .news-digest-meta-label { color: #566274; font-size: .76rem; font-weight: 800; letter-spacing: .12em; text-transform: uppercase; }
    @media print { body { background: white; } .generated-news-print { max-width: none; } }
  </style>
</head>
<body data-layout="reader-post">
  <article class="news-digest-shell generated-news-print">
    <section class="news-digest-hero">
      <div class="news-digest-hero-copy">
        <p class="section-kicker">Focused Brief</p>
        <h1>${escapeHtml(draft.title)}</h1>
        <p class="news-digest-lead">${escapeHtml(draft.summary || '')}</p>
      </div>
      <div class="news-digest-meta-grid">
        <div class="news-digest-meta-card"><span class="news-digest-meta-label">Issue</span><strong>review draft</strong></div>
        <div class="news-digest-meta-card"><span class="news-digest-meta-label">Generated</span><strong>${escapeHtml(generatedAt)} KST</strong></div>
        <div class="news-digest-meta-card"><span class="news-digest-meta-label">Sources</span><strong>${sources.length} cards</strong></div>
      </div>
    </section>
    <section class="news-digest-signal-brief">
      <header class="news-digest-section-head"><p class="section-kicker">Signal Brief</p><h2>Draft copy</h2></header>
      ${markdownBlocksHtml(draft.markdown)}
    </section>
    <section class="news-digest-signal-brief">
      <header class="news-digest-section-head"><p class="section-kicker">Evidence</p><h2>Selected source cards</h2></header>
      <div class="news-digest-card-grid">${sourceCards}</div>
    </section>
  </article>
</body>
</html>`;
}

function openPrintIssue(draft) {
  document.querySelector('[data-news-print-frame]')?.remove();
  const frame = document.createElement('iframe');
  frame.dataset.newsPrintFrame = '';
  frame.title = 'Print focused brief';
  frame.setAttribute('aria-hidden', 'true');
  frame.setAttribute('sandbox', 'allow-same-origin allow-modals');
  frame.style.cssText = 'position:fixed;right:0;bottom:0;width:1px;height:1px;opacity:0;pointer-events:none;border:0';
  frame.addEventListener(
    'load',
    async () => {
      const printWindow = frame.contentWindow;
      if (!printWindow) return;
      await printWindow.document.fonts?.ready;
      if (!frame.isConnected) return;
      printWindow.addEventListener('afterprint', () => frame.remove(), { once: true });
      printWindow.focus();
      printWindow.print();
    },
    { once: true },
  );
  frame.srcdoc = buildPrintIssueHtml(draft);
  document.body.append(frame);
}

function downloadBlob(blob, filename) {
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = filename;
  document.body.append(anchor);
  anchor.click();
  anchor.remove();
  setTimeout(() => URL.revokeObjectURL(url), 500);
}

// Plain-text headlines only. Keep browser wrapping unless the last line is
// short and the headline exceeds the browser's usual six-line balance limit.
let pretext;
const preparedTitles = new WeakMap();

function titleLines(title) {
  const range = document.createRange();
  range.selectNodeContents(title);
  return range.getClientRects();
}

function resetTitle(title) {
  title.classList.remove('news-title-fit');
  title.style.removeProperty('max-width');
}

function fittedWidth(layout, { title, font, spacing, wordBreak, width, lines }) {
  let cached = preparedTitles.get(title);
  if (!cached || cached.font !== font || cached.spacing !== spacing || cached.wordBreak !== wordBreak) {
    const prepared = layout.prepare(title.textContent, font, { letterSpacing: spacing, wordBreak });
    cached = { prepared, font, spacing, wordBreak };
    preparedTitles.set(title, cached);
  }
  const count = (w) => layout.measureLineStats(cached.prepared, w).lineCount;
  if (count(width) !== lines.length) return width;
  let low = Math.ceil(width * 0.85);
  let high = Math.floor(width);
  while (low < high) {
    const mid = Math.floor((low + high) / 2);
    if (count(mid) <= lines.length) high = mid;
    else low = mid + 1;
  }
  return high + 2;
}

async function fitNewsTitles(changed, current) {
  const candidates = [];
  for (const entry of changed) {
    if (!current(entry)) continue;
    const { title, width } = entry;
    const style = getComputedStyle(title);
    const lineCount = Math.round(title.offsetHeight / parseFloat(style.lineHeight));
    if (lineCount <= 6 || parseFloat(style.wordSpacing)) continue;
    const lines = titleLines(title);
    if (lines.length !== lineCount || lines[lines.length - 1].width >= width * 0.45) continue;
    const font = `${style.fontStyle} ${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
    const wordBreak = style.wordBreak === 'keep-all' ? 'keep-all' : 'normal';
    candidates.push({ entry, title, width, lines, font, wordBreak, spacing: parseFloat(style.letterSpacing) || 0 });
  }
  if (!candidates.length) return;

  pretext ??= import('./pretext/layout.js').catch(() => null);
  const fonts = candidates.map(({ font, title }) => document.fonts.load(font, title.textContent));
  const [layout, loaded] = await Promise.all([pretext, Promise.allSettled(fonts)]);
  if (!layout) return;
  const applied = [];
  for (const [i, item] of candidates.entries()) {
    if (!current(item.entry) || loaded[i].status === 'rejected') continue;
    const width = fittedWidth(layout, item);
    if (width >= item.width) continue;
    item.title.classList.add('news-title-fit');
    item.title.style.maxWidth = `${width}px`;
    applied.push(item);
  }
  // Browser shaping (optical sizing, alternate glyphs) can differ from canvas.
  // Read all final lines before restoring any that did not actually improve.
  const rejected = applied.filter(({ title, lines }) => {
    const actual = titleLines(title);
    const last = lines.length - 1;
    return actual.length !== lines.length || actual[last].width <= lines[last].width;
  });
  for (const { title } of rejected) resetTitle(title);
}

function watchNewsTitles(root) {
  const latest = new WeakMap();
  const current = (entry) => entry.title.isConnected && latest.get(entry.title) === entry;
  const observer = new ResizeObserver((entries) => {
    const changed = [];
    for (const { target, contentRect: { width } } of entries) {
      const title = target.querySelector(':scope > :is(strong, h3)');
      // Text zoom or user spacing can change the height without changing width.
      const entry = { title, width };
      latest.set(title, entry);
      if (width) changed.push(entry);
    }
    if (!changed.length) return;
    requestAnimationFrame(() => {
      for (const entry of changed) {
        if (current(entry) && entry.title.classList.contains('news-title-fit')) resetTitle(entry.title);
      }
      fitNewsTitles(changed, current);
    });
  });
  return () => {
    observer.disconnect();
    // Observe the unmodified column, not the narrower headline inside it.
    for (const column of root.querySelectorAll('.news-candidate-body, .generated-news-cover, .generated-news-source-body')) {
      observer.observe(column);
    }
  };
}

function setupFocusedIssueLab() {
  const lab = document.querySelector('[data-focused-issue-lab]');
  if (!lab) return;
  const form = lab.querySelector('[data-news-search-form]');
  const output = lab.querySelector('[data-focused-issue-output]');
  const status = lab.querySelector('[data-focused-issue-status]');
  const results = lab.querySelector('[data-news-search-results]');
  const draftButton = lab.querySelector('[data-draft-selected-news]');
  const downloadButtons = [...lab.querySelectorAll('[data-download-draft]')];
  const dateInput = lab.querySelector('[name="date"]');
  const watchResults = watchNewsTitles(results);
  const watchDraft = watchNewsTitles(output);
  if (dateInput && !dateInput.value) dateInput.value = new Date().toISOString().slice(0, 10);

  let currentDraft = null;
  let pendingRequest = null;
  let state = createNewsDeskState({ date: dateInput?.value });

  const setDownloadEnabled = (enabled) => {
    for (const button of downloadButtons) button.disabled = !enabled;
  };

  const setDraftEnabled = (enabled) => {
    if (draftButton) draftButton.disabled = !enabled;
  };

  const selectedSources = () => [...lab.querySelectorAll('input[name="sources"]:checked')].map((input) => input.value).filter(Boolean);

  const selectedIndexes = () =>
    [...lab.querySelectorAll('[data-candidate-index]:checked')]
      .map((checkbox) => Number(checkbox.dataset.candidateIndex))
      .filter((index) => Number.isInteger(index));

  const setCandidateSelection = (checked) => {
    for (const checkbox of lab.querySelectorAll('[data-candidate-index]')) {
      checkbox.checked = checked;
    }
    return dispatch({ type: 'candidate.selection.changed', selectedIndexes: selectedIndexes() });
  };

  const setSourceGroupSelection = (button) => {
    const group = button.closest('[data-source-group]');
    if (!group) return;
    const checked = button.dataset.sourceGroupAction === 'select';
    for (const checkbox of group.querySelectorAll('input[name="sources"]')) {
      checkbox.checked = checked;
    }
  };

  const applyEffect = async (effect) => {
    if (effect.type === 'render-status') {
      setStatus(status, effect.message, effect.kind);
    } else if (effect.type === 'clear-output') {
      output.textContent = '';
      watchDraft();
      currentDraft = null;
    } else if (effect.type === 'set-download-enabled') {
      setDownloadEnabled(effect.enabled);
    } else if (effect.type === 'set-draft-enabled') {
      setDraftEnabled(effect.enabled);
    } else if (effect.type === 'render-candidates') {
      renderSearchResults(results, effect);
      watchResults();
    } else if (effect.type === 'render-draft') {
      currentDraft = renderFocusedIssue(output, effect.data);
      watchDraft();
    } else if (effect.type === 'cancel-request') {
      pendingRequest?.abort();
      pendingRequest = null;
    } else if (effect.type === 'post-json') {
      pendingRequest?.abort();
      const controller = new AbortController();
      pendingRequest = controller;
      const event = await runNewsDeskEffect(effect, { postJson: (path, body) => postJson(path, body, controller.signal) });
      if (pendingRequest === controller) pendingRequest = null;
      if (event) await dispatch(event);
    }
  };

  async function dispatch(event) {
    const step = newsDeskReducer(state, event);
    state = step.state;
    for (const effect of step.effects) {
      await applyEffect(effect);
    }
    lab.dataset.newsDeskPhase = state.phase;
  }

  results?.addEventListener('change', () => {
    dispatch({ type: 'candidate.selection.changed', selectedIndexes: selectedIndexes() });
  });

  results?.addEventListener('click', (event) => {
    const button = event.target.closest('[data-candidate-action]');
    if (!button) return;
    event.preventDefault();
    setCandidateSelection(button.dataset.candidateAction === 'select-all');
  });

  form?.addEventListener('click', (event) => {
    const button = event.target.closest('[data-source-group-action]');
    if (!button) return;
    event.preventDefault();
    setSourceGroupSelection(button);
  });

  form?.addEventListener('submit', (event) => {
    event.preventDefault();
    const formData = new FormData(form);
    dispatch({
      type: 'search.submitted',
      query: formData.get('query'),
      queryMode: formData.get('queryMode'),
      date: formData.get('date'),
      sources: selectedSources(),
    });
  });

  draftButton?.addEventListener('click', () => {
    dispatch({ type: 'candidate.selection.changed', selectedIndexes: selectedIndexes() }).then(() => dispatch({ type: 'draft.requested' }));
  });

  for (const button of downloadButtons) {
    button.addEventListener('click', () => {
      if (!currentDraft) return;
      const markdown = draftMarkdown(currentDraft);
      const filename = slugify(currentDraft.title);
      if (button.dataset.downloadDraft === 'pdf') {
        openPrintIssue(currentDraft);
      } else {
        downloadBlob(new Blob([markdown], { type: 'text/markdown;charset=utf-8' }), `${filename}.md`);
      }
    });
  }

  dispatch({ type: 'lab.mounted' });
  showSnapshotCoverage(lab.querySelector('[data-news-snapshot-status]'));
}

setupFocusedIssueLab();
document.body.dataset.blogLabReady = 'true';
