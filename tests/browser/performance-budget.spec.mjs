import { test, expect, devices } from '@playwright/test';

const desktopViewport = { width: 1440, height: 900 };

async function runtimeAudit(page) {
  return page.evaluate(() => {
    const resources = performance.getEntriesByType('resource').map((entry) => ({
      name: entry.name,
      transferSize: entry.transferSize,
      encodedBodySize: entry.encodedBodySize,
    }));
    const archive = JSON.parse(document.getElementById('archive-data')?.textContent || '[]');
    return {
      archiveCount: Array.isArray(archive) ? archive.length : 0,
      nodes: document.getElementsByTagName('*').length,
      workCards: document.querySelectorAll('.v3-work-card').length,
      pretextLoaded: resources.some(({ name }) => name.includes('/assets/pretext/')),
      pretextCatSprites: document.querySelectorAll('.pretext-cat-sprite').length,
      pretextRainStages: document.querySelectorAll('.pretext-rain-stage').length,
      pretextRainColumns: JSON.parse(document.querySelector('[data-pretext-rain-columns]')?.textContent || '[]').length,
      pretextRainBehaviors: document.querySelector('.pretext-rain-stage')?.dataset.behaviors || '',
      pretextPolishPanels: document.querySelectorAll('[data-pretext-polish]').length,
      pretextEditorialLayers: document.querySelectorAll('[data-pretext-editorial]').length,
      pretextDecorations: document.querySelectorAll('.pretext-cat-paw,.pretext-cat-shadow,.pretext-ambient-layer,.pretext-front-glass').length,
      graphCount: document.querySelectorAll('[data-archive-graph]').length,
      fieldStages: document.querySelectorAll('[data-field-stage]').length,
      scrollWidth: document.documentElement.scrollWidth,
      clientWidth: document.documentElement.clientWidth,
      resources,
    };
  });
}

test('performance measurements omit the full page address, cookies and referrer', async ({ page, context, baseURL }) => {
  await context.addCookies([{ name: 'private', value: 'fixture', url: baseURL }]);
  const measurement = page.waitForRequest('**/api/vitals');
  await page.goto('/cfp/?q=private#unpublished');
  const request = await measurement;
  const headers = await request.allHeaders();
  expect(headers.referer).toBeUndefined();
  expect(headers.cookie).toBeUndefined();
  expect(request.postDataJSON()).toEqual({ name: expect.stringMatching(/^(TTFB|FCP|CLS|INP|LCP)$/), value: expect.any(Number) });
});

test('desktop and mobile v3 homepage stay fast, readable, and free of decorative motion', async ({ browser }) => {
  for (const [name, contextOptions] of [
    ['desktop', { viewport: desktopViewport }],
    ['mobile', { ...devices['Pixel 5'] }],
  ]) {
    const context = await browser.newContext(contextOptions);
    const page = await context.newPage();
    const pageErrors = [];
    page.on('pageerror', (error) => pageErrors.push(error.message));
    await page.goto('/', { waitUntil: 'networkidle' });
    const audit = await runtimeAudit(page);

    expect(audit.archiveCount, name).toBeGreaterThan(0);
    expect(audit.workCards, name).toBeGreaterThanOrEqual(7);
    expect(audit.pretextLoaded, name).toBe(false);
    expect(audit.graphCount, name).toBe(0);
    expect(audit.fieldStages, name).toBe(0);
    expect(audit.pretextCatSprites, name).toBe(0);
    expect(audit.pretextPolishPanels, name).toBe(0);
    expect(audit.pretextEditorialLayers, name).toBe(0);
    expect(audit.pretextRainStages, name).toBe(0);
    expect(audit.pretextRainColumns, name).toBe(0);
    expect(audit.pretextRainBehaviors, name).toBe('');
    expect(audit.pretextDecorations, name).toBe(0);
    expect(audit.nodes, name).toBeLessThanOrEqual(980);
    expect(audit.scrollWidth, name).toBeLessThanOrEqual(audit.clientWidth + 1);
    expect(pageErrors, name).toEqual([]);

    const resourceBudget = audit.resources.reduce((sum, resource) => sum + resource.encodedBodySize, 0);
    expect(resourceBudget, name).toBeLessThanOrEqual(450_000);
    await context.close();
  }
});

test('reading and resizing the homepage keep the introduction intact without extra layout modules', async ({ page }) => {
  const layouts = [];
  page.on('request', (request) => {
    if (new URL(request.url()).pathname === '/assets/pretext/layout.js') layouts.push(request.url());
  });
  await page.goto('/posts/slower-beam-controller/');
  await page.locator('[data-cmd-open]').click();
  await expect(page.locator('[data-cmd-input]')).toBeFocused();
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto('/');
  const bio = page.locator('.v3-bio-source');
  const original = await bio.textContent();
  expect(layouts).toEqual([]);
  for (const width of [1440, 320, 1024, 390]) {
    await page.setViewportSize({ width, height: 844 });
    await expect(bio).toHaveText(original);
    expect(await bio.evaluate((p) => p.scrollWidth <= p.clientWidth)).toBe(true);
  }
  expect(layouts).toEqual([]);
});

const headline = 'unslothai/unsloth — Local UI to run and train LLMs and diffusion models fast. Supports GGUF, MLX, Qwen4, DeepSeek-V4.1, MiniMax-H3, Gemma 4, FLUX and more.';

async function searchWithLongTitle(page) {
  await page.setViewportSize({ width: 440, height: 844 });
  await page.route('/api/news-search', (route) => route.fulfill({
    json: {
      ok: true,
      query: 'unsloth',
      candidates: [{ id: 'repo', title: headline, url: 'https://github.com/unslothai/unsloth', source: 'GitHub' }],
    },
  }));
  await page.goto('/news/search/');
  // Fix the measure in characters so the short final line is independent of local fonts.
  await page.addStyleTag({ content: `@media (max-width: 560px) {
    .news-candidate-body { font: bold 16px monospace; width: 24ch; }
    .news-candidate-body strong { font: inherit; line-height: 1.22; }
  }` });
  await page.getByRole('searchbox', { name: 'Search query' }).fill('unsloth');
  await page.getByRole('button', { name: 'Search news' }).click();
  const title = page.locator('.news-candidate-body > strong').first();
  await expect(title).toHaveText(headline);
  return title;
}

function lineWidths(title) {
  return title.evaluate((el) => {
    const range = document.createRange();
    range.selectNodeContents(el);
    return [...range.getClientRects()].map((r) => r.width);
  });
}

test('a late layout module improves a long result without adding lines or changing the text', async ({ page }) => {
  const pending = Promise.withResolvers();
  await page.route('**/assets/pretext/layout.js', (route) => pending.resolve(route));
  const title = await searchWithLongTitle(page);
  const request = await pending.promise;
  const before = await lineWidths(title);
  await request.continue();
  await expect.poll(async () => (await lineWidths(title)).at(-1)).toBeGreaterThan(before.at(-1));
  expect(await lineWidths(title)).toHaveLength(before.length);
  await expect(title).toHaveText(headline);
  // Text size and spacing can change while the containing column stays fixed.
  const enlarged = await page.addStyleTag({ content: `
    .news-candidate-body > strong { font-size: 200%; line-height: 1.5; letter-spacing: .12em; word-spacing: .16em; }
  ` });
  await expect.poll(() => title.evaluate((el) => el.clientWidth === el.parentElement.clientWidth)).toBe(true);
  await enlarged.evaluate((el) => el.remove());
  await expect.poll(async () => (await lineWidths(title)).at(-1)).toBeGreaterThan(before.at(-1));
  await page.setViewportSize(desktopViewport);
  await expect.poll(async () => (await lineWidths(title)).length).toBeLessThan(before.length);
  await expect(title).toHaveText(headline);
});

test('news results and keyboard navigation work when the optional layout fails', async ({ page }) => {
  const errors = [];
  page.on('pageerror', (err) => errors.push(err.message));
  const failed = page.waitForEvent('requestfailed', (r) => r.url().endsWith('/assets/pretext/layout.js'));
  await page.route('**/assets/pretext/layout.js', (route) => route.abort());
  const title = await searchWithLongTitle(page);
  await failed;
  await expect(title).toHaveText(headline);
  expect(await title.evaluate((el) => el.scrollHeight <= el.clientHeight + 1)).toBe(true);
  await page.locator('[data-cmd-open]').click();
  await expect(page.locator('[data-cmd-input]')).toBeFocused();
  expect(errors).toEqual([]);
});

test('reduced-motion v3 homepage stays readable without decorative background motion', async ({ browser }) => {
  const context = await browser.newContext({ viewport: desktopViewport, reducedMotion: 'reduce' });
  const page = await context.newPage();
  const pageErrors = [];
  page.on('pageerror', (error) => pageErrors.push(error.message));
  await page.goto('/', { waitUntil: 'networkidle' });
  const audit = await runtimeAudit(page);

  expect(audit.archiveCount).toBeGreaterThan(0);
  expect(audit.workCards).toBeGreaterThanOrEqual(7);
  expect(audit.pretextLoaded).toBe(false);
  expect(audit.graphCount).toBe(0);
  expect(audit.fieldStages).toBe(0);
  expect(audit.pretextPolishPanels).toBe(0);
  expect(audit.pretextEditorialLayers).toBe(0);
  expect(audit.pretextRainStages).toBe(0);
  expect(audit.nodes).toBeLessThanOrEqual(980);
  expect(pageErrors).toEqual([]);
  await context.close();
});
