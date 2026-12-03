function escapeTaskText(text) {
  // The sample edits a plain-text task, not Markdown syntax. In particular, do
  // not let an inserted fence turn the following (unchanged) blocks into code.
  return text.replace(/[\\`*_[\]<>#~]/g, '\\$&').replaceAll('&', '&amp;')
    .replace(/^(\s*)([+=-]|\d{1,9}[.)])(?=\s|$)/, (_, space, marker) =>
      `${space}${marker.slice(0, -1)}\\${marker.at(-1)}`);
}

function mount(root) {
  const reading = root.querySelector('[data-rusty-reading]');
  const open = root.querySelector('[data-rusty-open]');
  const editor = root.querySelector('[data-rusty-editor]');
  const edit = root.querySelector('[data-rusty-edit]');
  const input = root.querySelector('[data-rusty-block]');
  const save = root.querySelector('[data-rusty-save]');
  const status = root.querySelector('[data-rusty-status]');
  const source = root.querySelector('[data-rusty-source]');
  const original = source.textContent;
  const task = /^- \[ \] ([^\r\n]+)$/m.exec(original);
  if (!task) return;

  const originalBody = task[1];
  const offset = task.index + '- [ ] '.length;
  const before = original.slice(0, offset);
  const after = original.slice(offset + originalBody.length);
  let body = originalBody;
  let atOpen = originalBody;
  let exported;
  let composing = false;

  function showStatus(message) {
    if (status.textContent !== message) status.textContent = message;
  }

  function update(reportProblem = false) {
    const next = input.value;
    if (!next || next !== next.trim()) {
      save.disabled = true;
      if (reportProblem) input.setAttribute('aria-invalid', 'true');
      else input.removeAttribute('aria-invalid');
      showStatus(reportProblem ? 'Enter task text without leading or trailing whitespace.' : 'Finish the task before saving.');
      return false;
    }
    input.removeAttribute('aria-invalid');
    body = next;
    const changed = body !== originalBody;
    source.textContent = changed ? before + escapeTaskText(body) + after : original;
    edit.textContent = body;
    edit.setAttribute('aria-label', `Edit task: ${body}`);
    const dirty = body !== (exported ?? originalBody);
    save.disabled = !dirty || composing;
    showStatus(dirty ? 'Unsaved changes.' : exported === undefined ? 'No edits yet.' : 'Download requested.');
    return true;
  }

  function close(restoreFocus) {
    editor.hidden = true;
    open.hidden = false;
    if (restoreFocus) edit.focus();
  }

  edit.addEventListener('click', () => {
    atOpen = body;
    input.value = body;
    open.hidden = true;
    editor.hidden = false;
    input.focus();
    input.select();
  });

  input.addEventListener('input', () => update());
  input.addEventListener('compositionstart', () => { composing = true; save.disabled = true; });
  input.addEventListener('compositionend', () => { composing = false; update(); });
  input.addEventListener('keydown', (event) => {
    if (composing || event.isComposing || (event.key !== 'Enter' && event.key !== 'Escape')) return;
    event.preventDefault();
    if (event.key === 'Escape') input.value = atOpen;
    if (update(true)) close(true);
  });

  save.addEventListener('click', () => {
    const url = URL.createObjectURL(new Blob([source.textContent], { type: 'text/markdown;charset=utf-8' }));
    const link = document.createElement('a');
    link.href = url;
    link.download = 'field-notes.md';
    root.append(link);
    link.click();
    link.remove();
    window.setTimeout(() => URL.revokeObjectURL(url), 30_000);
    exported = body;
    close(true);
    update();
  });

  input.value = originalBody;
  update();
  reading.hidden = true;
  open.hidden = false;
  root.querySelector('[data-rusty-actions]').hidden = false;
}

for (const root of document.querySelectorAll('[data-project-action="rusty-note"]')) mount(root);
