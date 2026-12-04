import React from 'react';
import { useCurrentFrame } from 'remotion';
import measurements from '../../static/media/mwc26-kit/v3/measurements.json';
import { SummaryFilm } from './SummaryFilm';
import { PALETTE, phase } from './theme';

export const MWC26_DURATION = 528;

const throughput = measurements.rows.find((row) => row.scenario === 'Irregular UE reports' && row.metric === 'throughput');
if (!throughput) throw new Error('MWC 2026 figure kit is missing the throughput measurement for irregular UE reports.');
const { conventional, predictive, unit } = throughput;

const contextFrame = 94;
const forecastFrame = 183;
const steerFrame = 269;
const resultFrame = 396;

type Point = { x: number; y: number };

// Unscaled marks explain one missing-report decision. They are not position samples.
const earlierFixes = [{ x: 50, y: 175 }, { x: 103, y: 161 }] as const;
const last = { x: 179, y: 153 };
const forecast = { x: 455, y: 153 };
const siteA = { x: 295, y: 97 };
const siteB = { x: 295, y: 219 };

function ProactiveBeam({ site, turn }: { site: Point; turn: number }) {
  const oldAngle = Math.atan2(last.y - site.y, last.x - site.x);
  const newAngle = Math.atan2(forecast.y - site.y, forecast.x - site.x);
  const angle = oldAngle + (newAngle - oldAngle) * turn;
  const oldRange = Math.hypot(last.x - site.x, last.y - site.y);
  const range = oldRange + (Math.hypot(forecast.x - site.x, forecast.y - site.y) - oldRange) * turn;
  return (
    <g transform={`translate(${site.x} ${site.y}) rotate(${angle * 180 / Math.PI})`}>
      <path d={`M14 -3L${range - 15} -15Q${range + 5} 0 ${range - 15} 15L14 3Z`}
        fill={PALETTE.teal} fillOpacity=".16" stroke={PALETTE.teal} strokeWidth={2.5} />
      <path d={`M14 0H${range - 10}`} stroke={PALETTE.teal} strokeWidth={3} />
    </g>
  );
}

function CellSite({ at, label, below = false }: { at: Point; label: string; below?: boolean }) {
  return (
    <g transform={`translate(${at.x} ${at.y})`}>
      <rect x={-13} y={-13} width={26} height={26} rx={6} fill={PALETTE.card} stroke={PALETTE.ink} strokeWidth={3} />
      <circle r={4} fill={PALETTE.ink} />
      <text y={below ? 39 : -22} textAnchor="middle" fontSize={28} fontWeight={680}>{label}</text>
    </g>
  );
}

function PromptContext() {
  return (
    <g textAnchor="middle" fontSize={28} fontWeight={650}>
      <rect x={24} y={281} width={169} height={42} rx={8} fill={PALETTE.card} stroke={PALETTE.border} strokeWidth={2} />
      <rect x={225} y={281} width={158} height={42} rx={8} fill={PALETTE.card} stroke={PALETTE.border} strokeWidth={2} />
      <rect x={449} y={281} width={127} height={42} rx={8} fill={PALETTE.card} stroke={PALETTE.navy} strokeWidth={2.5} />
      <text x={109} y={312}>Guidance</text>
      <text x={209} y={312} fill={PALETTE.muted}>+</text>
      <text x={304} y={312}>Reports</text>
      <path d="M394 302H437m-10 -8 10 8-10 8" fill="none" stroke={PALETTE.navy} strokeWidth={3.5} />
      <text x={512} y={312} fill={PALETTE.navy}>LLM</text>
    </g>
  );
}

function WorkedForecast({ frame }: { frame: number }) {
  const forecasting = frame >= forecastFrame;
  const turning = frame >= steerFrame;
  const forecastReveal = phase(frame, forecastFrame, forecastFrame + 28);
  const turn = phase(frame, steerFrame, steerFrame + 47);
  const forecastX = last.x + (forecast.x - last.x) * forecastReveal;
  return (
    <>
      <rect x={8} y={7} width={584} height={326} rx={18} fill={PALETTE.card} stroke={PALETTE.border} strokeWidth={2} />
      <text x={24} y={42} fontSize={27} fill={PALETTE.muted}>Schematic</text>
      <text x={575} y={42} fontSize={29} fontWeight={680} textAnchor="end">No new fix</text>

      <path d={`M${siteA.x} ${siteA.y}L${last.x} ${last.y}L${siteB.x} ${siteB.y}`}
        fill="none" stroke={PALETTE.muted} strokeWidth={3.5} strokeDasharray="7 8" />
      {turning && turn > 0 && <>
        <ProactiveBeam site={siteA} turn={turn} />
        <ProactiveBeam site={siteB} turn={turn} />
      </>}
      {forecasting && (
        <path d={`M${last.x + 14} ${last.y}H${Math.max(last.x + 14, forecastX - 13)}`}
          stroke={PALETTE.teal} strokeWidth={3} strokeDasharray="3 10" strokeLinecap="round" />
      )}
      <CellSite at={siteA} label="BS A" />
      <CellSite at={siteB} label="BS B" below />
      {earlierFixes.map(({ x, y }) => (
        <circle key={x} cx={x} cy={y} r={7} fill={PALETTE.navy} />
      ))}
      <circle cx={last.x} cy={last.y} r={12} fill={PALETTE.card} stroke={PALETTE.navy} strokeWidth={4} />
      <circle cx={last.x} cy={last.y} r={5} fill={PALETTE.navy} />
      <text x={last.x} y={199} fontSize={28} fontWeight={670} textAnchor="middle" fill={PALETTE.navy}>Last fix</text>
      <g opacity={forecastReveal}>
        <path transform={`translate(${forecast.x} ${forecast.y})`} d="M0-13 13 0 0 13-13 0Z"
          fill={PALETTE.card} stroke={PALETTE.teal} strokeWidth={4} strokeLinejoin="round" />
        <path d={`M${forecast.x} 94V134`} fill="none" stroke={PALETTE.teal} strokeWidth="2" />
        <text x={forecast.x} y={83} fontSize={27} fontWeight={680} textAnchor="middle" fill={PALETTE.teal}>1-step forecast</text>
      </g>

      <path d="M8 271H592V314Q592 333 573 333H27Q8 333 8 314Z"
        fill={PALETTE.cardSoft} stroke={PALETTE.border} strokeWidth={2} />
      {turning ? (
        <g fontSize={27} fontWeight={680}>
          <text x={26} y={311}>Reactive · 34 ms</text>
          <text x={573} y={311} textAnchor="end" fill={PALETTE.teal}>Predictive · 1,475 ms</text>
        </g>
      ) : frame >= contextFrame ? <PromptContext /> : (
        <text x={26} y={311} fontSize={29} fontWeight={660}>Reactive aim: last reported fix</text>
      )}
    </>
  );
}

function Measurements() {
  return (
    <>
      <rect x={8} y={7} width={584} height={326} rx={18} fill={PALETTE.card} stroke={PALETTE.border} strokeWidth={2} />
      <text x={29} y={48} fontSize={28} fill={PALETTE.muted}>VIAVI RSG · Simulation</text>
      <text x={29} y={99} fontSize={44} fontWeight={720}>Downlink throughput</text>
      <text x={29} y={140} fontSize={29} fill={PALETTE.muted}>Irregular UE reports</text>
      {[
        { x: 26, label: 'Conventional', value: conventional, ink: PALETTE.ink },
        { x: 310, label: 'Predictive', value: predictive, ink: PALETTE.teal },
      ].map(({ x, label, value, ink }) => (
        <g key={label} transform={`translate(${x} 0)`}>
          <rect y={166} width={264} height={143} rx={13} fill={PALETTE.cardSoft} stroke={PALETTE.border} strokeWidth={2} />
          <text x={18} y={213} fontSize={31} fontWeight={660}>{label}</text>
          <text x={18} y={274} fontSize={44} fontWeight={740} fill={ink}>
            {value}<tspan dx={9} fontSize={29} fontWeight={620}>{unit}</tspan>
          </text>
        </g>
      ))}
    </>
  );
}

export const Mwc26AiRanDemo: React.FC = () => {
  const frame = useCurrentFrame();
  const caption = frame < contextFrame ? 'During a reporting gap, reactive steering aims at the last fix.'
    : frame < forecastFrame ? 'The LLM combines recent network reports with offline guidance.'
    : frame < steerFrame ? 'It forecasts one step ahead. That forecast is not a new report.'
    : frame < resultFrame ? 'Both sites aim ahead. Times show inference per decision.'
    : 'With irregular reports, simulated downlink rose to 16.45 Mbps.';
  return (
    <SummaryFilm name="MWC 2026" topic="Predictive beam steering" caption={caption}>
      {frame < resultFrame ? <WorkedForecast frame={frame} /> : <Measurements />}
    </SummaryFilm>
  );
};
