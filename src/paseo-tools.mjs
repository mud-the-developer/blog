function usage(inputs, windowKey) {
  let sum = 0;
  let count = 0;
  for (const input of inputs) {
    const value = input.dataset[windowKey];
    if (!input.checked || value === undefined) continue;
    sum += Number(value);
    count++;
  }
  if (!count) return 'no reports';
  return `${sum / count}% used ${count === 1 ? 'by 1 login' : `across ${count} logins`}`;
}

function mountUsage(root) {
  const controls = root.querySelector('[data-usage-controls]');
  const inputs = controls.querySelectorAll('input');
  const week = root.querySelector('[data-usage-week]');
  const short = root.querySelector('[data-usage-short]');
  function update() {
    week.textContent = usage(inputs, 'week');
    short.textContent = usage(inputs, 'short');
  }
  controls.addEventListener('change', update);
  window.addEventListener('pageshow', () => requestAnimationFrame(update));
  update();
  controls.hidden = false;
}

if (typeof document !== 'undefined') {
  const root = document.querySelector('[data-project-action="paseo-tools"]');
  if (root) mountUsage(root);
}
