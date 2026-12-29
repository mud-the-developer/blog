import fs from 'node:fs';
import { expect, test } from '@playwright/test';

const days = fs.readdirSync('data/news/picks').filter((name) => name.endsWith('.json')).map((name) => name.slice(0, -5)).sort();

// Labels that leave the drawing or cover each other.
const collisions = (page) => page.evaluate(() => {
  const hit = (a, b) => Math.min(a.right, b.right) - Math.max(a.left, b.left) > 1 && Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > 1;
  const found = [];
  for (const svg of document.querySelectorAll('svg.nf')) {
    const frame = svg.closest('.np-figure').getBoundingClientRect();
    const lines = [...svg.querySelectorAll('tspan')].map((node) => ({ label: node.textContent, box: node.getBoundingClientRect(), group: node.parentNode }));
    const boxes = [...svg.querySelectorAll('text')].map((node) => ({ label: node.textContent, box: node.getBoundingClientRect() }));
    for (const { label, box } of boxes) {
      if (box.left < frame.left || box.right > frame.right || box.top < frame.top || box.bottom > frame.bottom) found.push(`outside: ${label}`);
    }
    lines.forEach((a, index) => {
      for (const b of lines.slice(index + 1)) if (a.group !== b.group && hit(a.box, b.box)) found.push(`${a.label} / ${b.label}`);
    });
  }
  return found;
});

test.describe('daily news picks', () => {
  test.skip(days.length === 0, 'no picks published');

  for (const width of [360, 768, 1280]) {
    test(`drawings stay legible at ${width}px`, async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      for (const day of days.slice(-5)) {
        await page.goto(`/news/${day}/`);
        await page.evaluate(() => document.fonts.ready);
        expect(await collisions(page), day).toEqual([]);
        expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
      }
    });
  }

  test('each pick is drawn, linked and explained on demand', async ({ page }) => {
    const day = days.at(-1);
    const { picks } = JSON.parse(fs.readFileSync(`data/news/picks/${day}.json`, 'utf8'));
    await page.goto(`/news/${day}/`);
    await expect(page.locator('.np-picks > li')).toHaveCount(picks.length);
    await expect(page.getByRole('img', { name: picks[0].line, exact: true })).toBeVisible();
    const first = page.locator('#pick-1');
    await expect(first.getByRole('link', { name: picks[0].headline })).toHaveAttribute('href', picks[0].url);
    await expect(first.getByText(picks[0].why, { exact: true })).toBeHidden();
    await first.locator('summary').press('Enter');
    await expect(first.getByText(picks[0].why, { exact: true })).toBeVisible();
    await page.getByRole('link', { name: 'All collected items' }).click();
    await expect(page.getByRole('heading', { name: 'News archive', exact: true })).toBeVisible();
    expect((await page.goto('/news/2020-01-01/')).status()).toBe(404);
  });

  test('system dark mode recolours the drawing but not its parts', async ({ page }) => {
    const colours = () => page.evaluate(() => {
      const read = (selector, name) => getComputedStyle(document.querySelector(selector))[name];
      return { line: read('.nf-arrow', 'stroke'), label: read('.nf-label', 'fill'), panel: read('.np-figure', 'backgroundColor') };
    });
    await page.emulateMedia({ colorScheme: 'light' });
    await page.goto(`/news/${days.at(-1)}/`);
    const light = await colours();
    await page.emulateMedia({ colorScheme: 'dark' });
    const dark = await colours();
    for (const name of Object.keys(light)) expect(dark[name], name).not.toBe(light[name]);
  });
});
