import { test, expect } from '@playwright/test';
import fs from 'node:fs';
import { currentDateInKst } from '../../cfp-radar/web/cfp-deadlines.mjs';

const collected = JSON.parse(fs.readFileSync('data/cfp/latest.json', 'utf8'));
const snapshot = JSON.parse(fs.readFileSync('static/cfp/data/latest.json', 'utf8'));
const asOf = new Date(snapshot.generatedAt);

test('daily CFP has no archive and publishes matching dates and calendar feeds', async ({ page }) => {
  await page.clock.setFixedTime(asOf);
  await page.goto('/cfp/');
  await expect(page.locator('body')).toHaveAttribute('data-layout', 'cfp-index');
  await expect(page.locator('.post-body td[data-cfp-deadline-as-of]').first()).toHaveAttribute(
    'data-cfp-deadline-as-of',
    currentDateInKst(asOf),
  );
  await expect(page.locator('[data-cfp-history]')).toHaveCount(0);
  await expect(page.locator('[data-cfp-open-count]')).toHaveText(String(snapshot.activeCount));
  const response = await page.request.get('/cfp/data/latest.json');
  expect(await response.json()).toEqual(snapshot);
  // The collector keeps every call; the site drops those closed for more than 90 days.
  expect(snapshot.items).toEqual(
    collected.items.filter(({ daysUntilDeadline: days }) => days == null || days >= -90),
  );
  const feed = await page.request.get('/cfp/radar.ics');
  const mirror = await page.request.get('/cfp/data/radar.ics');
  expect(await feed.text()).toBe(await mirror.text());
});

test('the former post address redirects to the dashboard', async ({ page }) => {
  const response = await page.request.get('/posts/cfp-radar/', { maxRedirects: 0 });
  expect([301, 308]).toContain(response.status());
  expect(response.headers().location).toBe('/cfp/');
});

test('a late web font does not move the dashboard on a phone', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 800 });
  await page.clock.setFixedTime(asOf);
  let release;
  const held = new Promise((resolve) => { release = resolve; });
  let fonts = 0;
  await page.route('https://fonts.gstatic.com/**', async (route) => {
    fonts += 1;
    await held;
    await route.continue();
  });
  await page.addInitScript(() => {
    window.shift = 0;
    new PerformanceObserver((list) => {
      for (const entry of list.getEntries()) if (!entry.hadRecentInput) window.shift += entry.value;
    }).observe({ type: 'layout-shift', buffered: true });
  });
  await page.goto('/cfp/', { waitUntil: 'domcontentloaded' });
  await expect(page.locator('.cfp-radar-table tbody tr').first()).toBeAttached();
  await expect.poll(() => fonts).toBeGreaterThan(0);
  await page.waitForTimeout(300);
  release();
  await page.evaluate(() => document.fonts.ready);
  await expect.poll(() => page.evaluate(() => document.fonts.check('16px Inter'))).toBe(true);
  await page.waitForTimeout(300);
  expect(await page.evaluate(() => window.shift)).toBeLessThan(0.1);
});

test('the dashboard keeps timed, date-only and undated calls distinct', async ({ page }) => {
  const openTimed = snapshot.items.filter((item) =>
    item.deadlineVerified && item.deadlineCutoff && item.deadlineStatus !== 'closed',
  );
  const openDateOnly = snapshot.items.filter((item) =>
    ['CoNEXT', 'DySPAN'].includes(item.acronym) && item.configuredDeadline
    && item.deadlineVerified && !item.deadlineCutoff && item.deadlineStatus !== 'closed',
  );
  const undated = snapshot.items.find((item) => item.acronym === 'SEC' && !item.configuredDeadline)
    ?? snapshot.items.find((item) => item.venueType === 'Conference' && !item.configuredDeadline);
  await page.clock.setFixedTime(asOf);
  const response = await page.request.get('/cfp/radar.ics');
  const events = (await response.text()).replaceAll('\r\n ', '').split('BEGIN:VEVENT\r\n').slice(1);
  await page.goto('/cfp/');
  const radar = page.locator('.cfp-radar-table tbody tr');
  for (const item of openTimed) {
    const name = `${item.acronym} ${item.edition}`;
    const marker = new Date(item.deadlineCutoff).toISOString().replace(/[-:]|\.\d{3}/g, '');
    const row = radar.filter({ has: page.getByText(name, { exact: true }) });
    await expect(row.locator('time')).toHaveAttribute('datetime', item.deadlineCutoff);
    await expect(row.locator('time')).toContainText('KST');
    await expect(row.locator('a[href*="calendar.google.com"]').last()).toHaveAttribute(
      'href',
      new RegExp(`dates=${marker}/`),
    );
    expect(events.find((event) => event.includes(`\r\nURL:${item.url}\r\n`))).toContain(
      `\r\nDTSTART:${marker}\r\n`,
    );
  }
  for (const item of openDateOnly) {
    const start = item.configuredDeadline.replaceAll('-', '');
    const end = new Date(`${item.configuredDeadline}T00:00:00Z`);
    end.setUTCDate(end.getUTCDate() + 1);
    const endDate = end.toISOString().slice(0, 10).replaceAll('-', '');
    const row = radar.filter({ has: page.getByText(`${item.acronym} ${item.edition}`, { exact: true }) });
    await expect(row.locator('[data-cfp-deadline]')).toHaveAttribute('data-cfp-deadline', item.configuredDeadline);
    await expect(row.locator('time')).toHaveCount(0);
    await expect(row.locator('a[href*="calendar.google.com"]').last()).toHaveAttribute(
      'href',
      new RegExp(`dates=${start}/${endDate}&`),
    );
    const event = events.find((entry) => entry.includes(`\r\nURL:${item.url}\r\n`));
    expect(event).toContain(`\r\nDTSTART;VALUE=DATE:${start}\r\nDTEND;VALUE=DATE:${endDate}\r\n`);
    if (item.acronym === 'DySPAN' && item.edition === 2027 && item.location === 'Ottawa, Canada') {
      await expect(row.locator('.cfp-mobile-details')).toContainText('May 17–20, 2027');
      expect(event).toContain('\r\nLOCATION:Ottawa\\, Canada\r\n');
    }
  }
  if (undated) {
    const name = `${undated.acronym} ${undated.edition}`;
    const named = page.getByText(name, { exact: true });
    await expect(radar.filter({ has: named })).toHaveCount(0);
    const row = page.locator('.cfp-watchlist-table tbody tr').filter({ has: named }).first();
    await expect(row.locator('.cfp-mobile-details a')).toHaveAttribute('href', undated.url);
    await expect(row.locator('a[href*="calendar.google.com"]')).toHaveCount(0);
    expect(events.some((event) => event.includes(`\r\nURL:${undated.url}\r\n`))).toBe(false);
  }
});

test('a fresh timed call stays open across the KST date change and closes at the cutoff', async ({ page }) => {
  const eligible = snapshot.items.filter((item) => {
    const cutoff = Date.parse(item.deadlineCutoff);
    return item.deadlineVerified && cutoff > asOf.getTime()
      && cutoff < Date.parse(item.lastVerifiedAt) + 7 * 24 * 60 * 60 * 1000;
  });
  const item = eligible.find((item) => item.acronym === 'MobiSys') ?? eligible[0];
  test.skip(!item, 'This collection has no timed cutoff within the verification window.');
  const cutoff = Date.parse(item.deadlineCutoff);
  await page.clock.setFixedTime(new Date(cutoff - 1000));
  await page.goto('/cfp/');
  const row = page.locator('.cfp-radar-table tbody tr').filter({
    has: page.getByText(`${item.acronym} ${item.edition}`, { exact: true }),
  });
  await expect(row).toBeVisible();
  await expect(row.locator('[data-cfp-cutoff-status]')).toContainText('due today');
  await expect(row.locator('a[href*="calendar.google.com"]').last()).not.toHaveAttribute('hidden');

  await page.clock.setFixedTime(new Date(cutoff));
  await page.reload();
  await expect(row).toBeHidden();
  await expect(row.locator('[data-cfp-cutoff-status]')).toHaveText('(closed)');
  await expect(row.locator('a[href*="calendar.google.com"]').last()).toHaveAttribute('hidden', '');
});

test('aging snapshots hide expired or stale calls and recalculate all open counts', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 1000 });
  await page.clock.setFixedTime(new Date(asOf.getTime() + 8 * 24 * 60 * 60 * 1000));
  await page.goto('/cfp/');
  await expect(page.locator('[data-cfp-open-count]')).toHaveText('0');
  await expect(page.locator('.cfp-radar-table tbody tr:visible')).toHaveCount(0);
  await expect(page.locator('.cfp-radar-table [data-cfp-empty]')).toBeVisible();
  await expect(page.locator('[data-cfp-stale-warning]')).toBeVisible();
  const open = page.locator('.cfp-watchlist-table tbody tr:visible [data-cfp-expired="true"]');
  await expect(open).toHaveCount(0);
  const staleRow = page
    .locator('.cfp-watchlist-table tbody tr:visible')
    .filter({ has: page.locator('[data-cfp-deadline][data-cfp-verified="true"]') })
    .first();
  await staleRow.locator('.cfp-venue summary').click();
  await expect(staleRow.locator('[data-cfp-deadline]')).toContainText('stale');
  await expect(staleRow.locator('.cfp-mobile-details a[href^="https://calendar.google.com/calendar/render"]')).toBeHidden();
  await expect(staleRow.locator('.cfp-mobile-details a', { hasText: 'Official CFP' })).toBeVisible();
});

test('CFP filter toolbar filters by venue type, urgency, and search query cleanly', async ({ page }) => {
  await page.clock.setFixedTime(asOf);
  await page.goto('/cfp/');
  const radarRows = page.locator('.cfp-radar-table tbody tr:visible');
  await expect(radarRows).toHaveCount(12);
  await expect(page.locator('.cfp-radar-table td[data-cfp-urgency]').first()).toHaveAttribute(
    'data-cfp-urgency',
    /^(urgent|soon|watch)$/,
  );
  await page.locator('[data-cfp-kind-filter="workshop"]').click();
  const workshopCount = await radarRows.count();
  expect(workshopCount).toBeGreaterThan(0);
  await expect(page.locator('[data-cfp-reset]')).toBeVisible();
  await page.locator('[data-cfp-reset]').click();
  await expect(radarRows).toHaveCount(12);
  await expect(page.locator('[data-cfp-reset]')).toBeHidden();
  await page.locator('[data-cfp-search]').fill('zzzz-no-such-venue');
  await expect(radarRows).toHaveCount(0);
  await expect(page.locator('.cfp-radar-table [data-cfp-empty]')).toBeVisible();
});
