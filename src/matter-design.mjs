function mountTintComparison(root) {
  const controls = root.querySelector('[data-tint-controls]');
  const input = controls.querySelector('input');
  const output = controls.querySelector('output');
  function update() {
    const percent = Math.round(input.valueAsNumber * 100);
    root.style.setProperty('--tint-strength', input.value);
    output.value = `${percent}%`;
    input.setAttribute('aria-valuetext', `${percent}% tint`);
  }
  input.addEventListener('input', update);
  window.addEventListener('pageshow', () => requestAnimationFrame(update));
  update();
  controls.hidden = false;
}

if (typeof document !== 'undefined') {
  const root = document.querySelector('[data-project-action="matter-design"]');
  if (root) mountTintComparison(root);
}
