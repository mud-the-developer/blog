// Self-contained Web Vitals RUM collector using native PerformanceObserver APIs.
// Reports LCP, INP, CLS, FCP, and TTFB to /api/vitals with zero external CDN dependencies.

(function () {
  'use strict';

  const endpoint = '/api/vitals';

  window.__mudReportWebVital = function reportWebVital(metric) {
    if (!metric) return;
    const value = metric.name === 'CLS' ? metric.value : Math.round(metric.value);
    // sendBeacon would include cookies and the full same-origin referrer.
    fetch(endpoint, {
      method: 'POST',
      mode: 'same-origin',
      credentials: 'omit',
      referrerPolicy: 'no-referrer',
      redirect: 'error',
      keepalive: true,
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ name: metric.name, value }),
    }).catch(() => {
      // A blocked measurement must not interrupt navigation or trigger retries.
    });
  };

  if (typeof PerformanceObserver !== 'function') return;

  const reported = new Set();
  const emitOnce = (name, value) => {
    if (reported.has(name) || !Number.isFinite(value) || value < 0) return;
    reported.add(name);
    window.__mudReportWebVital({ name, value });
  };

  const nav = performance.getEntriesByType('navigation')[0];
  if (nav && Number.isFinite(nav.responseStart) && nav.responseStart >= 0) {
    emitOnce('TTFB', nav.responseStart);
  }

  let latestLcp = 0;
  let clsTotal = 0;
  let maxInp = 0;

  const observeSafe = (options, handler) => {
    try {
      const observer = new PerformanceObserver((list) => handler(list.getEntries()));
      observer.observe(options);
      return observer;
    } catch {
      return null;
    }
  };

  observeSafe({ type: 'paint', buffered: true }, (entries) => {
    for (const entry of entries) {
      if (entry.name === 'first-contentful-paint') {
        emitOnce('FCP', entry.startTime);
      }
    }
  });

  observeSafe({ type: 'largest-contentful-paint', buffered: true }, (entries) => {
    const last = entries.at(-1);
    if (last && Number.isFinite(last.startTime)) {
      latestLcp = last.startTime;
    }
  });

  observeSafe({ type: 'layout-shift', buffered: true }, (entries) => {
    for (const entry of entries) {
      if (!entry.hadRecentInput && Number.isFinite(entry.value)) {
        clsTotal += entry.value;
      }
    }
  });

  observeSafe({ type: 'event', buffered: true, durationThreshold: 40 }, (entries) => {
    for (const entry of entries) {
      if (entry.interactionId && Number.isFinite(entry.duration)) {
        maxInp = Math.max(maxInp, entry.duration);
      }
    }
  });

  const flush = () => {
    if (latestLcp > 0) emitOnce('LCP', latestLcp);
    emitOnce('CLS', Number(clsTotal.toFixed(4)));
    if (maxInp > 0) emitOnce('INP', maxInp);
  };

  document.addEventListener?.('visibilitychange', () => {
    if (document.visibilityState === 'hidden') flush();
  });
  window.addEventListener?.('pagehide', flush, { once: true });
})();
