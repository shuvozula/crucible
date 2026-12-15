// Engine-side geometry: pad, bell, chamber, injector, frame, turbopump, valves, plumbing.
// Every part records its true A.* shape and flies with MOVE[id]; lines/dots are audit-invisible.
import { G, L, MOVE, at, bellR, byId, PADZ } from "./world.mjs";
import * as T from "../../../../.claude/skills/anatomy/kit/tube.mjs";
import * as A from "../../../../.claude/skills/anatomy/kit/audit.mjs";

const TAU = Math.PI * 2;
const putOf = (R) => (id, move, shapes, svg, name) =>
  R.put({ piece: id, name, move, shapes, svg, asset: byId[id] && byId[id].asset });

// Draw a tube route (records the audit shape, returns the chunked svg).
const run = (R, name, pts, r, tone, ropts = {}, draw = {}) => {
  R.route(name, pts, r, { owner: name, ...ropts });
  return T.tubePieces(pts, r, R.P, draw).map((c) => T.tubeSvg(c, { tone })).join("");
};

export function buildEngine(R) {
  buildEngineCore(R);
  buildEnginePump(R);
  buildEnginePlumbing(R);
}

function buildEngineCore(R) {
  const P = R.P;
  const Fz = L.frameAlong([0, 0, 0], [0, 0, 1]);
  const put = putOf(R);

  // Launch pad — grounded scenery, never flies (stand.* name grounds it).
  {
    const disc = L.disc(PADZ.z0, PADZ.z1, PADZ.r, Fz, P);
    const rim = L.ringBand(0, 3, 56, 62, Fz, P);
    const dots = L.dotsOf(Fz, 0.5, 50, 8, P);
    put("pad", [0, 0, 0],
      [A.disc(Fz, PADZ.z0, PADZ.z1, PADZ.r, { name: "stand.pad", ground: true }),
       A.ring(Fz, 0, 3, 56, 62, { name: "stand.rim" })],
      G.solidSvg(disc, { tone: "lo" }) + G.solidSvg(rim, { tone: "lo" }) + G.dotsSvg(dots, { size: 0.5, tone: "mid" }),
      "stand.pad");
  }

  // Nozzle bell — dense analytic profile so shading stays smooth (no wobble).
  {
    const prof = [];
    for (let i = 0; i <= 24; i++) { const s = i * 30 / 24; prof.push([s, bellR(s)]); }
    put("nozzle-bell", MOVE["nozzle-bell"],
      [A.solid(Fz, prof, { name: "bell" })],
      G.solidSvg(L.solidOf(prof, Fz, P), { tone: "hi" }), "bell");
  }

  // Bell liner — closed meridian hugging the bell exit, inner edge exactly on bellR.
  {
    const N = 8, mer = [];
    for (let i = 0; i <= N; i++) { const s = i * 3 / N; mer.push([s, bellR(s)]); }
    for (let i = N; i >= 0; i--) { const s = i * 3 / N; mer.push([s, bellR(s) + 1.2]); }
    put("bell-liner", MOVE["bell-liner"],
      [A.lathe(Fz, mer, { name: "bell.liner" })],
      G.solidSvg(L.lathe(mer, Fz, P), { tone: "hi" }), "bell.liner");
  }

  // Bell cooling coil — three rib runs following the bell curve; lines only.
  {
    const coil =
      L.ribsOf(Fz, 1, 11, bellR(1), 24, P, { r1: bellR(11), twist: 0.5 }) +
      L.ribsOf(Fz, 11, 21, bellR(11), 24, P, { r1: bellR(21), twist: 0.5 }) +
      L.ribsOf(Fz, 21, 29, bellR(21), 24, P, { r1: bellR(29), twist: 0.5 });
    put("bell-coil", MOVE["bell-coil"], [], G.lineSvg(coil, { tone: "mid" }), "bell.coil");
  }

  // Combustion chamber — hard-knot machined steps.
  {
    const prof = [[30, 9.5], [31.5, 10.3], [47, 10.3], [49, 9], [52, 9]];
    put("combustion-chamber", MOVE["combustion-chamber"],
      [A.solid(Fz, prof, { name: "chamber" })],
      G.solidSvg(L.solidOf(prof, Fz, P), { tone: "hi" }), "chamber");
  }

  // Chamber cooling coil — lines only, riding just above the chamber wall.
  {
    const coil =
      L.ribsOf(Fz, 31.5, 46, 10.5, 8, P, { twist: 0.5 }) +
      L.ribsOf(Fz, 49.5, 51.8, 9.35, 6, P, { twist: 0.5 });
    put("chamber-coil", MOVE["chamber-coil"], [], G.lineSvg(coil, { tone: "mid" }), "chamber.coil");
  }

  // Injector disc.
  {
    put("injector", MOVE["injector"],
      [A.disc(Fz, 52, 58, 12, { name: "injector" })],
      G.solidSvg(L.disc(52, 58, 12, Fz, P), { tone: "hi" }), "injector");
  }

  // Injector fittings — eight small ports sunk 0.3 into the injector rim.
  {
    const shapes = [], svg = [];
    for (let i = 0; i < 8; i++) {
      const [cx, cy] = at(i * TAU / 8, 12.8, 0);
      shapes.push(A.cylinder(cx, cy, 1.1, 54.5, 2.2, { name: "fitting" }));
      svg.push(G.solidSvg(G.cylinder(cx, cy, 1.1, 54.5, 2.2, P), { tone: "hi" }));
    }
    put("injector-fittings", MOVE["injector-fittings"], shapes, svg.join(""), "injector.fittings");
  }

  // Engine frame cone.
  {
    const prof = [[58, 13.6], [78, 12]];
    put("engine-frame", MOVE["engine-frame"],
      [A.solid(Fz, prof, { name: "frame" })],
      G.solidSvg(L.solidOf(prof, Fz, P), { tone: "mid" }), "frame");
  }

  // Frame members — two bottom-bolted straps, one item each so they fly apart.
  {
    put("frame-members", [28, 0, -124],
      [A.box([13.4, -2.2, 58], [16.2, 2.2, 78], { name: "member" })],
      G.solidSvg(G.slabOf({ x: 13.4, y: -2.2, w: 2.8, d: 4.4 }, 58, 20, P, 4, 0.4), { tone: "mid" }), "member");
    put("frame-members", [-28, 0, -124],
      [A.box([-16.2, -2.2, 58], [-13.4, 2.2, 78], { name: "member" })],
      G.solidSvg(G.slabOf({ x: -16.2, y: -2.2, w: 2.8, d: 4.4 }, 58, 20, P, 4, 0.4), { tone: "mid" }), "member");
  }

  // Frame bolts — two dot rows on the cone surface; dots only.
  {
    const fR = (s) => 13.6 - 0.08 * (s - 58);
    const dots = L.dotsOf(Fz, 62, fR(62), 10, P).concat(L.dotsOf(Fz, 72, fR(72), 10, P));
    put("frame-bolts", MOVE["frame-bolts"], [], G.dotsSvg(dots, { size: 0.5, tone: "mid" }), "frame.bolts");
  }
}

function buildEnginePump(R) {
  const P = R.P;
  const Fp = L.frameAlong([0, 22, 0], [0, 0, 1]);
  const put = putOf(R);

  // Turbopump — can + mounting strut + regen scroll wrapped around the can.
  // Scroll trimmed to r7.5 / tube 0.9 so its inner face clears the frame cone (gap 0.2).
  {
    const scroll = [];
    for (let i = 0; i <= 34; i++) {
      const t = (i / 34) * TAU * 1.15;
      scroll.push([7.5 * Math.cos(t), 22 + 7.5 * Math.sin(t), 60.5 + 6 * i / 34]);
    }
    const scrollSvg = run(R, "pump.scroll", scroll, 0.9, "hi",
      { owner: "pump.can", piece: "turbopump", move: MOVE["turbopump"], free: [true, true] },
      { maxLength: 30 });
    put("turbopump", MOVE["turbopump"],
      [A.cylinder(0, 22, 7, 58, 12, { name: "pump.can" }),
       A.box([-1.5, 14.5, 70], [1.5, 17.5, 78], { name: "pump.strut" })],
      G.solidSvg(G.cylinder(0, 22, 7, 58, 12, P), { tone: "hi" }) +
      G.solidSvg(G.slabOf({ x: -1.5, y: 14.5, w: 3, d: 3 }, 70, 8, P, 4, 0.4), { tone: "hi" }) +
      scrollSvg,
      "pump");
  }

  // Turbine bearings — two ring bands floating on the shaft, 0.2 clear of the can top.
  {
    put("turbine-bearings", MOVE["turbine-bearings"],
      [A.ring(Fp, 70.2, 71.6, 1.2, 3.2, { name: "bearing" }),
       A.ring(Fp, 74.8, 76.2, 1.2, 3.2, { name: "bearing" })],
      G.solidSvg(L.ringBand(70.2, 71.6, 1.2, 3.2, Fp, P), { tone: "hi" }) +
      G.solidSvg(L.ringBand(74.8, 76.2, 1.2, 3.2, Fp, P), { tone: "hi" }),
      "bearings");
  }

  // Turbine wheel + shafts — wheel bore and both shaft segments ride the wheel piece.
  {
    put("turbine-wheel", MOVE["turbine-wheel"],
      [A.ring(Fp, 71.8, 74.6, 1.2, 5.5, { name: "wheel" }),
       A.cylinder(0, 22, 1.2, 70, 7.5, { name: "shaft.upper" }),
       A.cylinder(0, 22, 1.2, 54, 4, { name: "shaft.lower" })],
      G.solidSvg(L.ringBand(71.8, 74.6, 1.2, 5.5, Fp, P), { tone: "hi" }) +
      G.solidSvg(G.cylinder(0, 22, 1.2, 70, 7.5, P), { tone: "hi" }) +
      G.solidSvg(G.cylinder(0, 22, 1.2, 54, 4, P), { tone: "hi" }),
      "wheel");
  }

  // Turbine blades — radial spokes on the wheel top face; lines only.
  {
    put("turbine-blades", MOVE["turbine-blades"], [],
      G.lineSvg(L.spokesOf(Fp, 74.6, 1.8, 5.2, 16, P, { sweep: 0.3 }), { tone: "hi" }), "blades");
  }

  // Pump impeller — bore rides the lower shaft.
  {
    put("pump-impeller", MOVE["pump-impeller"],
      [A.ring(Fp, 54.5, 57, 1.2, 4.6, { name: "impeller" })],
      G.solidSvg(L.ringBand(54.5, 57, 1.2, 4.6, Fp, P), { tone: "hi" }), "impeller");
  }

  // Pump seal — sunk 0.4 into the can bottom, seated on the impeller top.
  {
    put("pump-seal", MOVE["pump-seal"],
      [A.ring(Fp, 57, 58.4, 3, 4.6, { name: "seal" })],
      G.solidSvg(L.ringBand(57, 58.4, 3, 4.6, Fp, P), { tone: "hi" }), "seal");
  }
}

function buildEnginePlumbing(R) {
  const P = R.P;
  const Fz = L.frameAlong([0, 0, 0], [0, 0, 1]);
  const put = putOf(R);

  // Main fuel (+x) and ox (-x) valves, hung from the section flange (vehicle side).
  for (const sgn of [1, -1]) {
    const id = sgn > 0 ? "fuel-valve" : "ox-valve";
    const Fv = L.frameAlong([sgn * 28, 0, 0], [0, 0, 1]);
    const prof = [];
    for (let i = 0; i <= 12; i++) {
      const s = 62 + i;
      prof.push([s, 3.2 + 1.8 * Math.sqrt(Math.max(0, 1 - ((s - 68) / 6.5) ** 2))]);
    }
    put(id, MOVE[id],
      [A.solid(Fv, prof, { name: "valve.body" }),
       A.cylinder(sgn * 28, 0, 1.8, 74, 2.4, { name: "valve.stem" }),
       A.ball([sgn * 23.4, 0, 70.5], 1.3, { name: "port" })],
      G.solidSvg(L.solidOf(prof, Fv, P), { tone: "hi" }) +
      G.solidSvg(G.cylinder(sgn * 28, 0, 1.8, 74, 2.4, P), { tone: "hi" }) +
      G.solidSvg(L.sphereOf([sgn * 23.4, 0, 70.5], 1.3, P), { tone: "hi" }),
      "valve");
  }

  // Gimbal actuator at -y: body seats on the flange bottom, rod hangs to the chamber.
  put("gimbal-actuator", MOVE["gimbal-actuator"],
    [A.cylinder(0, -24, 3.2, 64, 12, { name: "gimbal.body" }),
     A.cylinder(0, -24, 1.1, 54, 10, { name: "gimbal.rod" })],
    G.solidSvg(G.cylinder(0, -24, 3.2, 64, 12, P), { tone: "hi" }) +
    G.solidSvg(G.cylinder(0, -24, 1.1, 54, 10, P), { tone: "hi" }),
    "gimbal");

  // Igniter — cartridge on the chamber wall at 15 deg (between cooling ribs), sunk 0.1.
  {
    const [ix, iy] = at(15 * Math.PI / 180, 12.3, 0);
    const Fi = L.frameAlong([ix, iy, 0], [0, 0, 1]);
    put("igniter", MOVE["igniter"],
      [A.cylinder(ix, iy, 2.1, 40, 8, { name: "igniter.body" }),
       A.solid(Fi, [[37, 0.4], [40, 2.1]], { name: "igniter.tip" })],
      G.solidSvg(G.cylinder(ix, iy, 2.1, 40, 8, P), { tone: "hi" }) +
      G.solidSvg(L.solidOf([[37, 0.4], [40, 2.1]], Fi, P), { tone: "hi" }),
      "igniter");
  }

  // Feed manifold ring — z56 clears the turbopump can (the plan's z66 intersected it).
  {
    const ring = [];
    for (let i = 0; i < 48; i++) ring.push(at(i / 48 * TAU, 20, 56));
    const ringSvg = run(R, "manifold", ring, 1.8, "mid",
      { closed: true, piece: "feed-manifold", move: MOVE["feed-manifold"] }, { closed: true });
    put("feed-manifold", MOVE["feed-manifold"], [], ringSvg, "manifold");
  }

  // Three drops ring->mount-ring (240 deg avoids the gimbal); gasket bores let them through.
  for (const deg of [30, 150, 240]) {
    const a = deg * Math.PI / 180;
    const svg = run(R, "drop", [at(a, 17, 78.2), at(a, 19, 67), at(a, 20, 57)], 1.3, "mid",
      { piece: "manifold-lines", move: [0, 0, -158] }, {});
    put("manifold-lines", [0, 0, -158], [], svg, "drop");
  }

  // Gasket rings seated on the mount ring around each drop top.
  {
    const shapes = [], svg = [];
    for (const deg of [30, 150, 240]) {
      const a = deg * Math.PI / 180;
      const [cx, cy] = at(a, 17, 0);
      const Fd = L.frameAlong([cx, cy, 0], [0, 0, 1]);
      shapes.push(A.ring(Fd, 76.6, 78, 1.8, 3.2, { name: "gasket" }));
      svg.push(G.solidSvg(L.ringBand(76.6, 78, 1.8, 3.2, Fd, P), { tone: "mid" }));
    }
    put("manifold-seal", MOVE["manifold-seal"], shapes, svg.join(""), "gaskets");
  }

  // Fuel / ox / pump feed lines, each its own manifold-lines item with a distinct move.
  {
    const svg = run(R, "fuel-line", [[26, 0, 62.5], [23, 0, 60], [20.5, 0, 57]], 1.2, "mid",
      { piece: "manifold-lines", move: [60, -16, -152] }, {});
    put("manifold-lines", [60, -16, -152], [], svg, "fuel line");
  }
  {
    const svg = run(R, "ox-line", [[-26, 0, 62.5], [-23, 0, 60], [-20.5, 0, 57]], 1.2, "mid",
      { piece: "manifold-lines", move: [-60, 16, -152] }, {});
    put("manifold-lines", [-60, 16, -152], [], svg, "ox line");
  }
  {
    const svg = run(R, "pump-line", [[0, 20, 58.2], [0, 20, 55.8]], 1.3, "mid",
      { piece: "manifold-lines", move: [0, 104, -160] }, {});
    put("manifold-lines", [0, 104, -160], [], svg, "pump line");
  }

  // Collars at the ring joints + bolt dots along the ring.
  {
    const shapes = [], svg = [];
    for (const deg of [0, 30, 90, 150, 180, 240]) {
      const [cx, cy] = at(deg * Math.PI / 180, 20, 0);
      shapes.push(A.cylinder(cx, cy, 2.4, 54.7, 2.6, { name: "collar" }));
      svg.push(G.solidSvg(G.cylinder(cx, cy, 2.4, 54.7, 2.6, P), { tone: "mid" }));
    }
    const dots = L.dotsOf(Fz, 56, 20, 12, P);
    put("manifold-fittings", MOVE["manifold-fittings"], shapes,
      svg.join("") + G.dotsSvg(dots, { size: 0.5, tone: "mid" }), "collars");
  }
}