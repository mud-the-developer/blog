import { readStoredTheme, THEME_STORAGE_KEY } from './site-chrome-effects.mjs';

const DURATION = 9;
const film = document.querySelector('#film');
const appearance = document.querySelector('#appearance');
const play = document.querySelector('#play');
const seek = document.querySelector('#seek');
const clock = document.querySelector('#clock');
const moments = document.querySelectorAll('.moments [data-at]');
const fileLink = document.querySelector('#file-link');
const errorMessage = document.querySelector('.viewer .error');
const dark = window.matchMedia('(prefers-color-scheme: dark)');
const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');

function getSafeStorage() {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

const storage = getSafeStorage();
let storedTheme = readStoredTheme(storage);
let overrideTheme = storedTheme;
let selectedUrl;
let download;
let installed;
let playAttempt;
let activated = false;
// Keep the latest intent until the selected edition has metadata. Once it is
// installed, the video owns the clock, apart from a seek it hasn't finished.
let pending = { time: 0, playing: false };
let seekTarget;
let activeMoment;
let lastSecond;

function position() {
  return pending?.time ?? seekTarget ?? film.currentTime;
}

function isPlaying() {
  return pending?.playing ?? (!film.paused && (!film.ended || seekTarget !== undefined));
}

function atEnd(time) {
  return time >= DURATION || (!pending && seekTarget === undefined && film.ended);
}

function render() {
  const time = position();
  const second = Math.floor(time);
  seek.valueAsNumber = time;
  if (second !== lastSecond) {
    const stamp = `0:${String(second).padStart(2, '0')}`;
    seek.setAttribute('aria-valuetext', `${stamp} of 0:09`);
    clock.value = `${stamp} / 0:09`;
    lastSecond = second;
  }

  let label = 'Play film';
  if (!errorMessage.hidden) label = 'Retry film';
  else if (isPlaying()) label = 'Pause film';
  else if (atEnd(time)) label = 'Replay film';
  if (play.textContent !== label) play.textContent = label;

  const moment = activated ? moments[time < 2 ? 0 : time < 5.5 ? 1 : 2] : undefined;
  if (moment !== activeMoment) {
    activeMoment?.removeAttribute('aria-current');
    moment?.setAttribute('aria-current', 'true');
    activeMoment = moment;
  }
}

function resetMedia() {
  download?.abort();
  download = undefined;
  playAttempt = undefined;
  seekTarget = undefined;
  if (!installed) return;

  const { blobUrl } = installed;
  installed = undefined;
  film.pause();
  film.removeAttribute('src');
  film.load();
  URL.revokeObjectURL(blobUrl);
}

function clearFailure() {
  if (errorMessage.hidden) return;
  if (document.activeElement === fileLink) play.focus({ preventScroll: true });
  errorMessage.hidden = true;
}

function fail(playing = isPlaying()) {
  pending = { time: position(), playing };
  resetMedia();
  errorMessage.hidden = false;
  render();
}

async function downloadFilm(remoteUrl) {
  const controller = new AbortController();
  download = controller;
  let blobUrl;
  try {
    // Production does not honor byte ranges. Download once and seek locally.
    const response = await fetch(remoteUrl, { signal: controller.signal });
    if (download !== controller) return;
    if (!response.ok) throw new Error(`Film request failed: ${response.status}`);
    const blob = await response.blob();
    if (download !== controller) return;
    blobUrl = URL.createObjectURL(blob);
  } catch {
    if (download === controller) fail();
    return;
  }

  download = undefined;
  installed = { remoteUrl, blobUrl };
  film.preload = 'auto';
  film.src = blobUrl;
}

function applyIntent() {
  if (!pending || !installed || installed.remoteUrl !== selectedUrl ||
      film.currentSrc !== installed.blobUrl || film.readyState < film.HAVE_METADATA) return;

  const time = Math.min(pending.time, film.duration);
  const playing = pending.playing && time < film.duration;
  pending = undefined;
  if (!playing) {
    playAttempt = undefined;
    film.pause();
  }
  if (time !== (seekTarget ?? film.currentTime)) {
    film.currentTime = time;
    seekTarget = film.seeking ? time : undefined;
  }
  if (playing && film.paused) {
    const attempt = film.play();
    playAttempt = attempt;
    attempt.catch((error) => {
      if (playAttempt === attempt && error.name !== 'AbortError') fail(true);
    });
  }
}

function loadOrApply() {
  if (installed) applyIntent();
  else if (!download) void downloadFilm(selectedUrl);
}

function request(time, playing) {
  activated = true;
  pending = { time, playing };
  clearFailure();
  loadOrApply();
  render();
}

function syncSelection() {
  const choice = overrideTheme ?? 'system';
  if (appearance.value !== choice) appearance.value = choice;
  const root = document.documentElement;
  if (overrideTheme) root.dataset.theme = overrideTheme;
  else root.removeAttribute('data-theme');
  const theme = overrideTheme ?? (dark.matches ? 'dark' : 'light');
  const suffix = reducedMotion.matches ? '-cuts' : '';
  const url = new URL(`proof-${theme}${suffix}.mp4`, document.baseURI).href;
  if (url === selectedUrl) return;

  selectedUrl = url;
  fileLink.href = url;
  if (!activated) return;
  pending ??= { time: position(), playing: isPlaying() };
  resetMedia();
  clearFailure();
  loadOrApply();
  render();
}

function syncStoredTheme() {
  const theme = readStoredTheme(storage);
  if (theme !== storedTheme) {
    storedTheme = theme;
    overrideTheme = theme;
  }
  syncSelection();
}

appearance.addEventListener('change', () => {
  overrideTheme = appearance.value === 'system' ? null : appearance.value;
  if (storage) {
    try {
      if (overrideTheme === null) storage.removeItem(THEME_STORAGE_KEY);
      else storage.setItem(THEME_STORAGE_KEY, overrideTheme);
      storedTheme = overrideTheme;
    } catch {
      // The selection still applies to this page if it cannot be saved.
    }
  }
  syncSelection();
});
for (const media of [dark, reducedMotion]) media.addEventListener('change', syncSelection);
window.addEventListener('pageshow', syncStoredTheme);
window.addEventListener('storage', (event) => {
  if (event.key === null || event.key === THEME_STORAGE_KEY) syncStoredTheme();
});

play.addEventListener('click', () => {
  const time = position();
  if (!errorMessage.hidden) request(time, isPlaying());
  else if (isPlaying()) request(time, false);
  else request(atEnd(time) ? 0 : time, true);
});
seek.addEventListener('input', () => request(seek.valueAsNumber, isPlaying()));
for (const button of moments) {
  button.addEventListener('click', () => request(Number(button.dataset.at), false));
}

film.addEventListener('loadedmetadata', () => {
  applyIntent();
  render();
});
film.addEventListener('error', () => {
  if (installed && film.error) fail();
});
film.addEventListener('seeked', () => {
  if (!film.seeking) seekTarget = undefined;
  render();
});
for (const event of ['timeupdate', 'play', 'pause', 'ended']) film.addEventListener(event, render);

const nativeFocus = document.activeElement === film;
// Native sources are only for the no-script player. Remove them before reset
// so the element cannot try a remote file when an enhanced edition is cleared.
for (const source of film.querySelectorAll('source')) source.remove();
film.load();
film.controls = false;
film.tabIndex = -1;
syncSelection();
render();
play.closest('.tools').hidden = false;
appearance.closest('label').hidden = false;
if (nativeFocus) play.focus({ preventScroll: true });
