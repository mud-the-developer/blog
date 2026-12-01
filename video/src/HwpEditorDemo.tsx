import React from 'react';
import { useCurrentFrame } from 'remotion';
import { DemoStage, PALETTE, Pointer, phase, useCompactDemo } from './theme';

export const HWP_EDITOR_DURATION = 240;

const FILE = 'survey.hwpx';
const LOCATOR = '1쪽 구역 0 문단 14';
const EXCERPT = '북문에서 만납니다.';
const KOREAN_FONT = '"Noto Sans CJK KR", sans-serif';
const PAPER = 'light-dark(#fffefa, #2e2d2b)';
const INK = 'light-dark(#25292b, #f3f1e8)';
const CLICKS = [50, 59];

export const HwpEditorDemo: React.FC = () => {
  const frame = useCurrentFrame();
  const compact = useCompactDemo();
  const approach = phase(frame, 0, 48);
  const leave = phase(frame, 71, 122);
  const copied = frame >= 61;
  const pressed = CLICKS.some(start => frame >= start && frame < start + 4);
  const clickX = compact ? 280 : 300;
  const clickY = compact ? 202 : 353;
  const previewX = compact ? 24 : 80;
  const previewY = compact ? 78 : 156;
  const previewW = compact ? 592 : 488;
  const previewH = compact ? 176 : 350;
  const draftX = compact ? 24 : 616;
  const draftY = compact ? 278 : 156;
  const draftW = compact ? 592 : 584;
  const draftH = compact ? 222 : 350;

  return (
    <DemoStage>
      <text x={previewX + 24} y={compact ? 51 : 104} fontSize={compact ? 36 : 30} fill={PALETTE.muted}>Illustration</text>

      <g transform={`translate(${previewX} ${previewY})`}>
        <rect width={previewW} height={previewH} rx="12" fill={PAPER} stroke={PALETTE.border} strokeWidth="2" />
        <text x="24" y="50" fontSize="38" fontWeight="650">{FILE}</text>
        <path d={`M0 65H${previewW}`} stroke={PALETTE.border} strokeWidth="2" />
        {!compact && (
          <>
            <text x="28" y="129" fontSize="46" fontWeight="700" fill={INK}>Field survey</text>
            <path d="M28 146H460M28 258H460" stroke={PALETTE.border} strokeWidth="2" />
          </>
        )}
        <rect x="19" y={compact ? 88 : 161} width={previewW - 38} height="69" rx="5"
          fill={PALETTE.blueSoft} stroke={PALETTE.blue} strokeWidth="3" opacity={copied ? 1 : 0} />
        <text x="29" y={compact ? 136 : 209} fontSize={compact ? 48 : 46}
          fontFamily={KOREAN_FONT} lang="ko" fill={INK}>{EXCERPT}</text>
      </g>

      <g transform={`translate(${draftX} ${draftY})`}>
        <rect width={draftW} height={draftH} rx="12" fill={PALETTE.card}
          stroke={copied ? PALETTE.teal : PALETTE.border} strokeWidth="3" />
        <text x="24" y="50" fontSize="38" fontWeight="650">OMP draft</text>
        {copied && <text x={draftW - 24} y="50" textAnchor="end" fontSize="36" fill={PALETTE.teal}>Not sent</text>}
        <path d={`M0 65H${draftW}`} stroke={PALETTE.border} strokeWidth="2" />
        {copied ? (
          <g fontFamily={KOREAN_FONT} lang="ko">
            <text x="25" y={compact ? 111 : 134} fontSize="38" fill={PALETTE.teal}>{`[${FILE} ·`}</text>
            <text x="25" y={compact ? 155 : 192} fontSize="38" fill={PALETTE.teal}>{`${LOCATOR}]`}</text>
            <text x="25" y={compact ? 200 : 261} fontSize="42">{`"${EXCERPT}"`}</text>
          </g>
        ) : (
          <text x="25" y={compact ? 121 : 139} fontSize="38" fill={PALETTE.muted}>Waiting for a paragraph</text>
        )}
      </g>

      {CLICKS.map(start => {
        const t = phase(frame, start, start + 13);
        return <circle key={start} cx={clickX} cy={clickY} r={8 + 34 * t} fill="none"
          stroke={PALETTE.blue} strokeWidth="3" opacity={frame >= start ? 1 - t : 0} />;
      })}
      <g opacity={1 - leave}>
        <Pointer x={clickX + 126 * (1 - approach) + 54 * leave}
          y={clickY + 70 * (1 - approach) + 32 * leave} pressed={pressed} />
      </g>
    </DemoStage>
  );
};
