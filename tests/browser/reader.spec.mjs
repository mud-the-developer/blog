import { expect, test } from '@playwright/test';

test('the short beam controller note leads with prose and retains its section links', async ({ page }) => {
  await page.goto('/posts/slower-beam-controller/');

  await expect(page.locator('.post-reader > .eyebrow + .post-body > :first-child'))
    .toHaveText(/^The conventional controller in the MWC’26 beamforming demo/);
  const heading = page.getByRole('heading', { name: 'What the measurements settle' });
  await expect(heading).toHaveAttribute('id', 'what-the-measurements-settle');
});

test('project prose narrows on desktop without narrowing the plate or wasting phone width', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto('/posts/mwc26-ai-ran-beamforming/');
  const widths = () => page.locator('.post-body').evaluate((body) => {
    const width = (node) => node.getBoundingClientRect().width;
    return {
      reading: width(body),
      prose: width(body.querySelector(':scope > p')),
      plate: width(body.querySelector('.project-plate')),
    };
  });

  await expect.poll(async () => {
    const { prose, plate, reading } = await widths();
    return plate >= reading - 1 && prose < plate * .8;
  }).toBe(true);

  await page.setViewportSize({ width: 390, height: 844 });
  await expect.poll(async () => {
    const { prose, reading } = await widths();
    return Math.abs(prose - reading);
  }).toBeLessThanOrEqual(1);
});
