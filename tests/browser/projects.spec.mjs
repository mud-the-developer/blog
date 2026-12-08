import { expect, test } from '@playwright/test';

const directory = '/projects/';
const study = '/posts/mwc26-ai-ran-beamforming/';

test('keyboard discovery restores a shared project view, history, and empty reset', async ({ page, context }) => {
  const movies = [];
  page.on('request', (r) => { if (new URL(r.url()).pathname.endsWith('.mp4')) movies.push(r.url()); });
  await page.goto(directory);
  const search = page.getByRole('searchbox', { name: 'Search projects' });
  const count = page.locator('[data-result-count]');
  await expect(count).toHaveText('9 projects');
  await search.focus();
  await page.keyboard.press('Tab');
  await expect(page.getByRole('radio', { name: 'All', exact: true })).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await expect(count).toHaveText('2 projects');
  await page.keyboard.press('ArrowRight');
  await expect(count).toHaveText('5 projects');
  await search.focus();
  await search.pressSequentially('Rusty Island');
  await expect(count).toHaveText('1 project');
  const niri = page.getByRole('link', { name: /Rusty Island — Desktop Notifications/ });
  await expect(niri).toBeVisible();
  const url = await page.getByRole('link', { name: 'Link to this view' }).getAttribute('href');
  const shared = await context.newPage();
  await shared.goto(url);
  await expect(shared.getByRole('radio', { name: 'Tools' })).toBeChecked();
  await expect(shared.getByRole('searchbox')).toHaveValue('Rusty Island');
  await expect(shared.locator('[data-project-card]:visible')).toHaveCount(1);
  await shared.close();
  await page.goBack();
  await expect(count).toHaveText('5 projects');
  await expect(search).toHaveValue('');
  await page.goForward();
  await expect(count).toHaveText('1 project');
  await niri.focus();
  await niri.press('Enter');
  await expect(page).toHaveURL(/\/posts\/niri-desktop-suite\/$/);
  await expect(page.locator('.v3-post-project-meta').getByRole('link', { name: 'Watch the notification stack' }))
    .toHaveAttribute('href', '/posts/niri-desktop-suite/#notification-stack-film');
  await expect(page.locator('#workspace-handoff-film #notification-stack-film video')).toHaveCount(1);
  await page.goBack();
  await expect(search).toHaveValue('Rusty Island');
  await search.fill('no matching project');
  await expect(count).toHaveText('0 projects');
  await page.getByRole('button', { name: 'Clear search and filters' }).press('Enter');
  await expect(search).toBeFocused();
  await expect(count).toHaveText('9 projects');
  await expect(page).toHaveURL(/\/projects\/$/);
  expect(movies.filter((url) => !new URL(url).pathname.startsWith('/assets/media/rusty-island'))).toEqual([]);
});

test('a technology named only in collapsed details still finds its project', async ({ page }) => {
  await page.goto(directory);
  const details = page.getByText(/WPF.*WebView2/);
  await expect(details).toBeHidden();
  await page.getByRole('searchbox', { name: 'Search projects' }).fill('WebView2');
  await expect(page.locator('[data-result-count]')).toHaveText('1 project');
  const entry = page.locator('[data-project-card]:visible');
  await expect(entry.getByRole('heading', { name: 'HWP Editor — Agent-Driven HWPX Automation' })).toBeVisible();
  await expect(entry.getByRole('link', { name: 'Watch the agent edit' })).toBeVisible();
  await entry.getByText('Project details', { exact: true }).press('Enter');
  await expect(details).toBeVisible();
});

test('dark narrow directory shows a static print and usable category controls without movie requests', async ({ page, context }) => {
  await page.setViewportSize({ width: 320, height: 720 });
  await page.emulateMedia({ colorScheme: 'dark', reducedMotion: 'reduce' });
  const movies = [];
  page.on('request', (r) => { if (new URL(r.url()).pathname.endsWith('.mp4')) movies.push(r.url()); });
  await page.goto(`${directory}?category=automation#proof-title`);
  await expect(page.locator('[data-project-card]:visible')).toHaveCount(2);
  await expect(page.locator('.proof-print img')).toBeVisible();
  const thumbnail = page.locator('.proof-print img');
  const poster = (suffix) => new URL(`/assets/media/mudplot-compact${suffix}-poster.png?cut=7`, page.url()).href;
  await expect(thumbnail).toHaveJSProperty('currentSrc', poster('-dark'));
  await page.locator('[data-theme-toggle]').click();
  await expect(thumbnail).toHaveJSProperty('currentSrc', poster(''));
  await expect(page.locator('.proof-print img')).toHaveJSProperty('naturalWidth', 960);
  await expect(page.getByRole('link', { name: 'Search news sources' })).toBeVisible();
  await expect(page.getByRole('link', { name: 'Browse CFP deadlines' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Reset filters' })).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth + 1)).toBe(true);
  expect(movies).toEqual([]);
  await page.getByRole('searchbox').fill('news');
  await expect(page).toHaveURL(/#proof-title$/);
  const sharedURL = await page.getByRole('link', { name: 'Link to this view' }).getAttribute('href');
  const shared = await context.newPage();
  await shared.setViewportSize({ width: 320, height: 720 });
  await shared.emulateMedia({ colorScheme: 'dark', reducedMotion: 'reduce' });
  await shared.goto(sharedURL);
  await expect(shared).toHaveURL(/#project-directory$/);
  await expect(shared.getByRole('heading', { name: 'Project directory' })).toBeInViewport();
  await expect(shared.getByRole('searchbox')).toBeInViewport();
  await expect(shared.locator('[data-project-card]:visible')).toHaveCount(1);
  await shared.close();
});

test.describe('without JavaScript', () => {
  test.use({ javaScriptEnabled: false, viewport: { width: 320, height: 720 } });

  test('every project and its distinct primary resource remain available', async ({ page }) => {
    await page.goto(`${directory}?category=tools&q=wayland`);
    await expect(page.locator('[data-project-card]:visible')).toHaveCount(9);
    await expect(page.getByRole('link', { name: 'Download figure kit ZIP' })).toHaveAttribute('href', '/assets/media/mwc26-kit/kit-v3.zip');
    await expect(page.getByRole('searchbox')).toHaveCount(0);
    await page.getByRole('link', { name: 'Browse 9 projects' }).press('Enter');
    await expect(page).toHaveURL(/#project-directory$/);
    await expect(page.getByRole('heading', { name: 'Project directory' })).toBeInViewport();
    const cards = page.locator('[data-project-card]');
    for (const card of await cards.all()) {
      const hrefs = await card.locator('a').evaluateAll((links) => links.map((a) => a.href));
      expect(new Set(hrefs).size).toBe(hrefs.length);
      const action = card.locator('.project-action');
      await expect(action).toBeVisible();
      await expect(action).not.toHaveText(/Open Page|Project resource/);
    }
    const editor = cards.filter({ has: page.getByRole('heading', { name: /HWP Editor/ }) });
    await editor.getByText('Project details', { exact: true }).press('Enter');
    await expect(editor.getByText(/WPF.*WebView2/)).toBeVisible();
  });

  test('metric and scenario links expose all six published and calculated comparisons without scripts', async ({ page }) => {
    await page.goto(`${study}#experimental-highlights`);
    await expect(page.locator('article a[href="/posts/mudplot/#inspect-the-print"]')).toBeVisible();
    const inputLink = page.getByRole('link', { name: 'six simulation results (JSON)' });
    await expect(inputLink).toHaveAttribute('href', '/assets/media/mwc26-kit/v3/measurements.json');
    const inputs = await inputLink.getAttribute('href');
    const data = await (await page.request.get(inputs)).json();
    await expect(page.locator('table.comparison-table')).toHaveCount(6);
    const jump = page.getByRole('navigation', { name: 'Jump to a measurement' });
    await jump.getByRole('link', { name: 'Regional interference' }).press('Enter');
    await expect(page).toHaveURL(/#regional-interference$/);
    await expect(page.locator('#regional-interference')).toBeInViewport();
    await page.getByRole('region', { name: 'Regional interference' }).getByRole('link', { name: 'Back to comparisons' }).press('Enter');
    await expect(page).toHaveURL(/#comparison-index$/);
    await expect(jump).toBeInViewport();
    await jump.getByRole('link', { name: 'Robustness' }).first().press('Enter');
    await expect(page).toHaveURL(/#irregular-ue-reports-robustness$/);
    await expect(page.locator('#irregular-ue-reports-robustness')).toBeInViewport();
    const names = { throughput: 'Downlink throughput', robustness: 'Robustness', energy_efficiency: 'Energy efficiency' };
    for (const row of data.rows) {
      const table = page.getByRole('table', { name: new RegExp(`${names[row.metric]}.*${row.scenario}`) });
      const baseline = Number(row.conventional);
      const predictive = Number(row.predictive);
      const change = (100 * (predictive - baseline) / baseline).toFixed(2);
      const percentOfBaseline = row.reported_percentage_basis === 'percent_of_baseline';
      await expect(table.locator('caption')).toContainText(row.unit);
      await expect(table.locator('tbody th[scope="row"]')).toHaveText([
        'Conventional',
        'Predictive',
        `Slide quotation (${percentOfBaseline ? '% of baseline' : 'relative change'})`,
        ...(percentOfBaseline ? ['Percent of baseline (calculated)'] : []),
        'Relative change (calculated)',
      ]);
      await expect(table.locator('tbody td')).toHaveText([
        row.conventional,
        row.predictive,
        row.reported_percentage,
        ...(percentOfBaseline ? [`${(100 * predictive / baseline).toFixed(2)}%`] : []),
        `${Number(change) >= 0 ? '+' : ''}${change}%`,
      ]);
      await expect(table.locator('q')).toHaveText(row.reported_percentage);
    }
    const robustness = page.locator('#irregular-ue-reports-robustness');
    await expect(robustness.locator('q')).toHaveText('+310.34%');
    await expect(robustness.locator('tr').filter({ hasText: 'Percent of baseline (calculated)' }).getByRole('cell')).toHaveText('310.34%');
    await expect(robustness.locator('tr').filter({ hasText: 'Relative change (calculated)' }).getByRole('cell')).toHaveText('+210.34%');
    await expect(page.getByRole('complementary', { name: 'Robustness correction' })).toContainText('baseline as 0.25');
    for (const path of [study, '/posts/mudplot/']) {
      await page.goto(path);
      const resources = page.locator('.study-downloads');
      await expect(resources).toContainText('python reproduce.py --data measurements.json --output out');
      for (const asset of ['kit-v3.zip', 'v3/reproduce.py', 'v3/measurements.json', 'v3/requirements.txt', 'v3/README.md']) {
        const href = `/assets/media/mwc26-kit/${asset}`;
        await expect(resources.locator(`a[href="${href}"]`)).toBeVisible();
        expect((await page.request.head(href)).ok()).toBe(true);
      }
      for (const edition of ['plain', 'hatched']) {
        const href = `/assets/media/mudplot-print-${edition}.pdf`;
        await expect(resources.locator(`a[href="${href}"]`)).toBeVisible();
        expect((await page.request.head(href)).ok()).toBe(true);
      }
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth + 1)).toBe(true);
    }
  });
});
