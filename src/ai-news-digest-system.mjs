function markdownLink(link) {
  const title = link.textContent.trim().replaceAll('\\', '\\\\').replaceAll('[', '\\[').replaceAll(']', '\\]');
  return `[${title}](<${link.href}>)`;
}

function mountSourcePacket(root) {
  const snapshot = root.querySelector('[data-news-snapshot]');
  const capture = root.querySelector('time').dateTime;
  const picks = Array.from(root.querySelectorAll('[data-news-source]'), (card) => ({
    label: card.querySelector('[data-news-pick]'),
    input: card.querySelector('input'),
    link: card.querySelector('a'),
  }));
  const status = root.querySelector('[data-news-selection]');
  const download = root.querySelector('[data-news-export]');
  const selected = () => picks.filter(({ input }) => input.checked);

  function updateSelection() {
    const count = selected().length;
    status.textContent = `${count} of ${picks.length} sources selected`;
    download.disabled = count === 0;
  }

  download.addEventListener('click', () => {
    const sources = selected();
    if (!sources.length) return;
    const packet = [
      '# Video research source packet',
      '',
      `Selected from the ${markdownLink(snapshot)} (captured ${capture}).`,
      'This is a curated reading list, not an AI-written issue.',
      '',
      '## Selected sources',
      '',
      ...sources.map(({ link }) => `- ${markdownLink(link)}`),
      '',
    ].join('\n');
    const url = URL.createObjectURL(new Blob([packet], { type: 'text/markdown;charset=utf-8' }));
    const anchor = document.createElement('a');
    anchor.href = url;
    anchor.download = `video-research-sources-${capture.slice(0, 10)}.md`;
    document.body.append(anchor);
    anchor.click();
    anchor.remove();
    setTimeout(() => URL.revokeObjectURL(url), 500);
  });

  for (const { label, input } of picks) {
    input.addEventListener('change', updateSelection);
    label.hidden = false;
  }
  // History traversal may restore checkbox values after pageshow without a change event.
  window.addEventListener('pageshow', () => requestAnimationFrame(updateSelection));
  updateSelection();
  root.querySelector('[data-news-export-controls]').hidden = false;
}

if (typeof document !== 'undefined') {
  const root = document.querySelector('[data-project-action="ai-news-digest-system"]');
  if (root) mountSourcePacket(root);
}
