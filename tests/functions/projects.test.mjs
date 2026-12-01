import test from 'node:test';
import assert from 'node:assert/strict';
import { filterUrl, queryTerms, readFilters } from '../../src/projects.mjs';

test('directory filters round-trip shareable Unicode text, fragments and unrelated query parameters', () => {
  const initial = 'https://example.test/projects/?ref=paper#directory-title';
  const url = filterUrl(initial, 'tools', '  LCH + 색  ');
  assert.deepEqual(readFilters(url, new Set(['tools'])), { category: 'tools', query: 'LCH + 색' });
  assert.equal(url.searchParams.get('ref'), 'paper');
  assert.equal(filterUrl(url, '', '').href, initial);
});

test('unknown categories fall back to all and search tokens match normalized metadata', () => {
  const url = new URL('https://example.test/projects/?category=unknown&q=GTK3');
  assert.deepEqual(readFilters(url, new Set(['research'])), { category: '', query: 'GTK3' });
  assert.deepEqual(queryTerms('  ＧＴＫ３  Wayland '), ['gtk3', 'wayland']);
});
