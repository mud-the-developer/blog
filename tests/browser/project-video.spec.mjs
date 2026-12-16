import { expect, test } from '@playwright/test';

const cuts = {
  'licheerv-nano-fido2': 5, mudplot: 7,
  'mwc25-drl-beamforming': 8, 'mwc26-ai-ran-beamforming': 8, 'niri-desktop-suite': 7,
};
const filmStem = (slug) => slug === 'niri-desktop-suite' ? 'rusty-island' : slug;
const asset = (slug, filename) => `/assets/media/${filmStem(slug)}${filename}?cut=${cuts[slug]}`;

function trackDemoRequests(page, slug) {
  const files = new Set();
  const prefixes = [slug, filmStem(slug)].map((name) => `/assets/media/${name}`);
  page.on('request', (request) => {
    const { pathname, search } = new URL(request.url());
    if (prefixes.some((prefix) => pathname.startsWith(prefix))) files.add(pathname + search);
  });
  return files;
}

async function playAndPause(page, requests) {
  const video = page.locator('video');
  const play = page.getByRole('button', { name: 'Play video', exact: true });
  await expect(play).toBeVisible();
  await expect(video).toHaveJSProperty('controls', false);
  await expect(video).toHaveJSProperty('currentSrc', '');
  if (requests) {
    const poster = await video.getAttribute('poster');
    await expect.poll(() => [...requests]).toEqual([poster]);
  }
  await play.click();
  await expect.poll(() => video.evaluate((v) => !v.paused && v.currentTime > 0.1)).toBe(true);
  await video.evaluate((v) => {
    v.pause();
    v.currentTime = 0.25;
  });
}

async function expectVariant(page, slug, theme, { compact = false, requests } = {}) {
  const video = page.locator('video');
  const variant = `${compact ? '-compact' : ''}${theme === 'dark' ? '-dark' : ''}`;
  const src = asset(slug, `${variant}.mp4`);
  const poster = asset(slug, `${variant}-poster.png`);
  await expect.poll(() => video.evaluate((v) => (
    v.poster && new URL(v.poster).pathname + new URL(v.poster).search
  ))).toBe(poster);
  await expect.poll(() => video.evaluate((v) => v.videoWidth / v.videoHeight)).toBeCloseTo(compact ? 1 : 16 / 9, 3);
  await expect.poll(() => video.evaluate((v) => {
    if (v.seeking || v.readyState < HTMLMediaElement.HAVE_CURRENT_DATA) return null;
    // Sample the edge of the decoded canvas, not the poster or URL.
    const ctx = document.createElement('canvas').getContext('2d');
    ctx.drawImage(v, 5, 15, 1, 1, 0, 0, 1, 1);
    const [red, green, blue, alpha] = ctx.getImageData(0, 0, 1, 1).data;
    if (!alpha) return null;
    return Math.max(red, green, blue) < 64 ? 'dark' : 'light';
  })).toBe(theme);
  if (requests) {
    await expect.poll(() => [...requests].sort()).toEqual([poster, src].sort());
  }
  return video;
}

for (const slug of Object.keys(cuts)) {
  test(`${slug} shows only the dark poster until Play, then switches both assets to light`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: 'dark' });
    const requests = trackDemoRequests(page, slug);
    await page.goto(`/posts/${slug}/`);
    await expect(page.getByRole('article').locator('video')).toHaveCount(1);
    await expect(page.locator('figure[data-project-action]')).toHaveCount(0);
    await playAndPause(page, requests);
    const video = await expectVariant(page, slug, 'dark', { requests });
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
  await playAndPause(page, requests);
  const video = await expectVariant(page, 'mudplot', 'light', { requests });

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
  await playAndPause(page);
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

test('mudplot at 320px requests only the matching movie and poster', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 700 });
  await page.emulateMedia({ colorScheme: 'dark' });
  const requests = trackDemoRequests(page, 'mudplot');
  await page.goto('/posts/mudplot/');
  await playAndPause(page, requests);
  const video = await expectVariant(page, 'mudplot', 'dark', { compact: true, requests });
  await expect(video).toHaveJSProperty('controls', true);
});

for (const width of [320, 1280]) {
  test(`both mudplot plates change their paper, not just the frame, at ${width}px`, async ({ page }) => {
    const compact = width === 320;
    await page.setViewportSize({ width, height: 800 });
    await page.emulateMedia({ colorScheme: 'dark' });
    await page.goto('/posts/mudplot/#inspect-the-print');
    await playAndPause(page);
    for (const theme of ['dark', 'light']) {
      const video = await expectVariant(page, 'mudplot', theme, { compact });
      const plates = await video.evaluate((v, square) => {
        const ctx = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
        const areas = square ? [[.34, .41, .50, .11], [.34, .61, .50, .11]]
          : [[.10, .41, .32, .30], [.57, .41, .32, .30]];
        return areas.map(([x, y, w, h]) => {
          ctx.drawImage(v, x * v.videoWidth, y * v.videoHeight, w * v.videoWidth, h * v.videoHeight, 0, 0, 128, 96);
          const pixels = ctx.getImageData(0, 0, 128, 96).data;
          let paperWhite = 0, midtone = 0;
          for (let i = 0; i < pixels.length; i += 4) {
            const r = pixels[i];
            if (r > 224) paperWhite++;
            if (r >= 85 && r <= 200) midtone++;
          }
          return [paperWhite / (128 * 96), midtone / (128 * 96)];
        });
      }, compact);
      for (const [paperWhite, ink] of plates) {
        if (theme === 'dark') expect(paperWhite).toBeLessThan(.15);
        else expect(paperWhite).toBeGreaterThan(.22);
        expect(ink).toBeGreaterThan(.035);
      }
      if (theme === 'dark') await page.locator('[data-theme-toggle]').click();
    }
  });
}

test('MWC switches at 320px, preserving paused seek and native playback', async ({ page }) => {
  const slug = 'mwc26-ai-ran-beamforming';
  await page.setViewportSize({ width: 320, height: 700 });
  await page.emulateMedia({ colorScheme: 'dark' });
  const dark = page.waitForResponse(asset(slug, '-compact-dark.mp4'));
  await page.goto(`/posts/${slug}/#signal-gap-film`);
  await playAndPause(page);
  expect((await dark).ok()).toBe(true);
  const video = await expectVariant(page, slug, 'dark', { compact: true });
  await expect(video).toHaveJSProperty('controls', true);
  await expect(video).toHaveJSProperty('paused', true);
  await expect(video).toHaveAttribute('poster', asset(slug, '-compact-dark-poster.png'));
  await video.evaluate((player) => { player.currentTime = 2.5; });
  await expect.poll(() => video.evaluate((player) => player.seeking)).toBe(false);
  const light = page.waitForResponse(asset(slug, '-compact.mp4'));
  await page.locator('[data-theme-toggle]').click();
  expect((await light).ok()).toBe(true);
  await expectVariant(page, slug, 'light', { compact: true });
  await expect(video).toHaveAttribute('poster', asset(slug, '-compact-poster.png'));
  await expect(video).toHaveJSProperty('paused', true);
  await expect.poll(() => video.evaluate((player) => player.currentTime)).toBeCloseTo(2.5, 1);
  await video.press('Space');
  await expect.poll(() => video.evaluate((player) => player.currentTime)).toBeGreaterThan(2.65);
});

test('MWC uses the wide poster and decoded frame at 1280px', async ({ page }) => {
  const slug = 'mwc26-ai-ran-beamforming';
  await page.emulateMedia({ colorScheme: 'light' });
  const movie = page.waitForResponse(asset(slug, '.mp4'));
  await page.goto(`/posts/${slug}/#signal-gap-film`);
  await playAndPause(page);
  expect((await movie).ok()).toBe(true);
  const video = await expectVariant(page, slug, 'light');
  await expect(video).toHaveAttribute('poster', asset(slug, '-poster.png'));
  await expect(video).toHaveJSProperty('controls', true);
});

test('both MWC posters show the simulation result before the reader presses play', async ({ page }) => {
  for (const [width, theme] of [[320, 'dark'], [1280, 'light']]) {
    await page.setViewportSize({ width, height: 800 });
    await page.emulateMedia({ colorScheme: theme });
    for (const slug of ['mwc25-drl-beamforming', 'mwc26-ai-ran-beamforming']) {
      await page.goto(`/posts/${slug}/`);
      await playAndPause(page);
      const video = await expectVariant(page, slug, theme, { compact: width === 320 });
      const { schematic, result } = await video.evaluate(async (v) => {
        const poster = new Image();
        poster.src = v.poster;
        await poster.decode();
        const canvas = document.createElement('canvas');
        canvas.width = 160;
        canvas.height = Math.round(canvas.width * v.videoHeight / v.videoWidth);
        const ctx = canvas.getContext('2d', { willReadFrequently: true });
        const sample = (source) => {
          ctx.drawImage(source, 0, 0, canvas.width, canvas.height);
          return ctx.getImageData(0, 0, canvas.width, canvas.height).data;
        };
        const pixels = sample(poster);
        const difference = () => {
          const frame = sample(v);
          let error = 0;
          for (let i = 0; i < frame.length; i++) error += Math.abs(pixels[i] - frame[i]);
          return error / frame.length;
        };
        const schematic = difference();
        await new Promise((resolve) => {
          v.addEventListener('seeked', resolve, { once: true });
          v.currentTime = v.duration - 1;
        });
        return { schematic, result: difference() };
      });
      // Allow PNG/H.264 compression differences, but not an earlier diagram as the poster.
      expect(result).toBeLessThan(schematic / 3);
    }
  }
});

test('the phone downloads only its square cut and keeps its paused frame on rotation', async ({ page }) => {
  const slug = 'niri-desktop-suite';
  await page.setViewportSize({ width: 320, height: 700 });
  await page.emulateMedia({ colorScheme: 'dark' });
  const requests = trackDemoRequests(page, slug);
  await page.goto(`/posts/${slug}/`);
  await playAndPause(page, requests);
  const video = await expectVariant(page, slug, 'dark', { compact: true, requests });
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

test.describe('poster activation', () => {
  test.use({ hasTouch: true });

  for (const { theme, compact, activate } of [
    { theme: 'light', compact: false, activate: 'click' },
    { theme: 'dark', compact: true, activate: 'tap' },
  ]) {
    test(`shows only the ${compact ? 'compact' : 'wide'} ${theme} poster until ${activate}`, async ({ page }) => {
      await page.emulateMedia({ colorScheme: theme });
      if (compact) await page.setViewportSize({ width: 320, height: 700 });
      const requests = trackDemoRequests(page, 'mudplot');
      await page.goto('/posts/mudplot/');

      const play = page.getByRole('button', { name: 'Play video', exact: true });
      const video = page.locator('video');
      const stem = compact ? '-compact-dark' : '';
      const poster = asset('mudplot', `${stem}-poster.png`);
      await expect(play).toBeVisible();
      await expect(video).toHaveAttribute('poster', poster);
      await expect.poll(() => [...requests]).toEqual([poster]);
      await expect(video).toHaveJSProperty('currentSrc', '');
      await expect(video).toHaveJSProperty('controls', false);
      const captionOffset = () => video.evaluate((v) =>
        v.closest('figure').querySelector('figcaption').getBoundingClientRect().top - v.getBoundingClientRect().top);
      const beforePlay = await captionOffset();

      if (compact) await video.tap();
      else await play.click();
      await expectVariant(page, 'mudplot', theme, { compact, requests });
      await expect(video).toHaveJSProperty('controls', true);
      await expect.poll(() => video.evaluate((v) => v.currentTime)).toBeGreaterThan(0.5);
      expect(await captionOffset()).toBeCloseTo(beforePlay, 0);
    });
  }

  test('keyboard Play coalesces repeated activation and follows the selected cut', async ({ page }) => {
    await page.emulateMedia({ colorScheme: 'dark' });
    const movies = [];
    page.on('request', (request) => {
      const { pathname, search } = new URL(request.url());
      if (/^\/assets\/media\/mudplot.*\.mp4$/.test(pathname)) movies.push(pathname + search);
    });

    const compact = asset('mudplot', '-compact.mp4');
    // Hold the current cut in flight while repeated keys and a rotation arrive.
    await page.route(compact, () => {});
    await page.goto('/posts/mudplot/');
    await page.locator('[data-theme-toggle]').click();
    await page.setViewportSize({ width: 320, height: 700 });
    const video = page.locator('video');
    await expect(video).toHaveAttribute('poster', asset('mudplot', '-compact-poster.png'));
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
    expect(movies).toEqual([compact, asset('mudplot', '.mp4')]);
  });

  test('an unplayable response can be retried without leaving the article', async ({ page }) => {
    await page.emulateMedia({ colorScheme: 'light' });
    await page.route(asset('mudplot', '.mp4'), (route) => (
      route.fulfill({ contentType: 'text/html', body: '<title>Missing film</title>' })
    ), { times: 1 });
    await page.goto('/posts/mudplot/');
    await page.locator('video').click();
    await page.getByRole('button', { name: 'Retry video' }).press('Enter');
    const video = await expectVariant(page, 'mudplot', 'light');
    await expect(video).toBeFocused();
    await expect.poll(() => video.evaluate((v) => v.currentTime)).toBeGreaterThan(0.1);
    await expect(page.getByRole('link', { name: /Open the MP4 directly/ })).toBeHidden();
  });

  test('a failed theme switch keeps the timeline usable while offering a retry', async ({ page }) => {
    await page.emulateMedia({ colorScheme: 'dark' });
    await page.route(asset('mudplot', '.mp4'), (route) => route.fulfill({ status: 503 }), { times: 1 });
    await page.goto('/posts/mudplot/');
    await playAndPause(page);
    const video = await expectVariant(page, 'mudplot', 'dark');
    await page.locator('[data-theme-toggle]').click();
    const retry = page.getByRole('button', { name: 'Retry video' });
    await expect(retry).toBeVisible();
    await expect(video).toHaveJSProperty('controls', true);
    const frame = await video.boundingBox();
    expect((await retry.boundingBox()).y).toBeGreaterThanOrEqual(frame.y + frame.height);
    await retry.click();
    await expectVariant(page, 'mudplot', 'light');
    await expect(retry).toBeHidden();
    await expect(video).toHaveJSProperty('paused', true);
  });

  test('a failed fetch offers a keyboard-accessible link to the real MP4', async ({ page }) => {
    await page.emulateMedia({ colorScheme: 'dark' });
    const movie = asset('mudplot', '-dark.mp4');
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
  test('MWC selects the dark square native video and plays it without scripts', async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 700 });
    await page.emulateMedia({ colorScheme: 'dark' });
    await page.goto('/posts/mwc26-ai-ran-beamforming/#signal-gap-film');
    const video = page.locator('video');
    await expect(video).toHaveJSProperty('currentSrc', new URL(asset('mwc26-ai-ran-beamforming', '-compact-dark.mp4'), page.url()).href);
    await expect.poll(() => video.evaluate((player) => player.videoWidth / player.videoHeight)).toBe(1);
    await expect(video).toHaveJSProperty('controls', true);
    await video.press('Space');
    await expect.poll(() => video.evaluate((player) => player.currentTime)).toBeGreaterThan(0.1);
  });

  for (const slug of ['mwc25-drl-beamforming', 'niri-desktop-suite', 'licheerv-nano-fido2']) {
    test(`${slug} serves all four native versions`, async ({ page }) => {
      await page.setViewportSize({ width: 320, height: 700 });
      await page.emulateMedia({ colorScheme: 'dark' });
      await page.goto(`/posts/${slug}/`);
      const video = page.locator('video');
      const sources = await video.locator('source').evaluateAll((nodes) => nodes.map((node) => node.getAttribute('src')));
      expect(sources).toEqual(['-compact-dark', '-compact', '-dark', '']
        .map((suffix) => asset(slug, `${suffix}.mp4`)));
      await expect(video).toHaveJSProperty('currentSrc', new URL(asset(slug, '-compact-dark.mp4'), page.url()).href);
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
      await expect(video).toHaveJSProperty('currentSrc', new URL(asset('mudplot', `${suffix}.mp4`), page.url()).href);
      await expect(video).toHaveJSProperty('controls', true);
      await video.focus();
      await video.press('Space');
      await expect.poll(() => video.evaluate((v) => v.currentTime)).toBeGreaterThan(0.1);
    });
  }
});
