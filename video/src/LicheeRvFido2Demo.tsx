import React from 'react';
import { useCurrentFrame } from 'remotion';
import { SummaryFilm } from './SummaryFilm';
import { FONT_MONO, PALETTE, phase } from './theme';

export const LICHEERV_FIDO2_DURATION = 555;

const pins = Array.from({ length: 16 }, (_, i) => 553 + i * 39);
const traces = [
  'M528 343h69l46-46h79l22 22h38', 'M528 351h73l46-46h70l22 22h43',
  'M528 380h73l44 44h78l19-19h40', 'M528 388h68l44 44h87l19-19h36',
  'M855 294v-29l29-29h89', 'M863 294v-25l26-25h84',
  'M938 323h35l29-29h72', 'M938 331h39l29-29h68',
  'M935 387h62l41 41h46', 'M935 395h58l41 41h50',
  'M844 437v27l24 24h104', 'M852 437v23l20 20h100',
];

const Board: React.FC<{ press: number }> = ({ press }) => (
  <g>
    <defs>
      <linearGradient id="nano-pcb" x2=".7" y2="1">
        <stop stopColor="#354346" /><stop offset="1" stopColor="#182326" />
      </linearGradient>
      <linearGradient id="nano-shell" x2=".12" y2="1">
        <stop stopColor="#8d999b" /><stop offset=".19" stopColor="#edf0ed" />
        <stop offset=".67" stopColor="#b9c1bf" /><stop offset="1" stopColor="#768285" />
      </linearGradient>
    </defs>
    <rect x="492" y="172" width="728" height="387" rx="19" fill="#121b1c" />
    <rect x="492" y="162" width="728" height="387" rx="19" fill="url(#nano-pcb)" stroke="#566663" strokeWidth="3" />
    {pins.map(x => (
      <g key={x} fill="#151e21" stroke="#c2a86e" strokeWidth="5">
        <circle cx={x} cy="183" r="7.5" /><circle cx={x} cy="527" r="7.5" />
      </g>
    ))}
    <g fill="none" stroke="#77877d" strokeWidth="2.4" opacity=".72">
      {traces.map(d => <path key={d} d={d} />)}
    </g>
    <text x="545" y="278" fill="#eff1de" fontSize="69" fontWeight="650" letterSpacing="-1">LicheeRV Nano</text>
    <rect x="523" y="299" width="47" height="109" rx="3" fill="#11191b" />
    <rect x="481" y="306" width="71" height="106" rx="7" fill="url(#nano-shell)" stroke="#e2e4d9" strokeWidth="2" />
    <path d="M496 315v87 M539 315v15m0 58v15" stroke="#637073" strokeWidth="4" />

    <rect x="781" y="286" width="163" height="163" rx="9" fill="#101819" stroke="#8a938e" strokeWidth="2" />
    <rect x="791" y="296" width="143" height="143" rx="4" fill="#343c3d" />
    <circle cx="806" cy="311" r="4" fill="#9faaa4" />
    <g fill="#b5b8a9" stroke="#313534" strokeWidth="3">
      <path d="M652 336h32v13h-32z M652 357h32v13h-32z M652 378h32v13h-32z" />
      <path d="M986 350h22v11h-22z M1019 350h22v11h-22z" />
      <rect x="1017" y="250" width="59" height="25" rx="7" />
    </g>
    <g strokeWidth="3">
      <rect x="1084" y="383" width="79" height="82" rx="8" fill="url(#nano-shell)" stroke="#0e191d" />
      <circle cx="1124" cy="426" r="25" fill="#202526" stroke="#757c76" />
      <circle cx="1124" cy={419 + 6 * press} r={24 - 2 * press} fill="#444b4a" stroke="#b3bab2" />
    </g>
    <text x="1123" y="364" textAnchor="middle" fill="#f0f0df" fontFamily={FONT_MONO} fontSize="74" fontWeight="650">USER</text>
  </g>
);

// Three successive requests over the same physical USB connection.
const trials = [
  { title: '1 · Registration', request: 32, arrive: 57, approve: 85, reply: 99, accepted: 126 },
  { title: '2 · Authentication', request: 173, arrive: 196, approve: 224, reply: 238, accepted: 265 },
  { title: '3 · Authentication after restart', request: 373, arrive: 397, approve: 426, reply: 444, accepted: 476 },
] as const;

export const LicheeRvFido2Demo: React.FC = () => {
  const frame = useCurrentFrame();
  const step = frame < 155 ? 0 : frame < 316 ? 1 : 2;
  const { title, request, arrive, approve, reply, accepted } = trials[step];
  const restarting = step === 2 && frame < 362;
  const sending = frame >= request && frame < arrive;
  const returning = frame >= reply && frame < accepted;
  const verified = frame >= accepted;
  const waiting = frame >= arrive && frame < reply;
  const touch = phase(frame, approve, approve + 4) * (1 - phase(frame, reply - 5, reply + 1));
  const finger = phase(frame, approve - 9, approve + 4) * (1 - phase(frame, reply - 3, reply + 10));
  const packet = returning ? 1 - phase(frame, reply, accepted) : phase(frame, request, arrive);
  const caption =
    step === 0 ? 'Register over USB. A physical USER press approves the request.' :
    step === 1 ? 'Press USER again. The host verifies the assertion and reads counter 1.' :
    restarting ? 'Restart the authenticator process, not the board. It reloads the SD vault.' :
    !verified ? 'Authenticate with the same credential and press USER a third time.' :
    'The host verifies the new assertion. The counter advances from 1 to 2.';
  const status =
    verified ? [step === 0 ? 'Attestation' : 'Assertion', 'verified'] :
    returning ? ['Checking', 'reply'] :
    waiting ? ['Waiting for', 'USER press'] :
    sending ? ['Sending', 'request'] :
    restarting ? ['Waiting for', 'key process'] :
    ['USB key', 'connected'];

  return (
    <SummaryFilm name="LicheeRV Nano FIDO2" topic="Physical USB test · Not certified" caption={caption}>
      <text x="22" y="46" fontSize="33" fontWeight="680">{title}</text>
      <path d="M240 173H334" fill="none" stroke="#687174" strokeWidth="10" />
      <path d="M240 170H334" fill="none" stroke="#a1aaab" strokeWidth="2" />
      <text x="291" y="146" textAnchor="middle" fontSize="23" fontFamily={FONT_MONO} fill={PALETTE.muted}>USB</text>
      <rect x="22" y="93" width="230" height="146" rx="15" fill={PALETTE.card} stroke={PALETTE.border} strokeWidth="2" />
      <path d="M23 143H251" stroke={PALETTE.border} strokeWidth="2" />
      <text x="41" y="128" fontSize="26" fontWeight="580" fill={PALETTE.muted}>Test verifier</text>
      {verified && <path d="m212 119 8 8 17-19" fill="none" stroke={PALETTE.teal} strokeWidth="4" strokeLinecap="round" strokeLinejoin="round" />}
      <text x="41" y="182" fontSize="32" fontWeight="660">{status[0]}</text>
      <text x="41" y="218" fontSize="32" fontWeight="660">{status[1]}</text>

      <g transform="translate(326 92) scale(.34) translate(-492 -162)">
        <Board press={touch} />
      </g>
      {waiting && (
        <circle cx="541" cy="180" r={17 + 3 * touch} fill="none" stroke="#A4BBFF" strokeWidth="3.5" />
      )}
      {finger > 0 && (
        <g opacity={finger} transform={`translate(${541 + 20 * (1 - finger)} ${179 + 29 * (1 - finger) + 2 * touch}) rotate(-27)`}>
          <path d="M-8 50V10c0-7 3-10 8-10s8 4 8 10l1 17 11 23Z" fill="#d6aa8d" stroke="#684d42" strokeWidth="1.5" />
          <path d="M-4 11c-1-4 1-7 4-7s5 2 5 7v5H-4Z" fill="#edd0b7" stroke="#95705e" />
        </g>
      )}
      {(sending || returning) && (
        <g transform={`translate(${260 + 58 * packet} 173) scale(${returning ? -1 : 1} 1)`}>
          {returning
            ? <path d="m0-14 14 14-14 14-14-14Z" fill="#49D9B9" stroke="#606060" strokeWidth="2.5" />
            : <circle r="13" fill="#A4BBFF" stroke="#606060" strokeWidth="2.5" />}
          <path d="M-5 0H5 M1-4l4 4-4 4" fill="none" stroke="#242424" strokeWidth="2.5" strokeLinecap="round" strokeLinejoin="round" />
        </g>
      )}

      <rect x="22" y="260" width="552" height="61" rx="13" fill={PALETTE.card} stroke={PALETTE.border} strokeWidth="2" />
      <text x="43" y="299" fontSize="28" fontWeight="620">
        {restarting ? 'Reloading SD test vault' : frame >= 265 ? 'Signature counter' : `USER press ${step + 1} of 3`}
      </text>
      {frame >= 265 && !restarting && (
        <text x="550" y="301" textAnchor="end" fontSize="34" fontWeight="680" fontFamily={FONT_MONO} fill={step === 2 && verified ? PALETTE.teal : PALETTE.ink}>
          {step === 2 && verified ? '1 → 2' : '1'}
        </text>
      )}
    </SummaryFilm>
  );
};
