function normalize(value) {
  return value.normalize('NFKC').toLowerCase().trim();
}

export function readFilters(url, categories) {
  const value = normalize(url.searchParams.get('category') || '');
  return { category: categories.has(value) ? value : '', query: url.searchParams.get('q') || '' };
}

export function filterUrl(location, category, query) {
  const url = new URL(location);
  for (const [key, value] of [['q', query.trim()], ['category', category]]) {
    if (value) url.searchParams.set(key, value);
    else url.searchParams.delete(key);
  }
  return url;
}

export function queryTerms(query) {
  return normalize(query).split(/\s+/u).filter(Boolean);
}

function mountDirectory(root) {
  const form = root.querySelector('[data-directory-controls]');
  const search = form.elements.q;
  const fieldset = form.querySelector('fieldset');
  const empty = root.querySelector('[data-directory-empty]');
  const count = root.querySelector('[data-result-count]');
  const viewActions = root.querySelector('[data-view-actions]');
  const viewLink = viewActions.querySelector('a');
  const labels = new Map();
  const cards = Array.from(root.querySelectorAll('[data-project-card]'), (node) => {
    const category = normalize(node.dataset.category);
    labels.set(category, node.dataset.category);
    const text = normalize(`${node.textContent} ${node.dataset.keywords}`);
    return { node, category, text };
  });
  // Known facets lead in editorial order; newly authored categories follow them.
  const known = ['research', 'tools', 'automation'];
  const keys = ['', ...known.filter((key) => labels.has(key)), ...[...labels.keys()].filter((key) => !known.includes(key)).sort()];
  const radios = keys.map((key) => {
    const label = document.createElement('label');
    const radio = document.createElement('input');
    radio.type = 'radio';
    radio.name = 'category';
    radio.value = key;
    const face = document.createElement('span');
    face.textContent = labels.get(key) || 'All';
    label.append(radio, face);
    fieldset.append(label);
    return radio;
  });

  function render(category, query, url) {
    const terms = queryTerms(query);
    let visible = 0;
    for (const card of cards) {
      card.node.hidden = Boolean(category && card.category !== category) || !terms.every((term) => card.text.includes(term));
      if (!card.node.hidden) visible++;
    }
    count.textContent = `${visible} ${visible === 1 ? 'project' : 'projects'}`;
    empty.hidden = visible !== 0;
    viewActions.hidden = !category && !query.trim();
    viewLink.href = new URL(`#${root.id}`, url).href;
  }

  let editing = false;
  function restore() {
    editing = false;
    const url = new URL(location.href);
    const { category, query } = readFilters(url, labels);
    search.value = query;
    radios.find((radio) => radio.value === category).checked = true;
    render(category, query, url);
  }

  function update(replace) {
    const category = form.elements.category.value;
    const url = filterUrl(location.href, category, search.value);
    render(category, search.value, url);
    if (url.href === location.href) return false;
    if (replace) history.replaceState(history.state, '', url);
    else history.pushState(history.state, '', url);
    return true;
  }

  search.addEventListener('input', () => { if (update(editing)) editing = true; });
  search.addEventListener('blur', () => { editing = false; });
  form.addEventListener('submit', (event) => { event.preventDefault(); editing = false; });
  fieldset.addEventListener('change', () => { editing = false; update(false); });
  for (const button of root.querySelectorAll('[data-directory-reset]')) button.addEventListener('click', () => {
    search.value = '';
    radios[0].checked = true;
    editing = false;
    update(false);
    search.focus();
  });
  window.addEventListener('popstate', restore);
  window.addEventListener('pageshow', restore);
  restore();
  form.hidden = false;
}

if (typeof document !== 'undefined') {
  const root = document.querySelector('.directory-index');
  if (root) mountDirectory(root);
}
