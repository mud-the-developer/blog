import { test, expect } from '@playwright/test';

// CI has no graphics card. Lift the guard that keeps software renderers on the still picture.
const allowSoftware = () => {
  const { getContext } = HTMLCanvasElement.prototype;
  HTMLCanvasElement.prototype.getContext = function open(type, options) {
    return getContext.call(this, type, { ...options, failIfMajorPerformanceCaveat: false });
  };
};

const live = (page) => expect(page.locator('html')).toHaveClass(/chrome-live/);
const glassOf = (page) => page.locator('.v3-intro-copy').evaluate((block) => getComputedStyle(block).backdropFilter);

test('without a graphics card the home page keeps CSS glass and offers no motion control', async ({ page }) => {
  await page.addInitScript(() => {
    HTMLCanvasElement.prototype.getContext = () => null;
  });
  await page.goto('/', { waitUntil: 'networkidle' });
  await expect(page.locator('html')).not.toHaveClass(/chrome-live/);
  expect(await glassOf(page)).toContain('blur');
  await expect(page.locator('[data-chrome-motion]')).toBeHidden();
});

test('the chrome scene compiles, pauses, remembers the choice and survives losing its context', async ({ page }) => {
  const problems = [];
  page.on('pageerror', (error) => problems.push(error.message));
  page.on('console', (message) => message.text().includes('chrome background') && problems.push(message.text()));
  await page.addInitScript(allowSoftware);
  await page.goto('/');
  await live(page);
  expect(await glassOf(page)).toBe('none');
  await page.getByRole('button', { name: 'Pause background' }).click();
  await page.reload();
  await live(page);
  const resume = page.getByRole('button', { name: 'Resume background' });
  await expect(resume).toBeVisible();

  // A paused picture still follows the page, or glass would leave its block.
  const scroller = () => page.evaluate(() => {
    const { top, bottom } = document.querySelector('[data-chrome] canvas').getBoundingClientRect();
    return top <= 0 && bottom >= innerHeight;
  });
  await page.evaluate(() => scrollTo({ top: document.body.scrollHeight, behavior: 'instant' }));
  await expect.poll(scroller).toBe(true);

  await page.evaluate(() => {
    document.querySelector('[data-chrome] canvas').getContext('webgl2').getExtension('WEBGL_lose_context').loseContext();
  });
  await expect(page.locator('html')).not.toHaveClass(/chrome-live/);
  expect(await glassOf(page)).toContain('blur');
  await expect(resume).toBeHidden();
  expect(problems).toEqual([]);
});

test('reduced motion draws a still scene without a control', async ({ page }) => {
  await page.addInitScript(allowSoftware);
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/', { waitUntil: 'networkidle' });
  await live(page);
  await expect(page.locator('[data-chrome-motion]')).toBeHidden();
  const frames = await page.evaluate(async () => {
    // Fonts and the first size report may each ask for one more picture.
    await document.fonts.ready;
    await new Promise((resolve) => { setTimeout(resolve, 500); });
    let count = 0;
    const { drawArrays } = WebGL2RenderingContext.prototype;
    WebGL2RenderingContext.prototype.drawArrays = function counted(...args) {
      count += 1;
      return drawArrays.apply(this, args);
    };
    await new Promise((resolve) => { setTimeout(resolve, 500); });
    return count;
  });
  expect(frames).toBe(0);
});

test('more contrast replaces the scene with opaque blocks', async ({ page }) => {
  await page.addInitScript(allowSoftware);
  await page.emulateMedia({ contrast: 'more' });
  await page.goto('/', { waitUntil: 'networkidle' });
  await expect(page.locator('[data-chrome]')).toBeHidden();
  await expect(page.locator('html')).not.toHaveClass(/chrome-live/);
  await expect(page.locator('.v3-intro-copy')).toHaveCSS('background-color', 'rgb(255, 255, 255)');

  await page.emulateMedia({ contrast: 'no-preference' });
  await live(page);
  await page.emulateMedia({ contrast: 'more' });
  await expect(page.locator('html')).not.toHaveClass(/chrome-live/);
  await page.emulateMedia({ contrast: 'no-preference' });
  await live(page);
  await expect(page.locator('[data-chrome-motion]')).toBeVisible();
});
