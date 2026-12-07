import React from 'react';
import { AbsoluteFill, Img, staticFile, useCurrentFrame, useVideoConfig } from 'remotion';
import { DemoStage, PALETTE, Pointer, phase } from './theme';

export const NIRI_SUITE_DURATION = 300;

const samples = {
  compact: { height: 28, alt: 'Terminal beside the workspace indicators', caption: 'Hover over the notch.' },
  stack: { height: 111, alt: 'Build stack with two notifications; Build passed is on top', caption: 'Click the Build stack.' },
  expanded: { height: 192, alt: 'Build passed, then Build started', caption: 'Two notifications, newest first.' },
};

const SAMPLE_WIDTH = 478;
const HOVER = 72;
const EXPAND = 174;

export const NiriDesktopSuiteDemo: React.FC = () => {
  const frame = useCurrentFrame();
  const { width, height } = useVideoConfig();
  const square = width === height;
  const state = frame < HOVER ? 'compact' : frame < EXPAND ? 'stack' : 'expanded';
  const sample = samples[state];
  const scale = square ? 2.05 : 2.25;
  const inset = square ? 24 : 64;
  const surfaceWidth = width - 2 * inset;
  const surfaceTop = square ? 132 : 170;
  const surfaceHeight = square ? 400 : 448;
  const centeredLeft = (surfaceWidth - SAMPLE_WIDTH * scale) / 2;
  // In the square cut, frame the left side of the open list; the native labels stay full size.
  const imageLeft = square && state !== 'compact' ? 18 : centeredLeft;

  const hoverX = centeredLeft + 252 * scale;
  const approach = phase(frame, 24, HOVER);
  const reach = phase(frame, 109, 161);
  // Logical (218, 68) is inside the stack's body, away from its clear target.
  const pointerX = hoverX + 112 * (1 - approach) + (imageLeft + 218 * scale - hoverX) * reach;
  const pointerY = 27 * scale + 106 * (1 - approach) + (68 - 27) * scale * reach;
  const pointerOpacity = phase(frame, 20, 30) * (1 - phase(frame, 185, 204));

  return (
    <AbsoluteFill lang="en">
      <DemoStage background="light-dark(#f5f5f5, #141416)">
        <text x={inset} y={square ? 56 : 84} fontSize={square ? 42 : 52} fontWeight="680" letterSpacing="-1.5">
          Rusty Island
        </text>
        <text x={width - inset} y={square ? 55 : 81} textAnchor="end" fontSize={square ? 36 : 32} fill={PALETTE.muted}>
          Sample data
        </text>
        <text x={inset} y={square ? 110 : 140} fontSize="36">{sample.caption}</text>
        <foreignObject x={inset} y={surfaceTop} width={surfaceWidth} height={surfaceHeight}>
          <div style={{
            position: 'relative', width: '100%', height: '100%', overflow: 'hidden', borderRadius: 14,
            background: 'light-dark(#d9dce0, #45454a)',
          }}>
            <Img key={state} src={staticFile(`rusty-island/${state}.png`)} alt={sample.alt} style={{
              position: 'absolute', top: 0, left: imageLeft, width: SAMPLE_WIDTH * scale, height: sample.height * scale,
            }} />
            {pointerOpacity > 0 && (
              <svg aria-hidden="true" width={surfaceWidth} height={surfaceHeight} style={{
                position: 'absolute', inset: 0, opacity: pointerOpacity, colorScheme: 'dark',
              }}>
                <g transform={`translate(${pointerX} ${pointerY}) scale(${square ? 0.84 : 1})`}>
                  <Pointer x={0} y={0} pressed={frame >= 166 && frame < EXPAND} />
                </g>
              </svg>
            )}
          </div>
        </foreignObject>
      </DemoStage>
    </AbsoluteFill>
  );
};
