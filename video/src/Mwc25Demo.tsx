import React from 'react';
import { useCurrentFrame } from 'remotion';
import { SummaryFilm } from './SummaryFilm';
import { FONT_MONO, PALETTE, phase } from './theme';

export const MWC25_DURATION = 540;

function beam(x: number, aim: number, opacity: number, color: string) {
  // Each wedge shares the radio's origin; the colored area is illustrative, not a power scale.
  return <g opacity={opacity}>
    <path d={`M${x} 199 L${aim - 40} 72 Q${aim} 49 ${aim + 40} 72 Z`}
      fill={color} fillOpacity=".15" stroke={color} strokeWidth="2" />
    <path d={`M${x} 199L${aim} 66`} stroke={color} strokeWidth="3" strokeDasharray="7 5" />
  </g>;
}

export const Mwc25DrlDemo: React.FC = () => {
  const f = useCurrentFrame();
  const x = 204 + 196 * phase(f, 35, 296);
  const change = phase(f, 164, 226);
  const off = phase(f, 277, 327);
  const power = f >= 366;
  const caption = f < 130 ? 'As a phone moves between cells, two radio beams can overlap.'
    : f < 254 ? 'A learned controller uses mobility reports to pick the serving cell.'
    : f < 366 ? 'It then adjusts the beam angles and drops the redundant beam.'
    : 'Average power in the VIAVI test: 37.7 kW with AI off, 21.3 kW with AI on.';
  return <SummaryFilm name="MWC 2025" topic="5G / reinforcement learning" caption={caption}>
    <text x="14" y="26" fontSize="24" fill={PALETTE.muted}>Handover schematic</text>
    <path d="M17 74H582" stroke={PALETTE.grid} strokeWidth="22" />
    <path d="M19 74H581" stroke={PALETTE.muted} strokeWidth="1.5" strokeDasharray="11 12" />
    {beam(88, Math.min(x, 335), 1 - off, PALETTE.orange)}
    {beam(509, 263 + (x - 263) * change, .73 + .27 * change, PALETTE.blue)}
    <g transform={`translate(${x} 68)`}>
      <rect x="-12" y="-26" width="24" height="48" rx="5" fill={PALETTE.card} stroke={PALETTE.ink} strokeWidth="3.5" />
      <path d="M-4 -20h8M-3 17h6" stroke={PALETTE.ink} strokeWidth="2" />
    </g>
    {[{ x: 88, label: 'Cell A' }, { x: 509, label: 'Cell B' }].map(site =>
      <g key={site.label} transform={`translate(${site.x} 199)`}>
        <circle r="6" fill={PALETTE.ink} />
        <path d="M0 5l-12 34L0 32l12 7ZM-9 -10q-12 10 0 20M9 -10q12 10 0 20"
          fill="none" stroke={PALETTE.ink} strokeWidth="3" strokeLinejoin="round" />
        <text x={site.x < 100 ? 25 : -25} y="32" textAnchor={site.x < 100 ? 'start' : 'end'}
          fontSize="30" fontWeight="630">{site.label}</text>
      </g>)}
    <g opacity={off}><text x="43" y="171" fill={PALETTE.muted} fontSize="25">Beam off</text></g>
    <path d="M12 253H588" stroke={PALETTE.border} strokeWidth="2" />
    {power ? <>
      <text x="15" y="284" fill={PALETTE.muted} fontSize="24">VIAVI AVE · Average power</text>
      <text x="15" y="327" fontSize="33" fontWeight="640">AI off: 37.7 kW</text>
      <text x="584" y="327" textAnchor="end" fontSize="33" fontWeight="640" fill={PALETTE.blue}>AI on: 21.3 kW</text>
    </> : <>
      <text x="15" y="285" fill={PALETTE.muted} fontSize="24" fontFamily={FONT_MONO}>Serving cell</text>
      <text x="15" y="329" fontSize="38" fontWeight="650">{change < .5 ? 'Cell A' : 'Cell B'}</text>
    </>}
  </SummaryFilm>;
};
