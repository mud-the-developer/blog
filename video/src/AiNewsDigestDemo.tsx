import React from 'react';
import { useCurrentFrame } from 'remotion';
import { SummaryFilm } from './SummaryFilm';
import { FONT_MONO, PALETTE, Pointer, phase } from './theme';

export const NEWS_DURATION = 510;
// The Nov 28, 2026 issue contains all three of these HF Papers entries.
const papers = [
  { title: 'ProxyGenBench', id: '2611.34457' },
  { title: 'DexEngine', id: '2611.33579' },
  { title: 'ShowNow', id: '2611.34693' },
];

export const AiNewsDigestDemo: React.FC = () => {
  const f = useCurrentFrame();
  const selection = f >= 137;
  const removed = f >= 211;
  const draft = f >= 323;
  const closeGap = phase(f, 307, 323);
  const caption = f < 137 ? 'Each daily brief links to the source snapshot it was built from.'
    : f < 323 ? 'For a video research draft, keep the two papers on that topic.'
    : 'Export the draft as Markdown with its two source links for review.';
  return <SummaryFilm name="AI News Digest" topic="Daily brief / search desk" caption={caption}>
    <path d="M14 55H586M14 293H586" stroke={PALETTE.border} strokeWidth="2" />
    <text x="17" y="39" fontWeight="670" fontSize="34">{draft ? 'video-research.md' : selection ? 'Video research' : 'November 28 brief'}</text>
    <text x="583" y="39" textAnchor="end" fontSize="25" fill={PALETTE.teal}>{draft ? 'Draft' : 'HF Papers'}</text>
    <text x="18" y="91" fontSize="25" fill={PALETTE.muted}>
      {draft ? 'Source links · HF Papers' : selection ? 'Choose papers for this draft' : 'Snapshot · Nov 28, 2026 · 07:57 KST'}
    </text>
    {papers.map(({title, id}, i) => {
      const excluded = removed && i === 1;
      const y = 111 + i * 57 - (i === 2 ? 57 * closeGap : 0);
      return <g key={id} transform={`translate(22 ${y})`} opacity={i === 1 ? 1 - closeGap : 1}>
        {selection && !draft ? <>
          <rect y="5" width="33" height="33" rx="5" fill={excluded ? PALETTE.card : PALETTE.teal}
            stroke={excluded ? PALETTE.muted : PALETTE.teal} strokeWidth="2" />
          {!excluded && <path d="m7 22 7 7 13-17" fill="none" stroke={PALETTE.onAccent} strokeWidth="3.5" />}
        </> : <text y="32" fill={PALETTE.teal} fontSize="26" fontFamily={FONT_MONO}>{draft ? (i === 2 ? '02' : '01') : '—'}</text>}
        <text x="52" y="34" fill={excluded ? PALETTE.muted : PALETTE.ink} fontSize="36" fontWeight="620">{title}</text>
        {draft && <text x="556" y="31" textAnchor="end" fill={PALETTE.teal} fontFamily={FONT_MONO} fontSize="24">{id}</text>}
      </g>;
    })}
    {selection && !removed && <Pointer x={63 - 26 * phase(f, 178, 207)} y={204} pressed={f >= 204} />}
    <text x="18" y="327" fontSize="25" fill={PALETTE.muted}>
      {draft ? 'Markdown export · not published' : selection ? `${removed ? 2 : 3} papers selected` : 'Original entries remain linked'}
    </text>
  </SummaryFilm>;
};
