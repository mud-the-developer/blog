import React from 'react';
import { useCurrentFrame } from 'remotion';
import { SummaryFilm } from './SummaryFilm';
import { FONT_MONO, PALETTE, phase } from './theme';

export const CFP_DURATION = 510;

// The two official ICC fixtures show the extension as a date, not a verified time.
export const CfpPipelineDemo: React.FC = () => {
  const f = useCurrentFrame();
  const notice = f >= 137;
  const moved = f >= 299;
  const slide = phase(f, 270, 319);
  const eventX = 37 + 274 * slide;
  const caption = f < 133 ? 'CFP Radar checks official calls for paper submission deadlines.'
    : f < 271 ? 'ICC extended its paper deadline from October 16 to October 30.'
    : f < 380 ? 'The verified date updates the existing event in the subscribed calendar.'
    : 'The dashboard and calendar agree. No second event was added.';
  return <SummaryFilm name="CFP Radar" topic="Conference deadlines" caption={caption}>
    <rect x="9" y="6" width="582" height="141" rx="9" fill={PALETTE.card} stroke={PALETTE.border} strokeWidth="2" />
    <text x="29" y="43" fontSize="27" fill={PALETTE.muted}>Official call · ICC 2027</text>
    <text x="29" y="93" fontSize="36" fontWeight="660">Paper submission</text>
    <text x="29" y="129" fontSize="26" fill={notice ? PALETTE.teal : PALETTE.ink}>
      {notice ? 'Firm deadline: 30 October 2026' : 'Deadline: 16 October 2026'}
    </text>
    <text x="15" y="194" fontFamily={FONT_MONO} fontSize="27">radar.ics</text>
    <text x="585" y="193" textAnchor="end" fill={PALETTE.muted} fontSize="25">Subscribed calendar</text>
    <path d="M15 209H585M300 209v116" stroke={PALETTE.border} strokeWidth="2" />
    <text x="37" y="246" fontSize="27" fill={PALETTE.muted}>Fri · Oct 16</text>
    <text x="311" y="246" fontSize="27" fill={PALETTE.muted}>Fri · Oct 30</text>
    <g transform={`translate(${eventX} 260)`}>
      <rect width="241" height="57" rx="7" fill={PALETTE.teal} />
      <text x="120" y="39" textAnchor="middle" fontSize="31" fontWeight="660" fill={PALETTE.onAccent}>ICC papers</text>
    </g>
    {moved && <text x="37" y="300" fontSize="25" fill={PALETTE.muted}>Extended</text>}
  </SummaryFilm>;
};
