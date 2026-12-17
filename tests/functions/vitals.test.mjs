import assert from 'node:assert/strict';
import { test } from 'node:test';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';

import { onRequestPost } from '../../functions/api/vitals.js';

test('metrics preserve fractional CLS without sending visitor or navigation data', () => {
  const sent = [];
  const sandbox = {
    window: {},
    document: { createElement: () => ({}), head: { appendChild() {} } },
    fetch: async (url, init) => sent.push({ url, ...init, body: JSON.parse(init.body) }),
    navigator: { userAgent: 'private browser details' },
    performance: { getEntriesByType: () => [] },
    location: { href: 'https://blog.test/news/search/?q=private#secret' },
    Math,
    Date,
  };
  vm.runInNewContext(readFileSync('src/web-vitals-rum.js', 'utf8'), sandbox);
  sandbox.window.__mudReportWebVital({ name: 'CLS', value: 0.23, id: 'test-cls' });
  sandbox.window.__mudReportWebVital({ name: 'LCP', value: 1234.56, id: 'test-lcp' });
  assert.deepEqual(sent.map((r) => r.body), [{ name: 'CLS', value: 0.23 }, { name: 'LCP', value: 1235 }]);
  for (const req of sent) {
    assert.equal(req.url, '/api/vitals');
    assert.equal(req.credentials, 'omit');
    assert.equal(req.referrerPolicy, 'no-referrer');
    assert.equal(req.redirect, 'error');
  }
});

function request(body) {
  return new Request('https://mud-blog.pages.dev/api/vitals', {
    method: 'POST',
    body: typeof body === 'string' ? body : JSON.stringify(body),
  });
}

test('vitals logs only a validated measurement and computed rating even for legacy clients', async () => {
  const originalInfo = console.info;
  const records = [];
  console.info = (record) => records.push(JSON.parse(record));
  try {
    const result = await onRequestPost({
      request: request({
        name: 'LCP',
        value: 1234,
        rating: 'private client label',
        id: 'private id',
        url: 'https://mud-blog.pages.dev/?q=private#secret',
        ts: 1,
      }),
    });
    assert.equal(result.status, 204);
    assert.equal(result.headers.get('cache-control'), 'no-store');
    assert.deepEqual(records[0], {
      event: 'web-vital',
      name: 'LCP',
      value: 1234,
      rating: 'good',
    });
    const minimal = await onRequestPost({ request: request({ name: 'CLS', value: 0.23 }) });
    assert.equal(minimal.status, 204);
    assert.deepEqual(records[1], { event: 'web-vital', name: 'CLS', value: 0.23, rating: 'needs-improvement' });
  } finally {
    console.info = originalInfo;
  }
});

test('vitals endpoint rejects malformed and unknown metrics', async () => {
  assert.equal((await onRequestPost({ request: request('not-json') })).status, 400);
  assert.equal((await onRequestPost({ request: request(null) })).status, 400);
  assert.equal((await onRequestPost({ request: request({ name: 'LCP', value: -1 }) })).status, 400);
  assert.equal((await onRequestPost({ request: request({ name: 'LCP', value: 42, url: 'a'.repeat(4096) }) })).status, 413);
  assert.equal(
    (
      await onRequestPost({
        request: request({ name: 'CUSTOM', value: 1, id: 'x' }),
      })
    ).status,
    400,
  );
});
