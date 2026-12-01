import React from 'react';
import { AbsoluteFill, Img, interpolate, staticFile, useCurrentFrame, useVideoConfig } from 'remotion';
import { DemoStage, PALETTE, phase } from './theme';

export const MUDPLOT_DURATION = 192;

const plain = staticFile('mudplot-print/plain.png');
const hatched = staticFile('mudplot-print/hatched.png');
const plate: React.CSSProperties = { position: 'absolute', inset: 0, width: '100%', height: '100%', display: 'block' };
// In the 1920 × 1260 PDF raster this point is in the white gutter between the
// first two bars. A 244 px diameter field around it contains ink but no type.
const focusX = 914 / 1920;
const focusY = 562 / 1260;

// Both the print and the loupe sample this same registered pair, at different
// optical scales. Never regenerate a hatch or a bar in screen coordinates.
function Print() {
  return <>
    <Img src={plain} style={plate} />
    <Img src={hatched} style={{ ...plate, clipPath: `inset(0 0 0 ${focusX * 100}%)` }} />
  </>;
}

export const MudplotDemo: React.FC = () => {
  const frame = useCurrentFrame();
  const { width, height, props } = useVideoConfig();
  const compact = width === height;
  const pullback = phase(frame, 23, 79) - phase(frame, 151, 191);
  const mix = (a: number, b: number) => interpolate(pullback, [0, 1], [a, b]);
  const paperWidth = compact ? 608 : 890;
  const paperHeight = paperWidth * 21 / 32;
  const paperTop = compact ? 92 : 70;
  const radius = compact ? 198 : 240;
  // The sheet comes up behind the retracting loupe. Its corners start inside
  // the barrel; no fragments of labels flank the opening. At contact the two
  // copies of the ink land at exactly the same scale and position.
  const cx = (width - paperWidth) / 2 + focusX * paperWidth;
  const cy = mix(compact ? 285 : 368, paperTop + focusY * paperHeight);
  const sheet = mix(radius * 1.32, paperWidth);
  const sheetHeight = sheet * 21 / 32;
  const field = radius * Math.pow(122 * paperWidth / (1920 * radius), pullback);
  const w = field * 1920 / 122;
  const h = w * 21 / 32;
  const bezel = mix(compact ? 10 : 13, 1.5);
  const rimOpacity = Math.min(1, (1 - pullback) * 5);
  // The key follows the exposed top edge, never the glass or the print face.
  const captionY = mix((compact ? 285 : 368) - radius - (compact ? 29 : 32), paperTop - 20);

  return (
    <AbsoluteFill>
      <DemoStage>
        <defs>
          <linearGradient id="bench" x1="0" y1="0" x2="1" y2="1" gradientUnits="objectBoundingBox">
            <stop stopColor={PALETTE.card} stopOpacity=".48" />
            <stop offset=".56" stopColor={PALETTE.bg} stopOpacity="0" />
            <stop offset="1" stopColor={PALETTE.ink} stopOpacity=".06" />
          </linearGradient>
        </defs>
        <rect width={width} height={height} fill="url(#bench)" />
      </DemoStage>
      <div style={{ position: 'absolute', left: cx - focusX * sheet, top: cy - focusY * sheetHeight, width: sheet, height: sheetHeight,
        background: '#fff', boxShadow: '0 1px 0 #aba9a5, 0 3px 0 #e6e4df, 0 4px 0 #a9a7a1, 1px 8px 12px #15131122, 3px 15px 28px #15131112' }}>
        <Print />
      </div>
      <div style={{ position: 'absolute', left: cx - field - bezel, top: cy - field - bezel,
        width: (field + bezel) * 2, height: (field + bezel) * 2, borderRadius: '50%', opacity: rimOpacity,
        boxShadow: `2px ${bezel * .8}px ${bezel * 1.3}px #15130f40, 0 ${bezel * .22}px ${bezel * .35}px #15130f30` }} />
      <AbsoluteFill style={{ clipPath: `circle(${field}px at ${cx}px ${cy}px)` }}>
        <div style={{ position: 'absolute', left: cx - focusX * w, top: cy - focusY * h, width: w, height: h }}>
          <Print />
        </div>
      </AbsoluteFill>
      {/* Only the rim catches the light. Nothing overlays, refracts or
          reconstructs the printed marks inside the opening. */}
      <svg width={width} height={height} style={{ position: 'absolute', inset: 0 }}>
        <defs>
          <linearGradient id="barrel" x1="0" x2=".8" y1="0" y2="1">
            <stop stopColor="#777773" /><stop offset=".16" stopColor="#deddd8" />
            <stop offset=".32" stopColor="#999994" /><stop offset=".54" stopColor="#4e4e4b" />
            <stop offset=".74" stopColor="#a7a7a1" /><stop offset=".9" stopColor="#777773" /><stop offset="1" stopColor="#4b4b48" />
          </linearGradient>
        </defs>
        <g fill="none" transform={`translate(${cx} ${cy})`} opacity={rimOpacity}>
          <circle r={field + bezel / 2 + 1} cy={bezel * .25} stroke="#171715" strokeOpacity=".28" strokeWidth={bezel + 2} />
          <circle r={field + bezel / 2} stroke="url(#barrel)" strokeWidth={bezel} />
          <circle r={field + bezel * .82} stroke="#fcfcf7" strokeOpacity=".65" strokeWidth="1.2" />
          <circle r={field + bezel * .45} stroke="#292926" strokeOpacity=".48" strokeWidth="1" />
          <circle r={field + 1.1} stroke="#373734" strokeWidth="2.2" />
          {[-1, 1].map(side => <path key={side} d={`M0 ${side * (field + 2)}v${side * (bezel - 3)}`} stroke="#fcfcf7" strokeWidth="2" />)}
        </g>
      </svg>
      <svg width={width} height={height} style={{ position: 'absolute', inset: 0, colorScheme: props.theme === 'dark' ? 'dark' : 'light' }}>
        <g transform={`translate(${cx} ${captionY})`} fill={PALETTE.ink} fontFamily="Inter, system-ui, sans-serif" fontSize={compact ? 36 : 30} fontWeight="520">
          <text x="-18" textAnchor="end">Plain gray</text>
          <text x="18">Hatch + dot</text>
          <path d="M0 -12v25m-5 -3h10" fill="none" stroke={PALETTE.muted} strokeWidth="1.5" />
        </g>
      </svg>
    </AbsoluteFill>
  );
};
