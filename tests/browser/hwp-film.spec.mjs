import { expect, test } from '@playwright/test';

const filmPath = '/projects/hwp-editor/film/';
const readerPath = '/posts/hwp-editor-public/#edit-the-form';
const movie = (variant) => `${filmPath}proof-${variant}.mp4`;
const cta = { name: 'Watch the agent edit', exact: true };

function trackMovies(page) {
  const movies = new Set();
  page.on('request', (request) => {
    const { pathname } = new URL(request.url());
    if (pathname.endsWith('.mp4')) movies.add(pathname);
  });
  return movies;
}

async function expectPausedFrame(video, time, theme) {
  await expect.poll(() => video.evaluate((v) => {
    if (!v.paused || v.seeking || v.readyState < HTMLMediaElement.HAVE_CURRENT_DATA) return null;
    // Sample the margin of the decoded film, where neither cut has text or annotations.
    const canvas = document.createElement('canvas');
    canvas.width = canvas.height = 1;
    const ctx = canvas.getContext('2d');
    ctx.drawImage(v, 4, 4, 1, 1, 0, 0, 1, 1);
    const [r, g, b, a] = ctx.getImageData(0, 0, 1, 1).data;
    const edge = !a ? null : Math.max(r, g, b) < 64 ? 'dark' : Math.min(r, g, b) > 180 ? 'light' : null;
    return { duration: v.duration, ratio: v.videoWidth / v.videoHeight, time: v.currentTime, edge };
  })).toEqual({ duration: 9, ratio: 1, time: expect.closeTo(time, 1), edge: theme });
}

test('the HWP project directory and article lead to one dedicated film', async ({ page }) => {
  await page.goto('/projects/');
  const project = page.getByRole('article').filter({ has: page.getByRole('heading', { name: /^HWP Editor/ }) });
  await project.getByRole('link', cta).click();
  await expect(page).toHaveURL(filmPath);
  await expect(page.locator('video')).toHaveCount(1);
  await expect(page.locator('video#film')).toBeVisible();

  const legacyRequests = [];
  page.on('request', (request) => {
    const { pathname } = new URL(request.url());
    if (pathname.startsWith('/assets/media/hwp-editor-public')) legacyRequests.push(pathname);
  });
  await page.goto(readerPath);
  await expect(page).toHaveURL(readerPath);
  const reader = page.getByRole('article');
  await expect(reader.locator('video, audio, noscript[data-project-demo]')).toHaveCount(0);
  expect(legacyRequests).toEqual([]);
  await reader.getByRole('link', cta).and(reader.locator('#edit-the-form, #edit-the-form *')).click();
  await expect(page).toHaveURL(filmPath);
  await expect(page.locator('video#film')).toBeVisible();
});

test('HWP defers movies and keeps seeking and playback through appearance and motion changes', async ({ page }) => {
  await page.emulateMedia({ colorScheme: 'light', reducedMotion: 'reduce' });
  await page.addInitScript(() => localStorage.setItem('mud-blog-theme', 'dark'));
  const movies = trackMovies(page);
  const moviePattern = /\/projects\/hwp-editor\/film\/proof-[^/]+\.mp4$/;
  // Production sends the complete original file even to a native media Range request.
  await page.route(moviePattern, async (route) => {
    const headers = { ...route.request().headers() };
    delete headers.range;
    const full = await route.fetch({ headers });
    await route.fulfill({ response: full, headers: { ...full.headers(), 'accept-ranges': 'none' } });
  });
  const posterPath = `${filmPath}proof-poster.svg`;
  const poster = page.waitForResponse((response) => new URL(response.url()).pathname === posterPath && response.ok());
  await page.goto(filmPath);
  await poster;
  const video = page.locator('#film');
  const appearance = page.locator('#appearance');
  const play = page.locator('#play');
  const match = page.getByRole('button', { name: 'Match', exact: true });
  const compare = page.getByRole('button', { name: 'Compare', exact: true });
  await expect(play).toHaveAccessibleName('Play film');
  await expect(video).toHaveJSProperty('paused', true);
  await expect(video).toHaveJSProperty('autoplay', false);
  await expect(page.locator(':root')).toHaveCSS('color-scheme', 'dark');
  expect([...movies]).toEqual([]);
  await page.getByRole('slider', { name: 'Film position' }).press('ArrowRight');
  await expectPausedFrame(video, 0.25, 'dark');

  await match.press('Enter');
  await expectPausedFrame(video, 3.2, 'dark');
  expect([...movies]).toEqual([movie('dark-cuts')]);
  await compare.click();
  await expectPausedFrame(video, 6.5, 'dark');
  await appearance.selectOption('light');
  await expect(page.locator(':root')).toHaveCSS('color-scheme', 'light');
  await expectPausedFrame(video, 6.5, 'light');
  expect([...movies]).toEqual([movie('dark-cuts'), movie('light-cuts')]);

  await match.click();
  await expectPausedFrame(video, 3.2, 'light');
  await play.press('Space');
  await expect.poll(() => video.evaluate((v) => v.currentTime)).toBeGreaterThan(3.35);
  const before = await video.evaluate((v) => ({ source: v.currentSrc, time: v.currentTime }));
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  // A restart at zero could not reach the previous playhead within this window.
  await expect.poll(() => video.evaluate((v, previous) => (
    v.currentSrc !== previous.source && !v.paused && v.currentTime > previous.time + 0.1
  ), before), { timeout: 2_500 }).toBe(true);
  expect([...movies]).toEqual([movie('dark-cuts'), movie('light-cuts'), movie('light')]);
  await play.press('Space');
  await expect(video).toHaveJSProperty('paused', true);
});

test.describe('HWP without JavaScript', () => {
  test.use({ javaScriptEnabled: false, contextOptions: { colorScheme: 'dark', reducedMotion: 'reduce' } });

  test('the native player offers four cuts and plays the dark reduced-motion cut with the keyboard', async ({ page }) => {
    const movies = trackMovies(page);
    await page.goto(filmPath);
    const video = page.locator('video#film');
    await expect(video).toHaveJSProperty('controls', true);
    await expect(video).toHaveJSProperty('playsInline', true);
    await expect(page.locator('#play')).toBeHidden();
    const sources = await video.locator('source').evaluateAll((nodes) => nodes.map((node) => node.getAttribute('src')));
    expect(sources.sort()).toEqual(['proof-dark-cuts.mp4', 'proof-dark.mp4', 'proof-light-cuts.mp4', 'proof-light.mp4']);
    expect([...movies]).toEqual([]);
    await video.press('Space');
    await expect.poll(() => video.evaluate((v) => !v.paused && v.currentTime > 0.1)).toBe(true);
    await expect(video).toHaveJSProperty('currentSrc', new URL(movie('dark-cuts'), page.url()).href);
  });
});
