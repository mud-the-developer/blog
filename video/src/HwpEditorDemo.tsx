import React from 'react';
import { AbsoluteFill, useCurrentFrame, useVideoConfig } from 'remotion';
import { DemoStage, PALETTE } from './theme';

export const HWP_EDITOR_DURATION = 270;

// Baked editions of the reader's --space-bg, --paper, --ink, --muted, --line and --accent.
const page = {
  background: 'light-dark(#f5f5f5, #141416)',
  paper: PALETTE.card,
  ink: 'light-dark(#1c1c1e, #f4f4f6)',
  muted: 'light-dark(#505054, #b2b5be)',
  line: 'light-dark(rgb(0 0 0 / 9.5%), rgb(255 255 255 / 10.5%))',
  accent: 'light-dark(#24408a, #a4bbff)',
};

function Form({ x, y, width, compact, label, revised = false }: {
  x: number; y: number; width: number; compact: boolean; label: string; revised?: boolean;
}) {
  const inset = 24;
  const body = compact ? 80 : 131;
  return <g transform={`translate(${x} ${y})`}>
    <text y={-14} fill={page.muted} fontSize={compact ? 36 : 32} fontWeight="550">{label}</text>
    <rect width={width} height={compact ? 148 : 248} rx="4" fill={page.paper} stroke={page.line} strokeWidth="2" />
    <g fontSize={compact ? 36 : 34}>
      <text x={inset} y={compact ? 37 : 68}>FIELD VISIT REQUEST</text>
      <text x={inset} y={body}>Meeting point: {revised ? 'East Gate' : 'North Gate'}</text>
      <text x={inset} y={compact ? 123 : 194}>Supervisor: ____________________</text>
    </g>
    {/* A proofreader's mark in the margin, not formatting applied to the saved text. */}
    {revised && <path d={`M10 ${body - 23}v25`} stroke={page.accent} strokeWidth="5" strokeLinecap="round" />}
  </g>;
}

export const HwpEditorDemo: React.FC = () => {
  const revised = useCurrentFrame() >= 90;
  const { width, height } = useVideoConfig();
  const compact = width === height;
  const margin = compact ? 24 : 56;
  const paperWidth = compact ? width - 2 * margin : (width - 2 * margin - 28) / 2;
  const top = compact ? 158 : 294;
  return <AbsoluteFill lang="en">
    <DemoStage background={page.background}>
      <g fill={page.ink}>
        <text x={margin} y={compact ? 49 : 92} fontSize={compact ? 42 : 52} fontWeight="680" letterSpacing="-1.5">HWP Editor</text>
        <text x={width - margin} y={compact ? 47 : 89} textAnchor="end" fontSize={compact ? 36 : 32} fill={page.muted}>Illustration</text>
        <text x={margin} y={compact ? 101 : 184} fontSize={compact ? 36 : 48} letterSpacing="-.6">
          <tspan fill={page.muted}>Ask the agent: </tspan>“Use East Gate.”
        </text>
        <Form x={margin} y={top} width={paperWidth} compact={compact} label="Original" />
        <Form x={compact ? margin : width - margin - paperWidth} y={compact ? 355 : top}
          width={paperWidth} compact={compact} label="Working copy" revised={revised} />
      </g>
    </DemoStage>
  </AbsoluteFill>;
};
