// The recorded tour. One SCRIPT of operator moves; render(t) is a pure function of time, so the film, the live auto
// tour and the score read the same timeline and can never drift. Part 1 (t < 25) is the flight; part 2 (t >= 25) is
// the vehicle back on the pad, taken apart subsystem by subsystem. A hard cut lands at t = 25.
import * as THREE from 'three';
import {runSim} from 'teardown-kit/runtime.js';
import {clamp01, lerp, keyed, easeInOutCubic} from 'teardown-kit/util.js';
import {createStage} from './stage.js';
import {createConsole} from './console.js';
import {V, stateAt, sepFall, sepTumble} from './kin.js';

const D2R = Math.PI / 180;
const ss = (a, b, t) => {
  const x = clamp01((t - a) / (b - a || 1e-6));
  return x * x * (3 - 2 * x);
};

export const SCRIPT = [
  {t: 0, view: 'hero'},
  {t: 2.6, view: 'engine', display: {labels: true}},
  {t: 6, view: 'hero', display: {labels: false}},
  {t: 18.5, view: 'hero'},
  {t: 25, view: 'hero'}, // hard cut: flight -> pad study
  {t: 27, iso: 'engine', view: 'engine', display: {section: true, labels: true}, sel: '059'},
  {t: 33, view: 'turbo'},
  {t: 39, iso: 'vehicle', view: 'hero', sel: null, display: {section: false, exploded: true, labels: false}},
  {t: 45, iso: 'stage1', view: 'tanks', display: {exploded: false, section: true}},
  {t: 52, view: 'fins', display: {section: false}},
  {t: 58, iso: 'sep', view: 'joint', sel: '051'},
  {t: 63, sel: null},
  {t: 64.5, iso: 'upper', view: 'nose', display: {fairing: true}},
  {t: 70.5, iso: 'avionics', view: 'bay', sel: '053', display: {xray: true, fairing: false}},
  {t: 76.5, iso: 'vehicle', view: 'hero', sel: null, display: {xray: false, exploded: true, labels: false}},
  {t: 80, display: {exploded: false}},
  {t: 82.5, display: {labels: true, orbit: true}},
];

// mission-time program: one sweep up the profile in part 1, then test-fire points on the pad in part 2
const METKEYS = [
  [0, -2], [2.5, 0], [9, 55], [13.5, 118], [18, 140], [25, V.tSeco],
  [25.9, 0], [28.2, 128], [39, 128], [40.2, 0], [45, 60], [52, 60],
  [58, 133.5], [61, 137.5], [63, 137.5], [64.8, 200], [70, 200],
  [71.2, 150], [76, 150], [77.2, 0], [86, 0],
];
const missionAt = (t) => keyed(METKEYS, t, easeInOutCubic);

// display toggles, collected as flip lists so each can ease in and out independently
const FLIPS = {};
for (const e of SCRIPT) if (e.display) for (const k in e.display) (FLIPS[k] || (FLIPS[k] = [])).push([e.t, e.display[k]]);
const dispOn = (key, t) => {
  let v = false;
  for (const [ft, on] of FLIPS[key] || []) if (t >= ft) v = on;
  return v;
};
const dispAmt = (key, t, dur) => {
  let last = null;
  for (const [ft, on] of FLIPS[key] || []) if (t >= ft) last = [ft, on];
  if (!last) return 0;
  const [ft, on] = last;
  return on ? ss(ft, ft + dur, t) : 1 - ss(ft, ft + dur, t);
};
export function displayAt(t) {
  const d = {};
  for (const e of SCRIPT) if (t >= e.t && e.display) Object.assign(d, e.display);
  return d;
}
export function viewAt(t) {
  let v = 'hero';
  for (const e of SCRIPT) if (t >= e.t && e.view) v = e.view;
  return v;
}
export function isoAt(t) {
  let v = 'vehicle';
  for (const e of SCRIPT) if (t >= e.t && e.iso) v = e.iso;
  return v;
}
export function selAt(t) {
  let v = null;
  for (const e of SCRIPT) if (t >= e.t && 'sel' in e) v = e.sel;
  return v;
}

// camera targets in rocket-local metres; az/el in degrees
export const VIEW_FN = {
  hero: (ex) => ({tx: 0, ty: 7.5, tz: 0, az: 25, el: 12, d: 34 + 8 * ex}),
  stage1: () => ({tx: 0, ty: 5.5, tz: 0, az: 25, el: 10, d: 24}),
  engine: () => ({tx: 0, ty: -0.8, tz: 0, az: 35, el: 6, d: 4}),
  turbo: () => ({tx: 0.55, ty: 0.8, tz: 0, az: 60, el: 10, d: 1.6}),
  tanks: () => ({tx: 0, ty: 5.5, tz: 0, az: 25, el: 8, d: 20}),
  fins: () => ({tx: 0, ty: 9.3, tz: 0, az: 45, el: 14, d: 6}),
  joint: () => ({tx: 0, ty: 10.6, tz: 0, az: 25, el: 6, d: 8}),
  bay: () => ({tx: 0, ty: 11.75, tz: 0, az: 15, el: 8, d: 4}),
  nose: () => ({tx: 0, ty: 15.3, tz: 0, az: 25, el: 10, d: 8}),
};
const lerpAz = (a, b, k) => a + ((((b - a + 540) % 360) - 180) * k);
function orbitDrift(t) {
  if (!dispOn('orbit', t)) return 0;
  let onT = 0;
  for (const e of SCRIPT) if (e.display && e.display.orbit && e.t <= t) onT = e.t;
  return 14 * (t - onT);
}
export function camAt(t, ex) {
  let cur = 'hero', prev = 'hero', curT = 0;
  for (const e of SCRIPT) if (t >= e.t && e.view) {
    prev = cur;
    cur = e.view;
    curT = e.t;
  }
  const A = VIEW_FN[prev](ex), B = VIEW_FN[cur](ex);
  const k = ss(curT, curT + 1.6, t);
  return {
    tx: lerp(A.tx, B.tx, k), ty: lerp(A.ty, B.ty, k), tz: lerp(A.tz, B.tz, k),
    az: lerpAz(A.az, B.az, k) + orbitDrift(t), el: lerp(A.el, B.el, k), d: lerp(A.d, B.d, k),
    sx: 10, sy: -50,
  };
}

// label anchors in rocket-local metres, shown with the matching camera view
export const LABELSET = {
  engine: [
    {code: '063', text: 'TURBOPUMP ASSEMBLY', sub: '24 000 RPM', pos: [0.78, 0.82, 0]},
    {code: '061', text: 'COMBUSTION CHAMBER', sub: '55 BAR · 225 kN', pos: [-0.26, 0.62, 0]},
    {code: '062', text: 'NOZZLE', sub: 'EXTENSION BELL', pos: [0.32, -1.0, 0]},
    {code: '066', text: 'INJECTOR', sub: 'LOX + RP-1', pos: [0.22, 0.95, 0]},
    {code: '076', text: 'REGEN TUBING', pos: [0.35, 0.4, 0.35]},
  ],
  turbo: [
    {code: '063', text: 'TURBOPUMP CASING', pos: [0.55, 0.9, 0.2]},
    {code: '064', text: 'TURBINE WHEEL', pos: [0.55, 0.75, 0.35]},
    {code: '065', text: 'PUMP IMPELLER', pos: [0.55, 0.75, -0.35]},
    {code: '067', text: 'GIMBAL ACTUATOR', pos: [-0.55, 0.75, 0]},
  ],
  tanks: [
    {code: '079', text: 'LOX TANK', sub: '7 450 kg CRYO', pos: [0.62, 7.5, 0]},
    {code: '080', text: 'FUEL TANK', sub: '3 350 kg RP-1', pos: [0.62, 3.5, 0]},
    {code: '084', text: 'SPRAY FOAM', pos: [-0.62, 5.6, 0]},
    {code: '083', text: '2219 RING', pos: [0.5, 8.9, 0]},
  ],
  fins: [
    {code: '082', text: 'GRID FIN', pos: [1.35, 9.3, 0.4]},
    {code: '028', text: 'SERVO SM-220', pos: [0.86, 9.3, 0.3]},
    {code: '085', text: 'TI GRID STOCK', pos: [1.5, 9.55, 0]},
  ],
  joint: [
    {code: '051', text: 'INTERSTAGE RING', pos: [0.62, 10.6, 0]},
    {code: '052', text: 'STRINGERS ×8', pos: [-0.6, 10.6, 0.4]},
    {code: '024', text: 'SEPARATION NUTS ×24', pos: [0.86, 9.95, 0]},
    {code: 'U2E', text: 'U2 ENGINE', sub: 'NOT IN SEED BOM', pos: [0.5, 10.9, 0]},
  ],
  nose: [
    {code: '049', text: 'FAIRING HALF', pos: [0.5, 15.2, 0]},
    {code: '050', text: 'HINGE BRACKET ×4', pos: [0, 14.1, 0.5]},
    {code: '026', text: 'HINGE PINS ×8', pos: [0, 14.15, -0.5]},
    {code: '028', text: 'SERVOS ×2', pos: [0.3, 14.4, 0]},
  ],
  bay: [
    {code: '053', text: 'AVIONICS BAY', pos: [0.34, 11.75, 0]},
    {code: '030', text: 'STM32H743 ×2', pos: [0.1, 11.8, 0.15]},
    {code: '033', text: 'FLIGHT SSD', pos: [0, 11.62, 0.1]},
    {code: '031', text: 'PROX SENSORS ×4', pos: [-0.2, 11.6, 0.2]},
    {code: '054', text: 'WIRING HARNESS', pos: [0, 11.35, 0.3]},
  ],
  hero: [
    {code: '078', text: 'FIRST STAGE', pos: [-0.9, 5, 0]},
    {code: '059', text: 'FIRST-STAGE ENGINE', pos: [0.9, 0.3, 0]},
    {code: '048', text: 'UPPER STAGE', pos: [0.9, 12.7, 0]},
    {code: '049', text: 'FAIRING', pos: [0, 15.6, 0]},
  ],
};

export function poseAt(t) {
  const met = missionAt(t);
  const state = stateAt(met);
  const view = viewAt(t);
  const iso = isoAt(t);
  const sel = selAt(t);
  const display = displayAt(t);
  const explode = dispAmt('exploded', t, 1.3);
  const section = dispAmt('section', t, 0.9);
  const xray = dispAmt('xray', t, 0.9);
  const fairing = dispAmt('fairing', t, 1.5);
  const labels = dispAmt('labels', t, 0.5);
  const stand = t >= 25;
  return {
    met, state, view, iso, sel, display, explode, section, xray, fairing, labels, stand,
    orbit: dispOn('orbit', t),
    rocket: {
      pitch: state.pitch, sep: sepFall(met), tumble: sepTumble(met), explode, iso, section, xray, fairing,
      spin: state.spin, lox: state.lox, fuel: state.fuel, thrust: state.thr, sel, t,
      alt: stand ? 0 : state.alt,
    },
  };
}

const REST = [[860, 470], [760, 420], [940, 520], [820, 380]];
function spotFor(e, ui) {
  if (e.view) return ui.spots['view:' + e.view];
  if (e.iso) return ui.spots['iso:' + e.iso];
  if (e.display) return ui.spots['display:' + Object.keys(e.display)[0]];
  if ('sel' in e && e.sel) return ui.spots['chip:' + e.sel];
  return null;
}
export function cursorAt(t, ui) {
  let cur = null, idx = 0;
  for (let i = 0; i < SCRIPT.length; i++) {
    const e = SCRIPT[i];
    if (e.t <= t && (e.view || e.iso || e.display || 'sel' in e)) {
      cur = e;
      idx = i;
    }
  }
  const rest = REST[idx % REST.length];
  if (!cur) return {x: rest[0], y: rest[1]};
  const spot = spotFor(cur, ui);
  const dt = t - cur.t;
  if (!spot || dt < -0.25) return {x: rest[0], y: rest[1]};
  if (dt < 0.05) {
    const k = clamp01((dt + 0.25) / 0.3);
    return {x: lerp(rest[0], spot[0], k), y: lerp(rest[1], spot[1], k), press: dt > -0.05};
  }
  if (dt < 0.4) return {x: spot[0], y: spot[1], press: true, ring: clamp01(dt / 0.4)};
  const k2 = clamp01((dt - 0.4) / 1.0);
  return {x: lerp(spot[0], rest[0], k2), y: lerp(spot[1], rest[1], k2)};
}

export function makeFilm() {
  return ({canvas}) => {
    const st = createStage({canvas});
    const ui = createConsole(document.getElementById('app'), {});
    st.resize(1600, 900, Math.min(window.devicePixelRatio || 1, 2));
    const v3 = new THREE.Vector3();
    return {
      render(t) {
        const pose = poseAt(t);
        const cam = camAt(t, pose.explode);
        st.frame(pose.rocket, {...cam, az: cam.az * D2R, el: cam.el * D2R});
        const callouts = [];
        if (pose.labels > 0.02) {
          const set = LABELSET[pose.view] || (pose.view === 'hero' && t >= 80 ? LABELSET.hero : null);
          if (set) {
            for (const lb of set) {
              v3.set(lb.pos[0], lb.pos[1], lb.pos[2]);
              st.rocket.root.localToWorld(v3);
              const p = st.project(v3.x, v3.y, v3.z);
              if (!p) continue;
              callouts.push({code: lb.code, text: lb.text, sub: lb.sub, x: p[0], y: p[1], side: p[0] < 800 ? 'L' : 'R', o: pose.labels});
            }
          }
        }
        ui.update({
          met: pose.met, state: pose.state, phase: pose.state.phase, view: pose.view, iso: pose.iso,
          display: pose.display, sel: pose.sel, explode: pose.explode, paused: false, speed: 1, speedK: 0.3,
          callouts,
        });
        ui.pointer(cursorAt(t, ui));
        return {};
      },
      resize() {
        // the film is a fixed 1600 x 900 layout; the runtime calls resize() with no args
        st.resize(1600, 900, Math.min(window.devicePixelRatio || 1, 2));
      },
    };
  };
}

const DEFAULTS = {
  duration: 86, fps: 60, theme: 'light',
  hud: {enabled: false, title: 'ROCKET 058', subtitle: '/ TEARDOWN STUDY'},
  director: {enabled: false}, watermark: '', accent: '#e0511f',
};

export const run = () => runSim(DEFAULTS, makeFilm());