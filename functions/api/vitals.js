import { readJsonObject } from './_request.js';

const THRESHOLDS = new Map([
  ['CLS', [0.1, 0.25]],
  ['FCP', [1800, 3000]],
  ['INP', [200, 500]],
  ['LCP', [2500, 4000]],
  ['TTFB', [800, 1800]],
]);
const MAX_BODY_BYTES = 4096;

function response(status) {
  return new Response(null, {
    status,
    headers: {
      'cache-control': 'no-store',
      'x-content-type-options': 'nosniff',
    },
  });
}

export async function onRequestPost({ request }) {
  if (request.headers.get('sec-fetch-site') === 'cross-site') return response(403);
  const metric = await readJsonObject(request, MAX_BODY_BYTES);
  if (metric instanceof Response) return response(metric.status);
  const thresholds = THRESHOLDS.get(metric.name);
  if (!thresholds || !Number.isFinite(metric.value) || metric.value < 0) return response(400);
  const [good, poor] = thresholds;

  console.info(
    JSON.stringify({
      event: 'web-vital',
      name: metric.name,
      value: metric.value,
      rating: metric.value <= good ? 'good' : metric.value <= poor ? 'needs-improvement' : 'poor',
    }),
  );
  return response(204);
}
