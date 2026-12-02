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

test('all dismissal methods restore the toolbar trigger or the actual shortcut opener', async ({ page }) => {
  await page.goto('/writing/');
  const trigger = paletteTrigger(page);
  const dialog = page.getByRole('dialog');
  const input = dialog.getByRole('searchbox');
  const brand = page.getByRole('link', { name: 'mud blog home' });

  await page.keyboard.press('Tab');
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
  await page.locator('figcaption').getByRole('link', { name: 'inspect the mudplot print', exact: true }).click();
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
