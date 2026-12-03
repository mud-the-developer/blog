import React from 'react';
import { AbsoluteFill, useCurrentFrame, useVideoConfig } from 'remotion';
import checksums from '../../static/media/hwp-agent/checksums.json';
import { DemoStage, FONT_MONO, FONT_SANS, PALETTE, phase } from './theme';

export const HWP_EDITOR_DURATION = 540;

// Actual arguments and result of the offline edit reproduced by export-hwp-example.py.
const savedAt = 288;
const callAt = 116;
const originalHash = `${checksums.sha256['original.hwpx'].slice(0, 8)}…`;
const revisedHash = `${checksums.sha256['revised.hwpx'].slice(0, 8)}…`;

export const HwpEditorDemo: React.FC = () => {
  const frame = useCurrentFrame();
  const { width, height, props } = useVideoConfig();
  const compact = width === height;
  const called = frame >= callAt;
  const saved = frame >= savedAt;
  const reviewing = frame >= 369;
  const caption = !called ? 'Ask OMP to revise the existing HWPX form.'
    : !saved ? 'OMP calls hwpx_edit on one matching phrase.'
    : !reviewing ? 'The tool saves the file. The preview follows.'
    : 'OMP saved the edit. Ctrl+B compares versions.';
  const plateWidth = compact ? 592 : 555;
  const plateHeight = plateWidth * 166 / 560;
  const accent = saved ? PALETTE.teal : PALETTE.blue;
  return <AbsoluteFill lang="en" style={{ fontFamily: FONT_SANS, color: PALETTE.ink,
    colorScheme: props.theme === 'dark' ? 'dark' : 'light' }}>
    <DemoStage>
      <text x={compact ? 25 : 60} y={compact ? 45 : 76} fontSize={compact ? 36 : 48} fontWeight="680">HWP Editor</text>
      <text x={width - (compact ? 25 : 60)} y={compact ? 43 : 73} textAnchor="end"
        fontSize={compact ? 22 : 26} fontFamily={FONT_MONO} fill={PALETTE.muted}>Source e7809d4 · illustrated</text>
      <path d={compact ? 'M25 59H615' : 'M60 104H1220'} stroke={PALETTE.border} strokeWidth="2" />

      <svg x={compact ? 24 : 60} y={compact ? 150 : 245} width={plateWidth} height={plateHeight} viewBox="0 0 560 166">
        <rect x="1" y="1" width="558" height="164" rx="5" fill={PALETTE.card} stroke={PALETTE.border} strokeWidth="2" />
        <text x="17" y="28" fontSize="22" fontFamily={FONT_MONO} fill={PALETTE.muted}>Page preview</text>
        <text x="542" y="28" textAnchor="end" fontFamily={FONT_MONO} fontSize="22">visit.hwpx</text>
        <path d="M17 39H542" stroke={PALETTE.border} strokeWidth="2" />
        <text x="17" y="72" fontSize="30" letterSpacing=".6" fontWeight="700">FIELD VISIT REQUEST</text>
        <rect x="13" y="82" width="533" height="41" rx="3" fill={PALETTE.greenSoft}
          opacity={phase(frame, savedAt, savedAt + 12) * (1 - phase(frame, savedAt + 48, savedAt + 72))} />
        <text x="17" y="113" fontSize="32">Meeting point: <tspan fontWeight="650">{saved ? 'East Gate' : 'North Gate'}</tspan></text>
        <text x="17" y="151" fontSize="24" fill={PALETTE.muted}>Supervisor:</text>
        <path d="M156 150H535" stroke={PALETTE.muted} strokeWidth="2" />
      </svg>

      <svg x={compact ? 24 : 664} y={compact ? 334 : 245} width={plateWidth} height={plateHeight} viewBox="0 0 560 166">
        <rect x="1" y="1" width="558" height="164" rx="5" fill={PALETTE.cardSoft} stroke={PALETTE.border} strokeWidth="2" />
        <text x="17" y="28" fontFamily={FONT_MONO} fontSize="22" fontWeight="650" fill={PALETTE.navy}>OMP AGENT</text>
        <text x="542" y="28" textAnchor="end" fontFamily={FONT_MONO} fontSize="22" fill={accent}>
          {saved ? 'Tool result' : called ? 'Tool call' : 'User request'}
        </text>
        <path d="M17 39H542" stroke={PALETTE.border} strokeWidth="2" />
        {!called ? <g fontSize="32" fontWeight="550">
          <text x="17" y="82">“Move the meeting point to</text>
          <text x="17" y="120">East Gate. Keep the form.”</text>
        </g> : <>
          <text x="17" y="75" fontFamily={FONT_MONO} fontSize="31" fontWeight="650">hwpx_edit</text>
          <text x="541" y="74" textAnchor="end" fontFamily={FONT_MONO} fontSize="24" fill={accent}>
            {saved ? 'ok: true' : 'visit.hwpx'}
          </text>
          <g fontSize="25" fontFamily={FONT_MONO}>
            <text x="17" y="112" fill={PALETTE.muted}>{saved ? 'Original' : 'find'}</text>
            <text x="160" y="112">{saved && !compact ? originalHash : 'North Gate'}</text>
            <text x="17" y="147" fill={PALETTE.muted}>{saved ? 'Saved' : 'replace'}</text>
            <text x="160" y="147" fill={accent}>{saved && !compact ? revisedHash : 'East Gate'}</text>
          </g>
        </>}
      </svg>
      {!compact && <>
        <path d="M60 454H1220" stroke={PALETTE.border} strokeWidth="2" />
        <text x="60" y="503" fontSize="27" fontFamily={FONT_MONO} fill={PALETTE.muted}>
          {reviewing ? 'File history' : 'Working folder'}
        </text>
        <text x="60" y="554" fontSize="38" fontWeight="610">
          {reviewing ? 'North Gate → East Gate' : 'visit.hwpx'}
        </text>
        {reviewing && <text x="1218" y="552" textAnchor="end" fontSize="29" fill={PALETTE.teal}>Only the body text changed</text>}
      </>}
    </DemoStage>
    <div style={{ position: 'absolute', left: compact ? 26 : 60, top: compact ? 72 : 128,
      width: compact ? 586 : 1156, fontSize: compact ? 36 : 46, lineHeight: 1.06, fontWeight: 590,
      letterSpacing: '-.033em' }}>{caption}</div>
  </AbsoluteFill>;
};
