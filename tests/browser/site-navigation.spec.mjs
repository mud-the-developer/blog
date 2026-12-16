import { expect, test } from '@playwright/test';

const paletteTrigger = (page) => page.getByRole('button', { name: 'Open command palette (Command K)' });
const closeButton = (dialog) => dialog.getByRole('button', { name: 'Close command palette' });

test('Tab and Shift+Tab stay in the palette as results change', async ({ page }) => {
  await page.goto('/');
  const home = page.url();
  const trigger = paletteTrigger(page);
  const dialog = page.getByRole('dialog');
  const input = dialog.getByRole('searchbox');
  const close = closeButton(dialog);
  const results = dialog.getByRole('link');

  await trigger.press('Enter');
  await expect(input).toBeFocused();
  await page.keyboard.press('Shift+Tab');
  await expect(results.last()).toBeFocused();
  await page.keyboard.press('p');
  await page.keyboard.press('Tab');
  await expect(input).toBeFocused();
  await expect(page).toHaveURL(home);

  await page.keyboard.press('Tab');
  await expect(close).toBeFocused();
  await page.keyboard.press('w');
  await page.keyboard.press('Tab');
  await expect(results.first()).toBeFocused();
  await expect(page).toHaveURL(home);

  await input.fill('zzzz-no-archive-match');
  await expect(results).toHaveCount(0);
  await expect(dialog.getByRole('status')).toHaveText('No matching pages, papers, or projects.');
  await page.keyboard.press('Enter');
  await expect(input).toBeFocused();
  await page.keyboard.press('Shift+Tab');
  await expect(close).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(input).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(close).toBeFocused();
  await page.keyboard.press('Shift+Tab');
  await expect(input).toBeFocused();

  await input.fill('Interactive News Search');
  await expect(results).toHaveCount(1);
  await page.keyboard.press('Shift+Tab');
  await expect(dialog.getByRole('link', { name: /Interactive News Search/ })).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
  await expect(trigger.and(page.locator(':focus-visible'))).toBeFocused();
});

test('quick navigation fits narrow and short screens without cutting off results', async ({ page }) => {
  await page.goto('/projects/');
  await paletteTrigger(page).click();
  const dialog = page.getByRole('dialog');
  const input = dialog.getByRole('searchbox');
  await input.fill('project');
  await expect(dialog.getByRole('link').first()).toBeVisible();
  for (const [width, height] of [[320, 568], [844, 390]]) {
    await page.setViewportSize({ width, height });
    await input.press('ArrowDown');
    await expect(dialog.locator('[data-cmd-active]')).toBeInViewport();
    const bounds = await dialog.boundingBox();
    expect(bounds.y + bounds.height).toBeLessThanOrEqual(height);
    const clipped = await dialog.locator('.v3-cmd-results, .v3-cmd-label, .v3-cmd-meta')
      .evaluateAll((els) => els.filter((el) => el.scrollWidth > el.clientWidth + 1).map((el) => el.className));
    expect(clipped).toEqual([]);
  }
});

test('a keyboard reader can skip the toolbar and continue in the page content', async ({ page }) => {
  for (const path of ['/', '/projects/', '/writing/', '/posts/slower-beam-controller/', '/cv/', '/news/', '/news/search/', '/cfp/']) {
    await page.goto(path);
    await page.keyboard.press('Tab');
    const skip = page.getByRole('link', { name: 'Skip to content' });
    await expect(skip).toBeFocused();
    await expect(skip).toBeInViewport();
    await page.keyboard.press('Enter');
    await expect(page.getByRole('main')).toBeFocused();
    await page.keyboard.press('Tab');
    await expect(page.locator('main :focus')).toBeVisible();
  }
});

test('all dismissal methods restore the toolbar trigger or the actual shortcut opener', async ({ page }) => {
  await page.goto('/writing/');
  const trigger = paletteTrigger(page);
  const dialog = page.getByRole('dialog');
  const input = dialog.getByRole('searchbox');
  const brand = page.getByRole('link', { name: 'mud blog home' });

  await brand.focus();
  await expect(brand).toBeFocused();
  await page.keyboard.press('Control+k');
  await expect(input).toBeFocused();
  await page.keyboard.press('Control+k');
  await expect(dialog).toBeHidden();
  await expect(brand).toBeFocused();

  await trigger.click();
  await expect(input).toBeFocused();
  await closeButton(dialog).click();
  await expect(dialog).toBeHidden();
  await expect(trigger).toBeFocused();

  await trigger.click();
  await expect(input).toBeFocused();
  await page.mouse.click(8, 8);
  await expect(dialog).toBeHidden();
  await expect(trigger).toBeFocused();
});

test('arrows announce the chosen result and Enter opens either the choice or the focused link', async ({ page }) => {
  await page.goto('/');
  const trigger = paletteTrigger(page);
  const dialog = page.getByRole('dialog');
  const input = dialog.getByRole('searchbox');
  const status = dialog.getByRole('status');

  await trigger.click();
  await page.keyboard.press('ArrowDown');
  await expect(status).toHaveText(/^Projects & Demonstrations\. Result 2 of \d+\.$/);
  await page.keyboard.press('ArrowUp');
  await expect(status).toHaveText(/^Home\. Result 1 of \d+\.$/);
  await page.keyboard.press('ArrowDown');
  await expect(input).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page).toHaveURL(/\/projects\/$/);

  await page.goBack();
  await trigger.click();
  await input.fill('Interactive News Search');
  await page.keyboard.press('Tab');
  await expect(closeButton(dialog)).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(dialog.getByRole('link', { name: /Interactive News Search/ })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page).toHaveURL(/\/news\/search\/$/);
});

test('a publication result dismisses search, focuses its own card, and preserves Back', async ({ page }) => {
  await page.goto('/cv/');
  const dialog = page.getByRole('dialog');
  const selected = page.getByRole('article', { name: /Quantum Infidelity/ });
  for (const activate of ['Enter', 'click']) {
    await paletteTrigger(page).click();
    const search = dialog.getByRole('searchbox');
    await search.fill('Quantum Infidelity');
    const result = dialog.getByRole('link', { name: /Quantum Infidelity/ });
    const href = await result.getAttribute('href');
    if (activate === 'Enter') await search.press('Enter');
    else await result.click();
    await expect(dialog).toBeHidden();
    await expect(page).toHaveURL(new URL(href, page.url()).href);
    await expect(selected).toBeFocused();
    await expect(selected).toBeInViewport();
    await page.keyboard.press('Tab');
    await expect(selected.getByRole('link').first()).toBeFocused();
  }
  await page.goBack();
  await expect(page).toHaveURL(/\/cv\/$/);
  await page.goto('/writing/');
  await paletteTrigger(page).click();
  await dialog.getByRole('searchbox').fill('Quantum Infidelity');
  await dialog.getByRole('searchbox').press('Enter');
  await expect(selected).toBeFocused();
});

test('a project’s Projects link opens the directory, not the referring article', async ({ page, context }) => {
  await page.goto('/posts/mwc26-ai-ran-beamforming/');
  const referringArticle = page.url();
  await page.getByRole('article').locator('a[href="/posts/mudplot/#inspect-the-print"]').click();
  await expect(page).toHaveURL(/\/posts\/mudplot\/#inspect-the-print$/);
  const project = page.url();
  const projects = page.getByRole('article').getByRole('link', { name: 'Projects', exact: true });
  await expect(projects).toHaveAttribute('href', '/projects/');

  const [newTab] = await Promise.all([
    context.waitForEvent('page'),
    projects.click({ modifiers: ['ControlOrMeta'] }),
  ]);
  await expect(newTab).toHaveURL(/\/projects\/$/);
  await expect(page).toHaveURL(project);
  await newTab.close();

  await projects.click();
  await expect(page).toHaveURL(/\/projects\/$/);
  await expect(page.getByRole('searchbox', { name: 'Search projects' })).toBeVisible();
  await page.goBack();
  await expect(page).toHaveURL(project);
  await page.goBack();
  await expect(page).toHaveURL(referringArticle);
});

for (const javaScriptEnabled of [true, false]) {
  test.describe(`project anchors with JavaScript ${javaScriptEnabled ? 'enabled' : 'disabled'}`, () => {
    test.use({ javaScriptEnabled, reducedMotion: 'reduce' });

    test('headings and films land below the visible navigation', async ({ page }) => {
      for (const width of [600, 601, 768, 1024]) {
        await page.setViewportSize({ width, height: 820 });
        for (const [link, target] of [
          ['Compare the results', '#experimental-highlights'],
          ['Watch the print comparison', '#inspect-the-print'],
          [null, '#signal-gap-film'],
        ]) {
          if (link) {
            await page.goto('/projects/');
            await page.getByRole('link', { name: link }).press('Enter');
          } else {
            await page.goto(`/posts/mwc26-ai-ran-beamforming/${target}`);
          }
          await expect(page).toHaveURL(new RegExp(`${target}$`));
          if (width === 1024) await expect(page.locator('header.site-header')).toBeInViewport();
          await expect.poll(() => page.locator(target).evaluate((element) => {
            const { left, top, height } = element.getBoundingClientRect();
            const headerBottom = document.querySelector('header.site-header').getBoundingClientRect().bottom;
            return top >= Math.max(0, headerBottom) - 1
              && element.contains(document.elementFromPoint(left + 24, top + Math.min(16, height / 2)));
          })).toBe(true);
        }
      }
    });
  });
}
