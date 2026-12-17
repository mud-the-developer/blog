export function jsonResponse(payload, init = {}) {
  return new Response(JSON.stringify(payload), {
    status: init.status || 200,
    headers: {
      'content-type': 'application/json; charset=utf-8',
      'cache-control': 'no-store',
      ...(init.headers || {}),
    },
  });
}

export function apiKeyFromEnv(env = {}) {
  return env.GOOGLE_AI_API_KEY || env.GOOGLE_API_KEY || env.GEMINI_API_KEY || '';
}

export function modelNameFromEnv(env = {}) {
  const raw = String(env.GOOGLE_AI_MODEL || 'models/gemma-4-31b-it').trim();
  return raw.startsWith('models/') ? raw : `models/${raw}`;
}

export function modelNamesFromEnv(env = {}) {
  const fallbackRaw = String(env.GOOGLE_AI_FALLBACK_MODELS || 'models/gemini-2.5-flash-lite,models/gemma-4-31b-it');
  const names = [modelNameFromEnv(env), ...fallbackRaw.split(',')]
    .map((raw) => String(raw || '').trim())
    .filter(Boolean)
    .map((raw) => (raw.startsWith('models/') ? raw : `models/${raw}`));
  return [...new Set(names)].slice(0, 3);
}

export function normalizeKeywords(value) {
  const parts = Array.isArray(value) ? value : String(value || '').split(/[,;]/);
  const seen = new Set();
  const keywords = [];
  for (const raw of parts) {
    const keyword = String(raw || '')
      .replace(/\s+/g, ' ')
      .trim()
      .slice(0, 160);
    if (!keyword) continue;
    const key = keyword.toLowerCase();
    if (seen.has(key)) continue;
    seen.add(key);
    keywords.push(keyword);
    if (keywords.length === 6) break;
  }
  return keywords.slice(0, 6);
}

export function sanitizeText(value, max = 6000) {
  return String(value || '')
    .replace(/\s+/g, ' ')
    .trim()
    .slice(0, max);
}

export function stripModelThinking(value) {
  return String(value || '')
    .replace(/<think>[\s\S]*?<\/think>/gi, '')
    .replace(/```(?:thinking|thoughts?|reasoning)[\s\S]*?```/gi, '')
    .replace(/^\s*(?:thinking|thought|reasoning)\s*:\s*[\s\S]*?(?=\n\s*(?:\{|```|#{1,6}\s)|$)/i, '')
    .trim();
}

export async function readJsonAsset(env, url, path, fallback) {
  if (!env?.ASSETS?.fetch) return fallback;
  try {
    const assetUrl = new URL(path, url);
    const response = await env.ASSETS.fetch(new Request(assetUrl));
    if (!response.ok) return fallback;
    return await response.json();
  } catch (_error) {
    return fallback;
  }
}

export async function callGemma(env, payload) {
  const apiKey = apiKeyFromEnv(env);
  if (!apiKey) {
    return { text: '', usedGemma: false, missingKey: true };
  }
  const prompt = JSON.stringify(payload);
  if (new TextEncoder().encode(prompt).byteLength > 64 * 1024) {
    return { text: '', usedGemma: false, error: 'AI input exceeds the safe size limit.' };
  }
  const models = modelNamesFromEnv(env);
  const attempted = [];
  for (const model of models) {
    const controller = new AbortController();
    const timeout = setTimeout(() => controller.abort(), 15_000);
    try {
      const endpoint = `https://generativelanguage.googleapis.com/v1beta/${model}:generateContent`;
      const response = await fetch(endpoint, {
        method: 'POST',
        signal: controller.signal,
        redirect: 'error',
        headers: { 'content-type': 'application/json', 'x-goog-api-key': apiKey },
        body: JSON.stringify({
          contents: [{ role: 'user', parts: [{ text: prompt }] }],
          generationConfig: { temperature: 0.35, topP: 0.9, maxOutputTokens: 2400, responseMimeType: 'application/json' },
        }),
      });
      attempted.push(`${model}:${response.status}`);
      if (!response.ok) {
        if (![404, 429, 500, 502, 503, 504].includes(response.status)) break;
        continue;
      }
      const json = await response.json();
      const parts = json?.candidates?.[0]?.content?.parts;
      const text = stripModelThinking(
        Array.isArray(parts)
          ? parts
              .filter((part) => part?.thought !== true)
              .map((part) => part?.text || '')
              .join('\n')
          : '',
      );
      if (!text || !parseMaybeJson(text)) continue;
      return { text, usedGemma: true, modelName: model, modelFallbackFrom: model === models[0] ? undefined : models[0] };
    } catch {
      attempted.push(`${model}:${controller.signal.aborted ? 'timeout' : 'transport-or-response-error'}`);
    } finally {
      clearTimeout(timeout);
    }
  }
  return { text: '', usedGemma: false, error: `AI generation unavailable: ${attempted.join(', ')}`, modelName: models[0] };
}

export function parseMaybeJson(text) {
  const raw = stripModelThinking(text);
  if (!raw) return null;
  const fenced = raw.match(/```(?:json)?\s*([\s\S]*?)```/i);
  const candidate = fenced ? fenced[1].trim() : raw;
  const objectCandidate =
    candidate.includes('{') && candidate.includes('}')
      ? candidate.slice(candidate.indexOf('{'), candidate.lastIndexOf('}') + 1)
      : candidate;
  try {
    return JSON.parse(objectCandidate);
  } catch (_error) {
    return null;
  }
}
