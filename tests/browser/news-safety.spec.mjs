import { test, expect } from '@playwright/test';

const candidate = {
  title: 'Review source',
  url: 'https://example.test/review',
  source: 'Review wire',
  summary: 'A fixture.',
  type: 'paper',
  thumbnail: '/assets/news/thumb-paper.svg',
};

async function submit(page, query) {
  await page.locator('[name="query"]').fill(query);
  await page.locator('[data-news-search-form] button[type="submit"]').click();
}

test('unsafe draft links stay inert and PDF uses an isolated print frame, not an HTML download', async ({ page }) => {
  await page.addInitScript(() => {
    window.__printedHtml = '';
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
            window.__printedHtml = this.srcdoc;
          },
        };
      },
    });
  });
  await page.route('**/api/news-search', (route) =>
    route.fulfill({ json: { ok: true, candidates: [candidate], keywords: ['review'], searched: ['fixture'] } }),
  );
  await page.route('**/api/focused-issue', (route) =>
    route.fulfill({
      json: {
        ok: true,
        usedGemma: false,
        modelName: 'models/gemma-4-31b-it',
        issue: {
          title: 'Review draft',
          summary: 'Safe rendering test',
          markdown:
            "## Evidence\n[Unsafe link](javascript:document.body.dataset.executed='yes';void 0)\n[Safe link](https://example.test/paper)",
        },
        sources: [{ ...candidate, url: "javascript:document.body.dataset.executed='yes';void 0", thumbnail: 'javascript:alert(1)' }],
      },
    }),
  );
  await page.goto('/news/search/');
  await submit(page, 'review');
  await expect(page.locator('[data-draft-selected-news]')).toBeEnabled();
  await page.locator('[data-draft-selected-news]').click();
  await expect(page.locator('.generated-news-body')).toContainText('Unsafe link');
  await expect(page.locator('.generated-news-metrics')).toContainText('local fallback');
  await expect(page.locator('.generated-news-metrics')).not.toContainText('gemma-4-31b-it');
  await expect(page.locator('.generated-news-body a')).toHaveCount(1);
  await page.locator('.generated-news-body').getByText('Unsafe link', { exact: true }).click();
  expect(await page.evaluate(() => document.body.dataset.executed)).toBeUndefined();
  await expect(page.locator('.generated-news-source')).not.toHaveAttribute('href');
  await expect(page.locator('.generated-news-thumbnail')).toHaveAttribute('src', /\/assets\/news\//);
  const downloads = [];
  page.on('download', (download) => downloads.push(download.suggestedFilename()));
  await page.locator('[data-download-draft="pdf"]').click();
  await expect.poll(() => page.evaluate(() => window.__printedHtml)).toContain('Review draft');
  await expect(page.locator('[data-news-print-frame]')).toHaveAttribute('sandbox', 'allow-same-origin allow-modals');
  expect(
    await page.evaluate(() => {
      const doc = new DOMParser().parseFromString(window.__printedHtml, 'text/html');
      return [...doc.querySelectorAll('a')].some((link) => link.getAttribute('href')?.startsWith('javascript:'));
    }),
  ).toBe(false);
  expect(downloads).toEqual([]);
});

test('older searches cannot overwrite the latest search even if transport ignores cancellation', async ({ page }) => {
  await page.addInitScript(() => {
    const original = window.fetch.bind(window);
    window.fetch = (url, init = {}) => original(url, { ...init, signal: undefined });
  });
  let release;
  let firstReceived;
  const arrived = new Promise((resolve) => {
    firstReceived = resolve;
  });
  await page.route('**/api/news-search', async (route) => {
    const { query } = route.request().postDataJSON();
    if (query === 'first-query') {
      firstReceived();
      await new Promise((resolve) => {
        release = resolve;
      });
    }
    await route.fulfill({ json: { ok: true, candidates: [{ ...candidate, title: query }], searched: ['fixture'] } });
  });
  await page.goto('/news/search/');
  await submit(page, 'first-query');
  await arrived;
  await submit(page, 'second-query');
  await expect(page.locator('.news-candidate-body strong')).toHaveText('second-query');
  const response = page.waitForResponse(
    (response) => response.url().endsWith('/api/news-search') && response.request().postDataJSON().query === 'first-query',
  );
  release();
  await response;
  await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  await expect(page.locator('.news-candidate-body strong')).toHaveText('second-query');
  await expect(page.locator('[name="query"]')).toHaveValue('second-query');
});

test('snapshot coverage and outcomes distinguish no entries, no matches, and failures without contacting providers', async ({ page }) => {
  const capturedAt = '2026-12-01T05:00:28.083079+00:00';
  await page.route('**/news/data/latest.json', (route) =>
    route.fulfill({ json: { generatedAt: capturedAt, all: [{ source: 'geeknews' }] } }),
  );
  const requests = [];
  const response = {
    ok: true,
    candidates: [],
    sourceStatus: [{ id: 'x', provenance: 'snapshot', status: 'not-indexed', indexedCount: 0, count: 0, capturedAt }],
  };
  await page.route('**/api/news-search', (route) => {
    requests.push(route.request().postDataJSON());
    return route.fulfill({ json: response });
  });
  await page.goto('/news/search/');
  const snapshot = page.locator('[data-news-snapshot-status]');
  await expect(snapshot).toContainText('X: no indexed entries.');
  await expect(snapshot).toContainText('GeekNews: 1 indexed entry.');
  await expect(snapshot.locator('time')).toHaveAttribute('datetime', capturedAt);
  for (const clear of await page.locator('[data-source-group-action="clear"]').all()) await clear.click();
  await submit(page, 'graph routing');
  const status = page.locator('[data-focused-issue-status]');
  await expect(status).toHaveText('Select at least one news source.');
  expect(requests).toHaveLength(0);

  const x = page.getByRole('checkbox', { name: 'X', exact: true });
  await x.check();
  await submit(page, 'graph routing');
  const results = page.locator('[data-news-search-results]');
  await expect(results).toContainText('X — Snapshot: No indexed entries.');
  await expect(results.locator('time')).toHaveAttribute('datetime', capturedAt);
  await expect(page.getByRole('button', { name: 'Draft from selected news' })).toBeDisabled();
  expect(requests[0]).toMatchObject({ sources: ['x'], queryMode: 'exact' });

  await x.uncheck();
  await page.getByRole('checkbox', { name: 'GeekNews', exact: true }).check();
  response.sourceStatus = [
    { id: 'geeknews', provenance: 'snapshot', status: 'no-matches', indexedCount: 1, count: 0, capturedAt: null },
  ];
  await submit(page, 'unrelated query');
  await expect(results).toContainText('GeekNews — Snapshot: No query matches.');
  await expect(results).toContainText('Capture time unknown.');
  await expect(results.locator('time')).toHaveCount(0);

  response.sourceStatus = [{ id: 'geeknews', provenance: 'snapshot', status: 'error', reason: 'Snapshot could not be loaded' }];
  await submit(page, 'graph routing');
  await expect(results).toContainText('GeekNews — Snapshot: Snapshot could not be loaded.');
  await expect(results).not.toContainText('No query matches.');
  await expect(status).toHaveAttribute('data-state', 'warning');
});

test('mixed search shows the actual fallback model, snapshot cards, and a non-draftable Scholar link', async ({ page }) => {
  await page.route('**/news/data/latest.json', (route) => route.fulfill({ json: { generatedAt: 'invalid', all: [] } }));
  await page.route('**/api/news-search', (route) =>
    route.fulfill({
      json: {
        ok: true,
        queryPlan: { usedGemma: true, modelName: 'models/gemini-2.5-flash-lite', modelFallbackFrom: 'models/gemma-4-31b-it' },
        candidates: [{ ...candidate, source: 'huggingface.co', origin: 'digest-snapshot' }],
        sourceStatus: [
          { id: 'huggingface-papers', provenance: 'snapshot', status: 'ok', count: 1, capturedAt: null, liveStatus: 'error' },
          {
            id: 'google-scholar', provenance: 'link-only', status: 'link-only', liveStatus: 'no-matches',
            url: 'https://scholar.google.com/scholar?hl=en&q=graph%20routing',
          },
        ],
      },
    }),
  );
  await page.goto('/news/search/');
  await expect(page.locator('[data-news-snapshot-status]')).toContainText('Capture time unknown.');
  await page.getByLabel('AI-assisted expansion').check();
  await submit(page, 'graph routing');
  const results = page.locator('[data-news-search-results]');
  await expect(results.locator('.news-candidate-body em')).toContainText('Snapshot · HF Papers');
  await expect(results).toContainText('HF Papers — Snapshot: 1 candidate returned. Live search failed.');
  await expect(results).toContainText('AI-assisted query plan: gemini-2.5-flash-lite (fallback for gemma-4-31b-it).');
  await expect(results.getByRole('link', { name: 'Open Google Scholar search' })).toHaveAttribute('href', /scholar\.google\.com/);
  await expect(results.getByRole('checkbox')).toHaveCount(1);
  await expect(page.getByRole('button', { name: 'Draft from selected news' })).toBeEnabled();
});

test('unknown pages and assets return 404, and wiki heading targets exist', async ({ page }) => {
  for (const path of ['/missing-review-page/', '/posts/missing-review-post/', '/assets/missing-review-script.js']) {
    const response = await page.request.get(path);
    expect(response.status(), path).toBe(404);
  }
  await page.goto('/posts/cfp-radar-system/#overview');
  await expect(page.locator('#overview')).toHaveText('Overview');
  await page.goto('/posts/mwc26-ai-ran-beamforming/#technical-scope');
  await expect(page.locator('#technical-scope')).toHaveText('Technical Scope');
  expect(
    await page.evaluate(() => {
      const ids = [...document.querySelectorAll('[id]')].map((node) => node.id);
      return ids.length === new Set(ids).size;
    }),
  ).toBe(true);
});
