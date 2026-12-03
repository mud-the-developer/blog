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

export const LicheeRvFido2Demo: React.FC = () => {
  const frame = useCurrentFrame();
  const restarted = frame >= 366;
  const request = restarted ? 385 : 120;
  const arrive = restarted ? 401 : 144;
  const approve = restarted ? 412 : 217;
  const reply = restarted ? 421 : 228;
  const accepted = restarted ? 437 : 248;
  const sending = frame >= request && frame < arrive;
  const returning = frame >= reply && frame < accepted;
  const signed = frame >= accepted;
  const waiting = frame >= arrive && frame < reply;
  const touch = phase(frame, approve, approve + 5) * (1 - phase(frame, reply, reply + 6));
  const finger = phase(frame, approve - 11, approve + 2) * (1 - phase(frame, reply, reply + 10));
  const packet = returning ? 1 - phase(frame, reply, accepted) : phase(frame, request, arrive);
  const caption =
    frame < 120 ? 'A LicheeRV Nano board becomes a USB key for signing in.' :
    frame < 240 ? 'A browser request waits for a physical USER press.' :
    frame < 366 ? 'After approval, the key returns a signed response.' :
    'After its process restarted, the key signed a fresh request.';
  const status =
    signed ? ['Signed', 'response'] :
    returning ? ['Returning', 'response'] :
    waiting ? ['Awaiting', 'approval'] :
    sending ? [restarted ? 'New' : 'Browser', 'request'] :
    restarted ? ['Ready for', 'new request'] :
    ['USB key', 'connected'];

  return (
    <SummaryFilm name="LicheeRV Nano FIDO2" topic="Research key / not FIDO-certified" caption={caption}>
      <path d="M258 159H332" fill="none" stroke="#687174" strokeWidth="11" />
      <path d="M259 156H332" fill="none" stroke="#a1aaab" strokeWidth="2" />
      <rect x="22" y="70" width="240" height="154" rx="15" fill={PALETTE.card} stroke={PALETTE.border} strokeWidth="2" />
      <path d="M23 120H261" stroke={PALETTE.border} strokeWidth="2" />
      <text x="43" y="104" fontSize="26" fontWeight="560" fill={PALETTE.muted}>
        {restarted ? 'USB test host' : 'Browser'}
      </text>
      {signed && <path d="m220 97 8 9 18-21" fill="none" stroke={PALETTE.teal} strokeWidth="4" strokeLinecap="round" strokeLinejoin="round" />}
      <text x="43" y="162" fontSize="32" fontWeight="650">{status[0]}</text>
      <text x="43" y="200" fontSize="32" fontWeight="650">{status[1]}</text>

      <text x="450" y="65" textAnchor="middle" fontSize="25" fontWeight="590" fill={PALETTE.muted}>
        {restarted ? 'Key process restarted' : 'Research key'}
      </text>
      <g transform="translate(326 92) scale(.34) translate(-492 -162)">
        <Board press={touch} />
      </g>
      {waiting && touch === 0 && (
        <circle cx="541" cy="180" r="17" fill="none" stroke="#e7cd80" strokeWidth="2.5" />
      )}
      {finger > 0 && (
        <g opacity={finger} transform={`translate(${541 + 20 * (1 - finger)} ${179 + 29 * (1 - finger) + 2 * touch}) rotate(-27)`}>
          <path d="M-8 50V10c0-7 3-10 8-10s8 4 8 10l1 17 11 23Z" fill="#d6aa8d" stroke="#684d42" strokeWidth="1.5" />
          <path d="M-4 11c-1-4 1-7 4-7s5 2 5 7v5H-4Z" fill="#edd0b7" stroke="#95705e" />
        </g>
      )}
      {(sending || returning) && (
        <g transform={`translate(${268 + 52 * packet} 159) scale(${returning ? -1 : 1} 1)`}>
          <circle r="12" fill={PALETTE.card} stroke={returning ? PALETTE.teal : PALETTE.blue} strokeWidth="2.5" />
          <path d="M-5 0H5 M1-4l4 4-4 4" fill="none" stroke={returning ? PALETTE.teal : PALETTE.blue} strokeWidth="2.5" strokeLinecap="round" strokeLinejoin="round" />
        </g>
      )}

      {restarted && (
        <g>
          <rect x="22" y="260" width="552" height="60" rx="13" fill={PALETTE.card} stroke={PALETTE.border} strokeWidth="2" />
          <text x="43" y="299" fontSize="28" fontWeight="600">Signature counter</text>
          <text x="550" y="301" textAnchor="end" fontSize="34" fontWeight="680" fontFamily={FONT_MONO}
            fill={signed ? PALETTE.teal : PALETTE.ink}>{signed ? '1 → 2' : '1'}</text>
        </g>
      )}
    </SummaryFilm>
  );
};
