import { readFile } from 'node:fs/promises';
import { expect, test } from '@playwright/test';

test.use({ viewport: { width: 320, height: 740 }, colorScheme: 'dark' });

async function openAction(page, slug) {
  await page.goto(`/posts/${slug}/`);
  const figure = page.locator(`figure[data-project-action="${slug}"]`);
  await expect(figure).toHaveCount(1);
  await expect(page.getByRole('article').locator('video')).toHaveCount(0);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1)).toBe(true);
  return figure;
}

async function downloadWithKeyboard(page, button) {
  const [file] = await Promise.all([page.waitForEvent('download'), button.press('Enter')]);
  return { name: file.suggestedFilename(), text: await readFile(await file.path(), 'utf8') };
}

test('tint changes the material samples, not the labels or the layout', async ({ page }) => {
  const action = await openAction(page, 'matter-design');
  const tint = action.getByRole('slider', { name: 'Tint strength' });
  const board = action.locator('.tint-board');
  await expect(board.locator('span')).toHaveCount(9);
  await expect(action.getByRole('status')).toHaveText('100%');
  const samples = await board.screenshot();
  await tint.press('Home');
  await expect(action.getByRole('status')).toHaveText('0%');
  const mono = await board.screenshot();
  expect(mono.equals(samples)).toBe(false);
  await tint.press('PageUp');
  await expect(action.getByRole('status')).toHaveText('10%');
  const partial = await board.screenshot();
  expect(partial.equals(mono) || partial.equals(samples)).toBe(false);
  await tint.press('End');
  await expect(action.getByRole('status')).toHaveText('100%');
  expect((await board.screenshot()).equals(samples)).toBe(true);
});

test('usage averages include only logins reporting each window, including after Back', async ({ page }) => {
  const action = await openAction(page, 'paseo-tools');
  const result = action.getByRole('status');
  const third = action.getByRole('checkbox', { name: /Login C/ });
  await third.press('Space');
  await expect(result).toContainText('7 days: 69% used across 2 logins');
  await expect(result).toContainText('5 hours: no reports');
  await page.getByRole('article').getByRole('link', { name: 'Projects', exact: true }).click();
  await page.goBack();
  await expect(third).not.toBeChecked();
  await expect(result).toContainText('7 days: 69% used across 2 logins');
  await action.getByRole('checkbox', { name: /Login A/ }).uncheck();
  await action.getByRole('checkbox', { name: /Login B/ }).uncheck();
  await expect(result).toContainText('7 days: no reports');
  await third.check();
  await expect(result).toContainText('7 days: 12% used by 1 login');
  await expect(result).toContainText('5 hours: 50% used by 1 login');
});

test('the source packet exports only the selected real papers and their snapshot provenance', async ({ page }) => {
  const action = await openAction(page, 'ai-news-digest-system');
  const button = action.getByRole('button', { name: 'Download Markdown packet' });
  await expect(button).toBeDisabled();
  await action.getByLabel('Include ProxyVerse-15K').press('Space');
  await action.getByLabel('Include DuoEdit').press('Space');
  await expect(action.getByRole('status')).toHaveText('2 of 4 sources selected');
  await action.getByRole('link', { name: 'Open News Search' }).press('Enter');
  await expect(page).toHaveURL(/\/news\/search\/$/);
  await page.goBack();
  await expect(action.getByLabel('Include ProxyVerse-15K')).toBeChecked();
  await expect(action.getByLabel('Include DuoEdit')).toBeChecked();
  await expect(action.getByRole('status')).toHaveText('2 of 4 sources selected');
  await expect(button).toBeEnabled();
  const packet = await downloadWithKeyboard(page, button);
  expect(packet.name).toBe('video-research-sources-2026-12-02.md');
  expect(packet.text).toContain(await action.locator('[data-news-snapshot]').getAttribute('href'));
  expect(packet.text).toContain('2026-12-02T21:41:18');
  expect(packet.text.match(/https:\/\/huggingface\.co\/papers\/\d+\.\d+/g)).toEqual([
    'https://huggingface.co/papers/2611.36315', 'https://huggingface.co/papers/2611.35509',
  ]);
});

test('a changed Markdown block saves explicitly without rewriting the surrounding source', async ({ page }) => {
  const action = await openAction(page, 'rusty-note');
  const edit = action.locator('[data-rusty-edit]');
  const save = action.getByRole('button', { name: 'Save Markdown copy' });
  const task = action.getByRole('textbox', { name: 'Task text' });
  const original = await action.locator('[data-rusty-source]').textContent();
  expect(original).toContain('### Field notes ###\r\n\r\n');
  const previous = 'Check the cable before the next run';
  await edit.press('Enter');
  await expect(task).toBeFocused();
  await task.fill('Discard this attempt');
  await task.press('Escape');
  await expect(edit).toHaveText(previous);
  await expect(save).toBeDisabled();
  await edit.press('Enter');
  await task.fill('Use [channel 2] & verify');
  await task.press('Enter');
  await expect(action.getByRole('status')).toHaveText('Unsaved changes.');
  const copy = await downloadWithKeyboard(page, save);
  expect(copy.name).toBe('field-notes.md');
  expect(copy.text).toBe(original.replace(previous, 'Use \\[channel 2\\] &amp; verify'));
  await edit.press('Enter');
  await task.fill(previous);
  await task.press('Enter');
  await expect(action.getByRole('status')).toHaveText('Unsaved changes.');
  expect((await downloadWithKeyboard(page, save)).text).toBe(original);
  await edit.press('Enter');
  await task.fill('Verify the cable at bench-02');
  await task.press('Enter');
  const referenceUrl = await page.getByRole('link', { name: 'reference Markdown file' }).getAttribute('href');
  const reference = await page.request.get(referenceUrl);
  expect(reference.ok()).toBe(true);
  expect((await downloadWithKeyboard(page, save)).text).toBe(await reference.text());
  // Plain styled-run input through the v1.1.0 native serializer, not Markdown source-mode formatting.
  for (const [text, spelling] of [
    ['Test **literal** markers', 'Test \\*\\*literal\\*\\* markers'],
    ['Use `bench-01` again', 'Use \\`bench-01\\` again'],
    ['케이블을 확인하세요', '케이블을 확인하세요'],
  ]) {
    await edit.press('Enter');
    await task.fill(text);
    await task.press('Enter');
    expect((await downloadWithKeyboard(page, save)).text).toBe(original.replace(previous, spelling));
  }
  await edit.press('Enter');
  await task.fill('  pad both sides  ');
  await task.press('Enter');
  await expect(task).toBeFocused();
  await expect(task).toHaveAttribute('aria-invalid', 'true');
  await expect(save).toBeDisabled();
  await task.press('Escape');
  await expect(edit).toHaveText('케이블을 확인하세요');
  await expect(save).toBeDisabled();
});

test('CFP evidence shows what the published calendar actually contains for each official call', async ({ page }) => {
  const action = await openAction(page, 'cfp-radar-system');
  const calendar = await (await page.request.get('/cfp/radar.ics')).text();
  const snapshot = await (await page.request.get('/cfp/data/latest.json')).json();
  const events = calendar.replace(/\r?\n[ \t]/g, '').split('BEGIN:VEVENT').slice(1).map((item) => item.split('END:VEVENT')[0]);
  for (const name of ['DySPAN', 'ISIT', 'SEC']) {
    const panel = action.locator(`[data-cfp-example="${name}"]`);
    if (!await panel.evaluate((p) => p.open)) await panel.locator('summary').press('Enter');
    await panel.getByRole('button', { name: 'Check published feeds' }).press('Enter');
    const result = panel.getByRole('status');
    await expect(result).toContainText(snapshot.generatedAt);
    const uid = await panel.getAttribute('data-cfp-uid');
    const matched = events.filter((e) => e.split(/\r?\n/).includes(`UID:${uid}`));
    if (matched.length === 1) {
      await expect(result.locator('code')).toHaveText(matched[0].match(/^DTSTART[^\r\n]+/m)[0]);
    } else {
      await expect(result).toContainText(matched.length ? 'More than one calendar entry' : 'No event for this official call');
    }
  }
});

test('a changed CFP URL and a failed refresh preserve event identity and the earlier verification date', async ({ page }) => {
  const verified = '2026-12-04T07:00:00Z';
  const original = 'https://example.org/call';
  await page.route('**/cfp/data/latest.json', (route) => route.fulfill({ json: {
    generatedAt: '2026-12-05T15:00:00Z', items: [
      { acronym: 'DySPAN', edition: 2027, venueType: 'Conference', url: `${original}-new`, evidenceUrl: original,
        deadlineVerified: true, configuredDeadline: '2026-12-14', fetchStatus: 'fetch failed', lastVerifiedAt: verified },
      { acronym: 'SEC', edition: 2027, venueType: 'Conference', url: `${original}-sec`, evidenceUrl: `${original}-sec`,
        deadlineVerified: true, configuredDeadline: '2027-04-05', fetchStatus: 'fetched', lastVerifiedAt: verified },
    ],
  } }));
  await page.route('**/cfp/radar.ics', (route) => route.fulfill({ contentType: 'text/calendar', body: [
    'BEGIN:VCALENDAR', 'BEGIN:VEVENT', 'UID:DySPAN%3ASome%282027%29%3AConference%3A@mud-blog.pages.dev',
    'DTSTART;VALUE=DATE:20261214', `URL:${original}`, 'END:VEVENT',
    'BEGIN:VEVENT', 'UID:SEC%3ASome%282027%29%3AConference%3A@mud-blog.pages.dev',
    'DTSTART;VALUE=DATE:20270405', `URL:${original}-sec`, 'END:VEVENT', 'END:VCALENDAR', '',
  ].join('\r\n') }));
  const action = await openAction(page, 'cfp-radar-system');
  const panel = action.locator('[data-cfp-example="DySPAN"]');
  await panel.getByRole('button').press('Enter');
  const result = panel.getByRole('status');
  await expect(result).toContainText(`Latest fetch: fetch failed. Last verified: ${verified}`);
  await expect(result.getByRole('link', { name: 'Verification source' })).toHaveAttribute('href', original);
  await expect(result.locator('code')).toHaveText('DTSTART;VALUE=DATE:20261214');
  await expect(result).toContainText('calendar start differs from the dated example');
  await expect(result).toContainText('different source URLs');
  const sec = action.locator('[data-cfp-example="SEC"]');
  await sec.locator('summary').press('Enter');
  await sec.getByRole('button').press('Enter');
  await expect(sec.getByRole('status')).toContainText('event that was absent at capture');
  await expect(sec.getByRole('status').locator('code')).toHaveText('DTSTART;VALUE=DATE:20270405');
});

test('an absent CFP event distinguishes an elapsed date, an elapsed instant and a TBD call', async ({ page }) => {
  const makeRow = (acronym, configuredDeadline, deadlineCutoff = null) => ({
    acronym, edition: 2027, venueType: 'Conference', configuredDeadline, deadlineCutoff,
    deadlineVerified: Boolean(configuredDeadline), fetchStatus: 'fetched',
  });
  await page.route('**/cfp/data/latest.json', (route) => route.fulfill({ json: {
    generatedAt: '2026-12-02T00:00:00Z', items: [
      makeRow('DySPAN', '2026-12-07'), makeRow('ISIT', '2027-01-10', '2027-01-10T23:59:00-12:00'), makeRow('SEC', null),
    ],
  } }));
  await page.route('**/cfp/radar.ics', (route) => route.fulfill({
    contentType: 'text/calendar', body: 'BEGIN:VCALENDAR\r\nVERSION:2.0\r\nEND:VCALENDAR\r\n',
  }));
  const action = await openAction(page, 'cfp-radar-system');
  async function check(name, now) {
    await page.clock.setFixedTime(new Date(now));
    const panel = action.locator(`[data-cfp-example="${name}"]`);
    if (!await panel.evaluate((el) => el.open)) await panel.locator('summary').press('Enter');
    const button = panel.getByRole('button');
    const read = page.waitForResponse('**/cfp/radar.ics');
    await button.press('Enter');
    await read;
    await expect(button).toBeEnabled();
    const result = panel.getByRole('status');
    await expect(result).toContainText('No event for this official call');
    return result;
  }
  await expect(await check('DySPAN', '2026-12-07T14:59:59Z')).not.toContainText('has passed');
  await expect(await check('DySPAN', '2026-12-07T15:00:00Z')).toContainText('date-only planning day has passed');
  await expect(await check('ISIT', '2027-01-11T11:58:59Z')).not.toContainText('has passed');
  await expect(await check('ISIT', '2027-01-11T11:59:00Z')).toContainText('verified submission cutoff has passed');
  const pending = await check('SEC', '2027-01-11T12:00:00Z');
  await expect(pending).toContainText('No verified submission deadline.');
  await expect(pending).not.toContainText('has passed');
});

test('a calendar outage is not displayed as an unconfirmed or missing event', async ({ page }) => {
  await page.route('**/cfp/radar.ics', (route) => route.fulfill({ status: 503 }));
  const action = await openAction(page, 'cfp-radar-system');
  const panel = action.locator('[data-cfp-example="DySPAN"]');
  await panel.getByRole('button').click();
  await expect(panel.getByRole('status')).toContainText('Could not read the published feeds');
  await expect(panel.getByRole('link', { name: 'Official DySPAN call' })).toBeVisible();
});

test.describe('without JavaScript', () => {
  test.use({ javaScriptEnabled: false });
  test('the tinted finishes and their original source stay available', async ({ page }) => {
    const action = await openAction(page, 'matter-design');
    await expect(action.getByRole('slider')).toHaveCount(0);
    await expect(action.getByText('Liquid Glass', { exact: true })).toBeVisible();
    await expect(action.getByRole('link', { name: 'original sample sheet' })).toBeVisible();
  });

  test('the original usage example stays readable without interactive controls', async ({ page }) => {
    const action = await openAction(page, 'paseo-tools');
    await expect(action.getByRole('checkbox')).toHaveCount(0);
    await expect(action).toContainText('7 days: 50% used across 3 logins');
    await expect(action).toContainText('5 hours: 50% used by 1 login');
  });

  test('readers can still inspect sources, the original note, and an unconfirmed official deadline', async ({ page }) => {
    const news = await openAction(page, 'ai-news-digest-system');
    await expect(news.getByRole('link', { name: /^DuoEdit:/ })).toBeVisible();
    await expect(news.getByRole('button')).toHaveCount(0);
    const note = await openAction(page, 'rusty-note');
    await note.locator('summary').press('Enter');
    await expect(note.locator('[data-rusty-source]')).toContainText('- [ ] Check the cable');
    const radar = await openAction(page, 'cfp-radar-system');
    const sec = radar.locator('[data-cfp-example="SEC"]');
    await sec.locator('summary').press('Enter');
    await expect(sec.getByRole('link')).toBeVisible();
    await expect(sec).toContainText('No event.');
    await expect(radar.getByRole('link', { name: 'iCalendar feed' })).toHaveAttribute('href', '/cfp/radar.ics');
  });
});
