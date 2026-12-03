import React from 'react';
import { useCurrentFrame } from 'remotion';
import measurements from '../../static/media/mwc26-kit/measurements.json';
import { SummaryFilm } from './SummaryFilm';
import { PALETTE, phase } from './theme';

export const MWC26_DURATION = 528;

const throughput = measurements.rows.find((row) => row.scenario === 'Irregular UE reports' && row.metric === 'throughput');
if (!throughput) throw new Error('MWC 2026 figure kit is missing the throughput measurement for irregular UE reports.');
const { conventional, predictive, unit } = throughput;

const gapFrame = 132;
const forecastFrame = 190;
const steerFrame = 264;
const resultFrame = 396;

type Point = { x: number; y: number };

// Positions, report arrivals and beam motion are schematic, not VIAVI telemetry.
const arrivals = [0, 31, 69, 106];
const fixes = [{ x: 52, y: 151 }, { x: 122, y: 140 }, { x: 199, y: 124 }, { x: 274, y: 119 }] as const;
const last = fixes[3];
const forecast = { x: 465, y: 109 };
const siteA = { x: 246, y: 64 };
const siteB = { x: 477, y: 167 };
const reportedCurves = [
  'C77 151 95 147 122 140',
  'C150 132 169 124 199 124',
  'C228 124 249 120 274 119',
];
const extrapolation = 'M274 119C340 121 403 108 465 109';
const road = `M24 152Q36 152 52 151${reportedCurves.join('')}C356 116 421 152 576 132`;

function Beam({ site, from, to, progress }: { site: Point; from: Point; to: Point; progress: number }) {
  const start = Math.atan2(from.y - site.y, from.x - site.x);
  const end = Math.atan2(to.y - site.y, to.x - site.x);
  const turn = Math.atan2(Math.sin(end - start), Math.cos(end - start));
  const startRange = Math.hypot(from.x - site.x, from.y - site.y);
  const range = startRange + (Math.hypot(to.x - site.x, to.y - site.y) - startRange) * progress;
  const shoulder = Math.min(18, range * 0.14);
  return (
    <g transform={`translate(${site.x} ${site.y}) rotate(${(start + turn * progress) * 180 / Math.PI})`}>
      <path d={`M17 -4 Q${range * 0.5} ${-shoulder * 0.7} ${range - 10} ${-shoulder}
        Q${range + 4} 0 ${range - 10} ${shoulder} Q${range * 0.5} ${shoulder * 0.7} 17 4Z`}
        fill={PALETTE.teal} opacity={0.18} />
      <path d={`M18 0H${range - 12}`} stroke={PALETTE.teal} strokeWidth={3} strokeLinecap="round" />
    </g>
  );
}

function CellSite({ at }: { at: Point }) {
  return (
    <g transform={`translate(${at.x} ${at.y})`}>
      <rect x={-18} y={-18} width={36} height={36} rx={7} fill={PALETTE.card} stroke={PALETTE.border} strokeWidth={2} />
      <path d="M0-11V0L-9 7 M0 0L9 7 M-7-11H7 M-12 0L-6 11 M12 0L6 11"
        fill="none" stroke={PALETTE.ink} strokeWidth={3} strokeLinecap="round" strokeLinejoin="round" />
    </g>
  );
}

function Diamond({ at }: { at: Point }) {
  return <path transform={`translate(${at.x} ${at.y})`} d="M0 -12L12 0L0 12L-12 0Z"
    fill={PALETTE.card} stroke={PALETTE.teal} strokeWidth={4} strokeLinejoin="round" />;
}

const results = [
  { x: 28, label: 'Conventional', value: conventional, ink: PALETTE.ink },
  { x: 322, label: 'Predictive', value: predictive, ink: PALETTE.teal },
];

function Measurements() {
  return (
    <g>
      <text x={28} y={228} fontSize={30} fontWeight={700}>VIAVI lab downlink aggregate</text>
      <text x={28} y={254} fontSize={23} fill={PALETTE.muted}>Irregular phone reports</text>
      <path d="M298 268V317" stroke={PALETTE.border} strokeWidth={2} />
      {results.map(({ x, label, value, ink }) => (
        <g key={label} transform={`translate(${x} 0)`}>
          <text y={282} fontSize={25} fontWeight={600} fill={PALETTE.muted}>{label}</text>
          <text y={318} fontSize={37} fontWeight={740} fill={ink}>
            {value}<tspan dx={9} fontSize={23} fontWeight={600}>{unit}</tspan>
          </text>
        </g>
      ))}
    </g>
  );
}

export const Mwc26AiRanDemo: React.FC = () => {
  const frame = useCurrentFrame();
  const clipId = React.useId();
  const latestIndex = frame >= arrivals[3] ? 3 : frame >= arrivals[2] ? 2 : frame >= arrivals[1] ? 1 : 0;
  const latest = fixes[latestIndex];
  const gap = phase(frame, gapFrame, gapFrame + 10);
  const reveal = phase(frame, forecastFrame, forecastFrame + 30);
  const showForecast = phase(frame, forecastFrame + 20, forecastFrame + 30);
  const steering = frame >= steerFrame;
  const from = steering ? last : fixes[Math.max(0, latestIndex - 1)];
  const to = steering ? forecast : latest;
  const beamProgress = steering ? phase(frame, steerFrame, steerFrame + 44) :
    phase(frame, arrivals[latestIndex], arrivals[latestIndex] + 14);
  const observed = `M52 151${reportedCurves.slice(0, latestIndex).join('')}`;
  const caption = frame < gapFrame ? 'A phone sends position fixes to the LLM beam controller.' :
    frame < steerFrame ? 'When fixes stop, the controller predicts the next position.' :
      frame < resultFrame ? 'Both cell sites steer toward the forecast, not a new fix.' :
        `Lab downlink: ${conventional} ${unit} with conventional steering, ${predictive} with predictive.`;

  return (
    <SummaryFilm name="MWC 2026" topic="LLM beam controller" caption={caption}>
      <defs>
        <clipPath id={clipId}>
          <rect x={last.x - 3} width={(forecast.x - last.x + 6) * reveal} height={192} />
        </clipPath>
      </defs>
      <rect x={8} y={7} width={584} height={326} rx={18} fill={PALETTE.card} stroke={PALETTE.border} strokeWidth={2} />
      <path d="M24 99H96L112 113H24Z M364 158H407L431 186H345Z M521 85H572V101H507Z"
        fill={PALETTE.cardSoft} />
      <path d={road} fill="none" stroke={PALETTE.cardSoft} strokeWidth={26} strokeLinecap="round" />
      <path d={road} fill="none" stroke={PALETTE.border} strokeWidth={2} />
      <text x={28} y={35} fontSize={25} fontWeight={600} fill={PALETTE.muted}>Schematic</text>

      <Beam site={siteA} from={from} to={to} progress={beamProgress} />
      <Beam site={siteB} from={from} to={to} progress={beamProgress} />
      <CellSite at={siteA} />
      <CellSite at={siteB} />
      <text x={siteA.x} y={35} textAnchor="middle" fontSize={25} fontWeight={650}>Site A</text>
      <text x={505} y={175} fontSize={25} fontWeight={650}>Site B</text>

      <path d={observed} stroke={PALETTE.blue} strokeWidth={5} fill="none" strokeLinecap="round" />
      <path d={extrapolation} clipPath={`url(#${clipId})`} stroke={PALETTE.teal} strokeWidth={5}
        strokeDasharray="10 10" fill="none" strokeLinecap="round" />
      {fixes.slice(0, latestIndex + 1).map(({ x, y }, i) => (
        <circle key={x} cx={x} cy={y} r={i === latestIndex ? 10 : 8}
          fill={PALETTE.blue} stroke={PALETTE.card} strokeWidth={3} />
      ))}
      {frame < gapFrame && (
        <g transform={`translate(${latest.x} ${latest.y + 23})`}>
          <path d="M0-10V0" stroke={PALETTE.blue} strokeWidth={2.5} />
          <rect x={-8} width={16} height={22} rx={4} fill={PALETTE.card} stroke={PALETTE.ink} strokeWidth={2.5} />
          <path d="M-2 17H2" stroke={PALETTE.ink} strokeWidth={2} strokeLinecap="round" />
        </g>
      )}
      <g opacity={gap}>
        <path d="M274 132V146" stroke={PALETTE.muted} strokeWidth={2} />
        <text x={last.x} y={172} textAnchor="middle" fontSize={25} fontWeight={650}>Last fix</text>
      </g>
      <g opacity={showForecast}>
        <path d="M465 76V92" stroke={PALETTE.teal} strokeWidth={2} />
        <Diamond at={forecast} />
        <text x={forecast.x} y={69} textAnchor="middle" fontSize={25} fontWeight={650} fill={PALETTE.teal}>One-step forecast</text>
      </g>

      <path d="M8 201H592" stroke={PALETTE.border} strokeWidth={2} />
      {frame >= resultFrame ? <Measurements /> : (
        <g fontSize={29} fontWeight={630}>
          <path d="M28 267H66" stroke={PALETTE.blue} strokeWidth={5} strokeLinecap="round" />
          <circle cx={47} cy={267} r={8} fill={PALETTE.blue} stroke={PALETTE.card} strokeWidth={2} />
          <text x={81} y={276}>Reported fixes</text>
          <g opacity={showForecast}>
            <path d="M320 267H363" stroke={PALETTE.teal} strokeWidth={5} strokeDasharray="7 8" strokeLinecap="round" />
            <Diamond at={{ x: 342, y: 267 }} />
            <text x={379} y={276} fill={PALETTE.teal}>Forecast only</text>
          </g>
        </g>
      )}
    </SummaryFilm>
  );
};
