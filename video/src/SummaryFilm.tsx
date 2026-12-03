import React from 'react';
import { AbsoluteFill, useVideoConfig } from 'remotion';
import { DemoStage, FONT_MONO, FONT_SANS, PALETTE } from './theme';

/** The same working example stays in view while its explanation changes. */
export function SummaryFilm({ name, topic, caption, children, printSpread = false }: {
  name: string;
  topic: string;
  caption: string;
  children: React.ReactNode;
  printSpread?: boolean;
}) {
  const { width, height, props } = useVideoConfig();
  const compact = width === height;
  const spread = printSpread && !compact;
  const ink = PALETTE.ink;
  return (
    <AbsoluteFill lang="en" style={{ colorScheme: props.theme === 'dark' ? 'dark' : 'light', fontFamily: FONT_SANS, color: ink }}>
      <DemoStage>
        <text x={compact ? 27 : 62} y={compact ? 37 : 77} fontSize={compact ? 36 : 47} fontWeight={690} letterSpacing="-1.4">{name}</text>
        <text x={compact ? 28 : width - 62} y={compact ? 66 : 73} textAnchor={compact ? 'start' : 'end'}
          fontSize={25} fill={PALETTE.muted} fontFamily={FONT_MONO}>{topic}</text>
        <path d={compact ? 'M27 78H613' : 'M62 111H1218'} fill="none" stroke={PALETTE.border} strokeWidth="2" />
        <svg x={compact ? 24 : spread ? 62 : 548} y={compact ? 211 : spread ? 207 : 155}
          width={compact ? 592 : spread ? 1156 : 678} height={compact ? 295 : spread ? 370 : 385}
          viewBox={spread ? '0 0 1180 355' : '0 0 600 340'} overflow="hidden">{children}</svg>
      </DemoStage>
      {/* On phones the sentence comes first; keep the drawing above the native play/seek row. */}
      <div style={{ position: 'absolute', left: compact ? 28 : 62, top: compact ? 87 : spread ? 121 : 155,
        width: compact ? 584 : spread ? 1156 : 445, height: compact ? 119 : spread ? 80 : 385, display: 'flex', flexDirection: 'column',
        justifyContent: compact ? 'flex-start' : 'center', fontSize: compact ? 36 : spread ? 38 : 46, fontWeight: 590,
        lineHeight: compact ? 1.1 : 1.14, letterSpacing: '-0.032em', textWrap: 'pretty' }}>{caption}</div>
    </AbsoluteFill>
  );
}
