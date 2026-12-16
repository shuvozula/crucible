// The page you drive. Left alone it plays film.js's script as an auto tour with the same cursor; any click, drag,
// wheel or key hands control over, 25 s of quiet hands it back. The mission clock M is the one input in user mode:
// gauges, plume, separation and labels all read stateAt(M), so nothing on screen can disagree with the motion.
import * as THREE from 'three';
import {runSim} from 'teardown-kit/runtime.js';
import {warmComposer} from 'teardown-kit/warm.js';
import {createStage} from './stage.js';
import {createConsole, VIEWS, ISO, DISPLAY} from './console.js';
import {V, stateAt, sepFall, sepTumble} from './kin.js';
import {poseAt, camAt, cursorAt, LABELSET, VIEW_FN} from './film.js';

const D2R = Math.PI / 180;
const DURATION = 86; // the tour loop, same length as the film
const RATE = 8; // mission seconds per real second at x1
const MET0 = -2;
const MET1 = V.tSeco + 4; // the console timeline spans CH.t0..CH.t1

// quality tiers for weak GPUs: samples / AO / shadow map / pixel ratio
const TIERS = [
  {samples: 8, ao: true, shadow: 2048, pr: 2},
  {samples: 4, ao: false, shadow: 2048, pr: 1.5},
  {samples: 2, ao: false, shadow: 1024, pr: 1},
];

const CSS = `
html, body { margin:0; height:100%; overflow:hidden; background:#ece7dd; }
#app { position:fixed; inset:0; overflow:hidden; }
#gl { position:absolute; left:0; top:0; display:block; }
#fit { position:absolute; left:0; top:0; width:1600px; height:900px; transform-origin:0 0; }
.ui { position:absolute !important; left:0 !important; top:0 !important; width:1600px !important; height:900px !important; }
@keyframes livepulse { 0% { box-shadow:0 0 0 0 rgba(224,81,31,0.5); } 100% { box-shadow:0 0 0 14px rgba(224,81,31,0); } }
#card.pulse { animation:livepulse 0.6s ease-out; }
`;

const clamp = (v, a, b) => Math.max(a, Math.min(b, v));

function makeLive() {
  return ({canvas}) => {
    const style = document.createElement('style');
    style.textContent = CSS;
    document.head.appendChild(style);

    // one scaled wrapper holds the canvas and the console so both fit any window
    const fitEl = document.createElement('div');
    fitEl.id = 'fit';
    document.getElementById('app').appendChild(fitEl);
    fitEl.appendChild(canvas); // the runtime created it in #app; move it into the wrapper
    const fitView = () => {
      const s = Math.min(innerWidth / 1600, innerHeight / 900) || 1;
      fitEl.style.transform = `translate(${(innerWidth - 1600 * s) / 2}px,${(innerHeight - 900 * s) / 2}px) scale(${s})`;
    };

    // user state — everything the auto tour would otherwise drive
    const U = {
      view: 'hero', iso: 'vehicle', sel: null, paused: false, speedK: 0.3, speed: 0.97,
      display: {labels: false, section: false, xray: false, exploded: false, fairing: false, orbit: false},
      amt: {labels: 0, section: 0, xray: 0, exploded: 0, fairing: 0}, // eased toggle amounts
      off: {az: 0, el: 0, k: 1}, // orbit offsets from drag / wheel
    };
    const AP = {on: true, last: 0}; // auto tour on; last handover time
    let cyc = 0; // tour clock
    let M = MET0; // mission clock in user mode
    let lastMet = MET0; // where the tour was, so handover is seamless
    let prevT = 0;
    let lastNow = 0;
    const cam = {tx: 0, ty: 7.5, tz: 0, az: 25, el: 12, d: 42}; // eased camera
    const v3 = new THREE.Vector3();
    const ray = new THREE.Raycaster();
    const ndc = new THREE.Vector2();
    let tier = matchMedia('(pointer:coarse)').matches || innerWidth < 900 ? 2 : 0;
    let perfSum = 0;
    let perfN = 0;

    const st = createStage({canvas});
    const applyTier = () => {
      const q = TIERS[tier];
      st.setQuality({samples: q.samples, ao: q.ao, shadow: q.shadow});
      st.resize(1600, 900, Math.min(devicePixelRatio || 1, q.pr));
    };
    const takeOver = () => {
      if (AP.on) {
        AP.on = false;
        M = lastMet; // pick the mission up exactly where the tour left it
      }
      AP.last = performance.now();
    };
    const startTour = () => {
      AP.on = true;
    };

    // spots are measured at creation, before any transform — raw 1600 x 900 coords
    const ui = createConsole(fitEl, {
      onView: (k) => { takeOver(); U.view = k; },
      onIso: (k) => { takeOver(); U.iso = k; },
      onDisplay: (k) => { takeOver(); U.display[k] = !U.display[k]; },
      onPlay: () => { U.paused = !U.paused; },
      onScrub: (k) => { takeOver(); M = MET0 + k * (MET1 - MET0); },
      onSpeed: (k) => { U.speedK = k; U.speed = 0.1 + k * 2.9; },
      onChip: (c) => { takeOver(); U.sel = U.sel === c ? null : c; },
    });

    // canvas: click picks a part, drag orbits, wheel zooms — any of them hands control over
    let drag = null;
    canvas.addEventListener('pointerdown', (e) => {
      drag = {x: e.clientX, y: e.clientY, moved: 0};
      canvas.setPointerCapture(e.pointerId);
    });
    canvas.addEventListener('pointermove', (e) => {
      if (!drag) return;
      const dx = e.clientX - drag.x;
      const dy = e.clientY - drag.y;
      drag.x = e.clientX;
      drag.y = e.clientY;
      drag.moved += Math.abs(dx) + Math.abs(dy);
      if (drag.moved > 4) {
        takeOver();
        const s = Math.min(innerWidth / 1600, innerHeight / 900) || 1;
        U.off.az += ((dx / s) * 0.3);
        U.off.el = clamp(U.off.el + (dy / s) * 0.2, -30, 60);
      }
    });
    canvas.addEventListener('pointerup', (e) => {
      if (drag && drag.moved <= 4) {
        const r = canvas.getBoundingClientRect();
        ndc.set(((e.clientX - r.left) / r.width) * 2 - 1, -(((e.clientY - r.top) / r.height) * 2 - 1));
        ray.setFromCamera(ndc, st.camera);
        const hit = st.rocket.pick(ray);
        takeOver();
        U.sel = hit ? hit.code : null;
        if (hit) {
          ui.card.classList.remove('pulse');
          void ui.card.offsetWidth;
          ui.card.classList.add('pulse');
        }
      }
      drag = null;
    });
    canvas.addEventListener('wheel', (e) => {
      e.preventDefault();
      takeOver();
      U.off.k = clamp(U.off.k * Math.exp(e.deltaY * 0.0012), 0.4, 2.4);
    }, {passive: false});

    // keys. stopImmediatePropagation keeps the runtime's own space/r/arrows/1-9 from
    // seeking its loop clock; f and h fall through to it (fullscreen, hud).
    addEventListener('keydown', (e) => {
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      const k = e.key;
      if (k === ' ') U.paused = !U.paused;
      else if (k === 'r') { cyc = 0; M = MET0; U.paused = false; startTour(); }
      else if (k === 't') startTour();
      else if (k === 'ArrowLeft') { takeOver(); M = clamp(M - 2, MET0, MET1); }
      else if (k === 'ArrowRight') { takeOver(); M = clamp(M + 2, MET0, MET1); }
      else if (/^[1-9]$/.test(k)) { takeOver(); U.view = VIEWS[+k - 1]; }
      else return;
      e.preventDefault();
      e.stopImmediatePropagation();
    });

    const userPose = () => {
      const state = stateAt(M);
      const a = U.amt;
      return {
        met: M, state, view: U.view, iso: U.iso, sel: U.sel,
        display: U.display, explode: a.exploded, section: a.section, xray: a.xray, fairing: a.fairing, labels: a.labels,
        orbit: U.display.orbit,
        rocket: {
          pitch: state.pitch, sep: sepFall(M), tumble: sepTumble(M),
          explode: a.exploded, iso: U.iso, section: a.section, xray: a.xray, fairing: a.fairing,
          spin: state.spin, lox: state.lox, fuel: state.fuel, thrust: state.thr, sel: U.sel, t: M,
          alt: state.alt,
        },
      };
    };

    applyTier();
    fitView();

    return {
      render(t) {
        const now = performance.now();
        const wallDt = lastNow ? Math.min(0.1, (now - lastNow) / 1000) : 0.016;
        lastNow = now;
        let dt = t - prevT;
        if (dt < 0 || dt > 1) dt = 0.016; // tour wrap or a tab-return jump
        prevT = t;

        if (!U.paused) {
          if (AP.on) cyc = (cyc + dt * U.speed) % DURATION;
          M = clamp(M + dt * U.speed * RATE, MET0, MET1); // stale in tour mode; takeOver overwrites it
        }
        if (!AP.on && now - AP.last > 25000) startTour(); // quiet hands the page back

        const pose = AP.on ? poseAt(cyc) : userPose();
        if (AP.on) lastMet = pose.met;
        const kk = 1 - Math.exp(-wallDt / 0.35);
        for (const k in U.amt) U.amt[k] += ((U.display[k] ? 1 : 0) - U.amt[k]) * kk;

        // camera: the tour follows the script, the user follows VIEW_FN plus orbit offsets; both ease
        let target;
        if (AP.on) target = camAt(cyc, pose.explode);
        else {
          if (U.display.orbit) U.off.az += wallDt * 14;
          const b = VIEW_FN[U.view](U.amt.exploded);
          target = {tx: b.tx, ty: b.ty, tz: b.tz, az: b.az + U.off.az, el: clamp(b.el + U.off.el, -20, 85), d: b.d * U.off.k};
        }
        const ck = 1 - Math.exp(-wallDt / (AP.on ? 0.18 : 0.45));
        cam.tx += (target.tx - cam.tx) * ck;
        cam.ty += (target.ty - cam.ty) * ck;
        cam.tz += (target.tz - cam.tz) * ck;
        cam.az += ((((target.az - cam.az + 540) % 360) - 180) * ck);
        cam.el += (target.el - cam.el) * ck;
        cam.d += (target.d - cam.d) * ck;
        st.frame(pose.rocket, {tx: cam.tx, ty: cam.ty, tz: cam.tz, az: cam.az * D2R, el: cam.el * D2R, d: cam.d, sx: 10, sy: -50});

        const callouts = [];
        if (pose.labels > 0.02) {
          const set = LABELSET[pose.view] || (pose.view === 'hero' && cyc >= 80 ? LABELSET.hero : null);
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
          display: pose.display, sel: pose.sel, explode: pose.explode, paused: U.paused, speed: U.speed, speedK: U.speedK,
          callouts,
        });
        for (const v of VIEWS) ui.btn['view:' + v].classList.toggle('on', v === pose.view);
        for (const k of ISO) ui.btn['iso:' + k].classList.toggle('on', k === pose.iso);
        for (const k of DISPLAY) ui.btn['display:' + k].classList.toggle('on', !!pose.display[k]);
        ui.pointer(AP.on ? cursorAt(cyc, ui) : null);

        // sustained slow frames step the quality tier down
        perfSum += wallDt;
        perfN++;
        if (perfN >= 90) {
          if (perfSum / perfN > 0.022 && tier < TIERS.length - 1) {
            tier++;
            applyTier();
          }
          perfSum = 0;
          perfN = 0;
        }
        return {};
      },
      resize() {
        fitView();
      },
      warm() {
        return warmComposer(st.renderer, st.composer, st.scene, st.camera);
      },
    };
  };
}

const DEFAULTS = {
  duration: DURATION, fps: 60, theme: 'light',
  hud: {enabled: false, title: 'ROCKET 058', subtitle: '/ LIVE'},
  director: {enabled: false}, watermark: '', accent: '#e0511f',
};

export const runLive = () => runSim(DEFAULTS, makeLive());