import React from 'react';
import { Img, staticFile, useCurrentFrame, useVideoConfig } from 'remotion';
import { SummaryFilm } from './SummaryFilm';
import { PALETTE, phase } from './theme';

export const MUDPLOT_DURATION = 480;
const editions = [
  { name: 'Plain gray', plate: 'plain' },
  { name: 'Hatch + dot', plate: 'hatched' },
] as const;

// Sample either the whole original PDF plate or the same two bar rows in both plates.
function Plate({ x, y, w, src, crop }: { x: number; y: number; w: number; src: string; crop: boolean }) {
  const [left, top, width, height] = crop ? [730, 425, 1190, 277] : [0, 0, 1920, 1260];
  const scale = w / width;
  return <foreignObject x={x} y={y} width={w} height={height * scale}>
    <div style={{ position: 'relative', width: '100%', height: '100%', overflow: 'hidden' }}>
      <Img src={src} style={{ position: 'absolute', width: 1920 * scale, height: 1260 * scale,
        maxWidth: 'none', left: -left * scale, top: -top * scale }} />
    </div>
  </foreignObject>;
}

export const MudplotDemo: React.FC = () => {
  const frame = useCurrentFrame();
  const { width, height, props } = useVideoConfig();
  const dark = props.theme === 'dark';
  const compact = width === height;
  const caption = frame < 120 ? 'One mudplot spec. The same data and axis on both prints.'
    : frame < 228 ? 'A single gray fill cannot tell the two series apart.'
    : frame < 350 ? 'Enable hatching: stripes for conventional, dots for predictive.'
    : 'Same bar lengths: 7.03 and 16.45 Mbps. Different fills.';
  const inspect = phase(frame, 106, 125) - phase(frame, 345, 364);
  const emphasis = phase(frame, 214, 236);
  return <SummaryFilm name="mudplot" topic={dark ? 'FigureSpec / dark reading proof' : 'FigureSpec / paper proof'} caption={caption} printSpread>
    {compact && <text x="9" y="30" fontSize="29" fontWeight="620">Irregular reports · Downlink (Mbps)</text>}
    {editions.map(({ name, plate }, i) => {
      const x = compact ? 143 : 38 + i * 609;
      const y = compact ? 54 + i * 141 : 35;
      const w = compact ? 448 : 483;
      const labelX = compact ? 7 : x;
      const labelY = compact ? y + 42 : 26;
      return <g key={name}>
        <path d={compact ? `M${labelX} ${y+90}h112` : `M${labelX} 32h${w}`}
          stroke={PALETTE.teal} strokeWidth="3" opacity={inspect * (i ? emphasis : 1-emphasis)} />
        <text x={labelX} y={labelY} fontWeight="610" fontSize={compact ? 30 : 29}>
          {compact ? <>
            <tspan x={labelX}>{i ? 'Hatch' : 'Plain'}</tspan>
            <tspan x={labelX} dy="36">{i ? '+ dot' : 'gray'}</tspan>
          </> : `${name} · encoding ${i ? 'on' : 'off'}`}
        </text>
        <Plate x={x} y={y} w={w} src={staticFile(`mudplot-print/${plate}${dark ? '-dark' : ''}.png`)} crop={compact} />
      </g>;
    })}
  </SummaryFilm>;
};
