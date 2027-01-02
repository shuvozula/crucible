// Standalone builder: writes rocket.html + rocket-light.html next to this script.
// node build.mjs [--audit] — audit proves clearances, supports and depth order at
// rest, apart and in every replayed frame of the explode.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { makeProjection, CARD, PARTS, ASSETS, W, H, G } from "./world.mjs";
import { buildEngine } from "./engine.mjs";
import { buildVehicle } from "./vehicle.mjs";
import * as A from "../../../../.claude/skills/anatomy/kit/audit.mjs";
import { kitScript } from "../../../../.claude/skills/anatomy/scripts/inline-kit.mjs";

const here = path.dirname(fileURLToPath(import.meta.url));
const SPRING = { stagger: 0.035, stiffness: 64, damping: 14.2, substeps: 4 };

const P = makeProjection();
const R = A.recorder(P, { order: [], spring: SPRING });
buildEngine(R);
buildVehicle(R);

// put() keeps shapes on items only; the audit's solid passes read R.solids.
for (const it of R.items) for (const shape of it.shapes) R.solid(shape);

const sOf = Object.fromEntries(PARTS.map((p) => [p.id, p.s]));
R.order = [...new Set(R.items.map((i) => i.piece))].filter((id) => id in sOf).sort((a, b) => sOf[a] - sOf[b]);
A.settle(R, P);

// Screen Jacobian of the isometric camera: world move -> screen translate.
const { sinA, cosA, sinE, cosE, k } = G.cameraOf(P);
const EX = [sinA * k, -cosA * k, 0];
const EY = [cosA * sinE * k, sinA * sinE * k, -cosE * k];

const pieces = { pad: { say: "Test stand · grounded" } };
for (const p of PARTS) pieces[p.id] = { say: `${p.label} · ${ASSETS[p.asset]?.name ?? p.asset} · ${p.asset}` };

const D = { pieces, order: R.order, stagger: R.order, spring: SPRING, EX, EY, V: R.V, W, H };

const items = [...R.items].sort((a, b) => a.key - b.key);
const body = items
  .map((it) => {
    const oi = R.order.indexOf(it.piece);
    return `<g class="it" data-piece="${it.piece}" data-ride="${it.ride}" data-k="${it.key}" data-m="${it.move.join(",")}" data-i="${oi < 0 ? R.order.length : oi}" data-asset="${it.asset ?? ""}">${it.svg}</g>`;
  })
  .join("");

const focusCss =
  `<style>[data-focus] .it:not([data-on]){opacity:.35}` +
  `.it[data-on]{filter:drop-shadow(0 0 2.5px #fff)}` +
  `body[data-theme="light"] .it[data-on]{filter:drop-shadow(0 0 2.5px #000)}</style>`;
const plate = G.plateHtml({
  fig: CARD.fig,
  title: CARD.title,
  hint: CARD.hint,
  readout: "assembled · hover to blow apart",
  keys: CARD.keys,
  caption: CARD.caption,
  body: focusCss + G.figureSvg({ width: W, height: H, label: CARD.title, body }),
});

const live = fs.readFileSync(path.join(here, "live.js"), "utf8").replace("__DATA__", JSON.stringify(D));
const script = kitScript() + "\n" + live;
for (const [theme, file] of [["dark", "rocket.html"], ["light", "rocket-light.html"]]) {
  fs.writeFileSync(path.join(here, file), G.pageHtml({ title: `${CARD.title} (${theme})`, theme, body: plate, script, width: W }));
}
// The app embeds the dark page in an iframe; Vite serves frontend/public at root.
fs.mkdirSync(path.join(here, "../public/sim"), { recursive: true });
fs.copyFileSync(path.join(here, "rocket.html"), path.join(here, "../public/sim/rocket.html"));
console.log("wrote rocket.html + rocket-light.html + public/sim/rocket.html ·", items.length, "nodes ·", R.order.length, "pieces");

if (process.argv.includes("--audit")) A.auditOrExit(R, P);