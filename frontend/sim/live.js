// Hover blow-up for the rocket page: the stack springs apart on hover and back
// together on leave; hovering a part traces its seeded asset in the readout.
// Same D contract as the raptor reference (pieces / stagger / spring / EX / EY / V).
const D = __DATA__;
const root = document.querySelector(".iso-figure");
const stage = root.querySelector(".iso-plate");
const svg = stage.querySelector("svg");
const readout = root.querySelector("[data-readout]");
const still = matchMedia("(prefers-reduced-motion: reduce)");

const nodes = [...svg.querySelectorAll(".it")].map((el) => ({
  el,
  piece: el.dataset.piece,
  ride: el.dataset.ride || el.dataset.piece,
  key: Number(el.dataset.k),
  m: el.dataset.m.split(",").map(Number),
  index: Number(el.dataset.i),
  shown: "",
}));
for (const node of nodes) node.lift = node.m[0] * D.V[0] + node.m[1] * D.V[1] + node.m[2] * D.V[2];
let order = nodes.map((_, index) => index);

const IDS = Object.keys(D.pieces);
const STAGGER = D.stagger;
const SPRING = D.spring;
const piece = Object.fromEntries(IDS.map((id) => [id, { x: 0, v: 0, target: 0, pending: null }]));

let clock = 0;
let apart = false;
let selected = null;
let running = false;
let last = 0;

function say(text) {
  if (readout.textContent !== text) readout.textContent = text;
}

function describe() {
  say(selected ? D.pieces[selected].say : apart ? `apart · ${STAGGER.length} parts` : "assembled · hover to blow apart");
}

function setApart(on) {
  if (apart === on) return;
  apart = on;
  const goal = on ? 1 : 0;
  let index = 0;
  for (const id of on ? STAGGER : [...STAGGER].reverse()) {
    if (!piece[id]) continue;
    if (piece[id].target === goal) piece[id].pending = null;
    else piece[id].pending = { value: goal, at: clock + (still.matches ? 0 : index++ * SPRING.stagger) };
  }
  describe();
  run();
}

function select(id) {
  if (id === "pad") id = null;
  if (selected === id) return;
  selected = id;
  for (const node of nodes) {
    if (id !== null && node.piece === id) node.el.setAttribute("data-on", "");
    else node.el.removeAttribute("data-on");
  }
  if (id) stage.setAttribute("data-focus", "");
  else stage.removeAttribute("data-focus");
  describe();
}

function steerSpring(state, dt) {
  if (state.pending && clock >= state.pending.at) {
    state.target = state.pending.value;
    state.pending = null;
  }
  if (still.matches) {
    state.x = state.target;
    state.v = 0;
    return false;
  }
  for (let index = 0; index < SPRING.substeps; index++) {
    const h = dt / SPRING.substeps;
    state.v += ((state.target - state.x) * SPRING.stiffness - state.v * SPRING.damping) * h;
    state.x += state.v * h;
  }
  if (Math.abs(state.target - state.x) < 2e-4 && Math.abs(state.v) < 2e-4) {
    state.x = state.target;
    state.v = 0;
    return state.pending !== null;
  }
  return true;
}

function place() {
  for (const node of nodes) {
    const share = piece[node.ride].x;
    const tx = (D.EX[0] * node.m[0] + D.EX[1] * node.m[1] + D.EX[2] * node.m[2]) * share;
    const ty = (D.EY[0] * node.m[0] + D.EY[1] * node.m[1] + D.EY[2] * node.m[2]) * share;
    const text = share === 0 ? "" : `translate(${tx.toFixed(2)} ${ty.toFixed(2)})`;
    if (text !== node.shown) {
      node.shown = text;
      if (text) node.el.setAttribute("transform", text);
      else node.el.removeAttribute("transform");
    }
  }
  const next = nodes
    .map((_, index) => index)
    .sort((a, b) => nodes[a].key + nodes[a].lift * piece[nodes[a].ride].x - (nodes[b].key + nodes[b].lift * piece[nodes[b].ride].x));
  if (next.some((index, at) => index !== order[at])) {
    const fragment = document.createDocumentFragment();
    for (const index of next) fragment.append(nodes[index].el);
    svg.append(fragment);
    order = next;
  }
}

function run() {
  if (running) return;
  running = true;
  last = performance.now();
  requestAnimationFrame(tick);
}

function tick(t) {
  const dt = Math.min(0.05, Math.max(0.001, (t - last) / 1000));
  last = t;
  clock += dt;
  let active = false;
  for (const id of IDS) if (steerSpring(piece[id], dt)) active = true;
  place();
  if (active) requestAnimationFrame(tick);
  else running = false;
}

stage.addEventListener("pointerenter", () => setApart(true));
stage.addEventListener("pointerleave", () => {
  setApart(false);
  select(null);
});
svg.addEventListener("pointerover", (e) => {
  const g = e.target.closest(".it");
  if (g) select(g.dataset.piece);
});
svg.addEventListener("pointerout", (e) => {
  const g = e.target.closest(".it");
  if (!g || (e.relatedTarget && g.contains(e.relatedTarget))) return;
  select(null);
});
addEventListener("keydown", (e) => {
  if (e.key === "Escape") return select(null);
  if (e.key !== "ArrowRight" && e.key !== "ArrowLeft") return;
  const at = selected ? STAGGER.indexOf(selected) : -1;
  const step = e.key === "ArrowRight" ? 1 : -1;
  select(STAGGER[(at + step + STAGGER.length) % STAGGER.length]);
});

describe();