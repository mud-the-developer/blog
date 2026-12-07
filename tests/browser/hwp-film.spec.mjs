import { expect, test } from '@playwright/test';

const oldFilmPath = '/projects/hwp-editor/film/';
const postPath = '/posts/hwp-editor-public/';
const readerPath = `${postPath}#edit-the-form`;
const mediaStem = '/assets/media/hwp-form-comparison';
const asset = (variant, suffix) => `${mediaStem}${variant}${suffix}?cut=10`;
const inlineMovie = (page) => page.locator('article #edit-the-form video');

// The CSS reduced-data signal is available behind this flag in Chromium.
test.use({ launchOptions: { args: ['--enable-blink-features=PrefersReducedData'] } });

function trackMedia(page) {
  const files = new Set();
  page.on('request', (request) => {
    const { pathname, search } = new URL(request.url());
    if (pathname.startsWith(mediaStem)) files.add(pathname + search);
  });
  return files;
}

async function expectInlineMovie(page) {
  await expect(page).toHaveURL(readerPath);
  await expect(page.locator('video')).toHaveCount(1);
  const video = inlineMovie(page);
  await expect(video).toBeVisible();
  await expect(video).toHaveJSProperty('controls', true);
  return video;
}

async function playWithKeyboard(video) {
  await video.press('Space');
  await expect.poll(() => video.evaluate((v) => !v.paused && v.currentTime > 0.1)).toBe(true);
}

async function expectResultPoster(video, compact) {
  const { original, opening, result } = await video.evaluate(async (v, square) => {
    const poster = new Image();
    poster.src = v.poster;
    await poster.decode();
    const canvas = document.createElement('canvas');
    canvas.width = v.videoWidth;
    canvas.height = v.videoHeight;
    const ctx = canvas.getContext('2d', { willReadFrequently: true });
    // Compare the document body bands, not the headings, margins, or any one glyph.
    const bands = (square ? [[.06, .31, .88, .085], [.06, .618, .88, .085]]
      : [[.06, .53, .42, .08], [.528, .53, .42, .08]])
      .map(([x, y, w, h]) => [x * canvas.width, y * canvas.height, w * canvas.width, h * canvas.height]);
    const read = (source) => {
      ctx.drawImage(source, 0, 0, canvas.width, canvas.height);
      return bands.map((band) => ctx.getImageData(...band).data);
    };
    const reference = read(poster);
    const differences = () => read(v).map((pixels, band) => {
      let error = 0;
      for (let i = 0; i < pixels.length; i++) error += Math.abs(pixels[i] - reference[band][i]);
      return error / pixels.length;
    });
    const [original, opening] = differences();
    await new Promise((resolve) => {
      v.addEventListener('seeked', resolve, { once: true });
      v.currentTime = 8;
    });
    const [originalAtEnd, result] = differences();
    return { original: Math.max(original, originalAtEnd), opening, result };
  }, compact);
  // PNG and MP4 compression differ; only the working copy should change substantially.
  expect(original).toBeLessThan(opening / 2);
  expect(result).toBeLessThan(opening / 2);
}

test('the project directory and old film URL open the same inline movie', async ({ page }) => {
  await page.goto('/projects/');
  const project = page.getByRole('article').filter({ has: page.getByRole('heading', { name: /^HWP Editor/ }) });
  const link = project.getByRole('link', { name: 'Watch the agent edit', exact: true });
  await expect(link).toHaveAttribute('href', readerPath);
  await link.click();
  await expectInlineMovie(page);
  await expect(page.locator('link[rel="canonical"]')).toHaveAttribute('href', `https://mud-blog.pages.dev${postPath}`);

  await page.goto(oldFilmPath);
  await playWithKeyboard(await expectInlineMovie(page));
});

test('archived direct film links still serve MP4s', async ({ request }) => {
  for (const path of [`${oldFilmPath}proof-dark-cuts.mp4`, '/assets/media/hwp-editor-public-compact-dark.mp4']) {
    const response = await request.head(path);
    expect(response.ok(), path).toBe(true);
    expect(response.headers()['content-type'], path).toContain('video/mp4');
  }
});

for (const width of [320, 1280]) {
  for (const theme of ['dark', 'light']) {
    test(`the ${width}px ${theme} cut matches the blog colours and shows the result in its poster`, async ({ page }) => {
      const compact = width === 320;
      const variant = `${compact ? '-compact' : ''}${theme === 'dark' ? '-dark' : ''}`;
      const poster = asset(variant, '-poster.png');
      const movie = asset(variant, '.mp4');
      await page.setViewportSize({ width, height: 800 });
      await page.emulateMedia({ colorScheme: theme, reducedMotion: 'reduce' });
      const files = trackMedia(page);
      await page.goto(readerPath);
      const video = await expectInlineMovie(page);
      await expect(page.locator(':root')).toHaveCSS('color-scheme', theme);
      await expect(video).toHaveAttribute('poster', poster);
      await expect(video).toHaveJSProperty('autoplay', false);
      await expect(video).toHaveJSProperty('paused', true);
      await expect(video).toHaveJSProperty('currentTime', 0);
      await expect(video).toHaveJSProperty('duration', 9);
      await expect.poll(() => video.evaluate((v) => v.videoWidth / v.videoHeight)).toBeCloseTo(compact ? 1 : 16 / 9, 3);
      await expect.poll(() => [...files].sort()).toEqual([poster, movie].sort());

      // Seeking dismisses the poster; draw the actual pause frame, not the PNG.
      await video.evaluate((v) => { v.currentTime = 0.25; });
      await expect.poll(() => video.evaluate((v) => !v.seeking && v.readyState >= HTMLMediaElement.HAVE_CURRENT_DATA)).toBe(true);
      const colours = await video.evaluate((v, square) => {
        const canvas = document.createElement('canvas');
        canvas.width = canvas.height = 1;
        const ctx = canvas.getContext('2d', { willReadFrequently: true });
        const rgba = () => [...ctx.getImageData(0, 0, 1, 1).data];
        const styles = getComputedStyle(document.documentElement);
        const paperPoint = square ? [0.95, 0.375] : [0.475, 0.52];
        return [['--space-bg', [0, 0]], ['--paper', paperPoint]].map(([token, [x, y]]) => {
          ctx.fillStyle = styles.getPropertyValue(token).trim();
          ctx.fillRect(0, 0, 1, 1);
          const expected = rgba();
          ctx.clearRect(0, 0, 1, 1);
          ctx.drawImage(v, Math.floor(x * v.videoWidth), Math.floor(y * v.videoHeight), 1, 1, 0, 0, 1, 1);
          return { token, expected, decoded: rgba() };
        });
      }, compact);
      for (const { token, expected, decoded } of colours) {
        expect(Math.max(...decoded.map((channel, i) => Math.abs(channel - expected[i]))),
          `${token}: decoded ${decoded}; site ${expected}`).toBeLessThanOrEqual(5);
      }
      await expectResultPoster(video, compact);
    });
  }
}

test('HWP respects reduced data until the reader starts the compact film', async ({ page, context }) => {
  await page.setViewportSize({ width: 320, height: 800 });
  const session = await context.newCDPSession(page);
  await session.send('Emulation.setEmulatedMedia', {
    features: [
      { name: 'prefers-reduced-data', value: 'reduce' },
      { name: 'prefers-color-scheme', value: 'dark' },
    ],
  });
  const files = trackMedia(page);
  await page.goto(readerPath);
  expect(await page.evaluate(() => matchMedia('(prefers-reduced-data: reduce)').matches)).toBe(true);
  const play = page.getByRole('button', { name: 'Play video', exact: true });
  const video = inlineMovie(page);
  const poster = asset('-compact-dark', '-poster.png');
  await expect(play).toBeVisible();
  await expect(video).toHaveAttribute('poster', poster);
  await expect(video).toHaveJSProperty('currentSrc', '');
  await expect.poll(() => [...files]).toEqual([poster]);
  await play.click();
  await expect.poll(() => video.evaluate((v) => !v.paused && v.currentTime > 0.1)).toBe(true);
  await expect.poll(() => [...files].sort()).toEqual([poster, asset('-compact-dark', '.mp4')].sort());
});

test.describe('HWP without JavaScript', () => {
  test.use({ javaScriptEnabled: false });

  test('native controls select and play the dark square source from the old film URL', async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 800 });
    await page.emulateMedia({ colorScheme: 'dark', reducedMotion: 'reduce' });
    await page.goto(oldFilmPath);
    const video = await expectInlineMovie(page);
    await expect(video).toHaveJSProperty('currentSrc', new URL(asset('-compact-dark', '.mp4'), page.url()).href);
    await playWithKeyboard(video);
  });
});
