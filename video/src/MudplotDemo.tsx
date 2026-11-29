import React from 'react';
import { AbsoluteFill, Img, staticFile, useCurrentFrame, useVideoConfig } from 'remotion';
import { DemoStage, PALETTE, phase } from './theme';

export const MUDPLOT_DURATION = 192;

const plain = staticFile('mudplot-print/plain.png');
const hatched = staticFile('mudplot-print/hatched.png');
const face: React.CSSProperties = { position: 'absolute', inset: 0, width: '100%', height: '100%', display: 'block' };

export const MudplotDemo: React.FC = () => {
  const frame = useCurrentFrame();
  const { width, height } = useVideoConfig();
  const compact = width === height;
  const w = compact ? 608 : 928;
  const h = w * 21 / 32; // Both PDF pages are 6.4 × 4.2 inches.
  const x = (width - w) / 2;
  const y = (height - h) / 2 + (compact ? 2 : 13);

  // Only the loose edge moves. The printed area stays in register with the
  // lower sheet, so the same four bars pass unbroken through the final crease.
  const pull = phase(frame, 18, 90);
  const edge = w * (1 - pull / 2);
  const lift = Math.sqrt(pull);
  const lip = (compact ? 11 : 17) * lift;
  const bow = (compact ? 8 : 13) * Math.sin(pull * Math.PI);
  const down = `c${-bow} ${h * .24} ${-bow} ${h * .76} 0 ${h}`;
  const up = `c${-bow} ${-h * .24} ${-bow} ${-h * .76} 0 ${-h}`;
  const mask = `path("M0 0 H${edge} ${down} H0 Z")`;

  return (
    <AbsoluteFill>
      <DemoStage>
        <g fill={PALETTE.ink} fontSize={compact ? 37 : 33} fontWeight="580">
          <text x={x + 3} y={y - 16}>Plain</text>
          <text x={x + w - 3} y={y - 16} textAnchor="end" opacity={phase(frame, 40, 80)}>Hatched</text>
        </g>
      </DemoStage>
      <div style={{ position: 'absolute', left: x, top: y, width: w, height: h, background: '#fff',
        boxShadow: '0 1px 0 #d3d2ce, 1px 3px 0 #e7e6e2, 1px 4px 0 #c3c2bf, 2px 8px 16px #0002' }}>
        <Img src={hatched} style={face} />
        <Img src={plain} style={{ ...face, clipPath: mask }} />
        {pull > 0 && (
          <svg aria-hidden="true" width={w} height={h} style={{ position: 'absolute', inset: 0, overflow: 'visible' }}>
            <defs>
              <linearGradient id="paper-back">
                <stop stopColor="#f4f3f0" />
                <stop offset=".34" stopColor="#fff" />
                <stop offset=".73" stopColor="#e4e3df" />
                <stop offset="1" stopColor="#b5b4b0" />
              </linearGradient>
              <linearGradient id="paper-shadow">
                <stop stopColor="#161513" stopOpacity=".27" />
                <stop offset="1" stopColor="#161513" stopOpacity="0" />
              </linearGradient>
            </defs>
            <g transform={`translate(${edge} 0)`} opacity={lift}>
              <path d={`M0 0 ${down} h${lip * .8} ${up} Z`} fill="url(#paper-shadow)" />
              <path d={`M0 0 ${down} q${-lip / 2} ${lip * .27} ${-lip} 0 ${up} Z`} fill="url(#paper-back)" />
              <ellipse cx={-lip / 2} cy={0} rx={lip / 2} ry={lip * .16} fill="#d6d5d0" />
              <path d={`M${-lip} 0 q${lip * .49} ${-lip * .36} ${lip} 0`} fill="none" stroke="#fafafa" strokeWidth="1.2" />
            </g>
          </svg>
        )}
      </div>
    </AbsoluteFill>
  );
};
