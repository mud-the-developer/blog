import { expect, test } from '@playwright/test';

const posts = [
  'ai-news-digest-system', 'cfp-radar-system', 'hwp-editor-public', 'licheerv-nano-fido2',
  'matter-design', 'paseo-tools',
  'mudplot', 'mwc25-drl-beamforming', 'mwc26-ai-ran-beamforming', 'niri-desktop-suite', 'rusty-note',
];

async function expectPlate(page, slug, theme) {
  const image = page.locator('article .project-plate img');
  const path = `/assets/media/project-plates/${slug}${theme === 'dark' ? '-dark' : ''}.png`;
  await expect(image).toHaveAccessibleName(/\S/);
  await expect.poll(() => image.evaluate((img) => {
    if (!img.complete || !img.naturalWidth) return null;
    const canvas = document.createElement('canvas');
    canvas.width = 64;
    canvas.height = 36;
    const ctx = canvas.getContext('2d');
    ctx.drawImage(img, 0, 0, 64, 36);
    const pixels = ctx.getImageData(0, 0, 64, 36).data;
    let marked = 0;
    for (let i = 4; i < pixels.length; i += 4) {
      if (Math.abs(pixels[i] - pixels[0]) > 45) marked++;
    }
    return { path: new URL(img.currentSrc).pathname, theme: pixels[0] < 70 ? 'dark' : 'light',
      hasInk: marked > 20, ratio: img.naturalWidth / img.naturalHeight };
  })).toEqual({ path, theme, hasInk: true, ratio: 16 / 9 });
  return image;
}

test('directory requests only the saved edition of a preview until the reader switches themes', async ({ page }) => {
  await page.emulateMedia({ colorScheme: 'light' });
  await page.goto('/writing/');
  await page.locator('[data-theme-toggle]').click();
  const requests = [];
  page.on('request', (request) => {
    const path = new URL(request.url()).pathname;
    if (path.endsWith('-preview.webp')) requests.push(path);
  });
  await page.goto('/projects/#project-directory');
  await page.getByRole('link', { name: /^Matter Design/ }).scrollIntoViewIfNeeded();
  await expect.poll(() => requests).toContain('/assets/media/project-plates/matter-design-dark-preview.webp');
  expect(requests.every((path) => path.endsWith('-dark-preview.webp'))).toBe(true);
  await page.locator('[data-theme-toggle]').click();
  await expect.poll(() => requests).toContain('/assets/media/project-plates/matter-design-preview.webp');
});

test('each case study opens on its illustrated result at phone width and follows the saved site theme', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 740 });
  await page.emulateMedia({ colorScheme: 'light' });
  await page.goto('/projects/');
  await page.locator('[data-theme-toggle]').click();
  for (const slug of posts) {
    await page.goto(`/posts/${slug}/`);
    await expect(page.locator('html')).toHaveCSS('color-scheme', 'dark');
    const image = await expectPlate(page, slug, 'dark');
    await expect(image).toBeInViewport({ ratio: 0.8 });
  }
  await page.locator('[data-theme-toggle]').click();
  await expectPlate(page, posts.at(-1), 'light');
});

test.describe('without JavaScript', () => {
  test.use({ javaScriptEnabled: false });
  for (const theme of ['light', 'dark']) {
    test(`the ${theme} system setting selects readable artwork without the film player`, async ({ page }) => {
      await page.emulateMedia({ colorScheme: theme });
      for (const slug of ['mudplot', 'matter-design']) {
        await page.goto(`/posts/${slug}/`);
        await expectPlate(page, slug, theme);
      }
    });
  }
});
