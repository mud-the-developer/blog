import React from 'react';
import { useCurrentFrame } from 'remotion';
import { SummaryFilm } from './SummaryFilm';
import { FONT_MONO, PALETTE, Pointer, phase } from './theme';

export const NIRI_SUITE_DURATION = 540;

const DesktopWindow: React.FC<React.PropsWithChildren<{ title: string }>> = ({ title, children }) => (
  <g>
    <rect x="46" y="89" width="508" height="214" rx="12" fill={PALETTE.card} stroke={PALETTE.border} strokeWidth="2" />
    <text x="64" y="126" fontSize="30" fontWeight="620">{title}</text>
    <path d="M47 141H553 M519 110l12 12m0-12-12 12" fill="none" stroke={PALETTE.border} strokeWidth="2" />
    {children}
  </g>
);

const artworkDefs = (
  <defs>
    <linearGradient id="niri-wallpaper" x1="0" y1="0" x2="1" y2="1">
      <stop stopColor="light-dark(#d6e6df, #153337)" />
      <stop offset="1" stopColor="light-dark(#afc6c4, #2b424a)" />
    </linearGradient>
      <g id="niri-fish" strokeLinejoin="round" strokeLinecap="round">
        <path d="M2 50C34 14 85 4 152 15c32 5 66 21 94 29l35-24-8 30 11 26-38-19c-42 9-71 26-125 24C59 80 19 69 2 50Z" fill="#cedfd2" stroke="#ecf2d8" strokeWidth="2" />
        <g fill="#8faeae" stroke="#ecf2d8" strokeWidth="1.2">
          <path d="m79 15 17-17 6 14 20-17 11 17" /><path d="m152 19 17-11 7 16" />
          <path d="m116 77 19 16 10-16" /><path d="m169 72 16 9 8-16" />
        </g>
        <g fill="none" stroke="#32576a" strokeWidth="1.8">
          <path d="M2 49c23 5 27 4 38 1 M52 27c19 10 15 31-1 43 M61 26c15 12 14 31 0 42 M64 53l34 2-25 13" />
          <path d="M69 44c45-8 92-5 133 5l44 4 M84 21q14 2 19 12m-7-14q15 2 20 13m-8-13q17 4 22 13m-6-12q16 5 20 14m-4-12q14 5 19 14m-5-11q13 5 17 13" />
          <path d="m248 50 22-18m-19 20 22-10m-23 12 24 11 M13 57q18 3 29 8" />
        </g>
        <circle cx="35" cy="42" r="6.5" fill="#244456" stroke="#faf0cd" strokeWidth="2" />
      </g>
  </defs>
);

const desktopWindows = (
  <>
    <DesktopWindow title="Terminal">
      <g fontSize="27" fontFamily={FONT_MONO}>
        <text x="65" y="179" fill={PALETTE.teal}>~/prints</text>
        <text x="65" y="221"><tspan fill={PALETTE.muted}>$ </tspan>ls</text>
        <text x="65" y="262">inlet.svg  shoal.svg</text>
      </g>
    </DesktopWindow>
    <g transform="translate(0 233)">
      <DesktopWindow title="shoal.svg">
        <rect x="61" y="151" width="478" height="137" fill="#244456" />
        <path d="M69 159H531V280H69Z" fill="none" stroke="#92b2b3" opacity=".6" />
        <use href="#niri-fish" transform="translate(82 181) rotate(-5) scale(.66)" />
        <use href="#niri-fish" transform="translate(342 180) rotate(8) scale(.62)" />
        <use href="#niri-fish" transform="translate(233 235) rotate(-6) scale(.46)" />
      </DesktopWindow>
    </g>
  </>
);

export const NiriDesktopSuiteDemo: React.FC = () => {
  const frame = useCurrentFrame();
  const scroll = phase(frame, 82, 113);
  const second = scroll >= 0.5;
  const pointer = phase(frame, 37, 77);
  const wheel = phase(frame, 64, 77) * (1 - phase(frame, 113, 127));
  const menu = phase(frame, 142, 155);
  const submenu = frame >= 246;
  const handoff = frame >= 379;
  const caption =
    frame < 128 ? 'Scroll on the notch to reach the workspace with your target window.' :
    frame < 246 ? 'Open the separate Wofi palette and choose AI · Hermes Agent.' :
    frame < 379 ? 'Choose Explain focused window state to send context.' :
    'The script passes a prompt with the focused window’s details.';

  return (
    <SummaryFilm name="Niri Desktop Suite" topic="Illustrated desktop" caption={caption}>
      {artworkDefs}
      <defs>
        <clipPath id="niri-desks"><rect x="42" y="83" width="516" height="224" /></clipPath>
      </defs>
      <rect x="24" y="16" width="552" height="308" rx="17" fill="url(#niri-wallpaper)" stroke={PALETTE.border} strokeWidth="2" />
      <g clipPath="url(#niri-desks)">
        <g transform={`translate(0 ${-233 * scroll})`}>{desktopWindows}</g>
      </g>

      {/* The notch remains on the desktop; Wofi is a separate surface. */}
      <path d="M148 16H452Q435 16 435 31V48Q435 73 410 73H190Q165 73 165 48V31Q165 16 148 16Z" fill="#171c20" />
      <text x="300" y="54" textAnchor="middle" fill="#f4f4f6" fontSize="30" fontWeight="620">Workspace {second ? 2 : 1}</text>
      {frame >= 37 && frame < 136 && (
        <>
          <g opacity={wheel}>
            <rect x="397" y="91" width="147" height="43" rx="10" fill="#A4BBFF" stroke="#606060" strokeWidth="2" />
            <text x="470.5" y="121" textAnchor="middle" fill="#242424" fontSize="25" fontWeight="630">Scroll ↓</text>
          </g>
          <g opacity={1 - phase(frame, 120, 136)}>
            <Pointer x={515 - 102 * pointer} y={226 - 171 * pointer} />
          </g>
        </>
      )}

      {menu > 0 && !handoff && (
        <g transform={`translate(0 ${8 * (1 - menu)})`} opacity={menu}>
          <rect x="66" y="101" width="468" height="196" rx="15" fill={PALETTE.card} stroke={PALETTE.navy} strokeWidth="2.5" />
          <text x="88" y="148" fontSize="34" fontWeight="680">{submenu ? 'Hermes menu' : 'Wofi palette'}</text>
          <rect x="355" y="115" width="157" height="42" rx="8" fill={PALETTE.cardSoft} stroke={PALETTE.border} />
          <text x="433.5" y="144" textAnchor="middle" fontSize="25" fontFamily={FONT_MONO}>{frame < 192 ? 'Alt+Space' : 'Enter'}</text>
          <rect x="88" y="174" width="424" height="99" rx="10" fill="#A4BBFF" stroke="#606060" strokeWidth="2" />
          <path d="m107 211 10 9-10 9" fill="none" stroke="#242424" strokeWidth="3" strokeLinecap="round" strokeLinejoin="round" />
          <text x="136" y={submenu ? 214 : 232} fill="#242424" fontSize="32" fontWeight="640">
            {submenu ? 'Niri+AI · Explain' : 'AI · Hermes Agent'}
            {submenu && <tspan x="136" dy="36">focused window state</tspan>}
          </text>
        </g>
      )}

      {handoff && (
        <g opacity={phase(frame, 378, 394)}>
          <rect x="66" y="101" width="468" height="196" rx="15" fill={PALETTE.card} stroke={PALETTE.teal} strokeWidth="2.5" />
          <text x="88" y="148" fontSize="34" fontWeight="680">Command handoff</text>
          <path d="M103 190v54m-8-10 8 10 8-10" fill="none" stroke={PALETTE.teal} strokeWidth="3.5" strokeLinecap="round" strokeLinejoin="round" />
          <circle cx="103" cy="187" r="7" fill="#A4BBFF" stroke="#606060" strokeWidth="2" />
          <path d="m103 245 9 9-9 9-9-9Z" fill="#49D9B9" stroke="#606060" strokeWidth="2" />
          <text x="127" y="198" fontSize="29" fontWeight="580">Example title: shoal.svg</text>
          <text x="127" y="265" fontSize="27" fontFamily={FONT_MONO}>hermes chat -q "$prompt"</text>
        </g>
      )}
    </SummaryFilm>
  );
};
