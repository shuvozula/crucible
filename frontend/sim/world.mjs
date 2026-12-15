// backend/sim/world.mjs — shared world for the rocket blow-up.
// Camera, analytic curves, the assembled Z-table, the explode MOVE table and
// the apart-pose fit points. Geometry lives in engine.mjs / vehicle.mjs;
// build.mjs wires everything to the recorder and writes the pages.
import * as G from "../../../../.claude/skills/anatomy/kit/iso-kit.mjs";
import * as L from "../../../../.claude/skills/anatomy/kit/lathe.mjs";
import { PARTS } from "./data.mjs";

export { G, L };
export { ASSETS, CARD, PARTS, SPRING } from "./data.mjs";

// ---- canvas / camera --------------------------------------------------------
export const W = 760, H = 1400, AZ = 45, EL = 26, PAD = 34;

// ---- assembled Z-table (world z-up; barrel radius 45) -----------------------
export const RT = 45;
export const PADZ = { z0: -8, z1: 0, r: 62 };     // test-stand pad (ground)
export const BELL = { z0: 0, z1: 30 };            // nozzle bell, exit r26 -> throat r7
export const CHAMBER = { z0: 30, z1: 52 };
export const INJ = { z0: 52, z1: 58 };            // injector, r12
export const FRAME = { z0: 58, z1: 78 };          // thrust frame r13.6 -> r12
export const SECTION = { z0: 78, z1: 108 };       // engine-section cone r22 -> r45, wall 1.4
export const FUEL = { z0: 108, z1: 248 };
export const LOX = { z0: 248, z1: 388 };
export const INTER = { z0: 388, z1: 424 };        // interstage drum r45.8
export const UPPER = { z0: 424, z1: 524 };
export const FAIR = { z0: 524, z1: 624 };         // ogive nose, 100 tall

// nozzle bell — analytic radius/slope (s = z, 0 at the exit plane)
export const bellR = (s) => 7 * Math.sqrt(1 + ((30 - s) / 8.37) ** 2);
export const bellSlope = (s) => {
  const u = (30 - s) / 8.37;
  return (-7 * u) / (8.37 * Math.sqrt(1 + u * u));
};

// fairing ogive — s = z - 524 in 0..100; tangent to the tank at s = 0
export const ogiveR = (s) => RT * Math.sqrt(1 - (s / 100) ** 2);
export const ogiveSlope = (s) =>
  (-RT * (s / 10000)) / Math.sqrt(1 - (s / 100) ** 2);

// engine-section cone radii at z
export const coneRo = (z) => 22 + 23 * ((z - 78) / 30);
export const coneRi = (z) => 20.6 + 23 * ((z - 78) / 30);

// polar helper: angle a (radians), radius r, height z
export const at = (a, r, z) => [r * Math.cos(a), r * Math.sin(a), z];

export const byId = Object.fromEntries(PARTS.map((p) => [p.id, p]));

// ---- explode moves (build owns these; data.mjs `move` is the fallback) -----
// Pieces NOT listed here move per-item in their builder (stringers fly radial,
// sheeting rides its tank, screws ride stringers, lattice rides its fin,
// fin actuators get small radials, feed lines fly per route).
export const MOVE = {
  "fairing-shell":    [0, 0, 265],
  "fairing-skin":     [0, 0, 238],
  "hinge-bracket-1":  [70, -10, 128],
  "hinge-bracket-2":  [70, -10, 134],
  "hinge-bracket-3":  [70, -10, 140],
  "hinge-bracket-4":  [70, -10, 146],
  "hinge-servo-1":    [86, -14, 142],
  "hinge-servo-2":    [86, -14, 150],
  "hinge-pins":       [46, -6, 150],
  "hinge-bushings":   [78, -12, 136],

  "upper-shell":      [0, 0, 195],
  "stage-nuts-upper": [0, 0, 214],
  "ti-fastener-a":    [58, -14, 204],
  "ti-fastener-b":    [-58, 14, 204],

  "avionics-bay":     [0, 158, 40],
  "bay-enclosure":    [0, 166, 46],
  "avionics-board-a": [16, 176, 44],
  "avionics-board-b": [-16, 176, 50],
  "prox-sensor-1":    [30, 180, 30],
  "prox-sensor-2":    [-30, 180, 30],
  "prox-sensor-3":    [30, 180, 62],
  "prox-sensor-4":    [-30, 180, 62],
  "ssd-module":       [0, 178, 56],
  "d-sub-pack":       [0, 170, 26],
  "wiring-harness":   [0, 186, 36],
  "shielded-wire":    [0, 194, 32],
  "ferrite-cores":    [0, 200, 40],

  "interstage-ring":  [0, 0, 125],
  "interstage-sheet": [0, 0, 122],
  "ring-nuts":        [0, 0, 131],

  "grid-fin-fw-port": [-95, 0, 8],
  "grid-fin-fw-stbd": [95, 0, 8],
  "grid-fin-af-port": [0, -95, -8],
  "grid-fin-af-stbd": [0, 95, -8],

  "lox-tank":         [0, 0, 60],
  "lox-insulation":   [0, 0, 67],
  "fuel-tank":        [0, 0, -25],
  "fuel-insulation":  [0, 0, -19],

  "engine-section":   [0, 0, -62],
  "section-sheeting": [0, 0, -55],
  "mount-ring":       [0, 0, -88],
  "stage-nuts-lower": [0, 0, -74],

  "engine-frame":     [0, 0, -115],
  "frame-bolts":      [0, 0, -119],
  "combustion-chamber": [0, 0, -185],
  "chamber-coil":     [16, 0, -190],
  "nozzle-bell":      [0, 0, -250],
  "bell-coil":        [0, 0, -254],
  "bell-liner":       [0, 0, -243],

  "turbopump":        [0, 110, -148],
  "turbine-bearings": [0, 128, -156],
  "pump-seal":        [0, 118, -128],
  "turbine-wheel":    [0, 96, -190],
  "turbine-blades":   [0, 100, -196],
  "pump-impeller":    [0, -100, -186],
  "injector":         [-38, 0, -152],
  "injector-fittings": [-46, 0, -158],
  "gimbal-actuator":  [0, -95, -120],
  "fuel-valve":       [66, -18, -146],
  "ox-valve":         [-66, 18, -146],
  "igniter":          [64, 0, -148],
  "feed-manifold":    [0, 0, -166],
  "manifold-fittings": [0, 0, -162],
  "manifold-seal":    [0, 24, -160],
};

// ---- camera fit: apart-pose extents (rest pose sits inside these) ----------
// On-axis circles [z, r] and plan boxes {x,y,w,d,z0,z1}.
export const FIT_CIRCLES = [
  [-8, 62],                                    // pad (never moves)
  [-250, 27], [-220, 27],                      // bell apart
  [-155, 12], [-133, 13],                      // chamber apart
  [-98, 13], [-92, 13],                        // injector apart
  [-104, 23], [-96, 23], [-118, 22],           // fittings / manifold ring / turbine zone
  [-57, 15], [-37, 16],                        // frame apart
  [-14, 20], [-6, 20],                         // mount ring apart
  [14, 29],                                    // section flange apart
  [16, 45], [46, 47],                          // section cone apart
  [83, 49], [223, 49],                         // fuel tank + joint flange apart
  [308, 47], [448, 47],                        // LOX tank apart
  [513, 52], [537, 68], [549, 52],             // interstage + flying stringers
  [619, 49], [719, 49],                        // upper shell apart
  [765, 47],                                   // fairing skin apart
  [789, 47], [889, 40],                        // fairing shell apart
];

export const FIT_BOXES = [
  { x: -14, y: 116, w: 28, d: 40, z0: -132, z1: -78 },    // turbopump can + bearings
  { x: -8, y: 110, w: 16, d: 16, z0: -140, z1: -110 },    // turbine wheel + shafts
  { x: 87, y: -26, w: 14, d: 16, z0: -90, z1: -66 },      // fuel valve
  { x: -101, y: 10, w: 14, d: 16, z0: -90, z1: -66 },     // ox valve
  { x: -6, y: -126, w: 12, d: 14, z0: -70, z1: -40 },     // gimbal actuator
  { x: -8, y: -86, w: 16, d: 16, z0: -135, z1: -125 },    // pump impeller
  { x: 70, y: -6, w: 14, d: 12, z0: -112, z1: -96 },      // igniter
  { x: -19, y: 2, w: 38, d: 38, z0: -86, z1: -79 },       // manifold seals
  { x: -88, y: -26, w: 176, d: 154, z0: -120, z1: -78 },  // feed lines (all routes)
  { x: -36, y: 140, w: 72, d: 130, z0: 460, z1: 525 },    // avionics bay + contents
  { x: 137, y: -20, w: 10, d: 40, z0: 353, z1: 403 },     // fwd fin, starboard
  { x: -147, y: -20, w: 10, d: 40, z0: 353, z1: 403 },    // fwd fin, port
  { x: -20, y: 137, w: 40, d: 10, z0: 106, z1: 166 },     // aft fin, starboard
  { x: -20, y: -147, w: 40, d: 10, z0: 106, z1: 166 },    // aft fin, port
  { x: 100, y: -20, w: 14, d: 14, z0: 630, z1: 640 },     // TI fastener A
  { x: -114, y: 6, w: 14, d: 14, z0: 630, z1: 640 },      // TI fastener B
  { x: 60, y: -30, w: 80, d: 60, z0: 670, z1: 755 },      // hinge hardware
];

export function makeProjection() {
  const pts = [];
  for (const [z, r] of FIT_CIRCLES)
    for (let i = 0; i < 8; i++) pts.push(at((i / 8) * 2 * Math.PI, r, z));
  for (const b of FIT_BOXES)
    for (const cx of [b.x, b.x + b.w])
      for (const cy of [b.y, b.y + b.d])
        for (const cz of [b.z0, b.z1]) pts.push([cx, cy, cz]);
  return G.fitProjection(pts, W, H, { pad: PAD, azimuth: AZ, elevation: EL });
}