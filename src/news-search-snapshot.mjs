export const NEWS_SNAPSHOT_PATH = '/news/data/latest.json';

export const SNAPSHOT_ONLY_SOURCES = {
  x: ['x.com', 'X'],
  linkedin: ['linkedin.com', 'LinkedIn'],
  geeknews: ['geeknews', 'GeekNews'],
  endigest: ['endigest.dev', 'Endigest'],
};

export function snapshotCaptureTime(value) {
  if (typeof value !== 'string') return null;
  const date = /^(\d{4}-\d{2}-\d{2})T(?:[01]\d|2[0-3]):[0-5]\d:[0-5]\d(?:\.\d+)?(?:Z|[+-]\d{2}:\d{2})$/.exec(value)?.[1];
  if (!date || !Number.isFinite(Date.parse(value))) return null;
  return new Date(`${date}T00:00:00Z`).toISOString().startsWith(date) ? value : null;
}

export function snapshotSourceItems(feed, source) {
  if (!Array.isArray(feed?.all)) return null;
  const key = source === 'huggingface-papers' ? 'huggingface.co' : SNAPSHOT_ONLY_SOURCES[source]?.[0];
  return feed.all.filter((item) => typeof item?.source === 'string' && item.source.trim().toLowerCase() === key);
}
