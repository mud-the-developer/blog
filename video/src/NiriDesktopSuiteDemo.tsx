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
  const scroll = phase(frame, 163, 199);
  const second = scroll >= 0.5;
  const pointer = phase(frame, 132, 159);
  const wheel = phase(frame, 151, 161) * (1 - phase(frame, 199, 212));
  const palette = phase(frame, 258, 271) * (1 - phase(frame, 390, 399));
  const hud = phase(frame, 402, 413);
  const caption =
    frame < 126 ? 'A fixed notch shows which Niri workspace you are using.' :
    frame < 258 ? 'Scroll the notch to switch workspaces.' :
    frame < 390 ? 'Alt+Space opens the separately installed Wofi palette.' :
    'Outside the palette, Mod+I identifies the focused window.';

  return (
    <SummaryFilm name="Niri Desktop Suite" topic="Wayland companions" caption={caption}>
      {artworkDefs}
      <defs>
        <clipPath id="niri-desks"><rect x="42" y="83" width="516" height="224" /></clipPath>
      </defs>
      <rect x="24" y="16" width="552" height="308" rx="17" fill="url(#niri-wallpaper)" stroke={PALETTE.border} strokeWidth="2" />
      <g clipPath="url(#niri-desks)">
        <g transform={`translate(0 ${-233 * scroll})`}>{desktopWindows}</g>
      </g>

      {/* The notch stays outside the scrolling workspace viewport. */}
      <path d="M148 16H452Q435 16 435 31V48Q435 73 410 73H190Q165 73 165 48V31Q165 16 148 16Z" fill="#171c20" />
      <text x="300" y="54" textAnchor="middle" fill="#f0f5ed" fontSize="30" fontWeight="620">Workspace {second ? 2 : 1}</text>
      {frame >= 132 && frame < 231 && (
        <>
          <g opacity={wheel}>
            <rect x="397" y="89" width="147" height="43" rx="10" fill={PALETTE.ink} />
            <text x="470.5" y="119" textAnchor="middle" fill={PALETTE.card} fontSize="25" fontWeight="630">Scroll ↓</text>
          </g>
          <g opacity={1 - phase(frame, 212, 230)}>
            <Pointer x={504 - 91 * pointer} y={229 - 171 * pointer} />
          </g>
        </>
      )}

      {palette > 0 && (
        <g transform={`translate(0 ${8 * (1 - palette)})`} opacity={palette}>
          <rect x="102" y="100" width="396" height="184" rx="14" fill={PALETTE.card} stroke={PALETTE.blue} strokeWidth="2.5" />
          <text x="124" y="143" fontSize="32" fontWeight="670">Wofi</text>
          <rect x="322" y="111" width="155" height="42" rx="9" fill={PALETTE.cardSoft} stroke={PALETTE.border} />
          <text x="399.5" y="140" textAnchor="middle" fill={PALETTE.navy} fontSize="25" fontFamily={FONT_MONO}>Alt+Space</text>
          <rect x="124" y="165" width="352" height="46" rx="8" fill={PALETTE.cardSoft} stroke={PALETTE.border} />
          <path d="M155 194l8 8m-5-17a10 10 0 1 1-20 0 10 10 0 0 1 20 0Z" fill="none" stroke={PALETTE.muted} strokeWidth="2" strokeLinecap="round" />
          <text x="176" y="197" fontSize="27" fill={PALETTE.muted}>Search commands</text>
          <text x="124" y="251" fontSize="27" fontWeight="550">Niri · Wayland · App</text>
        </g>
      )}
      {hud > 0 && (
        <g transform={`translate(0 ${8 * (1 - hud)})`} opacity={hud}>
          <rect x="135" y="153" width="330" height="117" rx="14" fill={PALETTE.card} stroke={PALETTE.teal} strokeWidth="2.5" />
          <text x="156" y="195" fontSize="32" fontWeight="670">Focused window</text>
          <text x="156" y="242" fontSize="32" fontFamily={FONT_MONO}>shoal.svg</text>
          <rect x="337" y="211" width="107" height="42" rx="9" fill={PALETTE.cardSoft} stroke={PALETTE.border} />
          <text x="390.5" y="240" textAnchor="middle" fill={PALETTE.muted} fontSize="25" fontFamily={FONT_MONO}>Mod+I</text>
        </g>
      )}
    </SummaryFilm>
  );
};
