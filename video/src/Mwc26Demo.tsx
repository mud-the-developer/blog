import React from 'react';
import { useCurrentFrame } from 'remotion';
import measurements from '../../static/media/mwc26-kit/measurements.json';
import { DemoStage, PALETTE, phase, useCompactDemo } from './theme';

export const MWC26_DURATION = 240;

const throughput = measurements.rows.find((row) => row.scenario === 'Irregular UE reports' && row.metric === 'throughput');
if (!throughput) throw new Error('MWC’26 figure kit is missing the throughput measurement for irregular UE reports.');
const { scenario, conventional, predictive, unit } = throughput;

const arrivals = [0, 19, 42, 64];
const gapFrame = 78;
const forecastFrame = 110;
const steerFrame = 142;
const steeredFrame = 170;
const resetFrame = 222;

type Point = { x: number; y: number };
type MapLayout = {
  entrance: string;
  fixes: readonly [Point, Point, Point, Point];
  links: readonly [string, string, string];
  forecast: Point;
  extrapolate: string;
  exit: string;
  sites: readonly [Point, Point];
  lastLabel: Point;
  forecastLabelY: number;
};

// The two drawings share the same sequence, not a rescaled camera. Positions and
// frame timings are schematic, not VIAVI telemetry or a subsequent observed fix.
const phone: MapLayout = {
  entrance: 'M-25 328 C27 333 60 324 93 303',
  fixes: [{ x: 93, y: 303 }, { x: 168, y: 271 }, { x: 244, y: 252 }, { x: 330, y: 207 }],
  links: ['C119 284 137 281 168 271', 'C197 259 222 263 244 252', 'C277 238 293 219 330 207'],
  forecast: { x: 466, y: 187 },
  extrapolate: 'C374 188 414 179 466 187',
  exit: 'C539 197 566 233 665 199',
  sites: [{ x: 126, y: 165 }, { x: 475, y: 280 }],
  lastLabel: { x: 321, y: 296 },
  forecastLabelY: 143,
};

const wide: MapLayout = {
  entrance: 'M-35 415 C52 411 104 385 164 354',
  fixes: [{ x: 164, y: 354 }, { x: 310, y: 308 }, { x: 463, y: 293 }, { x: 633, y: 260 }],
  links: ['C213 329 249 317 310 308', 'C371 298 417 307 463 293', 'C525 275 566 273 633 260'],
  forecast: { x: 880, y: 221 },
  extrapolate: 'C733 240 788 226 880 221',
  exit: 'C1037 214 1102 275 1315 201',
  sites: [{ x: 346, y: 173 }, { x: 889, y: 355 }],
  lastLabel: { x: 620, y: 354 },
  forecastLabelY: 169,
};

const terrain = {
  land: 'light-dark(#E9EBED, #1D1D20)',
  parcel: 'light-dark(#E0E3E6, #252528)',
  contour: 'light-dark(#DBDFE3, #2D2D31)',
  roadEdge: 'light-dark(#C9CED4, #3E4147)',
  road: 'light-dark(#FCFCFD, #292B30)',
  lane: 'light-dark(#DCE0E4, #3A3C41)',
  array: 'light-dark(#E8EBED, #303137)',
};

function move({ x, y }: Point) {
  return `M${x} ${y}`;
}

function MapGround({ compact, road }: { compact: boolean; road: string }) {
  return (
    <g clipPath="url(#mwc-map)" fill="none" strokeLinecap="round" strokeLinejoin="round">
      {compact ? <>
        <path d="M-15 119H52Q71 147 63 187L25 258L-15 256Z M655 257C571 256 550 270 527 301L494 403H655Z"
          fill={terrain.land} />
        <path d="M34 112Q57 159 40 198L-11 285 M648 277Q556 272 543 327L525 404 M651 295Q579 293 561 335L545 404"
          stroke={terrain.contour} strokeWidth={2} />
        <path d="M153 354Q201 321 246 326L278 329Q299 332 325 353" stroke={terrain.parcel} strokeWidth={9} />
        <path d="M582 124L616 131L610 155L576 148Z M626 133L650 138L645 163L620 159Z"
          fill={terrain.parcel} />
      </> : <>
        <path d="M-20 184C65 178 147 206 202 253L214 279C117 319 53 389-20 401Z M1310 321C1159 307 1102 350 1057 426L1024 531H1310Z"
          fill={terrain.land} />
        <path d="M-15 203Q105 203 184 264 M-15 225Q90 225 155 274 M1308 352C1165 338 1120 366 1086 434L1054 534 M1308 373C1181 356 1139 394 1109 452L1084 534"
          stroke={terrain.contour} strokeWidth={3} />
        <path d="M75 452Q144 405 220 395L357 381Q413 377 455 405L527 455" stroke={terrain.parcel} strokeWidth={15} />
        <path d="M1062 140L1130 152L1124 180L1056 169Z M1145 155L1206 166L1200 194L1138 183Z M1221 169L1270 177L1263 205L1215 197Z"
          fill={terrain.parcel} />
      </>}
      <path d={road} stroke={terrain.roadEdge} strokeWidth={compact ? 39 : 55} />
      <path d={road} stroke={terrain.road} strokeWidth={compact ? 35 : 50} />
      <path d={road} stroke={terrain.lane} strokeWidth={2} strokeDasharray={compact ? '8 10' : '12 12'} />
    </g>
  );
}

function Beam({ site, from, to, progress }: { site: Point; from: Point; to: Point; progress: number }) {
  const start = Math.atan2(from.y - site.y, from.x - site.x);
  const end = Math.atan2(to.y - site.y, to.x - site.x);
  const turn = Math.atan2(Math.sin(end - start), Math.cos(end - start));
  const startRange = Math.hypot(from.x - site.x, from.y - site.y);
  const range = startRange + (Math.hypot(to.x - site.x, to.y - site.y) - startRange) * progress;
  const shoulder = Math.min(20, range * 0.13);
  return (
    <g transform={`translate(${site.x} ${site.y}) rotate(${(start + turn * progress) * 180 / Math.PI})`} fill={PALETTE.teal}>
      <path d={`M18 -4 Q${range * 0.5} ${-shoulder * 0.7} ${range - 12} ${-shoulder}
        Q${range + 5} 0 ${range - 12} ${shoulder} Q${range * 0.5} ${shoulder * 0.7} 18 4Z`} opacity={0.15} />
      <path d={`M21 0H${range - 7}`} stroke={PALETTE.teal} strokeWidth={3.5} strokeLinecap="round" opacity={0.7} />
    </g>
  );
}

function CellSite({ at, label, below, compact }: { at: Point; label: string; below: boolean; compact: boolean }) {
  return (
    <g transform={`translate(${at.x} ${at.y})`}>
      <rect x={-23} y={-23} width={46} height={46} rx={9} fill={terrain.array} stroke={terrain.roadEdge} strokeWidth={2} />
      <path d="M0-13V0L-12 8 M0 0L12 8 M-9-13H9 M-16 0L-8 14 M16 0L8 14"
        fill="none" stroke={PALETTE.ink} strokeWidth={4} strokeLinecap="round" strokeLinejoin="round" />
      <circle r={3.5} />
      <text y={below ? 53 : -31} textAnchor="middle" fontSize={compact ? 27 : 31} fontWeight={550} fill={PALETTE.muted}>
        {label}
      </text>
    </g>
  );
}

function Measurements({ compact }: { compact: boolean }) {
  const left = compact ? 34 : 66;
  const right = compact ? 606 : 1214;
  // Keep the values clear of the native player controls, including at 320px.
  const y = compact ? 352 : 454;
  const rows = [
    { x: compact ? left : 555, label: 'Conventional', value: conventional, ink: PALETTE.ink },
    { x: compact ? 337 : 891, label: 'Predictive', value: predictive, ink: PALETTE.teal },
  ];
  return (
    <g transform={`translate(0 ${y})`}>
      <path d={`M${left} 0H${right}`} stroke={terrain.roadEdge} strokeWidth={2} />
      <text x={left} y={compact ? 30 : 43} fontSize={compact ? 30 : 36} fontWeight={650}>
        {compact ? 'Measured VIAVI downlink' : 'Measured VIAVI'}
        {!compact && <tspan x={left} dy={41}>downlink throughput</tspan>}
      </text>
      <path d={compact ? 'M316 44V110' : 'M854 23V98'} stroke={terrain.roadEdge} strokeWidth={2} />
      {rows.map(({ x, label, value, ink }) => (
        <g key={label} transform={`translate(${x} 0)`}>
          <text y={compact ? 63 : 39} fontSize={compact ? 28 : 32} fontWeight={550} fill={PALETTE.muted}>{label}</text>
          <text y={compact ? 111 : 95} fontSize={compact ? 53 : 60} fontWeight={700} letterSpacing={-1.5} fill={ink}>
            {value}<tspan dx={9} fontSize={compact ? 27 : 31} fontWeight={550} letterSpacing={0}>{unit}</tspan>
          </text>
        </g>
      ))}
    </g>
  );
}

export const Mwc26AiRanDemo: React.FC = () => {
  const frame = useCurrentFrame();
  const compact = useCompactDemo();
  const layout = compact ? phone : wide;
  const { fixes, links, forecast, sites, lastLabel, forecastLabelY } = layout;
  let latestIndex = 0;
  while (latestIndex + 1 < arrivals.length && frame >= arrivals[latestIndex + 1]) latestIndex++;
  const latest = fixes[latestIndex];
  const last = fixes[3];
  const observed = move(fixes[0]) + links.slice(0, latestIndex).join('');
  const extrapolated = move(last) + layout.extrapolate;
  const road = layout.entrance + links.join('') + layout.extrapolate + layout.exit;
  const entry = phase(frame, 0, 10);
  const fade = entry * (1 - phase(frame, resetFrame, MWC26_DURATION - 1));
  const gap = phase(frame, gapFrame, gapFrame + 7);
  const predict = phase(frame, forecastFrame, forecastFrame + 24);
  const steer = phase(frame, steerFrame, steeredFrame);
  const beamFollow = phase(frame, arrivals[latestIndex], arrivals[latestIndex] + 13);
  const pulse = phase(frame, arrivals[latestIndex], arrivals[latestIndex] + 17);
  const headX = compact ? 34 : 66;
  const headY = compact ? 92 : 106;
  const r = compact ? 15 : 18;

  return (
    <DemoStage>
      <defs>
        <clipPath id="mwc-map">
          <rect x={0} y={compact ? 113 : 124} width={compact ? 640 : 1280} height={compact ? 237 : 321} />
        </clipPath>
        <mask id="mwc-extrapolate">
          <path d={extrapolated} pathLength={1} stroke="white" strokeWidth={14} strokeDasharray={`${predict} 1`}
            fill="none" />
        </mask>
      </defs>
      <text x={headX} y={compact ? 43 : 48} fontSize={compact ? 27 : 30} fontWeight={600}
        fill={PALETTE.muted}>{scenario} · schematic</text>
      <g opacity={fade} fontSize={compact ? 48 : 58} fontWeight={700} letterSpacing={-1.6}>
        <text x={headX} y={headY} opacity={1 - phase(frame, gapFrame - 6, gapFrame)}>Position reports arrive</text>
        <text x={headX} y={headY} opacity={gap}>No new reports</text>
      </g>

      <MapGround compact={compact} road={road} />
      <g opacity={fade}>
        {sites.map((site, i) => (
          <Beam key={i} site={site} from={frame < steerFrame ? fixes[Math.max(0, latestIndex - 1)] : last}
            to={frame < steerFrame ? latest : forecast} progress={frame < steerFrame ? beamFollow : steer} />
        ))}
        <path d={observed} stroke={PALETTE.ink} strokeWidth={compact ? 5 : 6}
          strokeLinecap="round" fill="none" />
        {fixes.slice(0, latestIndex + 1).map(({ x, y }, i) => (
          <circle key={i} cx={x} cy={y} r={i === latestIndex ? 12 : 8} fill={PALETTE.ink}
            stroke={terrain.road} strokeWidth={3} />
        ))}
        {pulse < 1 && <circle cx={latest.x} cy={latest.y} r={14 + 19 * pulse}
          fill="none" stroke={PALETTE.ink} strokeWidth={3} opacity={(1 - pulse) * 0.58} />}

        <g opacity={gap}>
          <path d={`M${last.x} ${last.y + 19}V${lastLabel.y - 36}H${lastLabel.x}`}
            fill="none" stroke={PALETTE.muted} strokeWidth={2.5} strokeLinecap="round" />
          <text x={lastLabel.x} y={lastLabel.y} textAnchor="middle" fontSize={compact ? 30 : 36}
            fontWeight={650}>Last report</text>
        </g>
        {predict > 0 && <>
          <path d={extrapolated} mask="url(#mwc-extrapolate)" fill="none" stroke={PALETTE.teal}
            strokeWidth={compact ? 6 : 7} strokeDasharray={compact ? '8 10' : '11 12'} strokeLinecap="round" />
          <g opacity={phase(frame, forecastFrame + 13, forecastFrame + 24)} fill={PALETTE.teal}>
            <path d={`M${forecast.x} ${forecastLabelY + 10}V${forecast.y - r - 6}`}
              stroke={PALETTE.teal} strokeWidth={2.5} strokeLinecap="round" />
            <path transform={`translate(${forecast.x} ${forecast.y})`} d={`M0 ${-r}L${r} 0L0 ${r}L${-r} 0Z`}
              fill={terrain.road} stroke={PALETTE.teal} strokeWidth={5} strokeLinejoin="round" />
            <text x={forecast.x} y={forecastLabelY} textAnchor="middle" fontSize={compact ? 30 : 36}
              fontWeight={650}>1-step forecast</text>
          </g>
        </>}
      </g>
      <CellSite at={sites[0]} label="Cell site A" below={false} compact={compact} />
      <CellSite at={sites[1]} label="Cell site B" below compact={compact} />
      <Measurements compact={compact} />
    </DemoStage>
  );
};
