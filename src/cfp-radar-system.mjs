import { safeUrl } from './safe-url.mjs';
import { deadlineStatus } from '../cfp-radar/web/cfp-deadlines.mjs';

function publishedEvents(calendar, uid) {
  // A conference can move its CFP page without changing its subscribed event.
  const text = calendar.replace(/\r?\n[ \t]/g, '').replaceAll('\r\n', '\n').trim();
  if (!text.startsWith('BEGIN:VCALENDAR\n') || !text.endsWith('\nEND:VCALENDAR')) {
    throw new Error('Invalid published calendar');
  }
  const events = [];
  for (const [, event] of text.matchAll(/^BEGIN:VEVENT\n([\s\S]*?)^END:VEVENT$/gm)) {
    const lines = event.split('\n');
    if (!lines.includes(`UID:${uid}`)) continue;
    const start = lines.find((line) => /^DTSTART[;:]/.test(line));
    if (!start) throw new Error('Published event is missing DTSTART');
    events.push({ start, url: lines.find((line) => line.startsWith('URL:'))?.slice(4) });
  }
  return events;
}

function showComparison(output, snapshot, row, events, capturedStart) {
  const json = document.createElement('p');
  const date = row?.deadlineVerified && row.configuredDeadline;
  const evidence = !row ? 'This edition is not listed.'
    : !date ? 'No verified submission deadline.'
      : row.deadlineCutoff ? `Verified cutoff: ${row.deadlineCutoff}.`
        : `Verified date: ${date}. No exact cutoff recorded.`;
  json.textContent = `JSON collection (${snapshot.generatedAt}): ${evidence}`;
  if (row) {
    json.append(` Latest fetch: ${row.fetchStatus}.`);
    if (row.lastVerifiedAt) json.append(` Last verified: ${row.lastVerifiedAt}.`);
    const url = safeUrl(row.evidenceUrl);
    if (url) {
      const link = document.createElement('a');
      link.href = url;
      link.textContent = 'Verification source';
      json.append(' ', link);
    }
  }

  const calendar = document.createElement('p');
  if (events.length === 1) {
    const code = document.createElement('code');
    const { start } = events[0];
    const valueAt = start.indexOf(':') + 1;
    code.append(start.slice(0, valueAt), document.createElement('wbr'), start.slice(valueAt));
    calendar.append('Published iCalendar entry: ', code);
    if (start !== capturedStart) {
      calendar.append(capturedStart ? ' The calendar start differs from the dated example above.'
        : ' The feed now includes an event that was absent at capture.');
    }
    if (row && events[0].url && events[0].url !== row.url) {
      calendar.append(' This edition has the same event ID, but the calendar and JSON list different source URLs.');
    }
  } else {
    calendar.textContent = events.length
      ? 'More than one calendar entry uses this edition’s event ID. See the full feed.'
      : 'No event for this official call in the published calendar.';
    if (!events.length && date) {
      if (row.deadlineCutoff && Date.now() >= Date.parse(row.deadlineCutoff)) {
        calendar.append(' The verified submission cutoff has passed.');
      } else if (!row.deadlineCutoff && deadlineStatus(date) === 'closed') {
        calendar.append(' The date-only planning day has passed on the KST radar. No exact submission time was published.');
      }
    }
  }
  output.replaceChildren(json, calendar);
}

function mountDeadlineEvidence(root) {
  const jsonUrl = root.querySelector('[data-cfp-json]').href;
  const calendarUrl = root.querySelector('[data-cfp-calendar]').href;
  for (const panel of root.querySelectorAll('[data-cfp-example]')) {
    const button = panel.querySelector('[data-cfp-check]');
    const output = panel.querySelector('[data-cfp-result]');
    const edition = Number(panel.dataset.cfpEdition);
    button.addEventListener('click', async () => {
      button.disabled = true;
      output.classList.add('action-output');
      output.textContent = 'Reading the published feeds…';
      try {
        const [json, ics] = await Promise.all([
          fetch(jsonUrl, { cache: 'no-cache' }),
          fetch(calendarUrl, { cache: 'no-cache' }),
        ]);
        if (!json.ok || !ics.ok) throw new Error('Published feed unavailable');
        const [snapshot, calendar] = await Promise.all([json.json(), ics.text()]);
        const row = snapshot.items.find((item) => item.acronym === panel.dataset.cfpExample
          && item.edition === edition && item.venueType === 'Conference');
        showComparison(output, snapshot, row, publishedEvents(calendar, panel.dataset.cfpUid), panel.dataset.cfpCapturedStart);
      } catch {
        output.textContent = 'Could not read the published feeds. The captured evidence above is still available.';
      } finally {
        button.disabled = false;
      }
    });
    panel.querySelector('[data-cfp-controls]').hidden = false;
  }
}

if (typeof document !== 'undefined') {
  const root = document.querySelector('[data-project-action="cfp-radar-system"]');
  if (root) mountDeadlineEvidence(root);
}
