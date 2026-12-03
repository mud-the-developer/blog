import React from 'react';
import { useCurrentFrame } from 'remotion';
import { SummaryFilm } from './SummaryFilm';
import { FONT_MONO, PALETTE, phase } from './theme';

export const RUSTY_NOTE_DURATION = 510;
const original = 'Pack cable';
const edited = 'Pack spare cable';
const paper = 'light-dark(#fff8df, #302f2a)';
const rule = 'light-dark(#c7bda0, #706d63)';

export const RustyNoteDemo: React.FC = () => {
  const f = useCurrentFrame();
  const editing = f >= 132 && f < 247;
  const saved = f >= 350;
  const note = f < 144 ? original
    : 'Pack ' + 'spare '.slice(0, Math.floor(6 * phase(f, 144, 184))) + 'cable';
  const caption = f < 124 ? 'Rusty Note opens a Markdown file as a native Windows sticky note.'
    : f < 247 ? 'Edit one task in place. The other blocks stay formatted.'
    : f < 350 ? 'Compare the two: the file on disk still has the original task.'
    : 'Ctrl+S writes the edit to the same Markdown file.';
  return <SummaryFilm name="Rusty Note" topic="Windows / Markdown" caption={caption}>
    <rect x="8" y="5" width="584" height="221" rx="10" fill={paper} stroke={rule} strokeWidth="2" />
    <text x="28" y="44" fontSize="27" fontFamily={FONT_MONO}>field-notes.md</text>
    <text x="566" y="43" textAnchor="end" fontSize="25" fill={PALETTE.muted}>{saved ? 'Saved' : f >= 147 ? 'Unsaved edit' : 'On desktop'}</text>
    <path d="M8 60H592" stroke={rule} strokeWidth="2" />
    <text x="28" y="105" fontWeight="700" fontSize="37">Trip checklist</text>
    <rect x="26" y="119" width="536" height="48" rx="5" fill={editing ? PALETTE.card : 'none'}
      stroke={editing ? PALETTE.blue : 'none'} strokeWidth="2" />
    <rect x="37" y="129" width="25" height="25" rx="3" fill="none" stroke={PALETTE.ink} strokeWidth="3" />
    <text x="81" y="154" fontSize="31">{note}</text>
    <rect x="37" y="181" width="25" height="25" rx="3" fill={PALETTE.teal} />
    <path d="m42 193 5 5 10-12" fill="none" stroke={PALETTE.onAccent} strokeWidth="3" />
    <text x="81" y="205" fontSize="30" fill={PALETTE.muted}>Check battery</text>
    <text x="12" y="267" fontSize="25" fill={PALETTE.muted} fontFamily={FONT_MONO}>On disk</text>
    {saved && <text x="584" y="267" textAnchor="end" fontSize="25" fill={PALETTE.teal}>Ctrl+S · Saved</text>}
    <rect x="8" y="280" width="584" height="54" rx="6" fill={PALETTE.cardSoft} />
    <text x="25" y="318" fontSize="30" fontFamily={FONT_MONO}>{`- [ ] ${saved ? edited : original}`}</text>
  </SummaryFilm>;
};
