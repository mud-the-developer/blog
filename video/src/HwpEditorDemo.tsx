import React from 'react';
import { AbsoluteFill, useCurrentFrame, useVideoConfig } from 'remotion';
import { DemoStage, FONT_MONO, FONT_SANS, PALETTE } from './theme';

export const HWP_EDITOR_DURATION = 540;
export const HWP_RESULT_FRAME = 430;
const ORIGINAL_POINT = 'North Gate';
export const EXAMPLE_POINT = 'East Gate';
const fieldLimit = 12;

type FormProps = {
  theme?: 'light' | 'dark';
  revision?: string;
  tooWide?: boolean;
  onEdit?: (value: string, fits: boolean) => void;
};

/** The paper is one fixed master. Only the content of the meeting-point cell changes. */
export const HwpEditorDemo: React.FC<FormProps> = ({ revision = EXAMPLE_POINT, tooWide, onEdit }) => {
  const frame = useCurrentFrame();
  const { width, height, props } = useVideoConfig();
  const compact = width === height;
  const dark = props.theme === 'dark';
  const replacing = frame >= 170 && frame < 226;
  const revised = frame >= 226;
  const value = onEdit ? revision : revised ? revision : replacing
    ? revision.slice(0, Math.floor((frame - 170) * revision.length / 56)) : ORIGINAL_POINT;
  const showDiff = !onEdit && frame >= 275 && revision !== ORIGINAL_POINT;
  const caption = onEdit ? (tooWide ? 'Shorten the meeting point to fit this cell.' : 'Type a new meeting point in the outlined cell.')
    : frame < 100 ? 'Start with the original field visit form.'
    : frame < 275 ? 'Replace the meeting point, not the table.'
    : revision === ORIGINAL_POINT ? 'The working copy matches the original form.'
    : revision.trim() ? 'Same form. New meeting point.' : 'The meeting point is blank.';
  const paperScale = compact ? 0.98 : 1.22;
  const rule = `2px solid ${PALETTE.muted}`;
  const row = (label: string, content: React.ReactNode, size: number, target = false) => (
    <div role="row" style={{ display: 'grid', gridTemplateColumns: '165px 1fr', height: size,
      borderTop: rule, boxSizing: 'border-box', alignItems: 'stretch' }}>
      <div role="rowheader" style={{ display: 'flex', alignItems: 'center', paddingLeft: 12, background: PALETTE.cardSoft,
        borderRight: rule, fontSize: 24, fontWeight: 620, lineHeight: 1.1 }}>{label}</div>
      <div role="cell" style={{ display: 'flex', alignItems: 'center', minWidth: 0, padding: '0 10px', position: 'relative',
        fontFamily: target ? FONT_MONO : FONT_SANS, fontSize: target ? 32 : 27, fontWeight: target ? 600 : 450,
        lineHeight: 1.1, whiteSpace: 'pre' }}>{content}</div>
    </div>
  );
  return <AbsoluteFill lang="en" style={{ fontFamily: FONT_SANS, colorScheme: dark ? 'dark' : 'light',
    color: PALETTE.ink, background: PALETTE.bg, textAlign: 'left', letterSpacing: 'normal' }}>
    <DemoStage>
      <text x={compact ? 27 : 60} y={compact ? 48 : 80} fontSize={compact ? 36 : 48} fontWeight="690">HWP Editor</text>
      <text x={width - (compact ? 28 : 60)} y={compact ? 46 : 77} textAnchor="end" fontFamily={FONT_MONO}
        fontSize={compact ? 22 : 26} fill={PALETTE.muted}>Illustration · sample form</text>
      <path d={compact ? 'M27 61H613' : 'M60 107H1220'} stroke={PALETTE.border} strokeWidth="2" />
    </DemoStage>
    <div style={{ position: 'absolute', left: compact ? 28 : 60, top: compact ? 73 : 177,
      width: compact ? 580 : 372, fontSize: compact ? 36 : 47, fontWeight: 610, lineHeight: 1.08,
      letterSpacing: '-0.035em' }}>{caption}
      {showDiff && <div role="group" aria-label="Meeting point change" style={{ display: 'flex',
        flexDirection: compact ? 'row' : 'column', gap: compact ? 10 : 9, marginTop: compact ? 3 : 18,
        fontFamily: FONT_MONO, fontWeight: 550, fontSize: 28, lineHeight: 1.15, letterSpacing: 'normal', whiteSpace: 'pre' }}>
        <span style={{ color: PALETTE.muted }}>− <del>{ORIGINAL_POINT}</del></span>
        <span style={{ color: PALETTE.teal }}>+ <ins>{revision.trim() ? revision : '(blank)'}</ins></span>
      </div>}
    </div>
    <div role="group" aria-label="Field visit request, form FV-04" style={{ position: 'absolute',
      left: compact ? 26 : 485, top: compact ? 156 : 147, width: 600, height: 350, boxSizing: 'border-box',
      transform: `scale(${paperScale})`, transformOrigin: 'top left', background: PALETTE.card,
      border: `2px solid ${PALETTE.border}`, borderRadius: 3, padding: '12px 19px', lineHeight: 1 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'baseline',
        fontFamily: FONT_MONO, fontSize: 20, color: PALETTE.muted }}>
        <span>FIELD OPERATIONS</span><span>FV-04</span>
      </div>
      <div style={{ margin: '7px 0 10px', fontSize: 39, fontWeight: 700,
        letterSpacing: '-.025em' }}>Field visit request</div>
      <div role="table" aria-label="Visit details" style={{ border: rule, borderTop: 'none' }}>
        {row('Visit date', '14 May 2026', 48)}
        {row('Meeting point', <>
          {(onEdit || (frame >= 100 && frame < 275)) && <span aria-hidden="true" style={{ position: 'absolute',
            inset: 4, border: `2px dashed ${PALETTE.blue}`, pointerEvents: 'none' }} />}
          {onEdit ? <input aria-label="Meeting point" aria-describedby="hwp-edit-help" aria-invalid={tooWide || undefined}
            type="text" maxLength={fieldLimit} value={revision} onChange={({ currentTarget: input }) => {
              onEdit(input.value, input.scrollWidth <= input.clientWidth);
            }} autoComplete="off" spellCheck={false}
            style={{ display: 'block', width: '100%', height: '100%', minWidth: 0, boxSizing: 'border-box', margin: 0,
              padding: 0, border: 0, borderRadius: 0, appearance: 'none', background: 'transparent',
              color: 'inherit', font: 'inherit', letterSpacing: 'inherit' }} /> : <span>{value}</span>}
        </>, 102, true)}
        {row('Team', 'Survey crew', 48)}
      </div>
      <div style={{ display: 'flex', alignItems: 'end', gap: 14, marginTop: 15, color: PALETTE.muted,
        fontSize: 24 }}><span>Supervisor signature</span><span aria-hidden="true" style={{ flex: 1, borderBottom: rule }} /></div>
    </div>
  </AbsoluteFill>;
};
