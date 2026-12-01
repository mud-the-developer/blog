import { expect, test } from '@playwright/test';

const mudplot = '/posts/mudplot/';
const inspectorURL = `${mudplot}#inspect-the-print`;
const study = '/posts/mwc26-ai-ran-beamforming/';

function inspector(page) {
  return page.getByRole('figure', { name: /^Inspect the print/ });
}

async function decodedPlates(figure) {
  const plates = figure.locator('img');
  await expect(plates).toHaveCount(2);
  for (const plate of await plates.all()) {
    await expect(plate).toHaveJSProperty('naturalWidth', 1920);
    await expect(plate).toHaveJSProperty('naturalHeight', 1260);
    await plate.evaluate((image) => image.decode());
  }
}

test('print inspector keyboard moves the seam and preserves the split when changing views', async ({ page }) => {
  await page.goto(inspectorURL);
  const figure = inspector(page);
  const slider = figure.getByRole('slider', { name: 'Print split' });
  const sheet = figure.locator('[data-print-sheet]');
  await decodedPlates(figure);
  await expect(slider).toHaveValue('47.6');
  await slider.press('ArrowRight');
  await expect(slider).toHaveValue('47.7');
  await slider.press('Home');
  await expect(slider).toHaveAttribute('aria-valuetext', 'All stripes and dots');
  const whole = await sheet.boundingBox();
  expect(whole.width / whole.height).toBeCloseTo(32 / 21, 2);
  await figure.getByRole('radio', { name: 'Ink detail' }).check();
  await expect(figure.getByText(/Crop of irregular UE reports/)).toContainText('conventional above (stripes), predictive below (dots)');
  await expect(slider).toHaveValue('0');
  const detail = await sheet.boundingBox();
  expect(detail.width / detail.height).toBeCloseTo(250 / 244, 2);
  await slider.press('End');
  await expect(slider).toHaveAttribute('aria-valuetext', 'All plain grayscale');
  await figure.getByRole('radio', { name: 'Whole sheet' }).check();
  await expect(slider).toHaveValue('100');
  expect((await sheet.boundingBox()).height).toBeCloseTo(whole.height, 1);
  await expect(figure.getByRole('link', { name: 'Watch the forecast steering film' })).toHaveAttribute('href', `${study}#signal-gap-film`);
  await figure.getByRole('link', { name: 'get the print PDFs' }).press('Enter');
  await expect(page).toHaveURL(/#rebuild-the-print-proofs$/);
  await expect(page.getByRole('heading', { name: 'Rebuild the print proofs' })).toBeInViewport();
});

test.describe('on a 320px touch screen', () => {
  test.use({ hasTouch: true, isMobile: true, viewport: { width: 320, height: 720 }, colorScheme: 'dark', reducedMotion: 'reduce' });

  test('on-sheet taps and horizontal drags move the split without trapping vertical swipes', async ({ page, context }) => {
    const movies = [];
    page.on('request', (request) => { if (new URL(request.url()).pathname.endsWith('.mp4')) movies.push(request.url()); });
    await page.goto(inspectorURL);
    const figure = inspector(page);
    const slider = figure.getByRole('slider');
    const sheet = figure.locator('[data-print-sheet]');
    await figure.getByRole('radio', { name: 'Ink detail' }).check();
    await sheet.scrollIntoViewIfNeeded();
    const box = await sheet.boundingBox();
    const x = (part) => box.x + box.width * part;
    const y = box.y + box.height / 2;
    await page.touchscreen.tap(x(.75), y);
    await expect.poll(async () => Number(await slider.inputValue())).toBeCloseTo(75, -1);
    const cdp = await context.newCDPSession(page);
    const touch = (type, tx, ty) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: type === 'touchEnd' ? [] : [{ x: tx, y: ty }] });
    await touch('touchStart', x(.75), y);
    for (const at of [.65, .55, .45, .35, .25]) await touch('touchMove', x(at), y);
    await touch('touchEnd');
    await expect.poll(async () => Number(await slider.inputValue())).toBeCloseTo(25, -1);
    const current = await slider.inputValue();
    const scrollBefore = await page.evaluate(() => window.scrollY);
    await touch('touchStart', x(.25), y);
    for (const offset of [25, 50, 75, 100]) await touch('touchMove', x(.25) + 3, y - offset);
    await touch('touchEnd');
    await expect.poll(() => page.evaluate(() => window.scrollY)).toBeGreaterThan(scrollBefore + 30);
    await expect(slider).toHaveValue(current);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(320);
    expect(movies.map((url) => new URL(url).pathname)).toEqual(['/assets/media/mudplot-compact-dark.mp4']);
  });
});

test.describe('without JavaScript', () => {
  test.use({ javaScriptEnabled: false, viewport: { width: 320, height: 720 } });

  test('the static print decodes and the PDFs plus both entry points remain usable', async ({ page }) => {
    const payload = [];
    page.on('request', (request) => {
      if (/\/assets\/(?:proofs\/|print-inspector\.)/.test(new URL(request.url()).pathname)) payload.push(request.url());
    });
    for (const [url, caption, link] of [
      ['/projects/#proof-title', '.proof-print', 'Inspect the print'],
      [`${study}#experimental-highlights`, '.study-print', 'Inspect the mudplot print'],
    ]) {
      await page.goto(url);
      expect(payload).toEqual([]);
      await page.locator(caption).getByRole('link', { name: link }).press('Enter');
      await expect(page).toHaveURL(new RegExp(`${inspectorURL}$`));
      await expect(page.getByRole('heading', { name: 'Inspect the print' })).toBeInViewport();
      const figure = inspector(page);
      await decodedPlates(figure);
      await expect(figure.getByRole('slider')).toHaveCount(0);
      await expect(figure.getByRole('radio')).toHaveCount(0);
      const alt = figure.getByRole('img', { name: /Downlink throughput/ });
      await expect(alt).toHaveAttribute('alt', /stripes for conventional and dots for predictive/);
      const resources = page.locator('.study-downloads');
      for (const label of ['Plain print PDF', 'Hatched print PDF']) {
        const href = await resources.getByRole('link', { name: label }).getAttribute('href');
        expect((await page.request.head(href)).ok()).toBe(true);
      }
      await expect(page.getByRole('link', { name: 'compare the six published results' })).toHaveAttribute('href', `${study}#experimental-highlights`);
      payload.length = 0;
    }
  });
});

test('other articles never request the print inspector assets', async ({ page }) => {
  const payload = [];
  page.on('request', (request) => {
    if (/\/assets\/(?:proofs\/|print-inspector\.)/.test(new URL(request.url()).pathname)) payload.push(request.url());
  });
  for (const url of ['/projects/', study, '/posts/niri-desktop-suite/']) {
    await page.goto(url);
    await expect(inspector(page)).toHaveCount(0);
    await page.locator('footer').scrollIntoViewIfNeeded();
  }
  expect(payload).toEqual([]);
});
