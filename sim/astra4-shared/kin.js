// The rocket's math. One input: mission time. Altitude, speed, thrust, chamber pressure, turbopump rpm and spin
// angle are integrated once at load into typed arrays; render() only ever reads them, so the film, the live page and
// the score can never drift. Numbers are a self-consistent model of a 16 t Astra-4-class vehicle built from the seed
// BOM (single in-house turbo-pump first-stage engine per ASSET-059) — a suborbital test profile, labelled as such.
import {clamp01} from 'teardown-kit/util.js';

export const V = {
  m0: 16000, // kg at ignition
  dry1: 2400, // first stage dry, kg
  prop1: 10800, // first stage propellant, kg (LOX + RP-1 at O/F 2.22)
  lox1: 7450,
  rp11: 3350,
  wet2: 2800, // upper stage wet, kg
  prop2: 1600,
  lox2: 1100,
  dry2: 1200, // upper stage dry incl. 400 kg payload
  f1: 225000, // N, sea level
  isp1: 280, // s
  f2: 70000, // N, vacuum
  isp2: 340, // s
  d: 1.6, // m, tank diameter
  cd: 0.32,
  rho0: 1.225,
  hs: 8500, // m, scale height
  g0: 9.81,
  rpm: 24000, // turbopump full rpm
  pcK: 0.55, // chamber pressure, bar per kN of thrust
};
V.mdot1 = V.f1 / (V.isp1 * V.g0);
V.mdot2 = V.f2 / (V.isp2 * V.g0);
V.tMeco = V.prop1 / V.mdot1; // ~131.9 s
V.tSep = V.tMeco + 2.5;
V.tU2 = V.tSep + 2.0;
V.tSeco = V.tU2 + V.prop2 / V.mdot2; // ~210 s

const DT = 1 / 30;
const TEND = V.tSeco + 40;
const N = Math.ceil(TEND / DT) + 2;
const F = () => new Float64Array(N);
export const TAB = {t: F(), alt: F(), vel: F(), q: F(), thr: F(), m: F(), pc: F(), rpm: F(), spin: F(), g: F(), pitch: F(), lox: F(), fuel: F()};
export const EV = {};

(function tabulate() {
  const A = Math.PI * (V.d / 2) ** 2;
  let m = V.m0, alt = 0, vel = 0, spin = 0, lox = V.lox1, rp1 = V.rp11, sepDropped = false;
  let qMax = 0, tMaxq = 0, tLiftoff = 0;
  for (let i = 0; i < N; i++) {
    const t = i * DT;
    // stage 1: spin-up, ignition ramp, cutoff at MECO, rpm decay after
    let thr = 0, rpm = 0;
    if (t >= 0 && t < V.tMeco) {
      thr = V.f1 * clamp01(t / 1.5);
      rpm = V.rpm * clamp01(t / 2.0);
    } else if (t >= V.tMeco) {
      rpm = V.rpm * (1 - clamp01((t - V.tMeco) / 3));
    }
    // upper stage engine (vehicle hardware — not in the seed BOM)
    let thr2 = 0, rpm2 = 0;
    if (t >= V.tU2 && t < V.tSeco) {
      thr2 = V.f2 * clamp01((t - V.tU2) / 1.2);
      rpm2 = V.rpm * 0.8 * clamp01((t - V.tU2) / 2);
    } else if (t >= V.tSeco) {
      rpm2 = V.rpm * 0.8 * (1 - clamp01((t - V.tSeco) / 3));
    }
    if (t >= 0 && t < V.tMeco) m -= (thr / (V.isp1 * V.g0)) * DT;
    if (t >= V.tSep && !sepDropped) { m -= V.dry1; sepDropped = true; } // stage 1 leaves the stack
    if (t >= V.tU2 && t < V.tSeco) m -= (thr2 / (V.isp2 * V.g0)) * DT;
    if (t >= 0 && t < V.tMeco) {
      const dm = (thr / (V.isp1 * V.g0)) * DT;
      lox -= Math.min(lox, dm * (V.lox1 / V.prop1));
      rp1 -= Math.min(rp1, dm * (V.rp11 / V.prop1));
    }
    const thrust = thr + thr2;
    const rho = V.rho0 * Math.exp(-alt / V.hs);
    const drag = 0.5 * rho * vel * vel * V.cd * A;
    // pitch program: vertical hold, then a gravity turn
    let pitch = 90;
    if (t > 12) pitch = 90 - 28 * clamp01((t - 12) / (V.tMeco - 12));
    if (t > V.tMeco) pitch = 62 - 7 * clamp01((t - V.tMeco) / (V.tSeco - V.tMeco));
    const ph = (pitch * Math.PI) / 180;
    const acc = (thrust - drag) / m - V.g0 * Math.sin(ph);
    vel = Math.max(0, vel + acc * DT);
    alt += vel * Math.sin(ph) * DT;
    const q = 0.5 * rho * vel * vel;
    if (q > qMax) { qMax = q; tMaxq = t; }
    if (alt > 0.05 && !tLiftoff) tLiftoff = t;
    spin += (rpm + rpm2) * 6 * DT; // degrees
    TAB.t[i] = t; TAB.alt[i] = alt; TAB.vel[i] = vel; TAB.q[i] = q;
    TAB.thr[i] = thrust; TAB.m[i] = m;
    TAB.pc[i] = (thrust / 1000) * V.pcK;
    TAB.rpm[i] = rpm + rpm2;
    TAB.spin[i] = spin;
    TAB.g[i] = thrust / (m * V.g0);
    TAB.pitch[i] = pitch;
    TAB.lox[i] = lox / V.lox1;
    TAB.fuel[i] = rp1 / V.rp11;
  }
  EV.tLiftoff = tLiftoff;
  EV.tMaxq = tMaxq;
  EV.qMax = qMax;
  EV.vMeco = TAB.vel[Math.round(V.tMeco / DT)];
  EV.vSeco = TAB.vel[Math.round(V.tSeco / DT)];
  EV.altSeco = TAB.alt[Math.round(V.tSeco / DT)];
})();

// phase labels come from the model's own events — nothing claimed the numbers do not support
export const PHASES = [
  [-2, 'PRELAUNCH'], [0, 'IGNITION'], [EV.tLiftoff, 'ASCENT'], [EV.tMaxq - 6, 'MAX Q'],
  [EV.tMeco - 1.5, 'MECO'], [V.tSep, 'SEP'], [V.tU2, 'U2 IGNITION'], [V.tU2 + 4, 'U2 BURN'], [V.tSeco, 'SECO · SUBORBITAL ARC'],
];
export function phaseAt(mt) {
  let label = PHASES[0][1];
  for (const [t, l] of PHASES) if (mt >= t) label = l;
  return label;
}

// stage 1 after separation: falls behind and tumbles, out of frame within seconds of model time
export function sepFall(mt) {
  if (mt < V.tSep) return 0;
  const dt = mt - V.tSep;
  return -Math.min(500, 6 * dt + 0.5 * 2.5 * dt * dt);
}
export function sepTumble(mt) {
  return mt < V.tSep ? 0 : 0.1 * (mt - V.tSep);
}

export function stateAt(mt) {
  const x = Math.max(0, Math.min(N - 2, mt / DT));
  const i = Math.floor(x);
  const f = Math.max(0, Math.min(1, x - i));
  const g = (k) => TAB[k][i] + (TAB[k][i + 1] - TAB[k][i]) * f;
  const thr = g('thr');
  return {
    mt, phase: phaseAt(mt), alt: g('alt'), vel: g('vel'), q: g('q'), thr, m: g('m'),
    pc: g('pc'), rpm: g('rpm'), spin: g('spin'), gLoad: g('g'), pitch: g('pitch'),
    lox: g('lox'), fuel: g('fuel'),
    burning: thr > 1000,
  };
}