import { callGemma, jsonResponse, normalizeKeywords, parseMaybeJson, readJsonAsset, sanitizeText } from './_shared.js';
import { readApiInput, requestLimit } from './_request.js';
import { NEWS_SNAPSHOT_PATH, SNAPSHOT_ONLY_SOURCES, snapshotCaptureTime, snapshotSourceItems } from '../../src/news-search-snapshot.mjs';
import { safeUrl } from '../../src/safe-url.mjs';

const SEARCH_RESPONSE_CACHE = new Map();
const SOURCE_COOLDOWNS = new Map();
const SEARCH_CACHE_TTL_MS = 10 * 60 * 1000;
const SOURCE_COOLDOWN_MS = 2 * 60 * 1000;

function stableCacheKey(parts) {
  return JSON.stringify(parts);
}

function cacheKeyHash(value) {
  let hash = 2166136261;
  for (let index = 0; index < value.length; index += 1) {
    hash ^= value.charCodeAt(index);
    hash = Math.imul(hash, 16777619);
  }
  return (hash >>> 0).toString(36);
}

function edgeCacheRequest(cacheKey, requestUrl) {
  return new Request(new URL(`/api/news-search-cache/${cacheKeyHash(cacheKey)}`, requestUrl).toString(), {
    headers: { 'x-news-search-cache-key': cacheKey },
  });
}

async function readCachedSearchResponse(cacheKey, requestUrl, nowMs = Date.now()) {
  const memory = readFreshCache(cacheKey, nowMs);
  if (memory) return memory;
  const edgeCache = globalThis.caches?.default;
  if (!edgeCache) return null;
  try {
    const response = await edgeCache.match(edgeCacheRequest(cacheKey, requestUrl));
    if (!response?.ok) return null;
    const body = await response.json();
    writeFreshCache(cacheKey, body, nowMs);
    return body;
  } catch (_error) {
    return null;
  }
}

async function writeCachedSearchResponse(cacheKey, requestUrl, body, nowMs = Date.now()) {
  writeFreshCache(cacheKey, body, nowMs);
  const edgeCache = globalThis.caches?.default;
  if (!edgeCache) return;
  try {
    await edgeCache.put(
      edgeCacheRequest(cacheKey, requestUrl),
      new Response(JSON.stringify(body), {
        headers: {
          'content-type': 'application/json; charset=utf-8',
          'cache-control': `public, max-age=${Math.floor(SEARCH_CACHE_TTL_MS / 1000)}`,
        },
      }),
    );
  } catch (_error) {
    // Cache API is opportunistic on Pages Functions; in-memory cache still covers warm isolates.
  }
}

function sourceStateKey(source, searchQuery) {
  return `${source}:${String(searchQuery || '').toLowerCase()}`;
}

function readFreshCache(key, nowMs = Date.now()) {
  const cached = SEARCH_RESPONSE_CACHE.get(key);
  if (!cached || cached.expiresAt <= nowMs) {
    if (cached) SEARCH_RESPONSE_CACHE.delete(key);
    return null;
  }
  return cached.body;
}

function writeFreshCache(key, body, nowMs = Date.now()) {
  if (SEARCH_RESPONSE_CACHE.size >= 128 && !SEARCH_RESPONSE_CACHE.has(key))
    SEARCH_RESPONSE_CACHE.delete(SEARCH_RESPONSE_CACHE.keys().next().value);
  SEARCH_RESPONSE_CACHE.set(key, { expiresAt: nowMs + SEARCH_CACHE_TTL_MS, body });
}

function cooldownFor(source, searchQuery, nowMs = Date.now()) {
  const key = sourceStateKey(source, searchQuery);
  const entry = SOURCE_COOLDOWNS.get(key);
  if (!entry || entry.until <= nowMs) {
    if (entry) SOURCE_COOLDOWNS.delete(key);
    return null;
  }
  return entry;
}

function putOnCooldown(source, searchQuery, reason, nowMs = Date.now()) {
  if (SOURCE_COOLDOWNS.size >= 256) SOURCE_COOLDOWNS.delete(SOURCE_COOLDOWNS.keys().next().value);
  SOURCE_COOLDOWNS.set(sourceStateKey(source, searchQuery), {
    until: nowMs + SOURCE_COOLDOWN_MS,
    reason,
  });
}

function decodeXml(value) {
  return String(value || '')
    .replace(/<!\[CDATA\[([\s\S]*?)\]\]>/g, '$1')
    .replace(/&amp;/g, '&')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"')
    .replace(/&#39;/g, "'")
    .replace(/&nbsp;/g, ' ')
    .replace(/<[^>]+>/g, ' ')
    .replace(/\s+/g, ' ')
    .trim();
}

function xmlTag(block, tag) {
  const match = String(block || '').match(new RegExp(`<${tag}(?:\\s[^>]*)?>([\\s\\S]*?)<\\/${tag}>`, 'i'));
  return decodeXml(match?.[1] || '');
}

function queryTokens(query) {
  return String(query || '')
    .toLowerCase()
    .split(/[^a-z0-9가-힣+-]+/i)
    .map((token) => token.trim())
    .filter((token) => token.length > 1)
    .slice(0, 12);
}

const FALLBACK_STOPWORDS = new Set([
  'about',
  'into',
  'from',
  'with',
  'using',
  'what',
  'when',
  'where',
  'why',
  'how',
  'news',
  'update',
  'updates',
  'release',
  'releases',
  'paper',
  'papers',
  'feature',
  'features',
  'model',
  'models',
  'agent',
  'agents',
  'tool',
  'tools',
]);

function snapshotMatchesQuery(item, query) {
  const categories = Array.isArray(item.categories) ? item.categories : [];
  const haystack = [item.title, item.summary, item.description, item.source, ...categories].join(' ').toLowerCase();
  const normalizedQuery = String(query || '')
    .toLowerCase()
    .replace(/\s+/g, ' ')
    .trim();
  if (normalizedQuery.length > 3 && haystack.includes(normalizedQuery)) return true;
  const tokens = queryTokens(query);
  const compoundTokens = tokens.filter((token) => /[-+]/.test(token));
  if (compoundTokens.length) {
    return compoundTokens.some((token) => {
      if (haystack.includes(token)) return true;
      const parts = token.split(/[-+]/).filter((part) => part.length > 2 && !FALLBACK_STOPWORDS.has(part));
      return parts.length > 1 && parts.every((part) => haystack.includes(part));
    });
  }
  const meaningful = tokens.filter((token) => token.length > 2 && !FALLBACK_STOPWORDS.has(token));
  if (!meaningful.length) return false;
  const hits = meaningful.filter((token) => haystack.includes(token)).length;
  return meaningful.length === 1 ? hits === 1 : hits >= 2;
}

function normalizeQueryMode(value) {
  return String(value || '').toLowerCase() === 'gemma-expand' ? 'gemma-expand' : 'exact';
}

function normalizeExpandedKeywords(query, values = []) {
  const seen = new Set();
  const keywords = [];
  for (const raw of [query, ...values]) {
    const keyword = sanitizeText(raw, 70)
      .replace(/["`{}[\]<>]/g, '')
      .trim();
    if (!keyword || keyword.length < 2) continue;
    const key = keyword.toLowerCase();
    if (seen.has(key)) continue;
    seen.add(key);
    keywords.push(keyword);
  }
  return keywords.slice(0, 6);
}

function queryFromKeywords(keywords = []) {
  return keywords.map((keyword) => (keyword.includes(' ') ? `"${keyword}"` : keyword)).join(' OR ');
}

async function planSearchQuery(query, queryMode, env = {}) {
  const mode = normalizeQueryMode(queryMode);
  if (mode === 'exact') {
    const keywords = normalizeExpandedKeywords(query, []);
    return { mode, originalQuery: query, searchQuery: query, keywords, usedGemma: false };
  }
  const gemma = await callGemma(env, {
    task: 'Expand an editorial news search query into precise source-search keywords.',
    originalQuery: query,
    instructions: [
      'Return JSON only: {"keywords": string[], "searchQuery": string}.',
      'Preserve the original phrase as the first keyword.',
      'Add 3-5 adjacent technical keywords, aliases, paper terms, and community phrases that improve search recall.',
      'Keep each keyword short enough for Google News, arXiv, Scholar, GitHub, and social/search sources.',
      'Do not invent specific paper titles, dates, companies, or claims.',
    ],
  });
  const parsed = parseMaybeJson(gemma.text);
  const modelKeywords = Array.isArray(parsed?.keywords)
    ? parsed.keywords.filter((keyword) => typeof keyword === 'string' && sanitizeText(keyword))
    : [];
  const parsedSearch = typeof parsed?.searchQuery === 'string' ? sanitizeText(parsed.searchQuery, 260) : '';
  const keywords = normalizeExpandedKeywords(query, modelKeywords);
  const usableSearch =
    parsedSearch &&
    keywords.some((keyword) => parsedSearch.toLowerCase().includes(keyword.toLowerCase().slice(0, Math.min(keyword.length, 16))));
  if (!gemma.usedGemma || (!modelKeywords.length && !usableSearch)) {
    return {
      mode,
      originalQuery: query,
      searchQuery: query,
      keywords,
      usedGemma: false,
      warning:
        gemma.error
          ? `${gemma.error}. Using the exact query.`
          : gemma.missingKey
            ? 'AI keyword expansion is unavailable without a Google AI API key; using the exact query.'
            : 'AI keyword expansion returned no usable keyword plan; using the exact query.',
    };
  }
  const searchQuery = usableSearch ? parsedSearch : queryFromKeywords(keywords);
  return {
    mode,
    originalQuery: query,
    searchQuery: searchQuery || query,
    keywords,
    usedGemma: true,
    modelName: gemma.modelName,
    modelFallbackFrom: gemma.modelFallbackFrom,
  };
}

function scoreCandidate(candidate, tokens, index = 0) {
  const haystack = [candidate.title, candidate.summary, candidate.source].join(' ').toLowerCase();
  let score = Math.max(0, 3 - index * 0.15);
  for (const token of tokens) {
    if (haystack.includes(token)) score += 2.5;
  }
  if (candidate.url) score += 0.5;
  if (candidate.source === 'GitHub' && Number(candidate.stars || 0) > 100) score += Math.log10(Number(candidate.stars)) * 0.6;
  const published = Date.parse(candidate.publishedAt || '');
  if (Number.isFinite(published)) score += Math.max(0, 2 - (Date.now() - published) / 86_400_000 / 21);
  return Number(score.toFixed(3));
}

function thumbnailForCandidate(candidate = {}) {
  const text = [candidate.source, candidate.type, candidate.url, ...(candidate.categories || []), ...(candidate.tags || [])]
    .join(' ')
    .toLowerCase();
  if (text.includes('github') || text.includes('repo')) return '/assets/news/thumb-repo.svg';
  if (text.includes('arxiv') || text.includes('paper') || text.includes('huggingface')) return '/assets/news/thumb-paper.svg';
  if (text.includes('ran') || text.includes('vran') || text.includes('o-ran')) return '/assets/news/thumb-vran.svg';
  return '/assets/news/thumb-ai.svg';
}

function normalizeCandidate(candidate, query, index) {
  const tokens = queryTokens(query);
  const item = {
    id: sanitizeText(candidate.id || `${candidate.source || 'source'}-${index + 1}`, 120),
    title: sanitizeText(candidate.title || `News candidate ${index + 1}`, 220),
    url: safeUrl(candidate.url),
    source: sanitizeText(candidate.source || '', 120),
    summary: sanitizeText(candidate.summary || '', 520),
    publishedAt: sanitizeText(candidate.publishedAt || '', 80),
    origin: sanitizeText(candidate.origin || 'live-search', 40),
    type: sanitizeText(candidate.type || 'news', 40),
    stars: candidate.stars ? Number(candidate.stars) : undefined,
  };
  return {
    ...item,
    score: scoreCandidate(item, tokens, index),
    thumbnail: safeUrl(candidate.thumbnail || candidate.image_url || candidate.imageUrl, thumbnailForCandidate(item)),
  };
}

function dedupeCandidates(candidates) {
  const seen = new Set();
  const unique = [];
  for (const candidate of candidates) {
    const key = String(candidate.url || candidate.title).toLowerCase();
    if (!key || seen.has(key)) continue;
    seen.add(key);
    unique.push(candidate);
  }
  return unique;
}

const SEARCH_HEADERS = {
  'user-agent': 'Mozilla/5.0 (compatible; mud-blog-news-search/1.0; +https://mud.blog/news/search)',
  accept: 'application/json, application/rss+xml, application/atom+xml, text/xml, text/html;q=0.8, */*;q=0.5',
  'accept-language': 'en-US,en;q=0.9,ko;q=0.7',
};

function fetchWithTimeout(url, options = {}, timeoutMs = 12_000) {
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), timeoutMs);
  return fetch(url, { ...options, signal: controller.signal }).finally(() => clearTimeout(timeout));
}

async function fetchWithRetry(url, options = {}, timeoutMs = 12_000, attempts = 1) {
  let lastResponse;
  for (let attempt = 0; attempt < attempts; attempt += 1) {
    lastResponse = await fetchWithTimeout(url, options, timeoutMs);
    if (![429, 500, 502, 503, 504].includes(lastResponse.status) || attempt === attempts - 1) return lastResponse;
    await new Promise((resolve) => setTimeout(resolve, 180 * (attempt + 1)));
  }
  return lastResponse;
}

function publishedDateFromParts(parts) {
  const date = Array.isArray(parts?.[0]) ? parts[0] : Array.isArray(parts) ? parts : [];
  if (!date.length) return '';
  const [year, month = 1, day = 1] = date;
  if (!year) return '';
  return `${String(year).padStart(4, '0')}-${String(month).padStart(2, '0')}-${String(day).padStart(2, '0')}`;
}

function openAlexAbstract(inverted = {}) {
  const entries = Object.entries(inverted || {}).flatMap(([word, positions]) =>
    (Array.isArray(positions) ? positions : []).map((position) => [Number(position), word]),
  );
  if (!entries.length) return '';
  return entries
    .sort((a, b) => a[0] - b[0])
    .map((entry) => entry[1])
    .join(' ');
}

async function searchGoogleNews(query, limit) {
  const url = `https://news.google.com/rss/search?q=${encodeURIComponent(query)}&hl=en-US&gl=US&ceid=US:en`;
  const response = await fetchWithRetry(url, { headers: SEARCH_HEADERS });
  if (!response.ok) throw new Error(`Google News RSS ${response.status}`);
  const xml = await response.text();
  return [...xml.matchAll(/<item[\s\S]*?<\/item>/gi)].slice(0, limit).map((match, index) => ({
    id: `google-news-${index + 1}`,
    title: xmlTag(match[0], 'title'),
    url: xmlTag(match[0], 'link'),
    source: xmlTag(match[0], 'source') || 'Google News',
    summary: xmlTag(match[0], 'description'),
    publishedAt: xmlTag(match[0], 'pubDate'),
    type: 'news',
  }));
}

function gdeltQuery(query) {
  return String(query || '')
    .split(/\s+/)
    .map((token) => (/^[\w]+-[\w-]+$/.test(token) ? `"${token}"` : token))
    .join(' ')
    .slice(0, 180);
}

async function searchGdelt(query, limit) {
  const url = `https://api.gdeltproject.org/api/v2/doc/doc?query=${encodeURIComponent(gdeltQuery(query))}&mode=artlist&format=json&maxrecords=${Math.min(limit, 10)}&sort=hybridrel`;
  const response = await fetchWithRetry(url, { headers: SEARCH_HEADERS }, 12_000, 2);
  if (!response.ok) throw new Error(`GDELT ${response.status}`);
  const json = await response.json();
  return (json.articles || []).slice(0, limit).map((article, index) => ({
    id: `gdelt-${index + 1}`,
    title: article.title || `GDELT article ${index + 1}`,
    url: article.url || '',
    source: article.sourceCommonName || article.domain || 'GDELT',
    summary: article.seendate
      ? `Seen by GDELT ${article.seendate}. ${article.language ? `Language: ${article.language}.` : ''}`
      : 'Live web/news article indexed by GDELT.',
    publishedAt: article.seendate || '',
    type: 'news',
    thumbnail: article.socialimage || undefined,
  }));
}

async function searchGithub(query, limit) {
  const url = `https://api.github.com/search/repositories?q=${encodeURIComponent(query)}&sort=updated&order=desc&per_page=${Math.min(limit, 10)}`;
  const response = await fetchWithTimeout(url, { headers: { ...SEARCH_HEADERS, accept: 'application/vnd.github+json' } });
  if (!response.ok) throw new Error(`GitHub search ${response.status}`);
  const json = await response.json();
  return (json.items || []).slice(0, limit).map((repo, index) => ({
    id: `github-${index + 1}`,
    title: repo.full_name || repo.name,
    url: repo.html_url,
    source: 'GitHub',
    summary: repo.description || '',
    publishedAt: repo.updated_at || '',
    type: 'repo',
    stars: repo.stargazers_count || 0,
  }));
}

async function searchArxiv(query, limit) {
  const url = `https://export.arxiv.org/api/query?search_query=all:${encodeURIComponent(query)}&start=0&max_results=${Math.min(limit, 10)}&sortBy=submittedDate&sortOrder=descending`;
  const response = await fetchWithTimeout(url, { headers: SEARCH_HEADERS });
  if (!response.ok) throw new Error(`arXiv search ${response.status}`);
  const xml = await response.text();
  return [...xml.matchAll(/<entry[\s\S]*?<\/entry>/gi)].slice(0, limit).map((match, index) => ({
    id: `arxiv-${index + 1}`,
    title: xmlTag(match[0], 'title'),
    url: xmlTag(match[0], 'id'),
    source: 'arXiv',
    summary: xmlTag(match[0], 'summary'),
    publishedAt: xmlTag(match[0], 'published') || xmlTag(match[0], 'updated'),
    type: 'paper',
  }));
}

async function searchOpenAlex(query, limit) {
  const url = `https://api.openalex.org/works?search=${encodeURIComponent(query)}&per-page=${Math.min(limit, 10)}&sort=relevance_score:desc`;
  const response = await fetchWithTimeout(url, { headers: SEARCH_HEADERS });
  if (!response.ok) throw new Error(`OpenAlex ${response.status}`);
  const json = await response.json();
  return (json.results || []).slice(0, limit).map((work, index) => {
    const doi = String(work.doi || '').replace(/^https?:\/\/doi\.org\//i, '');
    const url = doi ? `https://doi.org/${doi}` : work.primary_location?.landing_page_url || work.id || '';
    const authors = (work.authorships || [])
      .slice(0, 3)
      .map((entry) => entry.author?.display_name)
      .filter(Boolean)
      .join(', ');
    return {
      id: `openalex-${index + 1}`,
      title: work.display_name || `OpenAlex work ${index + 1}`,
      url,
      source: 'OpenAlex',
      summary: sanitizeText(
        openAlexAbstract(work.abstract_inverted_index) ||
          [authors, work.primary_location?.source?.display_name].filter(Boolean).join(' · '),
        520,
      ),
      publishedAt: work.publication_date || (work.publication_year ? `${work.publication_year}-01-01` : ''),
      type: 'paper',
    };
  });
}

async function searchCrossref(query, limit) {
  const url = `https://api.crossref.org/works?query=${encodeURIComponent(query)}&rows=${Math.min(limit, 10)}&sort=relevance`;
  const response = await fetchWithTimeout(url, { headers: SEARCH_HEADERS });
  if (!response.ok) throw new Error(`Crossref ${response.status}`);
  const json = await response.json();
  return (json.message?.items || []).slice(0, limit).map((work, index) => ({
    id: `crossref-${index + 1}`,
    title: (work.title || [])[0] || `Crossref work ${index + 1}`,
    url: work.URL || (work.DOI ? `https://doi.org/${work.DOI}` : ''),
    source: 'Crossref',
    summary: sanitizeText(
      [
        ...(work.author || []).slice(0, 3).map((author) => [author.given, author.family].filter(Boolean).join(' ')),
        work['container-title']?.[0],
        work.publisher,
      ]
        .filter(Boolean)
        .join(' · '),
      520,
    ),
    publishedAt: publishedDateFromParts(work.published?.['date-parts'] || work.issued?.['date-parts']),
    type: 'paper',
  }));
}

async function searchSemanticScholar(query, limit, env = {}) {
  const url = `https://api.semanticscholar.org/graph/v1/paper/search?query=${encodeURIComponent(query)}&limit=${Math.min(limit, 10)}&fields=title,url,abstract,year,authors,publicationDate,venue`;
  const headers = { ...SEARCH_HEADERS, accept: 'application/json' };
  if (env.SEMANTIC_SCHOLAR_API_KEY) headers['x-api-key'] = env.SEMANTIC_SCHOLAR_API_KEY;
  const response = await fetchWithTimeout(url, { headers });
  if (!response.ok) throw new Error(`Semantic Scholar ${response.status}`);
  const json = await response.json();
  return (json.data || []).slice(0, limit).map((paper, index) => ({
    id: `semantic-scholar-${index + 1}`,
    title: paper.title || `Semantic Scholar paper ${index + 1}`,
    url: paper.url || '',
    source: 'Semantic Scholar',
    summary: sanitizeText(
      paper.abstract ||
        [
          (paper.authors || [])
            .slice(0, 3)
            .map((author) => author.name)
            .filter(Boolean)
            .join(', '),
          paper.venue,
        ]
          .filter(Boolean)
          .join(' · '),
      520,
    ),
    publishedAt: paper.publicationDate || (paper.year ? `${paper.year}-01-01` : ''),
    type: 'paper',
  }));
}

async function searchHackerNews(query, limit) {
  const url = `https://hn.algolia.com/api/v1/search?query=${encodeURIComponent(query)}&tags=story&hitsPerPage=${Math.min(limit, 10)}`;
  const response = await fetchWithTimeout(url, { headers: SEARCH_HEADERS });
  if (!response.ok) throw new Error(`Hacker News ${response.status}`);
  const json = await response.json();
  return (json.hits || []).slice(0, limit).map((hit, index) => ({
    id: `hacker-news-${index + 1}`,
    title: hit.title || hit.story_title || `Hacker News story ${index + 1}`,
    url: hit.url || `https://news.ycombinator.com/item?id=${hit.objectID}`,
    source: 'Hacker News',
    summary: sanitizeText(
      [
        hit.author ? `by ${hit.author}` : '',
        Number.isFinite(hit.points) ? `${hit.points} points` : '',
        Number.isFinite(hit.num_comments) ? `${hit.num_comments} comments` : '',
      ]
        .filter(Boolean)
        .join(' · '),
      300,
    ),
    publishedAt: hit.created_at || '',
    type: 'social',
  }));
}

async function searchHuggingFacePapersLive(query, limit) {
  const url = `https://huggingface.co/papers?q=${encodeURIComponent(query)}`;
  const response = await fetchWithTimeout(url, { headers: SEARCH_HEADERS });
  if (!response.ok) throw new Error(`HF Papers ${response.status}`);
  const html = await response.text();
  const seen = new Set();
  const items = [];
  for (const match of html.matchAll(/<a\b([^>]*href=["']\/papers\/([^"']+)["'][^>]*)>([\s\S]*?)<\/a>/gi)) {
    const paperId = decodeXml(match[2]);
    if (!/^\d{4}\.\d{4,5}(?:v\d+)?$/.test(paperId) || seen.has(paperId)) continue;
    const title = decodeXml(match[3]);
    if (!title) continue;
    seen.add(paperId);
    items.push({
      id: `huggingface-paper-${items.length + 1}`,
      title,
      url: `https://huggingface.co/papers/${paperId}`,
      source: 'HF Papers',
      summary: 'Paper card surfaced from HF Papers search.',
      publishedAt: '',
      type: 'paper',
    });
    if (items.length >= limit) break;
  }
  return items;
}

function htmlAttr(block, name) {
  const match = String(block || '').match(new RegExp(`${name}=["']([^"']+)["']`, 'i'));
  return decodeXml(match?.[1] || '');
}

async function searchGoogleScholar(query, limit) {
  const url = `https://scholar.google.com/scholar?hl=en&q=${encodeURIComponent(query)}`;
  const response = await fetchWithTimeout(url, { headers: SEARCH_HEADERS });
  if (!response.ok) throw new Error(`Google Scholar ${response.status}`);
  const html = await response.text();
  return [
    ...html.matchAll(
      /<div[^>]+class=["'][^"']*gs_r[^"']*["'][^>]*>[\s\S]*?(?=<div[^>]+class=["'][^"']*gs_r[^"']*["']|<div[^>]+id=["']gs_res_ccl_bot["']|<\/body>|$)/gi,
    ),
  ]
    .slice(0, limit)
    .map((match, index) => {
      const block = match[0];
      const titleAnchor = block.match(/<h3[^>]+class=["'][^"']*gs_rt[^"']*["'][^>]*>[\s\S]*?<a\b([^>]*)>([\s\S]*?)<\/a>/i);
      const plainTitle = block.match(/<h3[^>]+class=["'][^"']*gs_rt[^"']*["'][^>]*>([\s\S]*?)<\/h3>/i);
      const meta = decodeXml(block.match(/<div[^>]+class=["'][^"']*gs_a[^"']*["'][^>]*>([\s\S]*?)<\/div>/i)?.[1] || '');
      const year = meta.match(/\b(19|20)\d{2}\b/)?.[0] || '';
      return {
        id: `google-scholar-${index + 1}`,
        title: decodeXml(titleAnchor?.[2] || plainTitle?.[1] || `Google Scholar result ${index + 1}`),
        url: htmlAttr(titleAnchor?.[1] || '', 'href'),
        source: 'Google Scholar',
        summary: decodeXml(block.match(/<div[^>]+class=["'][^"']*gs_rs[^"']*["'][^>]*>([\s\S]*?)<\/div>/i)?.[1] || meta),
        publishedAt: year,
        type: 'paper',
      };
    })
    .filter((item) => item.title && safeUrl(item.url) && !/Google Scholar result \d+/.test(item.title));
}

const SEARCH_SOURCE_IDS = new Set([
  'gdelt',
  'google-news-rss',
  'hacker-news',
  'github-repositories',
  'arxiv',
  'huggingface-papers',
  'openalex',
  'crossref',
  'semantic-scholar',
  'google-scholar',
  ...Object.keys(SNAPSHOT_ONLY_SOURCES),
]);

function snapshotBatch(feed, id, queries, limit) {
  const indexed = snapshotSourceItems(feed, id);
  if (!indexed) {
    return { candidates: [], status: { id, provenance: 'snapshot', status: 'error', reason: 'Snapshot could not be loaded' } };
  }
  const candidates = indexed
    .filter((item) => queries.some((query) => snapshotMatchesQuery(item, query)))
    .slice(0, limit)
    .map((item, index) => ({
      id: `asset-${id}-${index + 1}`,
      title: item.title,
      url: item.url,
      source: item.source,
      summary: item.summary || item.description || item.excerpt || '',
      publishedAt: item.publishedAt || item.date || '',
      type: (Array.isArray(item.categories) && item.categories[0]) || 'news',
      origin: 'digest-snapshot',
      thumbnail: item.image_url || item.imageUrl,
    }));
  return {
    candidates,
    status: {
      id,
      provenance: 'snapshot',
      status: candidates.length ? 'ok' : indexed.length ? 'no-matches' : 'not-indexed',
      count: candidates.length,
      indexedCount: indexed.length,
      capturedAt: snapshotCaptureTime(feed.generatedAt),
    },
  };
}

export async function onRequestPost({ request, env }) {
  const limited = requestLimit(request, 'search');
  if (limited) return limited;
  const input = await readApiInput(request, 'search');
  if (input instanceof Response) return input;
  const query = sanitizeText(input.query || input.keywords || input.keyword, 160);
  if (!query) return jsonResponse({ ok: false, error: 'Search query is required.' }, { status: 400 });
  const mode = normalizeQueryMode(input.queryMode || input.searchMode);
  const limit = Math.max(3, Math.min(Number(input.limit) || 9, 15));
  const sourceIds =
    input.sources === undefined ? [...SEARCH_SOURCE_IDS] : [...new Set(input.sources.filter((source) => SEARCH_SOURCE_IDS.has(source)))];
  if (!sourceIds.length) return jsonResponse({ ok: false, error: 'Select at least one news source.' }, { status: 400 });
  sourceIds.sort();
  const cacheKey = stableCacheKey({ version: 5, query, mode, limit, sourceIds });
  const cached = await readCachedSearchResponse(cacheKey, request.url);
  if (cached) {
    return jsonResponse({ ...cached, cacheStatus: 'hit' });
  }
  const queryPlan = await planSearchQuery(query, mode, env);
  const searchQuery = queryPlan.searchQuery || query;
  const perSource = Math.max(3, Math.ceil(limit / 3));
  const snapshotQueries = queryPlan.usedGemma ? queryPlan.keywords : [searchQuery];
  let snapshot;
  const readSnapshot = () => (snapshot ??= readJsonAsset(env, request.url, NEWS_SNAPSHOT_PATH, null));
  const sourceTasks = {
    gdelt: () => searchGdelt(searchQuery, perSource),
    'google-news-rss': () => searchGoogleNews(searchQuery, perSource),
    'hacker-news': () => searchHackerNews(searchQuery, perSource),
    'github-repositories': () => searchGithub(searchQuery, perSource),
    arxiv: () => searchArxiv(searchQuery, perSource),
    'huggingface-papers': () => searchHuggingFacePapersLive(searchQuery, perSource),
    openalex: () => searchOpenAlex(searchQuery, perSource),
    crossref: () => searchCrossref(searchQuery, perSource),
    'semantic-scholar': () => searchSemanticScholar(searchQuery, perSource, env),
    'google-scholar': () => searchGoogleScholar(searchQuery, perSource),
  };
  const batches = await Promise.all(
    sourceIds.map(async (id) => {
      if (Object.hasOwn(SNAPSHOT_ONLY_SOURCES, id)) return snapshotBatch(await readSnapshot(), id, snapshotQueries, perSource);

      const cooldown = cooldownFor(id, searchQuery);
      let liveStatus = 'no-matches';
      let liveReason;
      if (cooldown) {
        liveStatus = 'cooldown';
        liveReason = cooldown.reason;
      } else {
        try {
          const candidates = await sourceTasks[id]();
          if (candidates.length) return { candidates, status: { id, provenance: 'live', status: 'ok', count: candidates.length } };
        } catch (error) {
          liveStatus = 'error';
          liveReason = error?.message || 'Search failed';
          putOnCooldown(id, searchQuery, liveReason);
        }
      }
      if (id === 'huggingface-papers') {
        const batch = snapshotBatch(await readSnapshot(), id, snapshotQueries, perSource);
        batch.status.liveStatus = liveStatus;
        batch.status.liveReason = liveReason;
        return batch;
      }
      if (id === 'google-scholar') {
        return {
          candidates: [],
          status: {
            id,
            provenance: 'link-only',
            status: 'link-only',
            url: `https://scholar.google.com/scholar?hl=en&q=${encodeURIComponent(searchQuery)}`,
            liveStatus,
            liveReason,
          },
        };
      }
      const status = { id, provenance: 'live', status: liveStatus };
      if (liveStatus === 'no-matches') status.count = 0;
      else status.reason = liveReason;
      return { candidates: [], status };
    }),
  );
  const sourceStatus = batches.map((batch) => batch.status);
  const candidates = batches.flatMap((batch) => batch.candidates);
  const warnings = queryPlan.warning ? [queryPlan.warning] : [];
  const problem = (status) => status === 'error' || status === 'cooldown';
  for (const source of sourceStatus) {
    if (problem(source.status)) {
      warnings.push(`${source.id}: ${source.status === 'cooldown' ? `provider cooldown (${source.reason})` : source.reason}`);
    }
    if (problem(source.liveStatus)) {
      warnings.push(`${source.id} live search: ${source.liveStatus === 'cooldown' ? 'provider cooldown' : source.liveReason}`);
    }
  }
  const normalized = dedupeCandidates(candidates.map((candidate, index) => normalizeCandidate(candidate, `${query} ${searchQuery}`, index)))
    .sort((a, b) => b.score - a.score)
    .slice(0, limit);
  const body = {
    ok: true,
    query,
    queryMode: queryPlan.mode,
    searchQuery,
    keywords: queryPlan.keywords.length ? queryPlan.keywords : normalizeKeywords(query),
    queryPlan,
    searched: sourceIds,
    sourceStatus,
    candidates: normalized,
    warning: warnings.length ? warnings.join('; ') : undefined,
    cacheStatus: 'miss',
  };
  if (sourceStatus.every((source) => !problem(source.status) && !problem(source.liveStatus))) {
    await writeCachedSearchResponse(cacheKey, request.url, body);
  }
  return jsonResponse(body);
}
