import React from 'react';
import { useCurrentFrame } from 'remotion';
import { SummaryFilm } from './SummaryFilm';
import { PALETTE, phase } from './theme';

export const MWC25_DURATION = 540;

const associationFrame = 116;
const beamFrame = 230;
const resultFrame = 396;
const siteY = 223;
const siteA = 93;
const siteB = 507;
const ue1 = { x: 112, y: 129 };
const ue3 = { x: 417, y: 118 };

type Point = { x: number; y: number };

function Beam({ site, target, ink, width = 19, opacity = 1 }: {
  site: number; target: Point; ink: string; width?: number; opacity?: number;
}) {
  const dx = target.x - site;
  const dy = target.y - siteY;
  const angle = Math.atan2(dy, dx) * 180 / Math.PI;
  const length = Math.hypot(dx, dy);
  return (
    <g transform={`translate(${site} ${siteY}) rotate(${angle})`} opacity={opacity}>
      <path d={`M12 -4L${length - 13} ${-width}Q${length + 8} 0 ${length - 13} ${width}L12 4Z`}
        fill={ink} fillOpacity=".16" stroke={ink} strokeWidth="2.5" />
      <path d={`M12 0H${length - 10}`} stroke={ink} strokeWidth="2.5" />
    </g>
  );
}

function Phone({ at, label, focus = false }: { at: Point; label: string; focus?: boolean }) {
  const ink = focus ? PALETTE.navy : PALETTE.ink;
  return (
    <g transform={`translate(${at.x} ${at.y})`}>
      <rect x={-10} y={-15} width={20} height={30} rx={4} fill={PALETTE.card} stroke={ink} strokeWidth={3.5} />
      <path d="M-3 8H3" stroke={ink} strokeWidth={2.5} strokeLinecap="round" />
      <text y={-23} textAnchor="middle" fontSize={29} fontWeight={680} fill={ink}>{label}</text>
    </g>
  );
}

function WorkedHandover({ frame }: { frame: number }) {
  // These are schematic angles and positions, not samples from the test run.
  const ue2 = { x: 222 + 133 * phase(frame, 8, 100), y: 147 };
  const oldA = { x: ue2.x + 20, y: 130 };
  const handingOver = frame >= associationFrame && frame < beamFrame;
  const reassigned = frame >= 154;
  const steering = frame >= beamFrame;
  const turn = phase(frame, beamFrame, 291);
  const prune = phase(frame, 270, 322);
  const linkFrom = reassigned ? siteB : siteA;
  const ink = steering ? PALETTE.teal : PALETTE.muted;

  return (
    <>
      <rect x={8} y={7} width={584} height={268} rx={18} fill={PALETTE.card} stroke={PALETTE.border} strokeWidth={2} />
      <text x={24} y={41} fontSize={27} fill={PALETTE.muted}>Schematic</text>
      <text x={575} y={41} fontSize={29} fontWeight={680} textAnchor="end">
        {steering ? '2 · Select beams' : handingOver ? '1 · Associate' : 'Overlapping beams'}
      </text>
      <path d={`M${Math.max(161, ue2.x - 112)} 147H${ue2.x - 22}m-9 -7 9 7-9 7`}
        stroke={PALETTE.navy} strokeWidth={3} strokeDasharray="5 5" fill="none" opacity={1 - phase(frame, 100, 133)} />

      <Beam site={siteA} target={{ x: 147 - 35 * turn, y: 126 + 3 * turn }} ink={ink} />
      <Beam site={siteB} target={{ x: 388 + 29 * turn, y: 133 - 15 * turn }} ink={ink} />
      {turn > 0 && <Beam site={siteB} target={{ x: 388 - 33 * turn, y: 133 + 14 * turn }} ink={ink} opacity={turn} />}
      {prune < 1 && <Beam site={siteA} target={oldA} ink={PALETTE.muted} width={29} opacity={1 - prune} />}

      {handingOver && (
        <path d={`M${linkFrom} ${siteY}L${ue2.x} ${ue2.y}`} fill="none"
          stroke={PALETTE.navy} strokeWidth={5} strokeDasharray="9 7" />
      )}
      {prune > 0 && (
        <g opacity={prune} stroke={PALETTE.muted} strokeWidth={3.5} strokeLinecap="round">
          <path d={`M${siteA} ${siteY}L242 174`} strokeDasharray="8 7" />
          <circle cx={242} cy={174} r={13} fill={PALETTE.card} />
          <path d="m236 168 12 12m0-12-12 12" />
        </g>
      )}

      <Phone at={ue1} label="UE 1" />
      <Phone at={ue2} label="UE 2" focus />
      <Phone at={ue3} label="UE 3" />
      {[{ x: siteA, label: 'BS A' }, { x: siteB, label: 'BS B' }].map(({ x, label }) => (
        <g key={label} transform={`translate(${x} ${siteY})`}>
          <rect x={-10} y={-10} width={20} height={20} rx={5} fill={PALETTE.card} stroke={PALETTE.ink} strokeWidth={3} />
          <circle r={3.5} fill={PALETTE.ink} />
          <text y={40} textAnchor="middle" fontSize={29} fontWeight={680}>{label}</text>
        </g>
      ))}

      <rect x={8} y={286} width={584} height={47} rx={11} fill={PALETTE.cardSoft} stroke={PALETTE.border} strokeWidth={2} />
      <text x={25} y={318} fontSize={30} fontWeight={670} fill={PALETTE.navy}>UE 2 → BS {reassigned ? 'B' : 'A'}</text>
      <text x={575} y={318} fontSize={29} fontWeight={650} textAnchor="end" fill={steering ? PALETTE.teal : PALETTE.muted}>
        {prune === 1 ? 'Old A beam off' : steering ? 'Both sites re-aim' : reassigned ? 'Handover' : 'Serving cell'}
      </text>
    </>
  );
}

// Values transcribed from the original VIAVI AVE console at 04:09.
const powerRows = [
  { label: 'AI off', value: 37.7, y: 158, ink: PALETTE.muted },
  { label: 'AI on', value: 21.3, y: 253, ink: PALETTE.teal },
];

function PowerComparison() {
  return (
    <>
      <rect x={8} y={7} width={584} height={326} rx={18} fill={PALETTE.card} stroke={PALETTE.border} strokeWidth={2} />
      <text x={29} y={48} fontSize={28} fill={PALETTE.muted}>VIAVI AVE · Simulation</text>
      <text x={29} y={101} fontSize={43} fontWeight={720}>Average power usage</text>
      {powerRows.map(({ label, value, y, ink }) => (
        <g key={label}>
          <text x={29} y={y} fontSize={33} fontWeight={670}>{label}</text>
          <text x={570} y={y} fontSize={37} fontWeight={720} textAnchor="end">{value} kW</text>
          <rect x={29} y={y + 16} width={541} height={20} rx={4} fill={PALETTE.cardSoft} />
          <rect x={29} y={y + 16} width={541 * value / 40} height={20} rx={4} fill={ink} />
        </g>
      ))}
    </>
  );
}

export const Mwc25DrlDemo: React.FC = () => {
  const frame = useCurrentFrame();
  const caption = frame < associationFrame ? 'Moving phones can bring beams from different sites into overlap.'
    : frame < beamFrame ? 'Using mobility reports, a learned policy moves UE 2 from BS A to BS B.'
    : frame < resultFrame ? 'Both sites re-aim. BS A drops its old beam to UE 2.'
    : 'Average simulated power fell from 37.7 to 21.3 kW with AI.';
  return (
    <SummaryFilm name="MWC 2025" topic="Learned handover and beams" caption={caption}>
      {frame < resultFrame ? <WorkedHandover frame={frame} /> : <PowerComparison />}
    </SummaryFilm>
  );
};
