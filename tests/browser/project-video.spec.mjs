import { expect, test } from '@playwright/test';

// The CSS reduced-data signal is available behind this flag in Chromium.
test.use({ launchOptions: { args: ['--enable-blink-features=PrefersReducedData'] } });

const cuts = {
  'ai-news-digest-system': 3, 'cfp-radar-system': 4, 'hwp-editor-public': 4,
  'licheerv-nano-fido2': 3, mudplot: 5, 'mwc25-drl-beamforming': 4,
  'mwc26-ai-ran-beamforming': 4, 'niri-desktop-suite': 3, 'rusty-note': 4,
};

function trackDemoRequests(page, slug) {
  const files = new Set();
  page.on('request', (request) => {
    const { pathname, search } = new URL(request.url());
    if (pathname.startsWith(`/assets/media/${slug}`)) files.add(pathname + search);
  });
  return files;
}

async function expectVariant(page, slug, theme, { compact = false, startupRequests } = {}) {
  const video = page.locator('video');
  const base = `/assets/media/${slug}${compact ? '-compact' : ''}${theme === 'dark' ? '-dark' : ''}`;
  const cut = `?cut=${cuts[slug]}`;
  const src = `${base}.mp4${cut}`;
  const poster = `${base}-poster.png${cut}`;
  await expect.poll(() => video.evaluate((v) => (
    v.poster && new URL(v.poster).pathname + new URL(v.poster).search
  ))).toBe(poster);
  await expect.poll(() => video.evaluate((v) => v.videoWidth / v.videoHeight)).toBeCloseTo(compact ? 1 : 16 / 9, 3);
  // A never-played video can report HAVE_ENOUGH_DATA while showing only its poster.
  await video.evaluate((v) => { if (v.paused && v.currentTime === 0) v.currentTime = 0.25; });
  await expect.poll(() => video.evaluate((v) => {
    if (v.seeking || v.readyState < HTMLMediaElement.HAVE_CURRENT_DATA) return null;
    // Sample the edge of the decoded canvas, not the poster or URL.
    const ctx = document.createElement('canvas').getContext('2d');
    ctx.drawImage(v, 5, 15, 1, 1, 0, 0, 1, 1);
    const [red, green, blue, alpha] = ctx.getImageData(0, 0, 1, 1).data;
    if (!alpha) return null;
    return Math.max(red, green, blue) < 64 ? 'dark' : 'light';
  })).toBe(theme);
  if (startupRequests) {
    await expect.poll(() => [...startupRequests].sort()).toEqual([poster, src].sort());
  }
  return video;
}

for (const slug of Object.keys(cuts)) {
  test(`${slug} initially loads only system-dark media, then switches both assets to light`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: 'dark' });
    const requests = trackDemoRequests(page, slug);
    await page.goto(`/posts/${slug}/`);
    const video = await expectVariant(page, slug, 'dark', { startupRequests: requests });
    for (const property of ['controls', 'loop', 'muted', 'playsInline', 'paused']) {
      await expect(video).toHaveJSProperty(property, true);
    }
    await page.locator('[data-theme-toggle]').click();
    await expectVariant(page, slug, 'light');
  });
}

test('stored theme wins on startup; storage and OS changes reload only a different variant', async ({ page, context }) => {
  const settings = await context.newPage();
  await settings.goto('/');
  await settings.evaluate(() => localStorage.setItem('mud-blog-theme', 'light'));
  await page.emulateMedia({ colorScheme: 'dark' });
  const requests = trackDemoRequests(page, 'mudplot');
  await page.goto('/posts/mudplot/');
  const video = await expectVariant(page, 'mudplot', 'light', { startupRequests: requests });

  // Removing the override while the OS is light changes the setting, not the media resource.
  await video.evaluate((v) => {
    window.mediaEmptied = 0;
    v.addEventListener('emptied', () => window.mediaEmptied++);
  });
  await page.emulateMedia({ colorScheme: 'light' });
  await settings.evaluate(() => localStorage.removeItem('mud-blog-theme'));
  await expect(page.locator('[data-theme-toggle]')).toHaveAttribute('data-active-theme', 'system-light');
  expect(await page.evaluate(() => window.mediaEmptied)).toBe(0);

  await page.emulateMedia({ colorScheme: 'dark' });
  await expectVariant(page, 'mudplot', 'dark');
  await settings.evaluate(() => localStorage.setItem('mud-blog-theme', 'light'));
  await expectVariant(page, 'mudplot', 'light');
});

test('native playback retains a paused seek and resumes at speed after rapid toggles', async ({ page }) => {
  // Serve the real file as a complete 200 even if a native media URL requests bytes.
  await page.route(/\/assets\/media\/[^/]+\.mp4(?:\?|$)/, async (route) => {
    const headers = { ...route.request().headers() };
    if (!headers.range) return route.continue();
    delete headers.range;
    const full = await route.fetch({ headers });
    await route.fulfill({ response: full, headers: { ...full.headers(), 'accept-ranges': 'none' } });
  });
  await page.emulateMedia({ colorScheme: 'light' });
  await page.goto('/posts/mudplot/');
  const video = await expectVariant(page, 'mudplot', 'light');
  const seekTime = await video.evaluate((v) => Math.floor(v.duration / 2));
  await video.evaluate((v, t) => new Promise((resolve) => {
    v.addEventListener('seeked', () => resolve(), { once: true });
    v.playbackRate = 1.5;
    v.currentTime = t;
  }), seekTime);
  await expect(video).toHaveJSProperty('currentTime', seekTime);

  const toggle = page.locator('[data-theme-toggle]');
  await toggle.click();
  await expectVariant(page, 'mudplot', 'dark');
  await expect(video).toHaveJSProperty('paused', true);
  await expect(video).toHaveJSProperty('playbackRate', 1.5);
  await expect.poll(() => video.evaluate((v) => v.currentTime)).toBeCloseTo(seekTime, 2);

  await video.evaluate((v) => v.play());
  await expect.poll(() => video.evaluate((v) => v.currentTime)).toBeGreaterThan(seekTime);
  const from = await video.evaluate((v) => v.currentTime);
  // The same task cannot receive new metadata between switches.
  await toggle.evaluate((button) => { button.click(); button.click(); button.click(); });
  await expectVariant(page, 'mudplot', 'light');
  await expect(video).toHaveJSProperty('paused', false);
  await expect(video).toHaveJSProperty('playbackRate', 1.5);
  await expect.poll(() => video.evaluate((v) => v.currentTime)).toBeGreaterThan(from);
  const resumed = await video.evaluate((v) => v.currentTime);
  await expect.poll(() => video.evaluate((v) => v.currentTime)).toBeGreaterThan(resumed + 0.25);
});

test('mudplot at 320px requests the matching cut 5 movie and poster', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 700 });
  await page.emulateMedia({ colorScheme: 'dark' });
  const media = [];
  page.on('request', (request) => {
    const url = new URL(request.url());
    if (url.pathname.startsWith('/assets/media/mudplot')) media.push(url.pathname + url.search);
  });
  await page.goto('/posts/mudplot/');
  const video = await expectVariant(page, 'mudplot', 'dark', { compact: true });
  await expect(video).toHaveJSProperty('controls', true);
  expect([...new Set(media)].sort()).toEqual([
    '/assets/media/mudplot-compact-dark-poster.png?cut=5',
    '/assets/media/mudplot-compact-dark.mp4?cut=5',
  ]);
});

test('MWC cut 4 switches at 320px, preserving paused seek and native playback', async ({ page }) => {
  const slug = 'mwc26-ai-ran-beamforming';
  await page.setViewportSize({ width: 320, height: 700 });
  await page.emulateMedia({ colorScheme: 'dark' });
  const dark = page.waitForResponse(`/assets/media/${slug}-compact-dark.mp4?cut=4`);
  await page.goto(`/posts/${slug}/#signal-gap-film`);
  expect((await dark).ok()).toBe(true);
  const video = await expectVariant(page, slug, 'dark', { compact: true });
  await expect(video).toHaveJSProperty('controls', true);
  await expect(video).toHaveJSProperty('paused', true);
  await expect(video).toHaveAttribute('poster', /-compact-dark-poster\.png\?cut=4$/);
  await video.evaluate((player) => { player.currentTime = 2.5; });
  await expect.poll(() => video.evaluate((player) => player.seeking)).toBe(false);
  const light = page.waitForResponse(`/assets/media/${slug}-compact.mp4?cut=4`);
  await page.locator('[data-theme-toggle]').click();
  expect((await light).ok()).toBe(true);
  await expectVariant(page, slug, 'light', { compact: true });
  await expect(video).toHaveAttribute('poster', /-compact-poster\.png\?cut=4$/);
  await expect(video).toHaveJSProperty('paused', true);
  await expect.poll(() => video.evaluate((player) => player.currentTime)).toBeCloseTo(2.5, 1);
  await video.press('Space');
  await expect.poll(() => video.evaluate((player) => player.currentTime)).toBeGreaterThan(2.65);
});

test('MWC cut 4 uses the wide poster and decoded frame at 1280px', async ({ page }) => {
  const slug = 'mwc26-ai-ran-beamforming';
  await page.emulateMedia({ colorScheme: 'light' });
  const movie = page.waitForResponse(`/assets/media/${slug}.mp4?cut=4`);
  await page.goto(`/posts/${slug}/#signal-gap-film`);
  expect((await movie).ok()).toBe(true);
  const video = await expectVariant(page, slug, 'light');
  await expect(video).toHaveAttribute('poster', /mwc26-ai-ran-beamforming-poster\.png\?cut=4$/);
  await expect(video).toHaveJSProperty('controls', true);
});

test('the phone downloads only its square cut and keeps its paused frame on rotation', async ({ page }) => {
  const slug = 'cfp-radar-system';
  await page.setViewportSize({ width: 320, height: 700 });
  await page.emulateMedia({ colorScheme: 'dark' });
  const requests = trackDemoRequests(page, slug);
  await page.goto(`/posts/${slug}/`);
  const video = await expectVariant(page, slug, 'dark', { compact: true, startupRequests: requests });
  const box = await video.boundingBox();
  expect(box.width).toBeCloseTo(box.height, 0);
  expect(box.width).toBeGreaterThan(280);

  await video.evaluate((v) => { v.playbackRate = 1.5; v.currentTime = 3.25; });
  await expect.poll(() => video.evaluate((v) => v.seeking)).toBe(false);
  await page.locator('[data-theme-toggle]').click();
  await expectVariant(page, slug, 'light', { compact: true });
  await page.setViewportSize({ width: 780, height: 360 });
  await expectVariant(page, slug, 'light');
  await expect.poll(() => video.evaluate((v) => v.currentTime)).toBeCloseTo(3.25, 2);
  await expect(video).toHaveJSProperty('paused', true);
  await expect(video).toHaveJSProperty('playbackRate', 1.5);
});

test.describe('data-saving preference', () => {
  test.use({ hasTouch: true });

  function setPreferences(session, data, colorScheme) {
    return session.send('Emulation.setEmulatedMedia', {
      features: [
        { name: 'prefers-reduced-data', value: data },
        { name: 'prefers-color-scheme', value: colorScheme },
      ],
    });
  }

  for (const { theme, compact, activate } of [
    { theme: 'light', compact: false, activate: 'click' },
    { theme: 'dark', compact: true, activate: 'tap' },
  ]) {
    test(`shows only the ${compact ? 'compact' : 'wide'} ${theme} poster until ${activate}`, async ({ page, context }) => {
      const session = await context.newCDPSession(page);
      await setPreferences(session, 'reduce', theme);
      if (compact) await page.setViewportSize({ width: 320, height: 700 });
      const requests = trackDemoRequests(page, 'mudplot');
      await page.goto('/posts/mudplot/');
      expect(await page.evaluate(() => matchMedia('(prefers-reduced-data: reduce)').matches)).toBe(true);

      const play = page.getByRole('button', { name: 'Play video', exact: true });
      const video = page.locator('video');
      const stem = `/assets/media/mudplot${compact ? '-compact-dark' : ''}`;
      const poster = `${stem}-poster.png?cut=5`;
      await expect(play).toBeVisible();
      await expect(video).toHaveAttribute('poster', poster);
      await expect.poll(() => [...requests]).toEqual([poster]);
      await expect(video).toHaveJSProperty('currentSrc', '');
      await expect(video).toHaveJSProperty('controls', false);

      await play[activate]();
      await expectVariant(page, 'mudplot', theme, { compact, startupRequests: requests });
      await expect(video).toHaveJSProperty('controls', true);
      await expect.poll(() => video.evaluate((v) => v.currentTime)).toBeGreaterThan(0.5);
    });
  }

  test('keyboard Play coalesces repeated activation and follows the selected cut', async ({ page, context }) => {
    const session = await context.newCDPSession(page);
    await setPreferences(session, 'reduce', 'dark');
    const movies = [];
    page.on('request', (request) => {
      const { pathname, search } = new URL(request.url());
      if (/^\/assets\/media\/mudplot.*\.mp4$/.test(pathname)) movies.push(pathname + search);
    });

    const compact = '/assets/media/mudplot-compact.mp4?cut=5';
    // Hold the current cut in flight while repeated keys and a rotation arrive.
    await page.route(compact, () => {});
    await page.goto('/posts/mudplot/');
    await page.locator('[data-theme-toggle]').click();
    await page.setViewportSize({ width: 320, height: 700 });
    const video = page.locator('video');
    await expect(video).toHaveAttribute('poster', '/assets/media/mudplot-compact-poster.png?cut=5');
    expect(movies).toEqual([]);

    const playRequest = page.waitForRequest(compact);
    await page.getByRole('button', { name: 'Play video', exact: true }).press('Space');
    await playRequest;
    await expect(page.getByRole('button', { name: 'Loading video…' })).toBeFocused();
    await page.keyboard.press('Space');
    await page.keyboard.press('Enter');
    await page.setViewportSize({ width: 780, height: 700 });
    await expectVariant(page, 'mudplot', 'light');
    await expect(video).toBeFocused();
    await expect.poll(() => video.evaluate((v) => v.currentTime)).toBeGreaterThan(0.5);
    expect(movies).toEqual([compact, '/assets/media/mudplot.mp4?cut=5']);
  });

  test('adjusts to data preference changes before the native player has been used', async ({ page, context }) => {
    const session = await context.newCDPSession(page);
    await setPreferences(session, 'no-preference', 'light');
    const requests = trackDemoRequests(page, 'mudplot');
    await page.goto('/posts/mudplot/');
    const video = await expectVariant(page, 'mudplot', 'light', { startupRequests: requests });
    const play = page.getByRole('button', { name: 'Play video', exact: true });
    await expect(play).toBeHidden();

    await setPreferences(session, 'reduce', 'dark');
    await expect(play).toBeVisible();
    await expect(video).toHaveAttribute('poster', '/assets/media/mudplot-dark-poster.png?cut=5');
    // Chromium may still report the previous currentSrc after unloading it.
    await expect(video).toHaveJSProperty('readyState', 0); // HAVE_NOTHING: no playable frame.
    await expect(video).toHaveJSProperty('videoWidth', 0);
    expect([...requests].filter((path) => path.includes('.mp4'))).toEqual(['/assets/media/mudplot.mp4?cut=5']);

    await setPreferences(session, 'no-preference', 'dark');
    await expectVariant(page, 'mudplot', 'dark');
    await expect(play).toBeHidden();
    await expect(video).toHaveJSProperty('paused', true);
  });

  test('a failed fetch offers a keyboard-accessible link to the real MP4', async ({ page, context }) => {
    const session = await context.newCDPSession(page);
    await setPreferences(session, 'reduce', 'dark');
    const movie = '/assets/media/mudplot-dark.mp4?cut=5';
    await page.route(movie, (route) => (
      route.request().resourceType() === 'fetch' ? route.fulfill({ status: 503 }) : route.continue()
    ));
    await page.goto('/posts/mudplot/');
    await page.getByRole('button', { name: 'Play video', exact: true }).press('Enter');
    const link = page.getByRole('link', { name: /Open the MP4 directly/ });
    await expect(link).toHaveAttribute('href', movie);
    await expect(link).toBeFocused();
    const response = page.waitForResponse((res) => new URL(res.url()).pathname.endsWith('/mudplot-dark.mp4') && res.ok());
    await link.press('Enter');
    expect((await response).headers()['content-type']).toContain('video/mp4');
  });
});

test.describe('without JavaScript', () => {
  test.use({ javaScriptEnabled: false });
  test('MWC cut 4 selects the dark square native video and plays it without scripts', async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 700 });
    await page.emulateMedia({ colorScheme: 'dark' });
    await page.goto('/posts/mwc26-ai-ran-beamforming/#signal-gap-film');
    const video = page.locator('video');
    await expect.poll(() => video.evaluate((player) => player.currentSrc)).toMatch(/-compact-dark\.mp4\?cut=4$/);
    await expect.poll(() => video.evaluate((player) => player.videoWidth / player.videoHeight)).toBe(1);
    await expect(video).toHaveJSProperty('controls', true);
    await video.press('Space');
    await expect.poll(() => video.evaluate((player) => player.currentTime)).toBeGreaterThan(0.1);
  });

  for (const slug of ['cfp-radar-system', 'hwp-editor-public', 'mwc25-drl-beamforming', 'rusty-note']) {
    test(`${slug} serves all four cut 4 native sources`, async ({ page }) => {
      await page.setViewportSize({ width: 320, height: 700 });
      await page.emulateMedia({ colorScheme: 'dark' });
      await page.goto(`/posts/${slug}/`);
      const video = page.locator('video');
      const sources = await video.locator('source').evaluateAll((nodes) => nodes.map((node) => node.getAttribute('src')));
      expect(sources).toEqual(['-compact-dark', '-compact', '-dark', '']
        .map((suffix) => `/assets/media/${slug}${suffix}.mp4?cut=4`));
      await expect.poll(() => video.evaluate((v) => v.currentSrc)).toMatch(/-compact-dark\.mp4\?cut=4$/);
      await video.press('Space');
      await expect.poll(() => video.evaluate((v) => v.currentTime)).toBeGreaterThan(0.1);
    });
  }

  for (const { name, width, theme, suffix } of [
    { name: 'wide light', width: 1080, theme: 'light', suffix: '' },
    { name: 'narrow dark', width: 320, theme: 'dark', suffix: '-compact-dark' },
  ]) {
    test(`native controls play the ${name} version`, async ({ page }) => {
      await page.setViewportSize({ width, height: 700 });
      await page.emulateMedia({ colorScheme: theme });
      await page.goto('/posts/mudplot/');
      const video = page.locator('video');
      await expect.poll(() => video.evaluate((v) => v.currentSrc && new URL(v.currentSrc).search)).toBe('?cut=5');
      await expect.poll(() => video.evaluate((v) => v.currentSrc && new URL(v.currentSrc).pathname)).toBe(`/assets/media/mudplot${suffix}.mp4`);
      await expect(video).toHaveJSProperty('controls', true);
      await video.focus();
      await video.press('Space');
      await expect.poll(() => video.evaluate((v) => v.currentTime)).toBeGreaterThan(0.1);
    });
  }
});
