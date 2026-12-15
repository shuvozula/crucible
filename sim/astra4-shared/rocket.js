// The rocket, built from code in real metres. Every mesh carries the seed-BOM asset code it stands for, so a click
// anywhere on the vehicle opens that asset's card in the console. Stack (root origin = engine section bottom, y = 0):
//   engine section 0..1.15 · fuel tank 1.15..5.95 · LOX tank 5.95..9.95 · joint 9.95 · interstage ..11.25 ·
//   upper stage ..14.15 · fairing ..16.55. Nozzle hangs to -1.68. Diameter 1.6 m.
// Vehicle hardware the seed BOM does not contain (upper stage tank, upper stage engine) is drawn and flagged.
import * as THREE from 'three';

const DEG = Math.PI / 180;
const V3 = THREE.Vector3;

// ---------------------------------------------------------------- seed BOM registry
// From the rocket dataset spec (docs/specs/2026-12-13-full-rocket-dataset-spec.md) + the d015 tree it reuses.
// kind: make|buy · status/vendor/cost/uom/onHand/lot: null when the seed does not carry one · tags: isolate groups.
const A = (name, kind, x = {}) => ({name, kind, status: null, vendor: null, cost: null, uom: 'EA', onHand: null, lot: null, in: null, qty: null, tags: [], major: false, shell: false, ...x});
export const ASSETS = {
  '058': A('Rocket', 'make', {status: 'released_to_production'}),
  '078': A('First-Stage Assembly', 'make', {status: 'released_as_prototype', in: '058', qty: 1, tags: ['stage1']}),
  '079': A('LOX Tank', 'make', {status: 'released_to_production', in: '078', qty: 1, tags: ['stage1'], major: true, shell: true}),
  '080': A('Fuel Tank', 'make', {status: 'released_to_production', in: '078', qty: 1, tags: ['stage1'], major: true, shell: true}),
  '081': A('Engine Section', 'make', {status: 'design_under_review', in: '078', qty: 1, tags: ['stage1'], major: true, shell: true}),
  '082': A('Grid Fin Assembly', 'make', {status: 'design_draft', in: '078', qty: 4, tags: ['stage1'], major: true}),
  '024': A('Stage Separation Nut', 'buy', {vendor: 'McMaster-Carr', cost: 12.75, status: 'kitted_allocated', onHand: 72, lot: 'LOT-SSN-0922', tags: ['stage1', 'sep'], major: true}),
  '059': A('First-Stage Engine', 'make', {status: 'released_as_prototype', in: '081', qty: 1, tags: ['stage1', 'engine'], major: true}),
  '086': A('Engine Mount Ring', 'buy', {vendor: 'McMaster-Carr', cost: 425, onHand: 1, lot: 'LOT-EMR-0818', in: '081', qty: 1, tags: ['stage1']}),
  '083': A('2219 Aluminium Alloy Sheet', 'buy', {vendor: 'McMaster-Carr', cost: 210, status: 'planned_scheduled', onHand: 10, lot: 'LOT-2219-0815', tags: ['stage1']}),
  '084': A('Cryogenic Tank Insulation', 'buy', {vendor: 'McMaster-Carr', cost: 88, status: 'planned_scheduled', onHand: 2, lot: 'LOT-INS-0816', tags: ['stage1']}),
  '085': A('Titanium Grid Fin Stock', 'buy', {vendor: 'McMaster-Carr', cost: 340, status: 'planned_scheduled', onHand: 10, lot: 'LOT-TIG-0817', tags: ['stage1']}),
  '028': A('Servo Motor SM-220', 'buy', {vendor: 'McMaster-Carr', cost: 310, status: 'planned_scheduled', onHand: 10, lot: 'LOT-SM2-0234', tags: ['stage1', 'fairing'], major: true}),
  '060': A('Engine Frame / Thrust Structure', 'make', {status: 'released_to_production', in: '059', qty: 1, tags: ['engine'], major: true}),
  '061': A('Combustion Chamber', 'make', {in: '059', qty: 1, tags: ['engine'], major: true}),
  '062': A('Nozzle Assembly', 'make', {status: 'design_under_review', in: '059', qty: 1, tags: ['engine'], major: true}),
  '063': A('Turbopump Assembly', 'make', {in: '059', qty: 1, tags: ['engine'], major: true}),
  '064': A('Turbine Wheel', 'make', {status: 'design_under_review', in: '063', qty: 1, tags: ['engine']}),
  '065': A('Pump Impeller', 'make', {status: 'design_under_review', in: '063', qty: 1, tags: ['engine']}),
  '066': A('Injector', 'make', {status: 'design_under_review', in: '059', qty: 1, tags: ['engine'], major: true}),
  '067': A('Gimbal Actuator', 'buy', {vendor: 'McMaster-Carr', cost: 1850, onHand: 1, lot: 'LOT-GMB-0811', in: '059', qty: 1, tags: ['engine']}),
  '068': A('Main Fuel Valve', 'buy', {vendor: 'McMaster-Carr', cost: 940, onHand: 1, lot: 'LOT-FVX-0812', in: '059', qty: 1, tags: ['engine']}),
  '069': A('Main Oxidizer Valve', 'buy', {vendor: 'McMaster-Carr', cost: 980, onHand: 1, lot: 'LOT-OVX-0813', in: '059', qty: 1, tags: ['engine']}),
  '070': A('Ignition System', 'buy', {vendor: 'McMaster-Carr', cost: 320, onHand: 1, lot: 'LOT-IGN-0814', in: '059', qty: 1, tags: ['engine']}),
  '071': A('Feed Plumbing / Manifold', 'make', {status: 'design_under_review', in: '059', qty: 1, tags: ['engine'], major: true}),
  '072': A('Inconel 718 Stock', 'buy', {onHand: 0, tags: ['engine']}),
  '073': A('High-Temp Bearings', 'buy', {onHand: 0, tags: ['engine']}),
  '074': A('Seal / Gasket Kit', 'buy', {onHand: 0, tags: ['engine']}),
  '075': A('Plumbing Fittings', 'buy', {vendor: 'McMaster-Carr', cost: 76, uom: 'PK', onHand: 24, lot: 'LOT-FIT-0819', tags: ['engine']}),
  '076': A('Regen Cooling Tubing', 'buy', {vendor: 'McMaster-Carr', cost: 12.4, uom: 'FT', onHand: 110, lot: 'LOT-COO-0820', tags: ['engine']}),
  '077': A('Turbine Blade Casting', 'buy', {onHand: 0, tags: ['engine']}),
  '022': A('Hex Bolt M6 (PK/100)', 'buy', {vendor: 'McMaster-Carr', cost: 8.25, status: 'kitted_allocated', onHand: 64, lot: 'LOT-M6-1290', uom: 'PK', tags: ['engine']}),
  '048': A('Rocket Upper Stage', 'make', {status: 'released_to_production', in: '058', qty: 1, tags: ['upper'], major: true}),
  '049': A('Fairing Assembly', 'make', {status: 'released_to_production', in: '048', qty: 1, tags: ['upper', 'fairing'], major: true, shell: true}),
  '050': A('Fairing Hinge Bracket', 'make', {status: 'released_as_prototype', onHand: 6, lot: 'LOT-HVY-01', in: '049', qty: 4, tags: ['fairing'], major: true}),
  '026': A('Fairing Hinge Pin', 'buy', {vendor: 'McMaster-Carr', cost: 22, status: 'planned_scheduled', onHand: 8, in: '049', qty: 8, tags: ['fairing'], major: true}),
  '019': A('2024-T6 Aluminium Sheet 4x8', 'buy', {vendor: 'McMaster-Carr', cost: 148, status: 'planned_scheduled', onHand: 24, in: '049', qty: 2, tags: ['fairing']}),
  '051': A('Interstage Ring', 'make', {status: 'released_to_production', in: '048', qty: 1, tags: ['upper', 'sep'], major: true, shell: true}),
  '052': A('Interstage Stringer', 'make', {status: 'design_under_review', in: '051', qty: 8, tags: ['sep'], major: true}),
  '021': A('304 Stainless Sheet', 'buy', {vendor: 'McMaster-Carr', cost: 4.85, status: 'planned_scheduled', uom: 'KG', onHand: 6, in: '051', qty: 4, tags: ['sep']}),
  '027': A('Titanium Fastener Kit', 'buy', {vendor: 'McMaster-Carr', cost: 145, status: 'kitted_allocated', onHand: 2, in: '048', qty: 2, tags: ['upper']}),
  '053': A('Stage Avionics Bay', 'make', {status: 'design_under_review', in: '048', qty: 1, tags: ['upper', 'avionics'], major: true}),
  '054': A('Wiring Harness', 'make', {status: 'design_draft', in: '053', qty: 1, tags: ['avionics'], major: true}),
  '030': A('STM32H743 Avionics Controller Board', 'buy', {vendor: 'NewEgg', cost: 24.9, status: 'planned_scheduled', onHand: 3, in: '053', qty: 2, tags: ['avionics'], major: true}),
  '031': A('Proximity Sensor PZ-88', 'buy', {vendor: 'McMaster-Carr', cost: 65, status: 'planned_scheduled', onHand: 4, in: '053', qty: 4, tags: ['avionics'], major: true}),
  '032': A('Ruggedized Avionics Enclosure', 'buy', {vendor: 'Amazon', cost: 31, status: 'planned_scheduled', onHand: 1, in: '053', qty: 1, tags: ['avionics'], major: true}),
  '033': A('Ruggedized SSD Module 1TB', 'buy', {vendor: 'Amazon', status: 'planned_scheduled', onHand: 0, in: '053', qty: 1, tags: ['avionics'], major: true}),
  '023': A('Counterscrew M4 (PK/100)', 'buy', {vendor: 'McMaster-Carr', cost: 6.4, status: 'kitted_allocated', uom: 'PK', onHand: 240, in: '052', qty: 24, tags: ['sep']}),
  '029': A('Structural Epoxy Adhesive Film', 'buy', {vendor: 'McMaster-Carr', status: 'planned_scheduled', onHand: 0, in: '052', qty: 1, tags: ['sep']}),
  '034': A('D-Sub Connector Pack', 'buy', {vendor: 'NewEgg', cost: 18.6, status: 'kitted_allocated', uom: 'PK', onHand: 8, in: '054', qty: 6, tags: ['avionics']}),
  '035': A('Shielded Wire 22AWG', 'buy', {vendor: 'Amazon', cost: 0.35, status: 'kitted_allocated', uom: 'FT', onHand: 300, in: '054', qty: 250, tags: ['avionics']}),
  '036': A('EMI Ferrite Core Set', 'buy', {vendor: 'NewEgg', status: 'planned_scheduled', onHand: 0, uom: 'PK', in: '054', qty: 3, tags: ['avionics']}),
  '020': A('6061 Aluminium Block', 'buy', {vendor: 'McMaster-Carr', cost: 86.5, status: 'planned_scheduled', onHand: 6, in: '050', qty: 1, tags: ['fairing']}),
  '025': A('Linear Bushing 8mm', 'buy', {vendor: 'McMaster-Carr', cost: 9.8, status: 'kitted_allocated', onHand: 12, in: '050', qty: 2, tags: ['fairing']}),
  // drawn but absent from the seed: the MES data gap, flagged on the card
  U2T: A('Upper Stage Tank', 'make', {seed: false, tags: ['upper'], major: true}),
  U2E: A('Upper Stage Engine', 'make', {seed: false, tags: ['upper'], major: true}),
};

// ---------------------------------------------------------------- materials
const std = (o) => new THREE.MeshStandardMaterial({envMapIntensity: 0.5, ...o});
export const MAT = {
  skin: std({color: '#f2efe8', roughness: 0.5, metalness: 0.04}),
  skin2: std({color: '#d9d4c9', roughness: 0.55, metalness: 0.05}),
  ti: std({color: '#9aa0a6', roughness: 0.45, metalness: 0.7}),
  tiDark: std({color: '#666c72', roughness: 0.5, metalness: 0.65}),
  inconel: std({color: '#7d7468', roughness: 0.5, metalness: 0.6}),
  steel: std({color: '#b9bec4', roughness: 0.38, metalness: 0.8}),
  foam: std({color: '#f7f4ec', roughness: 0.9, metalness: 0}),
  pcb: std({color: '#2e7d4f', roughness: 0.6, metalness: 0.1}),
  lox: std({color: '#bcd8e8', roughness: 0.2, metalness: 0, transparent: true, opacity: 0.85}),
  rp1: std({color: '#d8a24a', roughness: 0.35, metalness: 0, transparent: true, opacity: 0.9}),
  dark: std({color: '#3a3630', roughness: 0.6, metalness: 0.3}),
};

// ---------------------------------------------------------------- geometry helpers
const lathe = (prof, seg = 48, thetaStart = 0, thetaLength = Math.PI * 2) =>
  new THREE.LatheGeometry(prof.map(([r, y]) => new THREE.Vector2(r, y)), seg, thetaStart, thetaLength);
const cyl = (r, h, seg = 24, open = false) => new THREE.CylinderGeometry(r, r, h, seg, 1, open);
const box = (w, h, d) => new THREE.BoxGeometry(w, h, d);
const tor = (r, tube, seg = 8, tub = 32) => new THREE.TorusGeometry(r, tube, seg, tub);

export function buildRocket() {
  const root = new THREE.Group();
  root.userData.code = '058';
  const parts = {};
  const allMats = [];
  const anchors = {};

  const rec = (code, tags) => {
    const r = parts[code] || (parts[code] = {code, groups: [], meshes: [], mats: [], tags: tags || ASSETS[code].tags, explode: [], major: ASSETS[code].major, shell: ASSETS[code].shell});
    return r;
  };
  // add a group to a part: clones materials per mesh so section/x-ray/select never leak across parts
  const grp = (code, parent, opts = {}) => {
    const g = new THREE.Group();
    g.userData.code = code;
    if (opts.pos) g.position.set(...opts.pos);
    if (opts.rot) g.rotation.set(...opts.rot);
    const r = rec(code, opts.tags);
    r.groups.push(g);
    r.explode.push(new V3(...(opts.explode || [0, 0, 0])));
    r.base = r.base || [];
    r.base.push(g.position.clone());
    parent.add(g);
    if (opts.anchor) {
      const a = new THREE.Object3D();
      a.position.set(...opts.anchor);
      g.add(a);
      anchors[code] = anchors[code] || [];
      anchors[code].push(a);
    }
    return g;
  };
  // mesh helper inside a group being built
  const mk = (g, geo, mat, pos, rot, code) => {
    const m = new THREE.Mesh(geo, mat);
    if (pos) m.position.set(...pos);
    if (rot) m.rotation.set(...rot);
    if (code) m.userData.code = code;
    g.add(m);
    return m;
  };

  const gS1 = new THREE.Group(); gS1.userData.code = '078'; root.add(gS1);
  const gS2 = new THREE.Group(); gS2.userData.code = '048'; root.add(gS2);

  // ---------------------------------------------------------------- engine section + engine (ASSET-081 / 059)
  const gSec = grp('081', gS1, {explode: [0, -1.5, 0], anchor: [0.62, 0.6, 0.3]});
  mk(gSec, new THREE.CylinderGeometry(0.8, 0.8, 1.15, 48, 1, true), MAT.skin, [0, 0.575, 0]).material.side = THREE.DoubleSide;
  mk(gSec, tor(0.78, 0.05, 8, 48), MAT.skin2, [0, 0.06, 0], [Math.PI / 2, 0, 0]);
  mk(gSec, tor(0.8, 0.02, 6, 48), MAT.tiDark, [0, 1.13, 0], [Math.PI / 2, 0, 0], '083');

  const gRing = grp('086', gS1, {pos: [0, 0.35, 0], explode: [0, 0.45, 0]});
  mk(gRing, tor(0.5, 0.07, 10, 40), MAT.steel, [0, 0, 0], [Math.PI / 2, 0, 0]);

  const gEng = grp('059', gS1, {anchor: [0.2, 0.35, 0.62]});
  // frame 060 + bolts 022
  const gFrame = grp('060', gEng, {explode: [0, 0.55, 0], anchor: [0.52, 1.06, 0]});
  mk(gFrame, cyl(0.6, 0.09, 40), MAT.ti, [0, 1.0, 0]);
  for (let k = 0; k < 3; k++) mk(gFrame, box(0.06, 0.72, 0.12), MAT.ti, [Math.cos(k * 2.094 + 0.5) * 0.5, 0.6, Math.sin(k * 2.094 + 0.5) * 0.5], [0, -k * 2.094 - 0.5, 0]);
  mk(gFrame, tor(0.48, 0.055, 8, 40), MAT.ti, [0, 0.28, 0], [Math.PI / 2, 0, 0]);
  const gBolts = grp('022', gEng, {explode: [0, 0.75, 0]});
  for (let k = 0; k < 6; k++) mk(gBolts, cyl(0.026, 0.05, 6), MAT.steel, [Math.cos(k * 1.047) * 0.45, 1.06, Math.sin(k * 1.047) * 0.45]);
  // chamber 061 + cooling tubes 076
  const gCh = grp('061', gEng, {explode: [0, -0.45, 0], anchor: [-0.26, 0.62, 0]});
  mk(gCh, cyl(0.21, 0.5, 32), MAT.inconel, [0, 0.62, 0]);
  const gCool = grp('076', gEng, {explode: [0.3, -0.25, 0.6]});
  for (let k = 0; k < 10; k++) mk(gCool, cyl(0.014, 0.5, 6), MAT.steel, [Math.cos(k * 0.628) * 0.235, 0.62, Math.sin(k * 0.628) * 0.235]);
  // nozzle 062
  const gNoz = grp('062', gEng, {explode: [0, -1.3, 0], anchor: [0.32, -1.0, 0]});
  mk(gNoz, lathe([[0.14, 0.37], [0.16, 0.25], [0.2, 0.05], [0.27, -0.35], [0.35, -0.8], [0.43, -1.25], [0.475, -1.6], [0.475, -1.68]]), MAT.inconel).material.side = THREE.DoubleSide;
  mk(gNoz, tor(0.3, 0.018, 6, 32), MAT.tiDark, [0, -0.5, 0], [Math.PI / 2, 0, 0]);
  mk(gNoz, tor(0.4, 0.018, 6, 32), MAT.tiDark, [0, -1.1, 0], [Math.PI / 2, 0, 0]);
  // injector 066 + fittings 075
  const gInj = grp('066', gEng, {explode: [0, 0.3, 0], anchor: [0.22, 0.95, 0]});
  mk(gInj, cyl(0.28, 0.1, 32), MAT.steel, [0, 0.92, 0]);
  mk(gInj, tor(0.24, 0.02, 6, 32), MAT.tiDark, [0, 0.98, 0], [Math.PI / 2, 0, 0]);
  const gFit = grp('075', gEng, {explode: [0, 0.55, 0.3]});
  for (let k = 0; k < 4; k++) mk(gFit, cyl(0.022, 0.08, 8), MAT.steel, [Math.cos(k * 1.571 + 0.78) * 0.18, 1.0, Math.sin(k * 1.571 + 0.78) * 0.18]);
  // turbopump 063 with spinning turbine 064 + impeller 065
  const gTp = grp('063', gEng, {pos: [0.55, 0, 0], explode: [1.0, 0.25, 0], anchor: [0.78, 0.82, 0]});
  mk(gTp, cyl(0.16, 0.4, 24), MAT.tiDark, [0, 0.62, 0]);
  mk(gTp, cyl(0.13, 0.24, 24), MAT.ti, [0, 0.92, 0]);
  mk(gTp, cyl(0.03, 0.5, 10), MAT.steel, [0, 0.75, 0], [Math.PI / 2, 0, 0]);
  const spin = new THREE.Group();
  spin.position.set(0, 0.75, 0);
  gTp.add(spin);
  const gTur = grp('064', spin, {explode: [0.35, 0, 0.3]});
  mk(gTur, cyl(0.09, 0.02, 20), MAT.steel, [0, 0, 0.16], [Math.PI / 2, 0, 0]);
  for (let k = 0; k < 10; k++) mk(gTur, box(0.016, 0.06, 0.02), MAT.steel, [Math.cos(k * 0.628) * 0.055, Math.sin(k * 0.628) * 0.055, 0.16], [0, 0, k * 0.628]);
  const gImp = grp('065', spin, {explode: [0.35, 0, -0.3]});
  mk(gImp, cyl(0.085, 0.03, 20), MAT.ti, [0, 0, -0.16], [Math.PI / 2, 0, 0]);
  for (let k = 0; k < 8; k++) mk(gImp, box(0.014, 0.055, 0.02), MAT.ti, [Math.cos(k * 0.785) * 0.05, Math.sin(k * 0.785) * 0.05, -0.16], [0, 0, k * 0.785 + 0.4]);
  // gimbal 067, valves 068/069, igniters 070, plumbing 071
  const gGim = grp('067', gEng, {pos: [-0.55, 0.55, 0], explode: [-0.9, 0, 0]});
  mk(gGim, cyl(0.06, 0.42, 12), MAT.steel, [0, 0, 0], [0, 0, 0.35]);
  mk(gGim, cyl(0.025, 0.3, 8), MAT.tiDark, [0.1, 0.25, 0], [0, 0, 0.35]);
  const gVF = grp('068', gEng, {pos: [0.6, 0.45, 0.3], explode: [0.55, 0, 0.55]});
  mk(gVF, cyl(0.09, 0.2, 16), MAT.steel);
  mk(gVF, box(0.1, 0.08, 0.1), MAT.dark, [0, 0.14, 0]);
  const gVO = grp('069', gEng, {pos: [-0.6, 0.45, -0.3], explode: [-0.55, 0, -0.55]});
  mk(gVO, cyl(0.09, 0.2, 16), MAT.steel);
  mk(gVO, box(0.1, 0.08, 0.1), MAT.dark, [0, 0.14, 0]);
  const gIgn = grp('070', gEng, {pos: [0, 0.18, -0.3], explode: [0, -0.25, -0.7]});
  mk(gIgn, cyl(0.035, 0.16, 10), MAT.dark, [0.12, 0, 0], [0.5, 0, 0.3]);
  mk(gIgn, cyl(0.035, 0.16, 10), MAT.dark, [-0.12, 0, 0], [0.5, 0, -0.3]);
  const gPl = grp('071', gEng, {explode: [0, 0.35, -0.9], anchor: [-0.3, 0.92, -0.5]});
  mk(gPl, tor(0.45, 0.035, 8, 40), MAT.steel, [0, 0.95, 0], [Math.PI / 2, 0, 0]);
  mk(gPl, cyl(0.03, 0.5, 8), MAT.steel, [0.6, 0.7, 0.3], [0.3, 0, -0.2]);
  mk(gPl, cyl(0.03, 0.5, 8), MAT.steel, [-0.6, 0.7, -0.3], [-0.3, 0, 0.2]);
  mk(gPl, cyl(0.03, 0.45, 8), MAT.steel, [0.4, 0.75, 0], [0, 0, 0.9]);

  // ---------------------------------------------------------------- tanks (080 / 079)
  const gFuel = grp('080', gS1, {explode: [0, -0.7, 0], anchor: [0.62, 3.5, 0]});
  mk(gFuel, lathe([[0.001, 0.88], [0.35, 0.92], [0.6, 1.02], [0.78, 1.18], [0.8, 1.4], [0.8, 5.9]]), MAT.skin).material.side = THREE.DoubleSide;
  for (const y of [2.2, 3.5, 4.8]) mk(gFuel, tor(0.805, 0.018, 6, 48), MAT.tiDark, [0, y, 0], [Math.PI / 2, 0, 0], '083');
  const gInsF = grp('084', gS1, {explode: [0, -0.7, 0]});
  mk(gInsF, cyl(0.76, 4.4, 32, true), MAT.foam, [0, 3.6, 0]).material.side = THREE.DoubleSide;
  const loxF = mk(gFuel, cyl(0.72, 4.4, 32), MAT.rp1, [0, 3.6, 0]);
  loxF.userData.flame = 'fuel';
  const gLox = grp('079', gS1, {explode: [0, 0.8, 0], anchor: [0.62, 7.5, 0]});
  mk(gLox, lathe([[0.8, 5.95], [0.8, 9.5], [0.76, 9.75], [0.65, 9.9], [0.45, 9.95]]), MAT.skin).material.side = THREE.DoubleSide;
  mk(gLox, tor(0.8, 0.02, 6, 48), MAT.tiDark, [0, 5.97, 0], [Math.PI / 2, 0, 0], '083');
  mk(gLox, tor(0.805, 0.018, 6, 48), MAT.tiDark, [0, 7.7, 0], [Math.PI / 2, 0, 0], '083');
  const gInsL = grp('084', gS1, {explode: [0, 0.8, 0]});
  mk(gInsL, cyl(0.76, 3.6, 32, true), MAT.foam, [0, 7.75, 0]).material.side = THREE.DoubleSide;
  const loxM = mk(gLox, cyl(0.72, 3.6, 32), MAT.lox, [0, 7.75, 0]);
  loxM.userData.flame = 'lox';

  // ---------------------------------------------------------------- grid fins (082 ×4) + servos 028
  const gFins = new THREE.Group(); gFins.userData.code = '082'; gS1.add(gFins);
  for (let k = 0; k < 4; k++) {
    const az = k * Math.PI / 2 + Math.PI / 4;
    const gf = grp('082', gFins, {pos: [0, 9.3, 0], rot: [0, az, 0], explode: [1.3, 0, 0], anchor: k === 0 ? [1.35, 9.3, 0] : null});
    mk(gf, box(0.03, 0.5, 0.05), MAT.ti, [1.16, 0, 0], null, '085');
    mk(gf, box(0.03, 0.5, 0.05), MAT.ti, [1.52, 0, 0], null, '085');
    mk(gf, box(0.39, 0.03, 0.05), MAT.ti, [1.34, 0.24, 0], null, '085');
    mk(gf, box(0.39, 0.03, 0.05), MAT.ti, [1.34, -0.24, 0], null, '085');
    for (const x of [1.25, 1.34, 1.43]) mk(gf, box(0.016, 0.46, 0.035), MAT.ti, [x, 0, 0], null, '085');
    mk(gf, box(0.36, 0.016, 0.035), MAT.ti, [1.34, 0.1, 0], null, '085');
    mk(gf, box(0.36, 0.016, 0.035), MAT.ti, [1.34, -0.1, 0], null, '085');
    mk(gf, box(0.1, 0.09, 0.09), MAT.dark, [0.86, 0, 0], null, '028');
  }
  // separation nuts 024: 24 at the stage joint, 16 at the interstage top
  const gNut1 = grp('024', gS1, {explode: [0, 0.3, 0], anchor: [0.86, 9.95, 0]});
  for (let k = 0; k < 24; k++) mk(gNut1, cyl(0.028, 0.05, 6), MAT.steel, [Math.cos(k * 0.2618) * 0.83, 9.95, Math.sin(k * 0.2618) * 0.83]);

  // ---------------------------------------------------------------- upper stage (048): interstage, tank, engine, avionics
  const gInter = grp('051', gS2, {explode: [0, 0.6, 0], anchor: [0.62, 10.6, 0]});
  mk(gInter, cyl(0.8, 1.3, 48, true), MAT.skin, [0, 10.6, 0]).material.side = THREE.DoubleSide;
  for (let k = 0; k < 8; k++) mk(gInter, box(0.03, 1.24, 0.08), MAT.skin2, [Math.cos(k * 0.785) * 0.74, 10.6, Math.sin(k * 0.785) * 0.74], [0, -k * 0.785, 0], '052');
  const gNut2 = grp('024', gS2, {explode: [0, 0.9, 0]});
  for (let k = 0; k < 16; k++) mk(gNut2, cyl(0.028, 0.05, 6), MAT.steel, [Math.cos(k * 0.3927) * 0.83, 11.28, Math.sin(k * 0.3927) * 0.83]);
  const gU2T = grp('U2T', gS2, {explode: [0, 1.8, 0], anchor: [0.62, 12.7, 0]});
  mk(gU2T, cyl(0.8, 2.9, 48, true), MAT.skin, [0, 12.7, 0]).material.side = THREE.DoubleSide;
  mk(gU2T, tor(0.8, 0.02, 6, 48), MAT.tiDark, [0, 14.13, 0], [Math.PI / 2, 0, 0]);
  const gU2E = grp('U2E', gS2, {explode: [0, 0.2, 0], anchor: [0.5, 10.9, 0]});
  mk(gU2E, lathe([[0.16, 11.6], [0.2, 11.3], [0.3, 10.9], [0.45, 10.5], [0.6, 10.35], [0.62, 10.3]]), MAT.inconel).material.side = THREE.DoubleSide;
  mk(gU2E, cyl(0.16, 0.3, 20), MAT.tiDark, [0, 11.72, 0]);
  // avionics bay 053: enclosure 032, boards 030, ssd 033, sensors 031, harness 054
  const gBay = grp('053', gS2, {explode: [0, 0, 1.3], anchor: [0.34, 11.75, 0]});
  mk(gBay, box(0.46, 0.36, 0.32), MAT.steel, [0, 11.75, 0], null, '032');
  const gBrd = grp('030', gS2, {explode: [0, 0, 1.55]});
  mk(gBrd, box(0.02, 0.2, 0.15), MAT.pcb, [0.1, 11.75, 0.05], null, '030');
  mk(gBrd, box(0.02, 0.2, 0.15), MAT.pcb, [-0.1, 11.75, 0.05], null, '030');
  mk(gBrd, box(0.12, 0.04, 0.09), MAT.dark, [0, 11.62, 0.08], null, '033');
  const gSen = grp('031', gS2, {explode: [0, 0, 1.55]});
  for (const [x, z] of [[0.2, 0.18], [-0.2, 0.18], [0.2, -0.18], [-0.2, -0.18]]) mk(gSen, cyl(0.028, 0.07, 10), MAT.steel, [x, 11.6, z], [Math.PI / 2, 0, 0], '031');
  const gHrn = grp('054', gS2, {explode: [0, -0.3, 1.3], anchor: [0, 11.35, 0.3]});
  mk(gHrn, cyl(0.025, 0.5, 8), MAT.dark, [0.14, 11.35, 0.1], [0.2, 0, 0.15]);
  mk(gHrn, cyl(0.025, 0.5, 8), MAT.dark, [-0.14, 11.35, 0.1], [-0.2, 0, -0.15]);

  // ---------------------------------------------------------------- fairing (049): two clamshell halves on hinges
  const gFair = grp('049', gS2, {pos: [0, 14.15, 0], explode: [0, 2.6, 0]});
  const PROF = [[0.8, 0], [0.79, 0.35], [0.74, 0.8], [0.64, 1.3], [0.5, 1.8], [0.32, 2.2], [0.14, 2.4], [0.02, 2.45]];
  const halfA = grp('049', gFair, {explode: [0.5, 0.4, 0], anchor: [0.5, 15.2, 0]});
  mk(halfA, lathe(PROF, 32, 0, Math.PI), MAT.skin).material.side = THREE.DoubleSide;
  const halfB = grp('049', gFair, {explode: [-0.5, 0.4, 0]});
  mk(halfB, lathe(PROF, 32, Math.PI, Math.PI), MAT.skin).material.side = THREE.DoubleSide;
  const gBrk = grp('050', gS2, {explode: [0, 2.2, 0], anchor: [0, 14.1, 0.5]});
  for (const z of [0.45, -0.45]) { mk(gBrk, box(0.1, 0.12, 0.08), MAT.ti, [0.06, 14.1, z]); mk(gBrk, box(0.1, 0.12, 0.08), MAT.ti, [-0.06, 14.1, z]); }
  const gPin = grp('026', gS2, {explode: [0, 2.35, 0], anchor: [0, 14.15, -0.5]});
  for (const z of [-0.6, -0.2, 0.2, 0.6]) { mk(gPin, cyl(0.018, 0.16, 8), MAT.steel, [0.05, 14.15, z], [Math.PI / 2, 0, 0]); mk(gPin, cyl(0.018, 0.16, 8), MAT.steel, [-0.05, 14.15, z], [Math.PI / 2, 0, 0]); }
  const gSrv = grp('028', gS2, {explode: [0, 2.45, 0]});
  mk(gSrv, box(0.12, 0.1, 0.1), MAT.dark, [0.3, 14.4, 0]);
  mk(gSrv, box(0.12, 0.1, 0.1), MAT.dark, [-0.3, 14.4, 0]);

  // ---------------------------------------------------------------- plume
  const plumeMat = std({color: '#2a0d02', emissive: '#ff7a2a', emissiveIntensity: 0.9, roughness: 1, transparent: true, opacity: 0, depthWrite: false, side: THREE.DoubleSide});
  const plume = new THREE.Mesh(new THREE.CylinderGeometry(0.46, 1.05, 3.2, 24, 1, true), plumeMat);
  plume.position.set(0, -3.3, 0);
  plume.visible = false;
  gS1.add(plume);
  const plumeLight = new THREE.PointLight('#ff8a3a', 0, 14, 2);
  plumeLight.position.set(0, -2.4, 0);
  gS1.add(plumeLight);

  // clone materials per mesh once every group is populated: section/x-ray/select must not leak across parts
  for (const code in parts) {
    const p = parts[code];
    for (const g of p.groups) g.traverse((o) => {
      if (!o.isMesh) return;
      o.material = o.material.clone();
      o.userData.baseSide = o.material.side;
      o.castShadow = true;
      o.receiveShadow = true;
      p.meshes.push(o);
      if (!p.mats.includes(o.material)) { p.mats.push(o.material); allMats.push(o.material); }
    });
  }

  // ---------------------------------------------------------------- state
  const clip = new THREE.Plane(new V3(-1, 0, 0), 0);
  let lastSel = null;
  const setSel = (code) => {
    if (code === lastSel) return;
    if (lastSel && parts[lastSel]) for (const m of parts[lastSel].mats) { m.emissive.setHex(0x000000); m.emissiveIntensity = 1; }
    lastSel = code;
    if (code && parts[code]) for (const m of parts[code].mats) { m.emissive.set('#e0511f'); m.emissiveIntensity = 0.38; }
  };

  function update(s) {
    root.rotation.x = (90 - s.pitch) * DEG;
    gS1.position.y = s.sep;
    gS1.rotation.z = s.tumble;
    for (const code in parts) {
      const p = parts[code];
      p.groups.forEach((g, i) => {
        g.position.copy(p.base[i]).addScaledVector(p.explode[i], s.explode);
        const vis = s.iso === 'vehicle' || p.tags.includes(s.iso);
        g.visible = vis && !(code === '054' && s.iso === 'avionics' && false);
      });
    }
    gFins.visible = s.iso === 'vehicle' || parts['082'].tags.includes(s.iso);
    const cut = s.section > 0.02;
    for (const m of allMats) {
      if (cut !== m.userData.cut) { m.userData.cut = cut; m.needsUpdate = true; }
      m.side = cut ? THREE.DoubleSide : m.userData.baseSide;
      m.clippingPlanes = cut ? [clip] : [];
    }
    for (const code in parts) {
      const p = parts[code];
      if (!p.shell) continue;
      const x = s.xray > 0.02;
      for (const m of p.mats) {
        m.transparent = x;
        m.opacity = x ? 0.14 : 1;
        m.depthWrite = !x;
      }
    }
    halfA.rotation.z = -s.fairing * 1.0;
    halfB.rotation.z = s.fairing * 1.0;
    spin.rotation.z = -s.spin * DEG;
    // propellant levels follow the tanks' gauges
    loxM.scale.y = Math.max(0.001, s.lox); loxM.position.y = 5.95 + 3.6 * s.lox / 2;
    loxF.scale.y = Math.max(0.001, s.fuel); loxF.position.y = 1.4 + 4.4 * s.fuel / 2;
    loxM.visible = loxM.scale.y > 0.01; loxF.visible = loxF.scale.y > 0.01;
    // plume
    const burn = s.thrust > 1000;
    plume.visible = burn && (s.iso === 'vehicle' || s.iso === 'stage1' || s.iso === 'engine');
    plumeLight.intensity = burn ? 3 * Math.min(1, s.thrust / 225000) : 0;
    if (burn) {
      const len = 0.55 + 1.5 * Math.min(1.2, s.thrust / 225000);
      const fl = 1 + 0.05 * Math.sin(s.t * 43) + 0.03 * Math.sin(s.t * 71);
      plume.scale.set(fl, len, fl);
      plume.position.y = -1.68 - 1.6 * len;
      plumeMat.opacity = 0.5 + 0.3 * Math.min(1, s.thrust / 225000);
    }
    setSel(s.sel);
  }

  const pick = (raycaster) => {
    const hit = raycaster.intersectObject(root, true).find((h) => h.object.visible && h.object.userData.code);
    return hit ? {code: hit.object.userData.code, point: hit.point} : null;
  };

  return {root, parts, anchors, update, pick, clip, plumeMat};
}