import React from 'react';
import { Img, staticFile, useCurrentFrame, useVideoConfig } from 'remotion';
import { SummaryFilm } from './SummaryFilm';
import { PALETTE, phase } from './theme';

export const MUDPLOT_DURATION = 480;
const editions = [
  { name: 'Plain gray', src: staticFile('mudplot-print/plain.png') },
  { name: 'Hatch + dot', src: staticFile('mudplot-print/hatched.png') },
] as const;

// Sample either the whole original PDF plate or the same two bar rows in both plates.
function Plate({ x, y, w, src, crop }: { x: number; y: number; w: number; src: string; crop: boolean }) {
  const [left, top, width, height] = crop ? [730, 425, 1190, 277] : [0, 0, 1920, 1260];
  const scale = w / width;
  return <foreignObject x={x} y={y} width={w} height={height * scale}>
    <div style={{ position: 'relative', width: '100%', height: '100%', overflow: 'hidden', background: 'white' }}>
      <Img src={src} style={{ position: 'absolute', width: 1920 * scale, height: 1260 * scale,
        maxWidth: 'none', left: -left * scale, top: -top * scale }} />
    </div>
  </foreignObject>;
}

export const MudplotDemo: React.FC = () => {
  const frame = useCurrentFrame();
  const { width, height } = useVideoConfig();
  const compact = width === height;
  const caption = frame < 120 ? 'mudplot exports the same measurements as two print-ready PDFs.'
    : frame < 228 ? 'On plain paper, the two series share one gray fill.'
    : frame < 350 ? 'Stripes mark conventional beamforming; dots mark predictive.'
    : 'The bar ends agree: 7.03 and 16.45 Mbps on both prints.';
  const inspect = phase(frame, 106, 125) - phase(frame, 345, 364);
  const emphasis = phase(frame, 214, 236);
  return <SummaryFilm name="mudplot" topic="Python / publication figures" caption={caption} printSpread>
    {compact && <text x="9" y="30" fontSize="29" fontWeight="620">Irregular reports · Downlink (Mbps)</text>}
    {editions.map(({ name, src }, i) => {
      const x = compact ? 143 : 38 + i * 609;
      const y = compact ? 54 + i * 141 : 35;
      const w = compact ? 448 : 483;
      const labelX = compact ? 7 : x;
      const labelY = compact ? y + 42 : 26;
      return <g key={name}>
        <path d={compact ? `M${labelX} ${y+90}h112` : `M${labelX+175} 17h305`}
          stroke={PALETTE.teal} strokeWidth="3" opacity={inspect * (i ? emphasis : 1-emphasis)} />
        <text x={labelX} y={labelY} fontWeight="610" fontSize={compact ? 30 : 29}>
          {compact ? <>
            <tspan x={labelX}>{i ? 'Hatch' : 'Plain'}</tspan>
            <tspan x={labelX} dy="36">{i ? '+ dot' : 'gray'}</tspan>
          </> : name}
        </text>
        <Plate x={x} y={y} w={w} src={src} crop={compact} />
      </g>;
    })}
  </SummaryFilm>;
};
