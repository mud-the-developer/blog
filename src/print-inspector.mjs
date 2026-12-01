const inspector = document.querySelector('[data-print-inspector]');

if (inspector) {
  const sheet = inspector.querySelector('[data-print-sheet]');
  const views = inspector.querySelector('[data-print-views]');
  const controls = inspector.querySelector('[data-print-controls]');
  const range = inspector.querySelector('input[type="range"]');
  const value = inspector.querySelector('[data-print-value]');
  const note = inspector.querySelector('#print-crop-note');

  const renderSplit = () => {
    const plain = range.valueAsNumber;
    inspector.style.setProperty('--split', `${plain}%`);
    inspector.toggleAttribute('data-endpoint', plain === 0 || plain === 100);
    value.textContent = plain === 0 ? 'All patterned' : plain === 100 ? 'All plain' : `${plain}% plain`;
    const description = `${plain}% plain grayscale on the left; stripes and dots on the right`;
    range.setAttribute('aria-valuetext', plain === 0 ? 'All stripes and dots' : plain === 100 ? 'All plain grayscale' : description);
  };

  const renderView = () => {
    const view = views.querySelector(':checked').value;
    inspector.dataset.view = view;
    note.hidden = view !== 'detail';
  };
  range.addEventListener('input', renderSplit);
  views.addEventListener('change', renderView);

  const splitAt = (clientX) => {
    const { left, width } = sheet.getBoundingClientRect();
    range.valueAsNumber = Math.round(1000 * Math.max(0, Math.min(1, (clientX - left) / width))) / 10;
    renderSplit();
  };

  let gesture;
  sheet.addEventListener('pointerdown', (event) => {
    if (!event.isPrimary || event.button !== 0) return;
    const mouse = event.pointerType === 'mouse';
    gesture = { id: event.pointerId, x: event.clientX, y: event.clientY, direction: mouse ? 'horizontal' : null };
    sheet.setPointerCapture(event.pointerId);
    if (mouse) {
      range.focus({ preventScroll: true });
      splitAt(event.clientX);
    }
  });
  sheet.addEventListener('pointermove', (event) => {
    if (gesture?.id !== event.pointerId) return;
    const dx = Math.abs(event.clientX - gesture.x);
    const dy = Math.abs(event.clientY - gesture.y);
    if (!gesture.direction && Math.max(dx, dy) >= 6) gesture.direction = dx > dy ? 'horizontal' : 'vertical';
    if (gesture.direction === 'horizontal') splitAt(event.clientX);
  });
  sheet.addEventListener('pointerup', (event) => {
    if (gesture?.id !== event.pointerId) return;
    if (gesture.direction !== 'vertical') splitAt(event.clientX);
    gesture = undefined;
  });
  sheet.addEventListener('lostpointercapture', (event) => {
    if (gesture?.id === event.pointerId) gesture = undefined;
  });

  renderView();
  renderSplit();
  inspector.setAttribute('data-ready', '');
  views.hidden = controls.hidden = false;
}
