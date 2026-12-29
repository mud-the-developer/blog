import { test, expect } from '@playwright/test';
import fs from 'node:fs';

const rejectedCopy = [
  '읽기 좋은 노트',
  'Readable archive',
  'Markdown archive',
  'Pretext Kinetic Blog',
  'Research Radar',
  'README Post Template',
  'About Jinhyuk',
  'tokio · askama · htmx',
  'refresh fragment',
];

async function archivePostCount(page) {
  return page.evaluate(() => {
    const archive = JSON.parse(document.getElementById('archive-data')?.textContent || '[]');
    return Array.isArray(archive) ? archive.length : 0;
  });
}

test('personal homepage, writing, project and CV links work with the command palette', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto('/', { waitUntil: 'networkidle' });
  const archiveCount = await archivePostCount(page);
  expect(archiveCount).toBeGreaterThan(0);

  await expect(page.locator('html')).toHaveAttribute('data-runtime', 'tokio');
  await expect(page.locator('html')).toHaveAttribute('data-askama-template', 'index');
  await expect(page.locator('body')).toHaveAttribute('data-layout', 'v3-dossier');
  await expect(page.locator('body')).toHaveAttribute('data-palette', 'pair-07');
  await expect(page.locator('html')).not.toHaveAttribute('hx-boost', 'true');
  await expect(page.getByLabel('mud blog home')).toContainText('mud blog');
  await expect(page.locator('[data-theme-toggle]')).toBeVisible();
  await expect(page.locator('link[rel="stylesheet"][href^="/assets/style.css?v="]')).toHaveCount(1);
  await expect(page.locator('script[src^="/assets/site-chrome.mjs?v="]')).toHaveCount(1);
  await expect(page.locator('script[src^="/assets/pretext-stage.mjs?v="]')).toHaveCount(1);
  await expect(page.locator('script[src^="/assets/blog-lab.mjs"]')).toHaveCount(0);
  await expect(page.locator('script[src="/assets/pretext-polish.mjs"]')).toHaveCount(0);
  await expect(page.locator('script[src="/assets/pretext-editorial.mjs"]')).toHaveCount(0);
  await expect(page.locator('script[src="/assets/pretext-field.mjs"]')).toHaveCount(0);

  const bioWrap = page.locator('.v3-bio-wrap');
  const lines = await bioWrap.locator('p').evaluate((bio) => {
    const range = document.createRange();
    range.selectNodeContents(bio);
    return [...range.getClientRects()].map((rect) => rect.width);
  });
  expect(lines.length).toBeGreaterThanOrEqual(2);
  expect(Math.max(...lines)).toBeLessThanOrEqual((await bioWrap.boundingBox()).width + 1);
  expect(Math.min(...lines)).toBeGreaterThan(Math.max(...lines) / 2);

  // Home links to the latest independent writing, separately from projects.
  await expect(page.locator('[data-research-cluster]')).toHaveCount(0);
  await expect(page.locator('[data-theme-filter-bar]')).toHaveCount(0);
  await expect(page.getByRole('region', { name: 'Writing', exact: true }).getByRole('link', { name: /slower beam controller/i })).toHaveAttribute('href', '/posts/slower-beam-controller/');

  // Calm personal-site sections: 2x2 Selected Work, minimal Publications (no Copy BibTeX on home), Affiliations strip
  await expect(page.locator('.v3-work-tile')).toHaveCount(4);
  const snapshot = await (await page.request.get('/cfp/data/latest.json')).json();
  const calendarCard = page.locator('.v3-work-tile').filter({ has: page.getByRole('heading', { name: 'Call for Papers', exact: true }) });
  await expect(calendarCard.locator('time')).toHaveAttribute('datetime', snapshot.issueDate);
  await expect(calendarCard).toContainText(`${snapshot.activeCount} calls were open at collection`);
  await expect(page.locator('.v3-pub-row')).toHaveCount(3);
  await expect(page.locator('.v3-affil-item')).toHaveCount(3);
  await expect(page.locator('[data-copy-bibtex]')).toHaveCount(0);
  await expect(page.locator('a[href="/cv/jinhyuk-kim-cv.pdf"]')).toHaveCount(0);
  await page.locator('[data-cmd-open]').click();
  await expect(page.locator('[data-cmd-backdrop]')).toBeVisible();
  await page.locator('[data-cmd-input]').fill('MWC');
  await expect(page.locator('.v3-cmd-item').first()).toHaveAttribute('href', /mwc/i);
  await page.keyboard.press('Escape');
  await expect(page.locator('[data-cmd-backdrop]')).toBeHidden();

  // Check no legacy/rejected copy or private phone number
  const visibleText = await page.evaluate(() => document.body.textContent || '');
  expect(visibleText).not.toMatch(/(?:\(\+82\)\s*)?0?10-\d{4}-\d{4}/);
  for (const copy of rejectedCopy) {
    expect(visibleText).not.toContain(copy);
  }

  const audit = await page.evaluate(() => {
    const css = [...document.styleSheets]
      .flatMap((sheet) => {
        try {
          return [...sheet.cssRules].map((rule) => rule.cssText);
        } catch (_error) {
          return [];
        }
      })
      .join('\n');
    return {
      hasDecorativeBackgroundPattern: /radial-gradient|repeating-linear-gradient|skewY|orbit|bubble|stripe/i.test(css),
      mentionsNeon: css.toLowerCase().includes('neon'),
      decorativeCount: document.querySelectorAll('.pretext-rain-stage,.pretext-loom-stage,.pretext-cat-sprite,[data-pretext-polish],[data-pretext-editorial]').length,
      scrollWidth: document.documentElement.scrollWidth,
      clientWidth: document.documentElement.clientWidth,
    };
  });
  expect(audit.hasDecorativeBackgroundPattern).toBe(false);
  expect(audit.mentionsNeon).toBe(false);
  expect(audit.decorativeCount).toBe(0);
  expect(audit.scrollWidth).toBeLessThanOrEqual(audit.clientWidth + 1);

  // Single-key shortcut 'p' navigates from home to /projects/
  await Promise.all([
    page.waitForURL('**/projects/'),
    page.keyboard.press('p'),
  ]);
  await expect(page.locator('html')).toHaveAttribute('data-askama-template', 'projects');
  await expect(page.locator('[data-theme-filter-bar]')).toHaveCount(0);
  await expect(page.locator('a[href="/posts/matter-design/"]').first()).toBeVisible();
  await expect(page.locator('a[href="/posts/paseo-tools/"]').first()).toBeVisible();
  await expect(page.locator('a[href="/posts/mudplot/"]').first()).toBeVisible();
  await expect(page.locator('a[href="/posts/rusty-note/"]').first()).toBeVisible();
  await expect(page.locator('a[href="/posts/licheerv-nano-fido2/"]').first()).toBeVisible();
  await expect(page.locator('a[href="/posts/hwp-editor-public/"]').first()).toBeVisible();
  await expect(page.locator('a[href="/posts/niri-desktop-suite/"]').first()).toBeVisible();

  // Reader UX on OSS project post (video, TOC, MathML, syntax highlighting, copy button, prev/next pager)
  await page.goto('/posts/mudplot/');
  await expect(page.locator('html')).toHaveAttribute('lang', 'en');
  await expect(page.locator('video')).toBeVisible();
  await expect(page.locator('.post-toc')).toBeVisible();
  expect(await page.locator('math').count()).toBeGreaterThanOrEqual(2);
  await expect(page.locator('.code-block')).toHaveCount(1);
  const copyCodeBtn = page.locator('[data-copy-code]').first();
  await copyCodeBtn.click();
  await expect(copyCodeBtn).toHaveText(/Copied|Ready/);
  await expect(page.locator('.post-pager')).toBeVisible();

  // Dedicated /cv/ page
  await page.goto('/cv/');
  await expect(page.locator('html')).toHaveAttribute('data-askama-template', 'cv');
  await expect(page.locator('#education')).toContainText('Yonsei University');
  await expect(page.locator('#experience')).toContainText('Singapore University of Technology and Design');
  await expect(page.locator('#publications .v3-work-card')).toHaveCount(3);
  await expect(page.locator('[data-scholar-summary]')).toContainText('citations');
  const paper = page.locator('#publications article').first();
  const bib = await page.request.get(await paper.getByRole('link', { name: 'Download BibTeX' }).getAttribute('href'));
  expect(bib.ok()).toBe(true);
  await page.context().grantPermissions(['clipboard-read', 'clipboard-write'], { origin: new URL(page.url()).origin });
  await paper.getByRole('button', { name: 'Copy BibTeX' }).click();
  await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(await bib.text());
  await expect(page.locator('a[href="/cv/jinhyuk-kim-cv.pdf"]')).toBeVisible();
  await expect(page.locator('footer a[href="/rss.xml"]')).toBeVisible();
  const cvText = await page.evaluate(() => document.body.textContent || '');
  expect(cvText).not.toMatch(/(?:\(\+82\)\s*)?0?10-\d{4}-\d{4}/);
  expect(cvText).not.toContain('Submitted to');
  await page.setViewportSize({ width: 320, height: 750 });
  await page.goto('/writing/');
  await expect(page.locator('html')).toHaveAttribute('data-askama-template', 'writing');
  await expect(page.locator('footer a[href="/rss.xml"]')).toBeVisible();
  const notes = page.getByRole('region', { name: 'Published notes' });
  const essay = notes.getByRole('link', { name: /slower beam controller/i });
  await expect(essay).toHaveCount(1);
  await expect(essay).toBeInViewport();
  await essay.click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('When a slower beam controller can help');
  await expect(page.locator('a.back-link')).toHaveAttribute('href', '/writing/');
});

test('research sources sit beside their own measurements and follow them inline on phones', async ({ page }) => {
  await page.goto('/posts/slower-beam-controller/');
  for (const [width, largeText] of [[1440, false], [320, false], [1280, true]]) {
    await page.setViewportSize({ width, height: 900 });
    if (largeText) await page.addStyleTag({ content: 'html { font-size: 200% !important; }' });
    for (const [name, value, url] of [
      ['Timing source', '1,475 ms', '/posts/mwc26-ai-ran-beamforming/#technical-scope'],
      ['Throughput source', '16.45 Mbps', '/assets/media/mwc26-kit/v3/measurements.json'],
    ]) {
      const note = page.getByRole('complementary', { name });
      await expect(note.getByRole('link')).toHaveAttribute('href', url);
      const prose = await page.locator('.post-body > p').filter({ hasText: value }).boundingBox();
      const source = await note.boundingBox();
      if (width === 320 || largeText) {
        expect(source.y).toBeGreaterThanOrEqual(prose.y + prose.height);
        expect(source.x + source.width).toBeLessThanOrEqual(width);
      } else {
        expect(source.x).toBeGreaterThan(prose.x + prose.width);
        expect(source.y).toBeCloseTo(prose.y, 0);
      }
    }
  }
});

test('local preview serves focused issue API and a dedicated news page', async ({ page, request }) => {
  const api = await request.post('/api/focused-issue', {
    data: { date: '2026-04-14', keywords: 'open RAN, Gemma', limit: 4 },
  });
  expect(api.status()).not.toBe(404);
  expect(api.ok()).toBe(true);
  const payload = await api.json();
  expect(payload.ok).toBe(true);
  expect(payload.issue.title).toContain('open RAN');
  expect(payload.sources.length).toBeGreaterThan(0);

  await page.goto('/news/archive/');
  await expect(page.locator('html')).toHaveAttribute('data-askama-template', 'news');
  await expect(page.locator('body')).toHaveAttribute('data-layout', 'news-index');
  await expect(page.getByRole('heading', { name: 'News archive', exact: true })).toBeVisible();
  await expect(page.locator('.site-header nav a[href="/news/"]')).toHaveAttribute('aria-current', 'page');
  await expect(page.locator('a[href="/news/search/"]').first()).toBeVisible();
  await expect(page.locator('[data-focused-issue-lab]')).toHaveCount(0);
  await expect(page.locator('[data-news-visual-summary] svg.news-visual-svg')).toHaveCount(2);
  const newsVisualBox = await page.locator('[data-news-visual-summary] svg.news-visual-svg').first().boundingBox();
  expect(newsVisualBox?.width ?? 0).toBeGreaterThan(200);
  await expect(page.locator('[data-news-featured] .news-feature-card')).toHaveCount(1);
  await expect(page.locator('[data-news-featured] strong')).toBeInViewport();
  const newsIssues = await page.locator('[data-news-monthly-archive] .news-month-link').count();
  await expect(page.locator('[data-news-recent] .news-row')).toHaveCount(Math.min(7, Math.max(0, newsIssues - 1)));
  await expect(page.locator('[data-news-monthly-archive] .news-month-link')).toHaveCount(newsIssues);
  await expect(page.getByRole('link', { name: 'Latest source snapshot' })).toHaveAttribute('href', '/news/data/latest.json');
  await expect(page.locator('[data-news-digest-json]')).toHaveCount(0);
  const { trends, source_counts: sources } = JSON.parse(fs.readFileSync('data/news/latest.json', 'utf8'));
  await page.setViewportSize({ width: 320, height: 640 });
  const values = page.locator('[data-news-visual-summary] dl');
  const topic = trends.find((row) => row.label.trim());
  const chartSources = sources.filter((row) => row.label.trim() && row.value > 0).slice(0, 6);
  const [source] = chartSources;
  const total = chartSources.reduce((sum, row) => sum + row.value, 0);
  await expect(values.first().locator('dt').first()).toHaveText(topic.label);
  await expect(values.first().locator('dd').first()).toContainText(`${topic.count} total · ${topic.fresh_count} new`);
  await expect(values.last().locator('dt').first()).toHaveText(source.label);
  await expect(values.last().locator('dd').first()).toHaveText(`${source.value} · ${Math.round(source.value / total * 100)}%`);
  for (const list of await values.all()) {
    expect((await list.boundingBox()).width).toBeGreaterThan(200);
  }
  await page.setViewportSize({ width: 1280, height: 900 });
  const latest = page.locator('[data-news-monthly-archive] .news-month-link').first();
  const title = await latest.locator('strong').textContent();
  const featured = page.locator('[data-news-featured] .news-feature-card');
  await expect(featured).toHaveAttribute('href', await latest.getAttribute('href'));
  await expect(featured.locator('strong')).toHaveText(title);
  await featured.click();
  await expect(page.locator('article.post-reader > h1')).toHaveText(title);
  await page.goto('/news/search/');
  await expect(page.locator('html')).toHaveAttribute('data-askama-template', 'news-search');
  await expect(page.locator('.site-header nav a[href="/news/"]')).toHaveAttribute('aria-current', 'page');
  await expect(page.locator('[data-focused-issue-lab]')).toBeVisible();
  await expect(page.getByText('AI-assisted expansion', { exact: true })).toBeVisible();
  await expect(page.getByText('Gemma 4', { exact: false })).toHaveCount(0);
  await expect(page.locator('[data-overview-figure]')).toHaveCount(0);
});

test('preview searches only the selected snapshot source and rejects an empty selection', async ({ request }) => {
  const feed = await (await request.get('/news/data/latest.json')).json();
  const expected = feed.all.filter(item => item.source.trim().toLowerCase() === 'x.com').length;
  const query = { query: 'nonexistent-item-19ba97', queryMode: 'exact' };
  const response = await request.post('/api/news-search', { data: { ...query, sources: ['x'] } });
  expect(response.ok()).toBe(true);
  const result = await response.json();
  expect(result.candidates).toEqual([]);
  expect(result.sourceStatus).toEqual([expect.objectContaining({
    id: 'x', provenance: 'snapshot', indexedCount: expected, capturedAt: feed.generatedAt,
    status: expected ? 'no-matches' : 'not-indexed',
  })]);
  expect((await request.post('/api/news-search', { data: { ...query, sources: [] } })).status()).toBe(400);
});

test('mobile news digest shows complete titles for all visible stories', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto('/news/archive/');
  const latestHref = await page.locator('[data-news-featured] a.news-feature-card').first().getAttribute('href');
  expect(latestHref).toMatch(/^\/posts\/\d{4}-\d{2}-\d{2}-ai-news-digest\/$/);
  await page.goto(latestHref);

  const audit = await page.evaluate(() => {
    const isVisible = (node) => {
      if (!node) return false;
      const style = getComputedStyle(node);
      const box = node.getBoundingClientRect();
      return style.display !== 'none' && style.visibility !== 'hidden' && box.width > 0 && box.height > 0;
    };
    const paperRows = [...document.querySelectorAll('.news-digest-compact-row--paper')];
    const paperTitles = paperRows.map((row) => row.querySelector('.news-digest-compact-copy > strong')?.textContent.trim() || '');
    const paperLeadTitles = [...document.querySelectorAll('.news-digest-lead-card--paper strong')];
    const repoRows = [...document.querySelectorAll('.news-digest-compact-row--repo')];
    return {
      visiblePaperRows: paperRows.filter(isVisible).length,
      visibleRepoRows: repoRows.filter(isVisible).length,
      paperTitles,
      visiblePaperLeadTitles: paperLeadTitles.filter(isVisible).map((title) => title.textContent.trim()),
      clippedTitles: [...document.querySelectorAll('.news-digest-lead-card strong, .news-digest-compact-copy > strong')]
        .filter((title) => isVisible(title) && (title.scrollHeight > title.clientHeight + 1 || title.scrollWidth > title.clientWidth + 1))
        .map((title) => title.textContent),
      scrollWidth: document.documentElement.scrollWidth,
      clientWidth: document.documentElement.clientWidth,
    };
  });

  expect(audit.visiblePaperRows).toBeGreaterThanOrEqual(1);
  expect(audit.visibleRepoRows).toBeGreaterThanOrEqual(1);
  expect(audit.paperTitles.every((title) => title.length > 0)).toBe(true);
  expect(audit.paperTitles.some((title) => title.endsWith('…'))).toBe(false);
  expect(audit.visiblePaperLeadTitles.some((title) => title.endsWith('…'))).toBe(false);
  expect(audit.clippedTitles).toEqual([]);
  expect(audit.scrollWidth).toBeLessThanOrEqual(audit.clientWidth + 1);

  for (const width of [320, 561, 901, 1280]) {
    await page.setViewportSize({ width, height: 844 });
    if (width === 1280) await page.addStyleTag({ content: 'html { font-size: 200% }' });
    if (width > 560) await expect(page.locator('.news-digest-compact-row--paper .news-digest-row-visual em').first()).toBeVisible();
    const broken = await page.evaluate(async () => {
      await document.fonts.ready;
      const labels = document.querySelectorAll('.news-digest-row-visual > *, .news-digest-lead-index');
      return [...labels].filter((el) => {
        if (!el.offsetWidth) return false;
        const range = document.createRange();
        range.selectNodeContents(el);
        const box = el.closest('.news-digest-row-visual, .news-digest-lead-index').getBoundingClientRect();
        const lines = [...range.getClientRects()];
        return lines.length > 1 || lines.some((line) => line.left < box.left - 1 || line.right > box.right + 1);
      }).map((el) => el.textContent);
    });
    expect(broken, `source and category labels at ${width}px`).toEqual([]);
  }
});

test('narrow inline paths preserve the filename, link and copyable text at double size', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 844 });
  await page.goto('/posts/cfp-radar-system/');
  await page.addStyleTag({ content: 'html { font-size: 200% }' });
  const path = '/cfp/data/latest.json';
  const link = page.getByRole('link', { name: path, exact: true });
  await expect(link).toHaveAttribute('href', path);
  const result = await link.evaluate(async (el) => {
    await document.fonts.ready;
    const range = document.createRange();
    range.selectNodeContents(el);
    const text = range.toString();
    const walker = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
    let offset = text.lastIndexOf('/') + 1;
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      if (offset < node.length) {
        range.setStart(node, offset);
        break;
      }
      offset -= node.length;
    }
    return { text, lines: new Set([...range.getClientRects()].map((rect) => rect.top)).size };
  });
  expect(result).toEqual({ text: path, lines: 1 });
});

test('narrow project tables and enlarged headings wrap between words', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto('/posts/mwc25-drl-beamforming/');
  const splitWords = (locator) => locator.evaluate(async (el) => {
    await document.fonts.ready;
    const text = el.firstChild;
    const range = document.createRange();
    return [...text.data.matchAll(/[A-Za-z]+/g)].filter(({ index, 0: word }) => {
      range.setStart(text, index);
      range.setEnd(text, index + word.length);
      return range.getClientRects().length > 1;
    }).map(([word]) => word);
  });
  expect(await splitWords(page.getByRole('cell', { name: 'Downlink throughput' }))).toEqual([]);

  await page.setViewportSize({ width: 320, height: 844 });
  const title = page.locator('.post-reader > h1');
  const titleSize = () => title.evaluate((el) => parseFloat(getComputedStyle(el).fontSize));
  const original = await titleSize();
  await page.addStyleTag({ content: 'html { font-size: 200% }' });
  expect(await titleSize()).toBeGreaterThan(original);
  expect(await splitWords(title)).toEqual([]);
});

test('theme follows the system default and persists toggled override across navigation, reload, and back', async ({ browser }) => {
  const darkContext = await browser.newContext({ colorScheme: 'dark', viewport: { width: 1280, height: 820 } });
  const darkPage = await darkContext.newPage();
  await darkPage.goto('/');
  await expect(darkPage.locator('[data-theme-toggle]')).toHaveAttribute('data-active-theme', 'system-dark');
  let themeAudit = await darkPage.evaluate(() => {
    const style = getComputedStyle(document.body);
    return {
      htmlTheme: document.documentElement.dataset.theme || '',
      bg: style.backgroundColor,
      pressed: document.querySelector('[data-theme-toggle]')?.getAttribute('aria-pressed'),
      iconLabel: document.querySelector('[data-theme-toggle] .theme-toggle-label')?.textContent || '',
      saved: window.localStorage.getItem('mud-blog-theme'),
    };
  });
  expect(themeAudit.htmlTheme).toBe('');
  expect(themeAudit.pressed).toBe('false');
  expect(themeAudit.iconLabel).toContain('Dark');
  expect(themeAudit.saved).toBeNull();
  expect(themeAudit.bg).not.toBe('rgb(246, 242, 234)');

  await darkPage.locator('[data-theme-toggle]').click();
  await expect(darkPage.locator('html')).toHaveAttribute('data-theme', 'light');
  await expect(darkPage.locator('[data-theme-toggle]')).toHaveAttribute('aria-pressed', 'true');
  await expect(darkPage.locator('[data-theme-toggle]')).toHaveAttribute('data-active-theme', 'light');
  themeAudit = await darkPage.evaluate(() => ({
    saved: window.localStorage.getItem('mud-blog-theme'),
    iconLabel: document.querySelector('[data-theme-toggle] .theme-toggle-label')?.textContent || '',
  }));
  expect(themeAudit.saved).toBe('light');
  expect(themeAudit.iconLabel).toContain('Light');

  // Persists across reload and cross-page navigation
  await darkPage.reload();
  await expect(darkPage.locator('html')).toHaveAttribute('data-theme', 'light');
  await expect(darkPage.locator('[data-theme-toggle]')).toHaveAttribute('data-active-theme', 'light');

  await darkPage.locator('a[href="/posts/cfp-radar-system/"]').first().click();
  await darkPage.waitForURL('**/posts/cfp-radar-system/');
  await expect(darkPage.locator('html')).toHaveAttribute('data-theme', 'light');

  // Named section links follow their href; browser Back still retraces the visit.
  await darkPage.locator('a.back-link').click();
  await expect(darkPage).toHaveURL(/\/projects\/$/);
  await darkPage.goBack();
  await expect(darkPage).toHaveURL(/\/posts\/cfp-radar-system\/$/);
  await darkPage.goBack();
  await expect(darkPage.locator('html')).toHaveAttribute('data-askama-template', 'index');
  await expect(darkPage.locator('html')).toHaveAttribute('data-theme', 'light');
  await expect(darkPage.locator('.v3-bio-source')).toBeVisible();

  // Browser goBack / goForward preserves persisted theme
  await darkPage.goForward();
  await expect(darkPage).toHaveURL(/\/posts\/cfp-radar-system\/$/);
  await expect(darkPage.locator('html')).toHaveAttribute('data-theme', 'light');
  await darkContext.close();
});

test('global blog chrome is glass over space black with an inverted light mode and no decorative patterns', async ({ browser }) => {
  const context = await browser.newContext({ colorScheme: 'dark', viewport: { width: 1280, height: 900 } });
  const page = await context.newPage();
  await page.goto('/news/search/');

  const auditTheme = async (
    selectors = ['.site-header', '.focused-issue-lab'],
  ) =>
    page.evaluate((selectorsToAudit) => {
      const css = [...document.styleSheets]
        .flatMap((sheet) => {
          try {
            return [...sheet.cssRules].map((rule) => rule.cssText);
          } catch (_error) {
            return [];
          }
        })
        .join('\n');
      const parseRgb = (value) =>
        (value.match(/rgba?\(([^)]+)\)/)?.[1] || '')
          .split(',')
          .slice(0, 3)
          .map((part) => Number.parseFloat(part));
      const bodyRgb = parseRgb(getComputedStyle(document.body).backgroundColor);
      const glass = selectorsToAudit.map((selector) => {
        const node = document.querySelector(selector);
        const style = node ? getComputedStyle(node) : null;
        return {
          selector,
          present: Boolean(node),
          background: style?.backgroundColor || '',
          backdrop: style ? style.backdropFilter || style.webkitBackdropFilter || '' : '',
          border: style?.borderColor || '',
        };
      });
      return {
        bodyRgb,
        hasPatterns: /radial-gradient|repeating-linear-gradient|skewY|orbit|bubble|stripe/i.test(css),
        hasSpaceTokens: css.includes('--space-bg') && css.includes('--glass-bg') && css.includes('--glass-blur'),
        glass,
        scrollWidth: document.documentElement.scrollWidth,
        clientWidth: document.documentElement.clientWidth,
      };
    }, selectors);

  const dark = await auditTheme();
  expect(dark.bodyRgb.every((channel) => channel <= 22)).toBe(true);
  expect(dark.hasPatterns).toBe(false);
  expect(dark.hasSpaceTokens).toBe(true);
  expect(dark.glass.every((item) => item.present && item.backdrop.includes('blur'))).toBe(true);
  expect(dark.scrollWidth).toBeLessThanOrEqual(dark.clientWidth + 1);

  // CSS glass is what the home page shows without a graphics card.
  await page.addInitScript(() => { HTMLCanvasElement.prototype.getContext = () => null; });
  await page.goto('/');
  const homeDark = await auditTheme(['.site-header', '[data-glass]']);
  expect(homeDark.glass.every((item) => item.present && item.backdrop.includes('blur'))).toBe(true);
  expect(homeDark.hasPatterns).toBe(false);
  expect(homeDark.scrollWidth).toBeLessThanOrEqual(homeDark.clientWidth + 1);

  await page.goto('/writing/');
  const writingDark = await auditTheme(['.site-header']);
  await expect(page.locator('.post-card strong').first()).toBeInViewport();
  expect(writingDark.glass.every((item) => item.present && item.backdrop.includes('blur'))).toBe(true);
  expect(writingDark.scrollWidth).toBeLessThanOrEqual(writingDark.clientWidth + 1);
  await page.goto('/news/search/');
  await page.locator('[data-theme-toggle]').click();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
  const light = await auditTheme();
  expect(light.bodyRgb.every((channel) => channel >= 232)).toBe(true);
  expect(light.hasPatterns).toBe(false);
  expect(light.glass.every((item) => item.present && item.backdrop.includes('blur'))).toBe(true);
  expect(light.scrollWidth).toBeLessThanOrEqual(light.clientWidth + 1);

  await context.close();
});

test('reduced transparency keeps navigation opaque while scrolling and changing pages', async ({ page, context }) => {
  const session = await context.newCDPSession(page);
  await session.send('Emulation.setEmulatedMedia', {
    features: [{ name: 'prefers-reduced-transparency', value: 'reduce' }],
  });
  await page.goto('/');
  await page.mouse.wheel(0, 480);
  await expect.poll(() => page.evaluate(() => scrollY)).toBeGreaterThan(0);

  const header = page.getByRole('banner');
  const writing = header.getByRole('link', { name: 'writing', exact: true });
  await expect(header).toBeInViewport();
  await expect(header).toHaveCSS('backdrop-filter', 'none');
  await expect(header).toHaveCSS('background-color', /^rgb\(/);
  await writing.press('Enter');
  await expect(writing).toHaveAttribute('aria-current', 'page');
  await expect(header).toHaveCSS('background-color', /^rgb\(/);
});

test('dark mode keeps news desk buttons and chips readable', async ({ page }) => {
  await page.goto('/news/search/');
  await page.locator('[data-theme-toggle]').click();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');

  const contrastAudit = await page.evaluate(() => {
    const parseColor = (value) => {
      const text = value.trim();
      const rgb = text.match(/^rgba?\(([^)]+)\)$/);
      if (rgb) {
        const parts = rgb[1].split(/,\s*/).map(Number);
        return { r: parts[0], g: parts[1], b: parts[2], a: Number.isFinite(parts[3]) ? parts[3] : 1 };
      }
      const srgb = text.match(/^color\(srgb\s+([0-9.]+)\s+([0-9.]+)\s+([0-9.]+)(?:\s*\/\s*([0-9.]+))?\)$/);
      if (srgb) {
        return { r: Number(srgb[1]) * 255, g: Number(srgb[2]) * 255, b: Number(srgb[3]) * 255, a: srgb[4] ? Number(srgb[4]) : 1 };
      }
      return { r: 0, g: 0, b: 0, a: 1 };
    };
    const flatten = (fg, bg) => ({
      r: fg.r * fg.a + bg.r * (1 - fg.a),
      g: fg.g * fg.a + bg.g * (1 - fg.a),
      b: fg.b * fg.a + bg.b * (1 - fg.a),
      a: 1,
    });
    const luminance = (color) => {
      const channel = (value) => {
        const normalized = value / 255;
        return normalized <= 0.03928 ? normalized / 12.92 : ((normalized + 0.055) / 1.055) ** 2.4;
      };
      return 0.2126 * channel(color.r) + 0.7152 * channel(color.g) + 0.0722 * channel(color.b);
    };
    const contrast = (fg, bg) => {
      const l1 = luminance(fg);
      const l2 = luminance(bg);
      return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
    };
    const bodyBg = parseColor(getComputedStyle(document.body).backgroundColor);
    const checks = [
      ['theme toggle', '[data-theme-toggle]', 4.5],
      ['active nav', '.site-header nav a[aria-current="page"]', 4.5],
      ['search button', '.lab-form button[type="submit"]', 4.5],
      ['disabled draft button', '.draft-selected-button:disabled', 3.6],
      ['disabled markdown button', '.download-draft-button:disabled', 3.6],
      ['source chip', '.source-picker label', 4.5],
      ['query label', '.news-query label', 4.5],
    ];
    return checks.map(([name, selector, minimum]) => {
      const node = document.querySelector(selector);
      const style = getComputedStyle(node);
      const fg = parseColor(style.color);
      const rawBg = parseColor(style.backgroundColor);
      const bg = rawBg.a < 1 ? flatten(rawBg, bodyBg) : rawBg;
      return { name, selector, minimum, ratio: Number(contrast(fg, bg).toFixed(2)), color: style.color, background: style.backgroundColor };
    });
  });

  const failing = contrastAudit.filter((item) => item.ratio < item.minimum);
  expect(failing).toEqual([]);
});

test('post pages keep typography and layout aligned with the article width', async ({ page }) => {
  await page.goto('/posts/mwc26-ai-ran-beamforming/');
  await expect(page.locator('html')).toHaveAttribute('data-askama-template', 'post');
  await expect(page.locator('body')).toHaveAttribute('data-layout', 'reader-post');
  await expect(page.getByRole('heading', { name: 'LLM-Based 5G Beamforming for AI-RAN' })).toBeVisible();
  await expect(page.locator('[data-blog-chat]')).toHaveCount(0);
  await expect(page.locator('script[src="/assets/blog-lab.mjs"]')).toHaveCount(0);

  const audit = await page.evaluate(() => {
    const article = document.querySelector('.post-reader')?.getBoundingClientRect();
    const backLink = document.querySelector('.back-link')?.getBoundingClientRect();
    const metadata = document.querySelector('.post-reader > .eyebrow')?.getBoundingClientRect();
    const images = [...document.querySelectorAll('.post-body img')].map((image) => image.getBoundingClientRect().width);
    const body = document.querySelector('.post-body');
    const bodyStyles = body ? getComputedStyle(body) : null;
    return {
      articleWidth: article?.width || 0,
      imageMax: images.length ? Math.max(...images) : 0,
      backBottom: backLink?.bottom || 0,
      metadataTop: metadata?.top || 0,
      lineHeight: bodyStyles ? Number.parseFloat(bodyStyles.lineHeight) : 0,
      scrollWidth: document.documentElement.scrollWidth,
      clientWidth: document.documentElement.clientWidth,
    };
  });
  expect(audit.articleWidth).toBeGreaterThanOrEqual(780);
  expect(audit.articleWidth).toBeLessThanOrEqual(1320);
  expect(audit.imageMax).toBeLessThanOrEqual(audit.articleWidth + 1);
  expect(audit.metadataTop).toBeGreaterThanOrEqual(audit.backBottom + 10);
  expect(audit.lineHeight).toBeGreaterThanOrEqual(30.8);
  expect(audit.lineHeight).toBeLessThanOrEqual(32.5);
  expect(audit.scrollWidth).toBeLessThanOrEqual(audit.clientWidth + 1);
});

test('narrow news search and post chrome keep controls separated without overlap', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 640 });
  await page.goto('/news/search/');
  await expect(page.getByRole('searchbox', { name: 'Search query' })).toBeInViewport({ ratio: 1 });
  await expect(page.getByRole('button', { name: 'Search news' })).toBeInViewport({ ratio: 1 });

  const newsLayout = await page.evaluate(() => {
    const rect = (selector) => {
      const node = document.querySelector(selector);
      if (!node) return null;
      const box = node.getBoundingClientRect();
      return { left: box.left, top: box.top, right: box.right, bottom: box.bottom, width: box.width, height: box.height };
    };
    const rects = (selector) =>
      [...document.querySelectorAll(selector)].map((node) => {
        const box = node.getBoundingClientRect();
        return {
          left: box.left,
          top: box.top,
          right: box.right,
          bottom: box.bottom,
          width: box.width,
          height: box.height,
          text: node.textContent.trim(),
        };
      });
    const overlaps = (a, b) => a && b && a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top;
    const inside = (child, parent) => child && parent && child.left >= parent.left - 1 && child.right <= parent.right + 1;
    const query = rect('.query-mode-picker');
    const queryLegend = rect('.query-mode-picker legend');
    const queryLabels = rects('.query-mode-picker label');
    const sourcePicker = rect('.source-picker');
    const sourceGroups = rects('.source-picker-group');
    const sourceLabels = rects('.source-picker label');
    const sourceActionButtons = rects('.source-picker-group [data-source-group-action]');
    const actionButtons = rects('.draft-action-row button');
    const queryInput = document.querySelector('[name="query"]');
    return {
      scrollWidth: document.documentElement.scrollWidth,
      clientWidth: document.documentElement.clientWidth,
      queryLabelWidths: queryLabels.map((label) => label.width),
      queryLegendOverlaps: queryLabels.map((label) => overlaps(queryLegend, label)),
      queryLabelsInside: queryLabels.map((label) => inside(label, query)),
      sourceGroupWidths: sourceGroups.map((group) => group.width),
      sourceGroupsInside: sourceGroups.map((group) => inside(group, sourcePicker)),
      sourceLabelHeights: sourceLabels.map((label) => label.height),
      sourceActionHeights: sourceActionButtons.map((button) => button.height),
      queryInputFontSize: queryInput ? Number.parseFloat(getComputedStyle(queryInput).fontSize) : 0,
      actionButtonOverlaps: actionButtons.flatMap((button, index) => actionButtons.slice(index + 1).map((next) => overlaps(button, next))),
    };
  });
  expect(newsLayout.scrollWidth).toBeLessThanOrEqual(newsLayout.clientWidth + 1);
  expect(newsLayout.queryLabelWidths.every((width) => width >= 160)).toBe(true);
  expect(newsLayout.queryLegendOverlaps).toEqual([false, false]);
  expect(newsLayout.queryLabelsInside).toEqual([true, true]);
  expect(newsLayout.sourceGroupWidths.every((width) => width >= 160)).toBe(true);
  expect(newsLayout.sourceGroupsInside).toEqual([true, true, true, true]);
  expect(newsLayout.sourceLabelHeights.every((height) => height >= 44)).toBe(true);
  expect(newsLayout.sourceActionHeights.every((height) => height >= 44)).toBe(true);
  expect(newsLayout.queryInputFontSize).toBeGreaterThanOrEqual(16);
  expect(newsLayout.actionButtonOverlaps.every((value) => value === false)).toBe(true);

  await page.goto('/posts/mwc26-ai-ran-beamforming/');
  const postLayout = await page.evaluate(() => {
    const back = document.querySelector('.back-link')?.getBoundingClientRect();
    const metadata = document.querySelector('.post-reader > .eyebrow')?.getBoundingClientRect();
    const body = document.querySelector('.post-body');
    const bodyStyles = body ? getComputedStyle(body) : null;
    return {
      backBottom: back?.bottom || 0,
      metadataTop: metadata?.top || 0,
      scrollWidth: document.documentElement.scrollWidth,
      clientWidth: document.documentElement.clientWidth,
      bodyFontSize: bodyStyles ? Number.parseFloat(bodyStyles.fontSize) : 0,
      bodyLineHeight: bodyStyles ? Number.parseFloat(bodyStyles.lineHeight) : 0,
    };
  });
  expect(postLayout.scrollWidth).toBeLessThanOrEqual(postLayout.clientWidth + 1);
  expect(postLayout.metadataTop).toBeGreaterThanOrEqual(postLayout.backBottom + 10);
  expect(postLayout.bodyFontSize).toBeGreaterThanOrEqual(17);
  expect(postLayout.bodyLineHeight).toBeGreaterThanOrEqual(30.5);
});

test('news page searches candidates before drafting an issue and does not expose keys or overflow text', async ({ page }) => {
  await page.route('/api/news-search', async (route) => {
    const body = route.request().postDataJSON();
    expect(body.query).toContain('open RAN');
    expect(body.queryMode).toBe('gemma-expand');
    expect(body.sources).toEqual([
      'gdelt',
      'google-news-rss',
      'github-repositories',
      'arxiv',
      'huggingface-papers',
      'openalex',
      'crossref',
      'semantic-scholar',
      'google-scholar',
      'hacker-news',
      'x',
      'linkedin',
      'geeknews',
      'endigest',
    ]);
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        ok: true,
        query: body.query,
        queryMode: body.queryMode,
        searchQuery: 'open RAN Gemma OR O-RAN automation OR agentic RAN operations',
        keywords: ['open RAN Gemma', 'O-RAN automation', 'agentic RAN operations'],
        searched: [
          'gdelt',
          'google-news-rss',
          'github-repositories',
          'arxiv',
          'huggingface-papers',
          'openalex',
          'crossref',
          'semantic-scholar',
          'google-scholar',
          'hacker-news',
          'x',
          'linkedin',
          'geeknews',
          'endigest',
        ],
        candidates: [
          {
            id: 'gnews-1',
            title: 'Open RAN Gemma operations update',
            url: 'https://news.example/oran-gemma',
            source: 'Example News',
            summary: 'Search result about Gemma and O-RAN operations.',
            publishedAt: '2026-04-14T08:00:00Z',
            score: 12,
            origin: 'live-search',
            thumbnail: '/assets/news/thumb-vran.svg',
          },
          {
            id: 'github-1',
            title: 'ran-lab/gemma-oran',
            url: 'https://github.com/ran-lab/gemma-oran',
            source: 'GitHub',
            summary: 'Repository signal from search.',
            publishedAt: '2026-04-14T09:00:00Z',
            score: 9,
            origin: 'live-search',
            thumbnail: '/assets/news/thumb-repo.svg',
          },
        ],
      }),
    });
  });
  await page.route('/api/focused-issue', async (route) => {
    const body = route.request().postDataJSON();
    expect(body.keywords).toEqual(['open RAN Gemma', 'O-RAN automation', 'agentic RAN operations']);
    expect(body.candidates.length).toBeGreaterThanOrEqual(2);
    expect(body.candidates[0].origin).toBe('live-search');
    await new Promise((resolve) => setTimeout(resolve, 150));
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        ok: true,
        keywords: ['open RAN', 'Gemma'],
        issue: {
          title: 'Open RAN + Gemma Brief — 2026-04-14',
          summary: 'Ranked source context ready for review.',
          markdown: `## Open RAN + Gemma\nRanked **source context** ready for review.\n\n${'verylongtoken'.repeat(80)}`,
        },
        sources: [
          {
            title: 'Open RAN accelerator stack',
            score: 8.5,
            url: 'https://example.test/oran',
            source: 'Example News',
            thumbnail: '/assets/news/thumb-vran.svg',
          },
        ],
        warning: 'Gemma is not configured; rendered a source-backed fallback.',
      }),
    });
  });

  await page.addInitScript(() => {
    window.__newsPrintDocuments = [];
    window.__newsPrintCalled = false;
    const descriptor = Object.getOwnPropertyDescriptor(HTMLIFrameElement.prototype, 'contentWindow');
    Object.defineProperty(HTMLIFrameElement.prototype, 'contentWindow', {
      configurable: true,
      get() {
        if (!this.hasAttribute('data-news-print-frame')) return descriptor.get.call(this);
        return {
          document: { fonts: { ready: Promise.resolve() } },
          focus() {},
          addEventListener() {},
          print: () => {
            window.__newsPrintDocuments.push(this.srcdoc);
            window.__newsPrintCalled = true;
          },
        };
      },
    });
  });

  await page.goto('/news/search/');
  await expect(page.locator('[data-focused-issue-lab]')).toBeVisible();
  await expect(page.locator('[data-blog-chat]')).toHaveCount(0);
  await expect(page.getByText('Gemma guide')).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Ask Gemma' })).toHaveCount(0);
  await expect(page.locator('script[src^="/assets/blog-lab.mjs"]')).toHaveCount(1);
  await expect(page.getByRole('searchbox', { name: 'Search query' })).toBeVisible();
  await expect(page.getByRole('group', { name: 'Search query mode' })).toBeVisible();
  await expect(page.getByLabel('Exact keyword')).toBeChecked();
  await expect(page.getByLabel('AI-assisted expansion')).not.toBeChecked();
  await expect(page.getByRole('group', { name: 'News sources' })).toBeVisible();
  await expect(page.locator('.source-picker-group')).toHaveCount(4);
  await expect(page.locator('.source-picker-group[data-source-group="code"]')).toContainText('Code');
  await expect(page.locator('.source-picker-group[data-source-group="paper"]')).toContainText('Paper');
  await expect(page.locator('.source-picker-group[data-source-group="social"]')).toContainText('Social');
  await expect(page.locator('[data-source-group-action]')).toHaveCount(8);
  await page.locator('.source-picker-group[data-source-group="paper"] [data-source-group-action="clear"]').click();
  await expect(page.getByLabel('arXiv papers')).not.toBeChecked();
  await expect(page.getByLabel('Scholar link')).not.toBeChecked();
  await page.locator('.source-picker-group[data-source-group="paper"] [data-source-group-action="select"]').click();
  await expect(page.getByLabel('GDELT live web')).toBeChecked();
  await expect(page.getByLabel('Google News')).toBeChecked();
  await expect(page.getByLabel('GitHub repositories')).toBeChecked();
  await expect(page.getByLabel('arXiv papers')).toBeChecked();
  await expect(page.getByLabel('HF Papers')).toBeChecked();
  await expect(page.getByText('Hugging Face Papers')).toHaveCount(0);
  await expect(page.getByLabel('OpenAlex')).toBeChecked();
  await expect(page.getByLabel('Crossref')).toBeChecked();
  await expect(page.getByLabel('Semantic Scholar')).toBeChecked();
  await expect(page.getByLabel('Scholar link')).toBeChecked();
  await expect(page.getByLabel('Hacker News')).toBeChecked();
  await expect(page.getByRole('checkbox', { name: 'X', exact: true })).toBeChecked();
  await expect(page.getByLabel('LinkedIn')).toBeChecked();
  await expect(page.getByLabel('GeekNews')).toBeChecked();
  await expect(page.getByLabel('Endigest')).toBeChecked();
  await expect(page.getByRole('button', { name: 'Search news' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Draft from selected news' })).toBeDisabled();
  await expect(page.locator('[data-news-pretext-board]')).toHaveCount(0);
  await expect(page.getByText('RANKING LANES')).toHaveCount(0);
  await expect(page.getByLabel('GeekNews')).toHaveAccessibleDescription(/latest published snapshot, not live/);

  await page.getByRole('searchbox', { name: 'Search query' }).fill('open RAN AI');
  await page.getByLabel('AI-assisted expansion').check();
  const dateLayout = await page.getByLabel('Issue date').evaluate((node) => {
    const input = node.getBoundingClientRect();
    const field = node.closest('.issue-date-field')?.getBoundingClientRect();
    const form = node.closest('form')?.getBoundingClientRect();
    return {
      inputWidth: input.width,
      fieldWidth: field?.width || 0,
      formRight: form?.right || 0,
      inputRight: input.right,
      pageScroll: document.documentElement.scrollWidth,
      pageWidth: document.documentElement.clientWidth,
    };
  });
  expect(dateLayout.inputWidth).toBeGreaterThanOrEqual(140);
  expect(dateLayout.inputWidth).toBeLessThanOrEqual(dateLayout.fieldWidth + 1);
  expect(dateLayout.inputRight).toBeLessThanOrEqual(dateLayout.formRight + 1);
  expect(dateLayout.pageScroll).toBeLessThanOrEqual(dateLayout.pageWidth + 1);
  await page.getByRole('button', { name: 'Search news' }).click();
  await expect(page.locator('[data-news-search-results]')).toContainText('Open RAN Gemma operations update');
  await expect(page.locator('[data-news-search-results] input[type="checkbox"]')).toHaveCount(2);
  await expect(page.locator('.news-source-radar')).toContainText('2 source candidates');
  await expect(page.locator('.news-candidate-toolbar')).toBeVisible();
  await page.locator('.news-candidate-toolbar [data-candidate-action="clear-all"]').click();
  await expect(page.locator('[data-news-search-results] input[type="checkbox"]:checked')).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Draft from selected news' })).toBeDisabled();
  await page.locator('.news-candidate-toolbar [data-candidate-action="select-all"]').click();
  await expect(page.locator('[data-news-search-results] input[type="checkbox"]:checked')).toHaveCount(2);
  await expect(page.locator('.news-candidate-rank')).toHaveCount(0);
  await expect(page.locator('[data-news-search-results]')).not.toContainText(/score \d/i);
  await expect(page.locator('.news-candidate-meter')).toHaveCount(2);
  await page.setViewportSize({ width: 390, height: 844 });
  const mobileNewsLayout = await page.evaluate(() => {
    const card = document.querySelector('.news-candidate-card');
    const thumb = document.querySelector('.news-candidate-thumbnail');
    const labels = [...document.querySelectorAll('.source-picker label')].map((node) => node.getBoundingClientRect());
    const cardBox = card?.getBoundingClientRect();
    const thumbBox = thumb?.getBoundingClientRect();
    return {
      pageScroll: document.documentElement.scrollWidth,
      pageWidth: document.documentElement.clientWidth,
      cardColumns: card ? getComputedStyle(card).gridTemplateColumns : '',
      cardRight: cardBox?.right || 0,
      viewportRight: document.documentElement.clientWidth,
      thumbWidth: Math.round(thumbBox?.width || 0),
      crampedSourceLabels: labels.filter((box) => box.width < 92).length,
    };
  });
  expect(mobileNewsLayout.pageScroll).toBeLessThanOrEqual(mobileNewsLayout.pageWidth + 1);
  expect(mobileNewsLayout.cardRight).toBeLessThanOrEqual(mobileNewsLayout.viewportRight + 1);
  expect(mobileNewsLayout.cardColumns).toContain('58px');
  expect(mobileNewsLayout.thumbWidth).toBeGreaterThanOrEqual(54);
  expect(mobileNewsLayout.crampedSourceLabels).toBe(0);
  await page.setViewportSize({ width: 1280, height: 900 });
  await expect(page.getByRole('button', { name: 'Draft from selected news' })).toBeEnabled();
  await page.getByRole('button', { name: 'Draft from selected news' }).click();
  await expect(page.locator('[data-focused-issue-status] .status-pulse')).toBeVisible();
  await expect(page.locator('[data-focused-issue-status]')).toContainText('Drafting selected sources');
  await expect(page.locator('[data-focused-issue-output]')).toContainText('Open RAN + Gemma Brief');
  await expect(page.locator('[data-focused-issue-output]')).toContainText('Gemma is not configured');
  await expect(page.locator('[data-focused-issue-output]')).toContainText('Open RAN accelerator stack');
  await expect(page.locator('[data-focused-issue-output] .generated-news-card')).toBeVisible();
  await expect(page.locator('[data-focused-issue-output] .generated-news-cover')).toBeVisible();
  await expect(page.locator('[data-focused-issue-output] .generated-news-metrics')).toContainText('sources');
  await expect(page.locator('[data-focused-issue-output] .generated-news-tape')).toContainText(/Example News/i);
  await expect(page.locator('[data-focused-issue-output] strong').filter({ hasText: 'source context' })).toBeVisible();
  await expect(page.locator('[data-news-search-results]')).not.toContainText(/score \d/i);
  await expect(page.locator('[data-focused-issue-output] .generated-news-thumbnail')).toHaveCount(1);
  await expect(page.locator('[data-focused-issue-output] .generated-news-source')).toHaveCount(1);
  await expect(page.locator('[data-focused-issue-output] pre')).toHaveCount(0);
  await expect(page.locator('[data-overview-figure]')).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Download Markdown' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Download PDF' })).toBeVisible();
  await page.getByRole('button', { name: 'Download PDF' }).click();
  await expect.poll(() => page.evaluate(() => window.__newsPrintCalled)).toBe(true);
  const printAudit = await page.evaluate(() => ({
    called: window.__newsPrintCalled,
    html: window.__newsPrintDocuments?.[0] || '',
  }));
  expect(printAudit.called).toBe(true);
  expect(printAudit.html).toContain('generated-news-print');
  expect(printAudit.html).toContain('news-digest-shell');
  expect(printAudit.html).toContain('Open RAN + Gemma Brief');
  expect(printAudit.html).toContain('Open RAN accelerator stack');
  expect(printAudit.html).not.toContain('%PDF-1.4');
  const draftLayout = await page.evaluate(() => ({
    outputScroll: document.querySelector('[data-focused-issue-output]')?.scrollWidth || 0,
    outputWidth: document.querySelector('[data-focused-issue-output]')?.clientWidth || 0,
    pageScroll: document.documentElement.scrollWidth,
    pageWidth: document.documentElement.clientWidth,
  }));
  expect(draftLayout.outputScroll).toBeLessThanOrEqual(draftLayout.outputWidth + 1);
  expect(draftLayout.pageScroll).toBeLessThanOrEqual(draftLayout.pageWidth + 1);

  const html = await page.content();
  expect(html).not.toContain('GOOGLE_AI_API_KEY');
  expect(html).not.toContain('GEMINI_API_KEY');
});
