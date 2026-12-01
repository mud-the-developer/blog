import React from 'react';
import { useCurrentFrame } from 'remotion';
import { DemoStage, PALETTE, useCompactDemo } from './theme';

export const RUSTY_NOTE_DURATION = 246;

const KOREAN_FONT = '"Noto Sans CJK KR", sans-serif';
const PAPER = 'light-dark(#fff9df, #2e2c29)';
const RIM = 'light-dark(#c6b979, #777267)';
const RULE = 'light-dark(#e4d9a7, #58554d)';
const PRINT = 'light-dark(#373021, #fff5d8)';
const QUIET = 'light-dark(#645a3e, #c6bda5)';

export const RustyNoteDemo: React.FC = () => {
  const frame = useCurrentFrame();
  const compact = useCompactDemo();
  const draft = frame < 22 ? '' : frame < 48 ? 'ㅎ' : frame < 74 ? '하' : '한';
  const saveAttempted = frame >= 108;
  const x = compact ? 24 : 206;
  const y = compact ? 74 : 112;
  const width = compact ? 592 : 868;
  const inset = compact ? 28 : 48;
  const right = width - inset;

  return (
    <DemoStage>
      <text x={x + inset} y={compact ? 49 : 82} fontSize={compact ? 36 : 32} fill={PALETTE.muted}>Illustration</text>
      <g transform={`translate(${x} ${y})`} fill={PRINT}>
        <rect width={width} height="435" rx="12" fill={PAPER} stroke={RIM} strokeWidth="2.5" />
        <path d={`M0 68H${width}`} stroke={RULE} strokeWidth="2.5" />
        <text x={inset} y="46" fontSize="36" fontWeight="650">Korean IME</text>
        <text x={right} y="46" textAnchor="end" fontSize="36" fill={QUIET}>note.md</text>

        <rect x={inset} y="96" width={right - inset} height="123" rx="7"
          fill={PALETTE.card} stroke={PALETTE.orange} strokeWidth="3" />
        <text x={inset + 20} y="138" fontSize="36" fill={QUIET}>Composing</text>
        <text x={inset + 20} y="199" fontSize="56" fontFamily={KOREAN_FONT} lang="ko">{draft}</text>
        <path d={`M${inset + (draft ? 82 : 24)} 155v47`} stroke={PALETTE.orange} strokeWidth="3" />

        {saveAttempted && (
          <>
            <rect x={inset} y="244" width={right - inset} height="60" rx="8" fill={PALETTE.card} stroke={RIM} strokeWidth="2" />
            <text x={inset + 20} y="285" fontSize="38" fontWeight="600">Save during composition</text>
            <text x={inset} y="356" fontSize={compact ? 44 : 49} fontWeight="720">Original unchanged</text>
            <text x={inset} y="406" fontSize="38" fill={QUIET}>No backup created</text>
          </>
        )}
      </g>
    </DemoStage>
  );
};
