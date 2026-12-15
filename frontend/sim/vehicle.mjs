// Vehicle-side geometry: section cone, tanks, fins, interstage, upper stage, avionics, fairing.
// Same contract as engine.mjs: every part records its true A.* shape and flies with MOVE[id].
import { G, L, MOVE, at, coneRo, ogiveR, RT, byId } from "./world.mjs";
import * as T from "../../../../.claude/skills/anatomy/kit/tube.mjs";
import * as A from "../../../../.claude/skills/anatomy/kit/audit.mjs";

const TAU = Math.PI * 2;
const putOf = (R) => (id, move, shapes, svg, name, extra = {}) =>
  R.put({ piece: id, name, move, shapes, svg, asset: byId[id] && byId[id].asset, ...extra });

// Draw a tube route (records the audit shape, returns the chunked svg).
const run = (R, name, pts, r, tone, ropts = {}, draw = {}) => {
  R.route(name, pts, r, { owner: name, ...ropts });
  return T.tubePieces(pts, r, R.P, draw).map((c) => T.tubeSvg(c, { tone })).join("");
};

export function buildVehicle(R) {
  buildSection(R);
  buildTanks(R);
  buildFins(R);
  buildInterstage(R);
  buildUpper(R);
  buildAvionics(R);
  buildFairing(R);
}

function buildSection(R) {
  const P = R.P;
  const Fz = L.frameAlong([0, 0, 0], [0, 0, 1]);
  const put = putOf(R);

  // Section cone — hollow shell (the engine frame and plumbing live inside it).
  {
    const mer = [[78, 22], [108, 45], [108, 43.6], [78, 20.6]];
    put("engine-section", MOVE["engine-section"],
      [A.solid(Fz, mer, { name: "section" }), A.ring(Fz, 76, 80, 23, 28, { name: "flange" })],
      G.solidSvg(L.solidOf(mer, Fz, P), { tone: "mid" }) +
      G.solidSvg(L.ringBand(76, 80, 23, 28, Fz, P), { tone: "mid" }),
      "section");
  }
  // Section sheeting — thin conical band hugging the cone outside, sunk 0.2.
  {
    const r0 = coneRo(88) - 0.2, r1 = coneRo(104) - 0.2;
    const mer = [[88, r0], [104, r1], [104, r1 + 1], [88, r0 + 1]];
    put("section-sheeting", MOVE["section-sheeting"],
      [A.lathe(Fz, mer, { name: "sheet" })],
      G.solidSvg(L.solidOf(mer, Fz, P), { tone: "mid" }),
      "sheet");
  }
  // Mount ring — rests on the engine frame top (z78), carries the manifold drops.
  {
    put("mount-ring", MOVE["mount-ring"],
      [A.ring(Fz, 78, 83, 8, 20, { name: "mount" })],
      G.solidSvg(L.ringBand(78, 83, 8, 20, Fz, P), { tone: "mid" }),
      "mount");
  }
  // Stage nuts, lower — bolt dots on the flange top rim.
  {
    const dots = L.dotsOf(Fz, 80, 25.5, 12, P);
    put("stage-nuts-lower", MOVE["stage-nuts-lower"], [], G.dotsSvg(dots, { size: 0.5, tone: "mid" }), "nuts");
  }
}

function buildTanks(R) {
  const P = R.P;
  const Fz = L.frameAlong([0, 0, 0], [0, 0, 1]);
  const put = putOf(R);

  // Fuel tank drum + bolted joint flange at the cone top.
  {
    const drum = [[108, 45], [248, 45]];
    put("fuel-tank", MOVE["fuel-tank"],
      [A.solid(Fz, drum, { name: "tank" }), A.ring(Fz, 106, 111, 44.6, 49, { name: "joint" })],
      G.solidSvg(L.solidOf(drum, Fz, P), { tone: "mid" }) +
      G.solidSvg(L.ringBand(106, 111, 44.6, 49, Fz, P), { tone: "mid" }),
      "tank");
  }
  // Lox tank drum, stacked on the fuel tank.
  {
    const drum = [[248, 45], [388, 45]];
    put("lox-tank", MOVE["lox-tank"],
      [A.solid(Fz, drum, { name: "tank" })],
      G.solidSvg(L.solidOf(drum, Fz, P), { tone: "mid" }),
      "tank");
  }
  // External insulation wraps, sunk 0.3 into their tank.
  put("fuel-insulation", MOVE["fuel-insulation"],
    [A.ring(Fz, 196, 212, 44.7, 46.6, { name: "insul" })],
    G.solidSvg(L.ringBand(196, 212, 44.7, 46.6, Fz, P), { tone: "mid" }), "insul");
  put("lox-insulation", MOVE["lox-insulation"],
    [A.ring(Fz, 258, 274, 44.7, 46.6, { name: "insul" })],
    G.solidSvg(L.ringBand(258, 274, 44.7, 46.6, Fz, P), { tone: "mid" }), "insul");
  // Sheeting courses ride their tank (shared spring slot), clear of fins and insulation.
  put("fuel-sheeting", MOVE["fuel-tank"],
    [A.ring(Fz, 162, 190, 44.8, 45.8, { name: "sheet" })],
    G.solidSvg(L.ringBand(162, 190, 44.8, 45.8, Fz, P), { tone: "mid" }), "sheet",
    { ride: "fuel-tank" });
  put("lox-sheeting", MOVE["lox-tank"],
    [A.ring(Fz, 280, 346, 44.8, 45.8, { name: "sheet" })],
    G.solidSvg(L.ringBand(280, 346, 44.8, 45.8, Fz, P), { tone: "mid" }), "sheet",
    { ride: "lox-tank" });
}

function buildFins(R) {
  const P = R.P;
  const put = putOf(R);
  // Four grid fins: block, stock panel sunk 0.4 into the outer face, ridge, root actuators.
  const fins = [
    { id: "grid-fin-fw-stbd", plan: { x: 44.6, y: -20, w: 10.4, d: 40 }, z: 350, h: 36,
      panel: { x: 54.6, y: -18, w: 1, d: 36 }, pz: 352, ph: 34,
      ridge: { x: 55.6, y: -1, w: 0.8, d: 2 },
      acts: [[50, -14], [50, 14]], az: 386 },
    { id: "grid-fin-fw-port", plan: { x: -55, y: -20, w: 10.4, d: 40 }, z: 350, h: 36,
      panel: { x: -55.6, y: -18, w: 1, d: 36 }, pz: 352, ph: 34,
      ridge: { x: -56.4, y: -1, w: 0.8, d: 2 },
      acts: [[-50, -14], [-50, 14]], az: 386 },
    { id: "grid-fin-af-stbd", plan: { x: -20, y: 44.6, w: 40, d: 10.4 }, z: 116, h: 42,
      panel: { x: -18, y: 54.6, w: 36, d: 1 }, pz: 118, ph: 38,
      ridge: { x: -1, y: 55.6, w: 2, d: 0.8 },
      acts: [[-14, 50], [14, 50]], az: 158 },
    { id: "grid-fin-af-port", plan: { x: -20, y: -55, w: 40, d: 10.4 }, z: 116, h: 42,
      panel: { x: -18, y: -55.6, w: 36, d: 1 }, pz: 118, ph: 38,
      ridge: { x: -1, y: -56.4, w: 2, d: 0.8 },
      acts: [[-14, -50], [14, -50]], az: 158 },
  ];
  for (const f of fins) {
    const move = MOVE[f.id];
    put(f.id, move, [A.slab(f.plan, f.z, f.h, { name: "fin" })],
      G.solidSvg(G.slabOf(f.plan, f.z, f.h, P, 8, 0.6), { tone: "mid" }), "fin");
    put("fin-stock-plates", move,
      [A.slab(f.panel, f.pz, f.ph, { name: "plate" }), A.slab(f.ridge, f.pz, f.ph, { name: "ridge" })],
      G.solidSvg(G.slabOf(f.panel, f.pz, f.ph, P, 4, 0.3), { tone: "mid" }) +
      G.solidSvg(G.slabOf(f.ridge, f.pz, f.ph, P, 4, 0.3), { tone: "mid" }),
      "plate", { ride: f.id });
    const shapes = f.acts.map(([ax, ay]) => A.cylinder(ax, ay, 1.1, f.az, 5, { name: "actuator" }));
    const svg = f.acts.map(([ax, ay]) => G.solidSvg(G.cylinder(ax, ay, 1.1, f.az, 5, P), { tone: "mid" })).join("");
    put("fin-actuators", move, shapes, svg, "actuator", { ride: f.id });
  }
}

function buildInterstage(R) {
  const P = R.P;
  const Fz = L.frameAlong([0, 0, 0], [0, 0, 1]);
  const put = putOf(R);

  // Interstage drum between the lox tank and the upper stage.
  {
    const drum = [[388, 45.8], [424, 45.8]];
    put("interstage-ring", MOVE["interstage-ring"],
      [A.solid(Fz, drum, { name: "drum" })],
      G.solidSvg(L.solidOf(drum, Fz, P), { tone: "mid" }),
      "drum");
  }
  // Retaining hoop clamped over the stringers (sunk 0.3 into them), clear of the drum.
  put("interstage-sheet", MOVE["interstage-sheet"],
    [A.ring(Fz, 400, 412, 49.7, 51.1, { name: "sheet" })],
    G.solidSvg(L.ringBand(400, 412, 49.7, 51.1, Fz, P), { tone: "mid" }), "sheet");
  // Bolt circle on the drum foot.
  {
    const dots = L.dotsOf(Fz, 390, 46.2, 12, P);
    put("ring-nuts", MOVE["ring-nuts"], [], G.dotsSvg(dots, { size: 0.5, tone: "mid" }), "nuts");
  }
  // Eight vertical stringers sunk 0.2 into the drum; end caps land on the drum faces
  // and the upper joint flange. Screws ride their own stringer.
  for (let i = 0; i < 8; i++) {
    const a = (i / 8) * TAU;
    const [cx, cy] = at(a, 47.8, 0);
    const move = [16 * Math.cos(a), 16 * Math.sin(a), 131];
    const svg = run(R, "stringer", [[cx, cy, 388], [cx, cy, 424]], 2.2, "mid",
      { piece: "stringer-" + (i + 1), move }, {});
    put("stringer-" + (i + 1), move, [], svg, "stringer");
    const screws = [], ssvg = [];
    for (const s of [396, 416]) {
      const [sx, sy] = at(a, 50.6, 0);
      screws.push(A.ball([sx, sy, s], 0.75, { name: "screw" }));
      ssvg.push(G.solidSvg(L.sphereOf([sx, sy, s], 0.75, P), { tone: "mid" }));
    }
    put("stringer-screws", move, screws, ssvg.join(""), "screw", { ride: "stringer-" + (i + 1) });
  }
}

function buildUpper(R) {
  const P = R.P;
  const Fz = L.frameAlong([0, 0, 0], [0, 0, 1]);
  const put = putOf(R);

  // Upper stage shell drum + bolted joint flange at its foot.
  {
    const drum = [[424, 45], [524, 45]];
    put("upper-shell", MOVE["upper-shell"],
      [A.solid(Fz, drum, { name: "shell" }), A.ring(Fz, 424, 431, 44.8, 48, { name: "joint" })],
      G.solidSvg(L.solidOf(drum, Fz, P), { tone: "mid" }) +
      G.solidSvg(L.ringBand(424, 431, 44.8, 48, Fz, P), { tone: "mid" }),
      "shell");
  }
  // Stage nuts, upper — bolt dots on the flange top, offset from the fasteners.
  {
    const dots = L.dotsOf(Fz, 431, 46.5, 12, P);
    put("stage-nuts-upper", MOVE["stage-nuts-upper"], [], G.dotsSvg(dots, { size: 0.5, tone: "mid" }), "nuts");
  }
  // Thrust-interface fasteners — two blocks seated on the flange top at +/-x.
  {
    const planA = { x: 46, y: -3, w: 6, d: 6 };
    put("ti-fastener-a", MOVE["ti-fastener-a"],
      [A.slab(planA, 431, 5, { name: "fastener" })],
      G.solidSvg(G.slabOf(planA, 431, 5, P, 4, 0.4), { tone: "mid" }), "fastener");
    const planB = { x: -52, y: -3, w: 6, d: 6 };
    put("ti-fastener-b", MOVE["ti-fastener-b"],
      [A.slab(planB, 431, 5, { name: "fastener" })],
      G.solidSvg(G.slabOf(planB, 431, 5, P, 4, 0.4), { tone: "mid" }), "fastener");
  }
}

function buildAvionics(R) {
  const P = R.P;
  const put = putOf(R);

  // Open avionics drawer on the +y hull: floor, back and side walls, four standoffs.
  {
    const shapes = [], svg = [];
    const add = (plan, z, h, name) => {
      shapes.push(A.slab(plan, z, h, { name }));
      svg.push(G.solidSvg(G.slabOf(plan, z, h, P, 4, 0.4), { tone: "mid" }));
    };
    add({ x: -32, y: 45, w: 64, d: 43 }, 460, 2, "floor");
    add({ x: -32, y: 45, w: 64, d: 2 }, 462, 16, "back");
    add({ x: -32, y: 47, w: 2, d: 41 }, 462, 16, "side");
    add({ x: 30, y: 47, w: 2, d: 41 }, 462, 16, "side");
    for (const [sx, sy] of [[-28, 52], [28, 52], [-28, 80], [28, 80]]) {
      shapes.push(A.cylinder(sx, sy, 1.6, 462, 6, { name: "standoff" }));
      svg.push(G.solidSvg(G.cylinder(sx, sy, 1.6, 462, 6, P), { tone: "mid" }));
    }
    put("avionics-bay", MOVE["avionics-bay"], shapes, svg.join(""), "bay");
  }
  // Enclosure lid seated on the wall tops.
  {
    const plan = { x: -32, y: 45, w: 64, d: 43 };
    put("bay-enclosure", MOVE["bay-enclosure"],
      [A.slab(plan, 478, 2, { name: "lid" })],
      G.solidSvg(G.slabOf(plan, 478, 2, P, 4, 0.4), { tone: "mid" }), "lid");
  }
  // Two circuit boards — the lit accent of the figure.
  for (const [id, plan] of [["avionics-board-a", { x: -26, y: 64, w: 24, d: 2 }],
                            ["avionics-board-b", { x: 2, y: 64, w: 24, d: 2 }]]) {
    put(id, MOVE[id], [A.slab(plan, 462, 10, { name: "board" })],
      G.solidSvg(G.slabOf(plan, 462, 10, P, 4, 0.4), { tone: "lit" }), "board");
  }
  // Proximity sensors standing on the board tops.
  for (let i = 0; i < 4; i++) {
    const px = [-20, -8, 8, 20][i];
    const id = "prox-sensor-" + (i + 1);
    put(id, MOVE[id], [A.cylinder(px, 65, 1.2, 472, 3, { name: "sensor" })],
      G.solidSvg(G.cylinder(px, 65, 1.2, 472, 3, P), { tone: "mid" }), "sensor");
  }
  // SSD module and D-sub pack seated on the floor.
  {
    const ssd = { x: -10, y: 70, w: 20, d: 12 };
    put("ssd-module", MOVE["ssd-module"],
      [A.slab(ssd, 462, 6, { name: "ssd" })],
      G.solidSvg(G.slabOf(ssd, 462, 6, P, 4, 0.4), { tone: "mid" }), "ssd");
    const dsub = { x: 14, y: 50, w: 12, d: 10 };
    put("d-sub-pack", MOVE["d-sub-pack"],
      [A.slab(dsub, 462, 8, { name: "dsub" })],
      G.solidSvg(G.slabOf(dsub, 462, 8, P, 4, 0.4), { tone: "mid" }), "dsub");
  }
  // Harness out of the back wall to the SSD; shielded wire out of the side wall.
  {
    const svg = run(R, "harness", [[0, 46.8, 463], [0, 58, 463], [0, 70.3, 463]], 1.0, "mid",
      { piece: "wiring-harness", move: MOVE["wiring-harness"] }, {});
    put("wiring-harness", MOVE["wiring-harness"], [], svg, "harness");
  }
  {
    const svg = run(R, "shielded", [[-30.3, 65, 462.8], [-28, 76, 462.8], [-9.7, 78, 463.4]], 0.8, "mid",
      { piece: "shielded-wire", move: MOVE["shielded-wire"] }, {});
    put("shielded-wire", MOVE["shielded-wire"], [], svg, "shielded");
  }
  // Ferrite toroids clipped on the harness: bore sunk 0.1 into the wire,
  // outer edge sunk 0.3 into the floor.
  {
    const Fy = L.frameAlong([0, 46.8, 463], [0, 1, 0]);
    const shapes = [], svg = [];
    for (const y of [50.5, 55.5, 60.5, 65.5]) {
      const s = y - 46.8;
      shapes.push(A.ring(Fy, s - 1.1, s + 1.1, 0.9, 1.3, { name: "core" }));
      svg.push(G.solidSvg(L.ringBand(s - 1.1, s + 1.1, 0.9, 1.3, Fy, P), { tone: "mid" }));
    }
    put("ferrite-cores", MOVE["ferrite-cores"], shapes, svg.join(""), "cores");
  }
}

function buildFairing(R) {
  const P = R.P;
  const Fz = L.frameAlong([0, 0, 0], [0, 0, 1]);
  const put = putOf(R);

  // Ogive nose shell, 524 to 624 — radius follows ogiveR, tip closed to the axis.
  {
    const prof = [];
    for (let i = 0; i <= 12; i++) {
      const s = (i * 100) / 12;
      prof.push([524 + s, Math.max(ogiveR(s), 0.001)]);
    }
    put("fairing-shell", MOVE["fairing-shell"],
      [A.solid(Fz, prof, { name: "nose" })],
      G.solidSvg(L.solidOf(prof, Fz, P), { tone: "mid" }),
      "nose");
  }
  // Two skin courses hugging the ogive outside, sunk 0.2 into the shell.
  {
    const course = (s0, s1) => {
      const r0 = ogiveR(s0), r1 = ogiveR(s1);
      return [[524 + s0, r0 - 0.2], [524 + s1, r1 - 0.2], [524 + s1, r1 + 0.8], [524 + s0, r0 + 0.8]];
    };
    const mers = [course(0, 9), course(9, 18)];
    put("fairing-skin", MOVE["fairing-skin"],
      mers.map((mer) => A.lathe(Fz, mer, { name: "skin" })),
      mers.map((mer) => G.solidSvg(L.solidOf(mer, Fz, P), { tone: "mid" })).join(""),
      "skin");
  }
  // Hinge line on the +x generatrix. The nose tapers, so each bracket sinks 0.4 at
  // its foot (the widest point of its z span) and stands off more at the top.
  {
    const zc = [546, 562, 578, 594];
    const ri = zc.map((z) => ogiveR(z - 524));
    zc.forEach((z, i) => {
      const inner = ogiveR(z - 4 - 524) - 0.4, outer = ri[i] + 2.0;
      const plan = { x: inner, y: -3, w: outer - inner, d: 6 };
      const id = "hinge-bracket-" + (i + 1);
      put(id, MOVE[id], [A.slab(plan, z - 4, 8, { name: "bracket" })],
        G.solidSvg(G.slabOf(plan, z - 4, 8, P, 4, 0.3), { tone: "mid" }), "bracket");
    });
    // Servos stand on the tops of brackets 1 and 3.
    for (const [n, bi] of [[1, 0], [2, 2]]) {
      const id = "hinge-servo-" + n;
      put(id, MOVE[id], [A.cylinder(ri[bi] + 1.4, 0, 1.6, zc[bi] + 4, 6, { name: "servo" })],
        G.solidSvg(G.cylinder(ri[bi] + 1.4, 0, 1.6, zc[bi] + 4, 6, P), { tone: "mid" }), "servo");
    }
    // Two hinge pins per bracket, sunk 0.15 into the outer face.
    {
      const shapes = [], svg = [];
      zc.forEach((z, i) => {
        for (const py of [-1.5, 1.5]) {
          const p3 = [ri[i] + 2.65, py, z];
          shapes.push(A.ball(p3, 0.8, { name: "pin" }));
          svg.push(G.solidSvg(L.sphereOf(p3, 0.8, P), { tone: "mid" }));
        }
      });
      put("hinge-pins", MOVE["hinge-pins"], shapes, svg.join(""), "pin");
    }
    // Pivot bushings on brackets 2 and 4.
    {
      const shapes = [], svg = [];
      for (const bi of [1, 3]) {
        const p3 = [ri[bi] + 3.35, 0, zc[bi] + 3];
        shapes.push(A.ball(p3, 1.5, { name: "bushing" }));
        svg.push(G.solidSvg(L.sphereOf(p3, 1.5, P), { tone: "mid" }));
      }
      put("hinge-bushings", MOVE["hinge-bushings"], shapes, svg.join(""), "bushing");
    }
  }
}