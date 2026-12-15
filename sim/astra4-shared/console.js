// The overlay: a fixed 1600 x 900 console of panels, charts, toggles and callouts. update(state) redraws it from the
// frame's state, so every number on screen is the same number that poses the parts. Every part on the vehicle carries
// its seed-BOM asset code; clicking one opens that asset's card here.
import {fmt, pad, clamp01} from 'teardown-kit/util.js';
import {ASSETS} from './rocket.js';
import {V, TAB, PHASES} from './kin.js';

export const C = {ink: '#2a2521', mute: '#9b8f80', faint: '#d9cdbb', line: '#eadfcd', panel: 'rgba(252,249,244,0.95)', or: '#e0511f', green: '#2fa36b', blue: '#3c79a8'};

export const VIEWS = ['hero', 'stage1', 'engine', 'turbo', 'tanks', 'fins', 'joint', 'bay', 'nose'];
export const VIEW_LABEL = {hero: 'HERO', stage1: 'STAGE 1', engine: 'ENGINE', turbo: 'TURBOPUMP', tanks: 'TANKS', fins: 'GRID FINS', joint: 'JOINT', bay: 'AVIONICS BAY', nose: 'NOSE'};
export const ISO = ['vehicle', 'stage1', 'engine', 'upper', 'fairing', 'avionics', 'sep'];
export const ISO_LABEL = {vehicle: 'VEHICLE', stage1: 'STAGE 1', engine: 'ENGINE', upper: 'UPPER', fairing: 'FAIRING', avionics: 'AVIONICS', sep: 'SEPARATION'};
export const DISPLAY = ['labels', 'section', 'xray', 'exploded', 'fairing', 'orbit'];
export const DISPLAY_LABEL = {labels: 'LABELS', section: 'SECTION', xray: 'X-RAY', exploded: 'EXPLODED', fairing: 'FAIRING', orbit: 'ORBIT'};

const el = (h) => {
  const d = document.createElement('div');
  d.innerHTML = h;
  return d.firstElementChild;
};
const row = (k, v) => `<div class="rw"><span>${k}</span><b>${v}</b></div>`;
const statusOf = (a) => (a.status ? a.status.replace(/_/g, ' ').toUpperCase() : '—');

// chart geometry, computed once from the tabulated profile
const CH = (() => {
  const w = 258, h = 52, t0 = -2, t1 = V.tSeco + 4;
  let aM = 1, vM = 1;
  for (let i = 0; i < TAB.alt.length; i++) {
    if (TAB.alt[i] > aM) aM = TAB.alt[i];
    if (TAB.vel[i] > vM) vM = TAB.vel[i];
  }
  const path = (arr, max) => {
    let d = '';
    for (let i = 0; i < arr.length; i += 6) {
      const x = ((TAB.t[i] - t0) / (t1 - t0)) * w;
      const y = h - (arr[i] / max) * (h - 6) - 2;
      d += (d ? 'L' : 'M') + x.toFixed(1) + ' ' + y.toFixed(1);
    }
    return d;
  };
  return {w, h, t0, t1, aM, vM, alt: path(TAB.alt, aM), vel: path(TAB.vel, vM)};
})();

const metStr = (mt) => {
  const s = Math.abs(Math.round(mt));
  return (mt < -0.5 ? 'T−' : 'T+') + pad(Math.floor(s / 3600), 2) + ':' + pad(Math.floor((s % 3600) / 60), 2) + ':' + pad(s % 60, 2);
};

const CSS = `
.ui{position:absolute;inset:0;font-family:'JetBrains Mono',monospace;color:${C.ink};pointer-events:none;user-select:none;}
.ui *{box-sizing:border-box;}
.cp{position:absolute;background:${C.panel};border:1px solid ${C.line};border-radius:6px;pointer-events:auto;box-shadow:0 1px 3px rgba(90,70,40,0.06);}
.ph{display:flex;justify-content:space-between;align-items:center;padding:7px 10px 5px;font-size:10px;letter-spacing:0.09em;color:${C.mute};border-bottom:1px solid #f0e7d8;}
.pn{color:${C.faint};}
.bd{padding:8px 10px 10px;}
.bt{font-family:'JetBrains Mono',monospace;font-size:9.5px;font-weight:600;letter-spacing:0.04em;color:${C.ink};background:transparent;border:1px solid ${C.line};border-radius:3px;padding:0 6px;height:23px;cursor:pointer;pointer-events:auto;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;}
.bt:hover{border-color:${C.mute};}
.bt.on{background:${C.or};border-color:${C.or};color:#fff;}
.grid{display:grid;grid-template-columns:1fr 1fr;gap:4px;}
.rw{display:flex;justify-content:space-between;align-items:baseline;font-size:10px;padding:2.5px 0;border-bottom:1px dotted #efe6d6;}
.rw span{color:${C.mute};letter-spacing:0.04em;}
.rw b{font-weight:600;}
.big{font-size:21px;font-weight:600;letter-spacing:0.02em;}
.chip{display:inline-block;font-size:9px;font-weight:600;letter-spacing:0.06em;padding:2px 6px;border-radius:3px;border:1px solid ${C.line};color:${C.mute};}
.chip.or{background:${C.or};border-color:${C.or};color:#fff;}
.bar{position:relative;height:7px;background:#efe7d7;border-radius:2px;overflow:hidden;margin:3px 0 7px;}
.bar i{position:absolute;left:0;top:0;bottom:0;background:${C.or};border-radius:2px;}
.bar.b i{background:${C.blue};}
.bar.g i{background:${C.green};}
.lbl{display:flex;justify-content:space-between;font-size:9px;color:${C.mute};letter-spacing:0.05em;}
.call{position:absolute;font-size:10px;line-height:1.25;background:${C.panel};border:1px solid ${C.line};border-left:3px solid ${C.or};border-radius:3px;padding:4px 7px;pointer-events:none;max-width:170px;}
.call b{display:block;font-size:10px;font-weight:600;letter-spacing:0.03em;}
.call span{display:block;font-size:9px;color:${C.mute};}
.cur{position:absolute;width:26px;height:26px;margin:-13px 0 0 -13px;border-radius:50%;background:rgba(224,81,31,0.16);border:2px solid ${C.or};pointer-events:none;transition:transform 0.1s;}
.ring{position:absolute;width:44px;height:44px;margin:-22px 0 0 -22px;border-radius:50%;border:2px solid ${C.or};pointer-events:none;opacity:0;}
.tl{position:relative;height:26px;pointer-events:auto;cursor:pointer;}
.tlf{position:absolute;top:11px;height:4px;background:${C.or};border-radius:2px;}
.tlk{position:absolute;top:6px;width:13px;height:13px;margin-left:-6px;border-radius:50%;background:#fff;border:2px solid ${C.or};}
.tlt{position:absolute;top:8px;width:1px;height:10px;background:${C.faint};}
.pl{position:absolute;width:34px;height:34px;border-radius:50%;border:1px solid ${C.line};background:#fff;cursor:pointer;pointer-events:auto;display:flex;align-items:center;justify-content:center;font-size:12px;color:${C.ink};}
.sp{position:relative;height:22px;pointer-events:auto;cursor:pointer;}
.spb{position:absolute;top:9px;height:4px;background:${C.faint};border-radius:2px;left:0;right:0;}
.spk{position:absolute;top:5px;width:12px;height:12px;margin-left:-6px;border-radius:50%;background:#fff;border:2px solid ${C.mute};}
.bom{display:flex;flex-wrap:wrap;gap:2px;}
.bc{font-size:8.5px;font-weight:600;width:15px;height:16px;line-height:14px;text-align:center;border:1px solid ${C.line};border-radius:2px;color:${C.mute};cursor:pointer;pointer-events:auto;}
.bc.maj{color:${C.ink};border-color:${C.faint};}
.bc.on{background:${C.or};border-color:${C.or};color:#fff;}
.bc.w{width:21px;}
.foot{position:absolute;font-size:8.5px;color:${C.mute};letter-spacing:0.05em;pointer-events:none;}
`;

export function createConsole(app, h = {}) {
  const root = el(`<div class="ui"></div>`);
  const style = document.createElement('style');
  style.textContent = CSS;
  root.appendChild(style);
  app.appendChild(root);

  const btn = {};
  const spots = {};
  const reg = (key, node) => {
    btn[key] = node;
    return node;
  };
  const spot = (key, node) => {
    const r = node.getBoundingClientRect();
    spots[key] = [r.left + r.width / 2, r.top + r.height / 2];
  };

  // header
  root.appendChild(el(`<div style="position:absolute;left:0;top:0;width:170px;height:89px;background:${C.ink};border-radius:0 0 6px 0;display:flex;flex-direction:column;justify-content:center;padding-left:18px;">
    <div style="font-size:9px;letter-spacing:0.2em;color:${C.faint};">ASSET</div>
    <div style="font-size:30px;font-weight:600;color:#fff;letter-spacing:0.04em;">058</div></div>`));
  root.appendChild(el(`<div style="position:absolute;left:190px;top:22px;">
    <div style="font-family:Inter,sans-serif;font-weight:800;font-size:24px;letter-spacing:0.01em;">ROCKET 058</div>
    <div class="mo" style="font-size:10px;color:${C.mute};letter-spacing:0.08em;margin-top:3px;">TWO-STAGE LAUNCH VEHICLE · TEARDOWN STUDY · SEED BOM 058–086</div></div>`));
  root.appendChild(el(`<div style="position:absolute;right:28px;top:26px;text-align:right;">
    <div style="font-size:10px;color:${C.mute};letter-spacing:0.06em;">16 t · MEDIUM LIFT · SUBORBITAL TEST PROFILE</div>
    <div style="font-size:10px;color:${C.or};letter-spacing:0.2em;margin-top:4px;">//// ONE INPUT: MISSION TIME ////</div></div>`));

  const panel = (x, y, w, hh, title, n) => {
    const p = el(`<div class="cp" style="left:${x}px;top:${y}px;width:${w}px;height:${hh}px;"></div>`);
    p.appendChild(el(`<div class="ph"><span>${title}</span><span class="pn">${n}</span></div>`));
    const bd = el(`<div class="bd"></div>`);
    p.appendChild(bd);
    root.appendChild(p);
    return bd;
  };

  // P01 vehicle state
  const p01 = panel(28, 126, 282, 254, 'VEHICLE STATE', '01');
  p01.innerHTML = `
    <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:6px;">
      <span class="chip or" id="phase">PRELAUNCH</span><span class="big" id="met">T−00:00:02</span></div>
    <div id="rows"></div>
    <svg id="chart" width="${CH.w}" height="${CH.h}" style="margin-top:7px;display:block;">
      <path d="${CH.vel}" fill="none" stroke="${C.blue}" stroke-width="1.4" opacity="0.8"/>
      <path d="${CH.alt}" fill="none" stroke="${C.or}" stroke-width="1.6"/>
      <line id="mk" y1="0" y2="${CH.h}" stroke="${C.ink}" stroke-width="1" opacity="0.5"/>
      <circle id="da" r="2.6" fill="${C.or}"/><circle id="dv" r="2.2" fill="${C.blue}"/></svg>
    <div style="display:flex;gap:10px;font-size:8.5px;color:${C.mute};margin-top:3px;"><span style="color:${C.or};">— ALT</span><span style="color:${C.blue};">— VEL</span></div>`;
  const $ = (id) => p01.querySelector('#' + id);

  // P02 propulsion
  const p02 = panel(28, 394, 282, 232, 'PROPULSION', '02');
  p02.innerHTML = `
    <div class="lbl"><span>THRUST</span><b id="thrV">0 kN</b></div><div class="bar"><i id="thrB" style="width:0%"></i></div>
    <div class="lbl"><span>CHAMBER PRESS</span><b id="pcV">0 bar</b></div><div class="bar"><i id="pcB" style="width:0%"></i></div>
    <div style="display:flex;align-items:center;gap:9px;margin:2px 0 8px;">
      <svg id="imp" width="30" height="30" viewBox="-15 -15 30 30"><g id="impG">
        ${[0, 1, 2, 3, 4, 5].map((k) => `<path d="M0 0 L${(Math.cos(k * 1.047) * 12).toFixed(1)} ${(Math.sin(k * 1.047) * 12).toFixed(1)} L${(Math.cos(k * 1.047 + 0.5) * 7).toFixed(1)} ${(Math.sin(k * 1.047 + 0.5) * 7).toFixed(1)} Z" fill="${C.mute}"/>`).join('')}
        <circle r="3.4" fill="${C.ink}"/></g></svg>
      <div><div class="lbl" style="margin-bottom:2px;"><span>TURBOPUMP</span></div><b id="rpmV" style="font-size:14px;">0 rpm</b></div></div>
    <div class="lbl"><span>LOX</span><b id="loxV">100%</b></div><div class="bar b"><i id="loxB" style="width:100%"></i></div>
    <div class="lbl"><span>RP-1</span><b id="fuelV">100%</b></div><div class="bar b"><i id="fuelB" style="width:100%"></i></div>`;
  const $2 = (id) => p02.querySelector('#' + id);

  // P03 subsystem (isolate)
  const p03 = panel(1313, 126, 259, 134, 'SUBSYSTEM', '03');
  const g3 = el(`<div class="grid"></div>`);
  p03.appendChild(g3);
  for (const k of ISO) {
    const b = reg('iso:' + k, el(`<button class="bt">${ISO_LABEL[k]}</button>`));
    b.onclick = () => h.onIso && h.onIso(k);
    g3.appendChild(b);
    spot('iso:' + k, b);
  }

  // P04 views
  const p04 = panel(1313, 274, 259, 156, 'CAMERA', '04');
  const g4 = el(`<div class="grid"></div>`);
  p04.appendChild(g4);
  for (const k of VIEWS) {
    const b = reg('view:' + k, el(`<button class="bt">${VIEW_LABEL[k]}</button>`));
    b.onclick = () => h.onView && h.onView(k);
    g4.appendChild(b);
    spot('view:' + k, b);
  }

  // P05 display toggles
  const p05 = panel(1313, 444, 259, 107, 'DISPLAY', '05');
  const g5 = el(`<div class="grid"></div>`);
  p05.appendChild(g5);
  for (const k of DISPLAY) {
    const b = reg('display:' + k, el(`<button class="bt">${DISPLAY_LABEL[k]}</button>`));
    b.onclick = () => h.onDisplay && h.onDisplay(k);
    g5.appendChild(b);
    spot('display:' + k, b);
  }

  // P06 part inspector
  const p06 = panel(1313, 565, 259, 295, 'PART INSPECTOR', '06');
  const card = el(`<div id="card"></div>`);
  p06.appendChild(card);

  // P07 mission
  const p07 = panel(340, 700, 940, 88, 'MISSION', '07');
  p07.innerHTML = `
    <div style="display:flex;align-items:center;gap:14px;">
      <button class="pl" id="play">❚❚</button>
      <div style="width:150px;"><div style="font-size:9px;color:${C.mute};letter-spacing:0.06em;">PHASE</div><div id="phase2" style="font-size:12px;font-weight:600;">PRELAUNCH</div></div>
      <div style="flex:1;">
        <div class="tl" id="tl"><div class="tlf" id="tlf" style="left:0;width:0;"></div><div id="ticks"></div><div class="tlk" id="tlk" style="left:0;"></div></div>
        <div style="display:flex;justify-content:space-between;font-size:8px;color:${C.mute};margin-top:1px;"><span>T−00:00:02</span><span id="metS">T+00:00:00</span><span>SECO</span></div></div>
      <div style="width:110px;"><div class="lbl"><span>SPEED</span><b id="spdV">×1.0</b></div><div class="sp" id="sp"><div class="spb"></div><div class="spk" id="spk" style="left:30%;"></div></div></div></div>`;
  const tl = p07.querySelector('#tl');
  const ticks = p07.querySelector('#ticks');
  for (const [t] of PHASES) {
    if (t < CH.t0 || t > CH.t1) continue;
    const x = ((t - CH.t0) / (CH.t1 - CH.t0)) * 100;
    ticks.appendChild(el(`<div class="tlt" style="left:${x}%;"></div>`));
  }
  const playBtn = p07.querySelector('#play');
  playBtn.onclick = () => h.onPlay && h.onPlay();
  spot('play', playBtn);

  // scrub + speed via pointer (rect ratio is scale-invariant)
  const dragEl = (node, cb) => {
    const set = (e) => {
      const r = node.getBoundingClientRect();
      cb(clamp01((e.clientX - r.left) / r.width));
    };
    node.addEventListener('pointerdown', (e) => {
      node.setPointerCapture(e.pointerId);
      set(e);
      const mv = (ev) => set(ev);
      node.addEventListener('pointermove', mv);
      node.addEventListener('pointerup', () => node.removeEventListener('pointermove', mv), {once: true});
    });
  };
  dragEl(tl, (k) => h.onScrub && h.onScrub(k));
  dragEl(p07.querySelector('#sp'), (k) => h.onSpeed && h.onSpeed(k));

  // P08 seed BOM
  const p08 = panel(340, 800, 940, 72, 'SEED BOM', '08');
  const codes = Object.keys(ASSETS);
  const nMake = codes.filter((c) => ASSETS[c].kind === 'make').length;
  const nBuy = codes.length - nMake;
  const nSeed = codes.filter((c) => ASSETS[c].seed === false).length;
  p08.innerHTML = `<div style="font-size:9px;color:${C.mute};letter-spacing:0.05em;margin-bottom:5px;">${codes.length} ASSETS · ${nMake} MAKE · ${nBuy} BUY${nSeed ? ` · ${nSeed} NOT IN SEED` : ''} · CLICK A PART OR A CODE</div>`;
  const bom = el(`<div class="bom"></div>`);
  p08.appendChild(bom);
  const chips = {};
  for (const c of codes) {
    const wide = c.length > 2;
    const b = el(`<div class="bc${ASSETS[c].major ? ' maj' : ''}${wide ? ' w' : ''}" data-code="${c}">${c}</div>`);
    b.onclick = () => h.onChip && h.onChip(c);
    bom.appendChild(b);
    chips[c] = b;
    spot('chip:' + c, b);
  }

  // footer
  root.appendChild(el(`<div class="foot" style="left:28px;top:882px;">EVERY MESH CARRIES ITS SEED-BOM ASSET CODE</div>`));
  root.appendChild(el(`<div class="foot" style="right:28px;top:882px;">CLICK ANY PART — ITS CARD OPENS · DRAG TO ORBIT · SCROLL TO ZOOM</div>`));

  // callout layer
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('width', '1600');
  svg.setAttribute('height', '900');
  svg.style.cssText = 'position:absolute;left:0;top:0;pointer-events:none;';
  root.appendChild(svg);
  const CALLS = [];
  for (let i = 0; i < 12; i++) {
    const line = document.createElementNS('http://www.w3.org/2000/svg', 'polyline');
    line.setAttribute('fill', 'none');
    line.setAttribute('stroke', C.or);
    line.setAttribute('stroke-width', '1');
    line.setAttribute('opacity', '0');
    svg.appendChild(line);
    const box = el(`<div class="call" style="opacity:0;"><b></b><span></span></div>`);
    root.appendChild(box);
    CALLS.push({line, box});
  }

  // tour cursor
  const cur = el(`<div class="cur" style="opacity:0;"></div>`);
  const ring = el(`<div class="ring"></div>`);
  root.appendChild(cur);
  root.appendChild(ring);

  const TLG = {x: 0, w: 0};
  const tlRect = () => tl.getBoundingClientRect();

  function cardHTML(code) {
    const a = ASSETS[code] || ASSETS['058'];
    const seedFlag = a.seed === false ? `<div style="font-size:9px;color:${C.or};font-weight:600;letter-spacing:0.05em;margin:2px 0;">⚠ NOT IN SEED BOM — VEHICLE HARDWARE</div>` : '';
    const rows = [
      row('TYPE', a.kind === 'make' ? 'MAKE · IN-HOUSE' : 'BUY'),
      row('VENDOR', a.vendor || (a.kind === 'make' ? '—' : '—')),
      row('UNIT COST', a.cost != null ? '$' + fmt(a.cost, 2) : a.kind === 'buy' ? 'UNPRICED' : '—'),
      row('UOM', a.uom || 'EA'),
    ];
    if (a.onHand != null) rows.push(row('ON HAND', String(a.onHand)));
    if (a.lot) rows.push(row('LOT', a.lot));
    if (a.in) rows.push(row('QTY IN ' + a.in, a.qty != null ? '×' + a.qty : '—'));
    if (a.in && ASSETS[a.in]) rows.push(row('PARENT', ASSETS[a.in].name.toUpperCase()));
    return `<div style="display:flex;gap:6px;align-items:center;margin-bottom:5px;">
        <span class="chip or">${code}</span><span class="chip">${a.kind.toUpperCase()}</span></div>
      ${seedFlag}
      <div style="font-family:Inter,sans-serif;font-weight:800;font-size:14px;line-height:1.2;margin-bottom:3px;">${a.name}</div>
      <div style="font-size:9px;color:${C.mute};letter-spacing:0.05em;margin-bottom:7px;">${statusOf(a)}</div>
      ${rows.join('')}`;
  }

  function stack(list, colX) {
    list.sort((a, b) => a.y - b.y);
    const top = 150, bot = 680, gap = 38;
    const g = list.length > 1 ? Math.min(gap, (bot - top) / (list.length - 1)) : gap;
    let ly = top;
    for (const c of list) {
      c.ly = ly;
      ly += g;
    }
    if (list.length && list[list.length - 1].ly > bot) {
      const sh = list[list.length - 1].ly - bot;
      for (const c of list) c.ly -= sh;
    }
    return colX;
  }

  function update(s) {
    const st = s.state;
    $('phase').textContent = s.phase;
    // phase2/metS live in P07 (mission), not P01 — $ is p01-scoped
    p07.querySelector('#phase2').textContent = s.phase;
    $('met').textContent = metStr(s.met);
    p07.querySelector('#metS').textContent = metStr(s.met);
    $('rows').innerHTML =
      row('ALTITUDE', fmt(st.alt / 1000, 1) + ' km') +
      row('VELOCITY', fmt(st.vel, 0) + ' m/s') +
      row('DYN PRESSURE', fmt(st.q / 1000, 2) + ' kPa') +
      row('G-LOAD', fmt(st.gLoad, 2) + ' g') +
      row('MASS', fmt(st.m / 1000, 2) + ' t');
    const mx = clamp01((s.met - CH.t0) / (CH.t1 - CH.t0)) * CH.w;
    $('mk').setAttribute('x1', mx);
    $('mk').setAttribute('x2', mx);
    const i = Math.max(0, Math.min(TAB.alt.length - 1, Math.round(s.met / (1 / 30))));
    $('da').setAttribute('cx', mx);
    $('da').setAttribute('cy', CH.h - (TAB.alt[i] / CH.aM) * (CH.h - 6) - 2);
    $('dv').setAttribute('cx', mx);
    $('dv').setAttribute('cy', CH.h - (TAB.vel[i] / CH.vM) * (CH.h - 6) - 2);

    $2('thrV').textContent = fmt(st.thr / 1000, 0) + ' kN';
    $2('thrB').style.width = clamp01(st.thr / V.f1) * 100 + '%';
    $2('pcV').textContent = fmt(st.pc, 0) + ' bar';
    $2('pcB').style.width = clamp01(st.pc / 130) * 100 + '%';
    $2('rpmV').textContent = fmt(st.rpm, 0) + ' rpm';
    $2('impG').setAttribute('transform', `rotate(${(st.spin % 360).toFixed(1)})`);
    $2('loxV').textContent = Math.round(st.lox * 100) + '%';
    $2('loxB').style.width = st.lox * 100 + '%';
    $2('fuelV').textContent = Math.round(st.fuel * 100) + '%';
    $2('fuelB').style.width = st.fuel * 100 + '%';

    for (const k of ISO) btn['iso:' + k].classList.toggle('on', s.iso === k);
    for (const k of VIEWS) btn['view:' + k].classList.toggle('on', s.view === k);
    for (const k of DISPLAY) btn['display:' + k].classList.toggle('on', !!(s.display && s.display[k]));
    playBtn.textContent = s.paused ? '▶' : '❚❚';

    const tlk = clamp01((s.met - CH.t0) / (CH.t1 - CH.t0));
    p07.querySelector('#tlf').style.width = tlk * 100 + '%';
    p07.querySelector('#tlk').style.left = tlk * 100 + '%';
    p07.querySelector('#spk').style.left = (s.speedK ?? 0.3) * 100 + '%';
    $2 && (p07.querySelector('#spdV').textContent = '×' + fmt(s.speed ?? 1, 1));

    card.innerHTML = cardHTML(s.sel || '058');
    for (const c in chips) chips[c].classList.toggle('on', c === s.sel);

    // callouts
    const list = s.callouts || [];
    const L = list.filter((c) => c.side === 'L');
    const R = list.filter((c) => c.side === 'R');
    stack(L, 340);
    stack(R, 1110);
    let ci = 0;
    for (const c of [...L, ...R]) {
      if (ci >= CALLS.length) break;
      const {line, box} = CALLS[ci++];
      const isL = c.side === 'L';
      const bx = isL ? 340 : 1110;
      box.style.left = bx + 'px';
      box.style.top = c.ly + 'px';
      box.style.opacity = c.o ?? 1;
      box.querySelector('b').textContent = c.text;
      box.querySelector('span').textContent = c.sub || '';
      const ax = isL ? bx + 170 : bx;
      const ay = c.ly + 15;
      line.setAttribute('points', `${ax},${ay} ${ax + (isL ? 18 : -18)},${ay} ${c.x},${c.y}`);
      line.setAttribute('opacity', (c.o ?? 1) * 0.7);
    }
    for (; ci < CALLS.length; ci++) {
      CALLS[ci].line.setAttribute('opacity', '0');
      CALLS[ci].box.style.opacity = '0';
    }
  }

  function pointer(c) {
    if (!c) {
      cur.style.opacity = '0';
      ring.style.opacity = '0';
      return;
    }
    cur.style.opacity = '1';
    cur.style.left = c.x + 'px';
    cur.style.top = c.y + 'px';
    cur.style.transform = `scale(${c.press ? 0.8 : 1})`;
    if (c.ring) {
      ring.style.opacity = String(1 - c.ring);
      const s = 0.5 + c.ring * 1.6;
      ring.style.left = c.x + 'px';
      ring.style.top = c.y + 'px';
      ring.style.transform = `scale(${s})`;
    } else ring.style.opacity = '0';
  }

  return {root, btn, spots, chips, card, TL: TLG, update, pointer, metStr, tlRect};
}