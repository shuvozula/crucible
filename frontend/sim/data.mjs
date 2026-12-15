// backend/sim/data.mjs — Starship-class rocket blow-up: single source of truth.
//
// Truth mirrored from the MES seed migrations (see backend/src/migration/):
//   d20261208_015_seed_rocket_factory.rs      upper stage + purchased hardware (ASSET-019..054)
//   d20261213_019_seed_engine_subtree.rs      first-stage engine subtree      (ASSET-059..077)
//   d20261213_020_seed_first_stage_vehicle.rs vehicle + first stage           (ASSET-058, 078..086)
//   d20261213_021_seed_inventory_alignment.rs on-hand quantities
//
// ASSET-037..047 are factory-floor / mainframe stock — not on the rocket, excluded.
// cost null = UNPRICED in the seed. Fields marked TODO were not yet re-verified
// against the migration text; the asset-coverage critic pass fills them.

// ---------------------------------------------------------------------------
// Asset truth table
// kind: "make" | "buy" · status: seed enum or null · uom: EA unless noted
// bom: [childCode, qty] per parent · onHand: from d021 (absent = not stocked)
// ---------------------------------------------------------------------------
export const ASSETS = {
  // ---- vehicle root -------------------------------------------------------
  "ASSET-058": { name: "Rocket", kind: "make", status: "released_to_production",
    bom: [["ASSET-078", 1], ["ASSET-048", 1]] },

  // ---- first stage (d020) -------------------------------------------------
  "ASSET-078": { name: "First-Stage Assembly", kind: "make", status: "released_as_prototype",
    bom: [["ASSET-079", 1], ["ASSET-080", 1], ["ASSET-081", 1], ["ASSET-082", 4], ["ASSET-024", 24]] },
  "ASSET-079": { name: "LOX Tank", kind: "make", status: null, // TODO status
    bom: [["ASSET-083", 3], ["ASSET-084", 1]] },
  "ASSET-080": { name: "Fuel Tank", kind: "make", status: null, // TODO status
    bom: [["ASSET-083", 3], ["ASSET-084", 1]] },
  "ASSET-081": { name: "Engine Section", kind: "make", status: "design_under_review",
    bom: [["ASSET-059", 1], ["ASSET-086", 1], ["ASSET-083", 2]] },
  "ASSET-082": { name: "Grid Fin Assembly", kind: "make", status: "design_draft",
    bom: [["ASSET-085", 2], ["ASSET-028", 2]] },

  // ---- upper stage (d015) -------------------------------------------------
  "ASSET-048": { name: "Rocket Upper Stage", kind: "make", status: "released_to_production",
    bom: [["ASSET-049", 1], ["ASSET-051", 1], ["ASSET-053", 1], ["ASSET-024", 24], ["ASSET-027", 2]] },
  "ASSET-049": { name: "Fairing Assembly", kind: "make", status: "released_to_production",
    bom: [["ASSET-050", 4], ["ASSET-028", 2], ["ASSET-019", 2], ["ASSET-026", 8]] },
  "ASSET-050": { name: "Fairing Hinge Bracket", kind: "make", status: "released_as_prototype",
    bom: [["ASSET-020", 1], ["ASSET-022", 12], ["ASSET-025", 2]] },
  "ASSET-051": { name: "Interstage Ring", kind: "make", status: "released_to_production",
    bom: [["ASSET-052", 8], ["ASSET-021", 4], ["ASSET-024", 16]] },
  "ASSET-052": { name: "Interstage Stringer", kind: "make", status: "design_under_review",
    bom: [["ASSET-019", 2], ["ASSET-023", 24], ["ASSET-029", 1]] },
  "ASSET-053": { name: "Stage Avionics Bay", kind: "make", status: "design_under_review",
    bom: [["ASSET-054", 1], ["ASSET-030", 2], ["ASSET-031", 4], ["ASSET-032", 1], ["ASSET-033", 1]] },
  "ASSET-054": { name: "Wiring Harness", kind: "make", status: "design_draft",
    bom: [["ASSET-034", 6], ["ASSET-035", 250], ["ASSET-036", 3]] },

  // ---- engine (d019) ------------------------------------------------------
  "ASSET-059": { name: "First-Stage Engine", kind: "make", status: "released_as_prototype",
    bom: [["ASSET-060", 1], ["ASSET-061", 1], ["ASSET-062", 1], ["ASSET-063", 1],
          ["ASSET-066", 1], ["ASSET-067", 1], ["ASSET-068", 1], ["ASSET-069", 1],
          ["ASSET-070", 1], ["ASSET-071", 1]] },
  "ASSET-060": { name: "Engine Frame / Thrust Structure", kind: "make", status: "released_to_production",
    bom: [["ASSET-072", 2], ["ASSET-022", 4]] },
  "ASSET-061": { name: "Combustion Chamber", kind: "make", status: null, // TODO status
    bom: [["ASSET-072", 1], ["ASSET-076", 20]] },
  "ASSET-062": { name: "Nozzle Assembly", kind: "make", status: null, // TODO status
    bom: [["ASSET-076", 30], ["ASSET-072", 1]] },
  "ASSET-063": { name: "Turbopump Assembly", kind: "make", status: null, // TODO status
    // TODO verify against d019: lines below inferred from 063's children in the tree
    bom: [["ASSET-064", 1], ["ASSET-065", 1], ["ASSET-073", 1], ["ASSET-074", 1]] },
  "ASSET-064": { name: "Turbine Wheel", kind: "make", status: null, // TODO status
    bom: [["ASSET-077", 1], ["ASSET-072", 1]] },
  "ASSET-065": { name: "Pump Impeller", kind: "make", status: null, // TODO status
    bom: [["ASSET-072", 1]] },
  "ASSET-066": { name: "Injector", kind: "make", status: null, // TODO status
    bom: [["ASSET-072", 1], ["ASSET-075", 8]] },
  "ASSET-071": { name: "Feed Plumbing / Manifold", kind: "make", status: null, // TODO status
    bom: [["ASSET-076", 40], ["ASSET-075", 12], ["ASSET-074", 1]] },

  // ---- purchased hardware (d015) ------------------------------------------
  "ASSET-019": { name: "2024-T6 Aluminium Sheet 4x8", kind: "buy", cost: 148 },
  "ASSET-020": { name: "6061 Aluminium Block", kind: "buy", cost: 86.5 },
  "ASSET-021": { name: "304 Stainless Sheet", kind: "buy", cost: 4.85, uom: "KG" },
  "ASSET-022": { name: "Hex Bolt M6 (PK/100)", kind: "buy", cost: 8.25, uom: "PK", onHand: 64 },
  "ASSET-023": { name: "Counterscrew M4 (PK/100)", kind: "buy", cost: 6.4, uom: "PK" },
  "ASSET-024": { name: "Stage Separation Nut", kind: "buy", cost: 12.75, onHand: 72 },
  "ASSET-025": { name: "Linear Bushing 8mm", kind: "buy", cost: 9.8 },
  "ASSET-026": { name: "Fairing Hinge Pin", kind: "buy", cost: 22 },
  "ASSET-027": { name: "Titanium Fastener Kit", kind: "buy", cost: 145 },
  "ASSET-028": { name: "Servo Motor SM-220", kind: "buy", cost: 310, onHand: 10 },
  "ASSET-029": { name: "Structural Epoxy Adhesive Film", kind: "buy", cost: null },
  "ASSET-030": { name: "STM32H743 Avionics Controller Board", kind: "buy", cost: 24.9 },
  "ASSET-031": { name: "Proximity Sensor PZ-88", kind: "buy", cost: 65 },
  "ASSET-032": { name: "Ruggedized Avionics Enclosure", kind: "buy", cost: 31 },
  "ASSET-033": { name: "Ruggedized SSD Module 1TB", kind: "buy", cost: null },
  "ASSET-034": { name: "D-Sub Connector Pack", kind: "buy", cost: 18.6, uom: "PK" },
  "ASSET-035": { name: "Shielded Wire 22AWG", kind: "buy", cost: 0.35, uom: "FT" },
  "ASSET-036": { name: "EMI Ferrite Core Set", kind: "buy", cost: null, uom: "PK" },

  // ---- purchased hardware (d019, engine) ----------------------------------
  "ASSET-067": { name: "Gimbal Actuator", kind: "buy", cost: 1850, onHand: 1 },
  "ASSET-068": { name: "Main Fuel Valve", kind: "buy", cost: 940, onHand: 1 },
  "ASSET-069": { name: "Main Oxidizer Valve", kind: "buy", cost: 980, onHand: 1 },
  "ASSET-070": { name: "Ignition System", kind: "buy", cost: 320, onHand: 1 },
  "ASSET-072": { name: "Inconel 718 Alloy Stock", kind: "buy", cost: null },
  "ASSET-073": { name: "High-Temp Turbine Bearings", kind: "buy", cost: null },
  "ASSET-074": { name: "Seal / Gasket Kit", kind: "buy", cost: null },
  "ASSET-075": { name: "Plumbing Fittings Assortment", kind: "buy", cost: 76, uom: "PK" },
  "ASSET-076": { name: "Regenerative Cooling Tubing", kind: "buy", cost: 12.4, uom: "FT" },
  "ASSET-077": { name: "Turbine Blade Casting", kind: "buy", cost: null },

  // ---- purchased hardware (d020, first stage) ------------------------------
  "ASSET-083": { name: "2219 Aluminium Alloy Sheet", kind: "buy", cost: 210, onHand: 10 },
  "ASSET-084": { name: "Cryogenic Tank Insulation", kind: "buy", cost: 88, onHand: 2 },
  "ASSET-085": { name: "Titanium Grid Fin Stock", kind: "buy", cost: 340, onHand: 10 },
  "ASSET-086": { name: "Engine Mount Ring", kind: "buy", cost: 425, onHand: 1 },
};

// ---------------------------------------------------------------------------
// Parts list — every drawable part tracks one asset. `asset` links to ASSETS;
// `move` is the apart-pose offset (world units, z up); `s` is the stagger
// group (0 = fairing peels first, engine internals last); `k` is spring
// stiffness (heavier bodies softer). Geometry lives in build.mjs.
// Assemblies 058 / 059 / 078 have no single solid — they trace through the
// BOM readout (hover any child part and its parent chain shows) + caption.
// 020 and 029 are stock consumed by 050 / 052 — they surface in those
// brackets' readouts, not as their own solids.
// ---------------------------------------------------------------------------
export const PARTS = [
  // ---- fairing (s0/s1) ------------------------------------------------------
  // kit has no partial-revolution lathe: the shell is one full ogive; the
  // hinge hardware on its +x generatrix flies separately in the apart pose.
  { id: "fairing-shell",    asset: "ASSET-049", label: "Fairing shell — ogive nose cone", grp: "fairing", s: 0, k: 95,  move: [0, 0, 265] },
  { id: "fairing-skin",     asset: "ASSET-019", label: "Fairing skin sheets ×2 courses (2024-T6)", grp: "fairing", s: 0, k: 120, move: [0, 0, 238] },
  { id: "hinge-bracket-1",  asset: "ASSET-050", label: "Fairing hinge bracket", grp: "fairing", s: 1, k: 130, move: [ 70, -28, 104] },
  { id: "hinge-bracket-2",  asset: "ASSET-050", label: "Fairing hinge bracket", grp: "fairing", s: 1, k: 130, move: [ 70, -28, 104] },
  { id: "hinge-bracket-3",  asset: "ASSET-050", label: "Fairing hinge bracket", grp: "fairing", s: 1, k: 130, move: [-70,  28, 104] },
  { id: "hinge-bracket-4",  asset: "ASSET-050", label: "Fairing hinge bracket", grp: "fairing", s: 1, k: 130, move: [-70,  28, 104] },
  { id: "hinge-servo-1",    asset: "ASSET-028", label: "Servo motor SM-220 (fairing hinge)", grp: "fairing", s: 1, k: 140, move: [ 84, -34, 128] },
  { id: "hinge-servo-2",    asset: "ASSET-028", label: "Servo motor SM-220 (fairing hinge)", grp: "fairing", s: 1, k: 140, move: [-84,  34, 128] },
  { id: "hinge-pins",       asset: "ASSET-026", label: "Fairing hinge pins ×8", grp: "fairing", s: 1, k: 150, move: [  0,   0, 132] },
  { id: "hinge-bushings",   asset: "ASSET-025", label: "Linear bushing 8 mm ×2", grp: "fairing", s: 1, k: 150, move: [ 55, -22,  98] },

  // ---- upper stage (s1) ---------------------------------------------------
  { id: "upper-shell",      asset: "ASSET-048", label: "Upper stage barrel section", grp: "upper", s: 1, k: 80, move: [0, 0, 66] },
  { id: "stage-nuts-upper", asset: "ASSET-024", label: "Stage separation nuts ×24 (M12×1.25)", grp: "upper", s: 1, k: 150, move: [0, 0, 84] },
  { id: "ti-fastener-a",    asset: "ASSET-027", label: "Titanium fastener kit", grp: "upper", s: 1, k: 140, move: [ 52, -18,  72] },
  { id: "ti-fastener-b",    asset: "ASSET-027", label: "Titanium fastener kit", grp: "upper", s: 1, k: 140, move: [-52,  18,  72] },

  // ---- avionics bay (s2/s3) — slides out sideways ----------------------------
  { id: "avionics-bay",     asset: "ASSET-053", label: "Stage avionics bay (rack)", grp: "avionics", s: 2, k: 90, move: [0, 128, 42] },
  { id: "bay-enclosure",    asset: "ASSET-032", label: "Ruggedized avionics enclosure", grp: "avionics", s: 2, k: 100, move: [0, 138, 46] },
  { id: "avionics-board-a", asset: "ASSET-030", label: "STM32H743 avionics board", grp: "avionics", s: 3, k: 130, move: [ 14, 150, 50] },
  { id: "avionics-board-b", asset: "ASSET-030", label: "STM32H743 avionics board", grp: "avionics", s: 3, k: 130, move: [-14, 150, 50] },
  { id: "prox-sensor-1",    asset: "ASSET-031", label: "Proximity sensor PZ-88", grp: "avionics", s: 3, k: 150, move: [ 26, 156, 36] },
  { id: "prox-sensor-2",    asset: "ASSET-031", label: "Proximity sensor PZ-88", grp: "avionics", s: 3, k: 150, move: [-26, 156, 36] },
  { id: "prox-sensor-3",    asset: "ASSET-031", label: "Proximity sensor PZ-88", grp: "avionics", s: 3, k: 150, move: [ 26, 156, 62] },
  { id: "prox-sensor-4",    asset: "ASSET-031", label: "Proximity sensor PZ-88", grp: "avionics", s: 3, k: 150, move: [-26, 156, 62] },
  { id: "ssd-module",       asset: "ASSET-033", label: "Ruggedized SSD module 1 TB", grp: "avionics", s: 3, k: 150, move: [0, 152, 58] },
  { id: "d-sub-pack",       asset: "ASSET-034", label: "D-Sub connector pack ×6", grp: "avionics", s: 3, k: 150, move: [0, 146, 30] },
  { id: "wiring-harness",   asset: "ASSET-054", label: "Wiring harness run", grp: "avionics", s: 3, k: 120, move: [0, 160, 40] },
  { id: "shielded-wire",    asset: "ASSET-035", label: "Shielded wire 22 AWG (250 ft)", grp: "avionics", s: 3, k: 130, move: [0, 168, 36] },
  { id: "ferrite-cores",    asset: "ASSET-036", label: "EMI ferrite cores ×3", grp: "avionics", s: 3, k: 150, move: [0, 174, 44] },

  // ---- interstage (s4/s5) --------------------------------------------------
  { id: "interstage-ring",  asset: "ASSET-051", label: "Interstage ring", grp: "interstage", s: 4, k: 85, move: [0, 0, 30] },
  { id: "stringer-1",       asset: "ASSET-052", label: "Interstage stringer", grp: "interstage", s: 4, k: 120, move: [0, 0, 38] },
  { id: "stringer-2",       asset: "ASSET-052", label: "Interstage stringer", grp: "interstage", s: 4, k: 120, move: [0, 0, 38] },
  { id: "stringer-3",       asset: "ASSET-052", label: "Interstage stringer", grp: "interstage", s: 4, k: 120, move: [0, 0, 38] },
  { id: "stringer-4",       asset: "ASSET-052", label: "Interstage stringer", grp: "interstage", s: 4, k: 120, move: [0, 0, 38] },
  { id: "stringer-5",       asset: "ASSET-052", label: "Interstage stringer", grp: "interstage", s: 4, k: 120, move: [0, 0, 38] },
  { id: "stringer-6",       asset: "ASSET-052", label: "Interstage stringer", grp: "interstage", s: 4, k: 120, move: [0, 0, 38] },
  { id: "stringer-7",       asset: "ASSET-052", label: "Interstage stringer", grp: "interstage", s: 4, k: 120, move: [0, 0, 38] },
  { id: "stringer-8",       asset: "ASSET-052", label: "Interstage stringer", grp: "interstage", s: 4, k: 120, move: [0, 0, 38] },
  { id: "interstage-sheet", asset: "ASSET-021", label: "304 stainless sheet band (4 kg)", grp: "interstage", s: 4, k: 130, move: [0, 0, 24] },
  { id: "ring-nuts",        asset: "ASSET-024", label: "Stage separation nuts ×16 (interstage)", grp: "interstage", s: 4, k: 150, move: [0, 0, 26] },
  { id: "stringer-screws",  asset: "ASSET-023", label: "Countersunk M4 screws (24 pk per stringer)", grp: "interstage", s: 5, k: 160, move: [0, 0, 44] },

  // ---- grid fins (s2, radial) ----------------------------------------------
  { id: "grid-fin-fw-port", asset: "ASSET-082", label: "Grid fin — forward port", grp: "fins", s: 2, k: 100, move: [-96,  40, 10] },
  { id: "grid-fin-fw-stbd", asset: "ASSET-082", label: "Grid fin — forward starboard", grp: "fins", s: 2, k: 100, move: [ 96, -40, 10] },
  { id: "grid-fin-af-port", asset: "ASSET-082", label: "Grid fin — aft port", grp: "fins", s: 2, k: 100, move: [-96, -40, -6] },
  { id: "grid-fin-af-stbd", asset: "ASSET-082", label: "Grid fin — aft starboard", grp: "fins", s: 2, k: 100, move: [ 96,  40, -6] },
  { id: "fin-stock-plates", asset: "ASSET-085", label: "Titanium grid-fin stock ×2 per fin", grp: "fins", s: 2, k: 130, move: [0, 0, 14] },
  { id: "fin-actuators",    asset: "ASSET-028", label: "Servo actuators ×8 (fin roots)", grp: "fins", s: 2, k: 140, move: [0, 0, 4] },

  // ---- first-stage tanks (s5/s6) ------------------------------------------
  { id: "lox-tank",         asset: "ASSET-079", label: "LOX tank", grp: "lox", s: 5, k: 70, move: [0, 0, 58] },
  { id: "lox-sheeting",     asset: "ASSET-083", label: "2219 aluminium sheeting ×3 panels", grp: "lox", s: 5, k: 90, move: [0, 0, 52] },
  { id: "lox-insulation",   asset: "ASSET-084", label: "Cryogenic tank insulation liner", grp: "lox", s: 5, k: 90, move: [0, 0, 64] },
  { id: "fuel-tank",        asset: "ASSET-080", label: "Fuel tank (RP-1)", grp: "fuel", s: 6, k: 70, move: [0, 0, -14] },
  { id: "fuel-sheeting",    asset: "ASSET-083", label: "2219 aluminium sheeting ×3 panels", grp: "fuel", s: 6, k: 90, move: [0, 0, -20] },
  { id: "fuel-insulation",  asset: "ASSET-084", label: "Cryogenic tank insulation liner", grp: "fuel", s: 6, k: 90, move: [0, 0, -8] },

  // ---- base (s7) ----------------------------------------------------------
  { id: "engine-section",   asset: "ASSET-081", label: "Engine section skirt", grp: "base", s: 7, k: 85, move: [0, 0, -62] },
  { id: "section-sheeting", asset: "ASSET-083", label: "2219 aluminium sheeting ×2 panels", grp: "base", s: 7, k: 110, move: [0, 0, -56] },
  { id: "mount-ring",       asset: "ASSET-086", label: "Engine mount ring", grp: "base", s: 7, k: 110, move: [0, 0, -92] },
  { id: "stage-nuts-lower", asset: "ASSET-024", label: "Stage separation nuts ×24 (M12×1.25)", grp: "base", s: 7, k: 150, move: [0, 0, -74] },

  // ---- engine hero (s8..s15) ----------------------------------------------
  { id: "engine-frame",     asset: "ASSET-060", label: "Engine frame / thrust structure", grp: "engine", s: 8, k: 90, move: [0, 0, -122] },
  { id: "frame-members",    asset: "ASSET-072", label: "Inconel 718 members ×2", grp: "engine", s: 8, k: 110, move: [0, 0, -132] },
  { id: "frame-bolts",      asset: "ASSET-022", label: "Hex bolts M6 (4 pk per frame)", grp: "engine", s: 8, k: 160, move: [0, 0, -128] },
  { id: "combustion-chamber", asset: "ASSET-061", label: "Combustion chamber", grp: "engine", s: 9, k: 95, move: [0, 0, -172] },
  { id: "chamber-coil",     asset: "ASSET-076", label: "Regen cooling coil — chamber (20 ft)", grp: "engine", s: 9, k: 110, move: [16, 0, -176] },
  { id: "nozzle-bell",      asset: "ASSET-062", label: "Nozzle bell", grp: "engine", s: 10, k: 80, move: [0, 0, -238] },
  { id: "bell-coil",        asset: "ASSET-076", label: "Regen cooling coil — bell (30 ft)", grp: "engine", s: 10, k: 100, move: [0, 0, -242] },
  { id: "bell-liner",       asset: "ASSET-072", label: "Inconel bell liner plate", grp: "engine", s: 10, k: 110, move: [0, 0, -230] },
  { id: "turbopump",        asset: "ASSET-063", label: "Turbopump assembly (volute)", grp: "engine", s: 11, k: 100, move: [108, -30, -150] },
  { id: "turbine-bearings", asset: "ASSET-073", label: "High-temp turbine bearings", grp: "engine", s: 11, k: 130, move: [128, -36, -158] },
  { id: "pump-seal",        asset: "ASSET-074", label: "Seal / gasket kit (pump)", grp: "engine", s: 11, k: 150, move: [118, -33, -140] },
  { id: "turbine-wheel",    asset: "ASSET-064", label: "Turbine wheel", grp: "engine", s: 12, k: 110, move: [ 92, -26, -192] },
  { id: "turbine-blades",   asset: "ASSET-077", label: "Turbine blade castings", grp: "engine", s: 12, k: 130, move: [ 96, -27, -198] },
  { id: "pump-impeller",    asset: "ASSET-065", label: "Pump impeller", grp: "engine", s: 12, k: 110, move: [-92,  26, -192] },
  { id: "injector",         asset: "ASSET-066", label: "Injector plate", grp: "engine", s: 13, k: 100, move: [-44,  0, -160] },
  { id: "injector-fittings", asset: "ASSET-075", label: "Plumbing fittings (8 pk per injector)", grp: "engine", s: 13, k: 140, move: [-52, 0, -166] },
  { id: "gimbal-actuator",  asset: "ASSET-067", label: "Gimbal actuator", grp: "engine", s: 14, k: 120, move: [-118, -20, -134] },
  { id: "fuel-valve",       asset: "ASSET-068", label: "Main fuel valve", grp: "engine", s: 14, k: 120, move: [ 74, -22, -146] },
  { id: "ox-valve",         asset: "ASSET-069", label: "Main Oxidizer Valve", grp: "engine", s: 14, k: 120, move: [-74,  22, -150] },
  { id: "igniter",          asset: "ASSET-070", label: "Torch igniter", grp: "engine", s: 14, k: 140, move: [ 0,  84, -154] },
  { id: "feed-manifold",    asset: "ASSET-071", label: "Feed plumbing / manifold", grp: "engine", s: 15, k: 100, move: [0, 104, -162] },
  { id: "manifold-lines",   asset: "ASSET-076", label: "Feed lines — regen tubing (40 ft)", grp: "engine", s: 15, k: 110, move: [0, 116, -170] },
  { id: "manifold-fittings", asset: "ASSET-075", label: "Plumbing fittings (12 pk per manifold)", grp: "engine", s: 15, k: 140, move: [0, 110, -166] },
  { id: "manifold-seal",    asset: "ASSET-074", label: "Seal / gasket kit (manifold)", grp: "engine", s: 15, k: 150, move: [0,  96, -156] },
];

// ---------------------------------------------------------------------------
// Card chrome
// ---------------------------------------------------------------------------
export const CARD = {
  fig: "Fig 1",
  title: "Starship-class rocket — asset blow-up",
  hint: "hover to blow it apart · hover a part to trace its asset",
  keys: [
    { mark: "fairing", label: "Fairing · 049/050" },
    { mark: "upper", label: "Upper stage · 048" },
    { mark: "avionics", label: "Avionics bay · 053" },
    { mark: "interstage", label: "Interstage · 051" },
    { mark: "lox", label: "LOX tank · 079" },
    { mark: "fuel", label: "Fuel tank · 080" },
    { mark: "fins", label: "Grid fins · 082" },
    { mark: "base", label: "Engine section · 081" },
    { mark: "engine", label: "Engine · 059" },
  ],
  caption:
    "Every solid tracks a seeded asset (ASSET-019…086) from migrations d015 · d019 · d020 · d021. " +
    "Assemblies 058 / 059 / 078 have no single solid — they trace through each part's BOM readout. " +
    "One first-stage engine per the seed (ASSET-059 ×1), fully disassembled in the apart pose.",
};

// Global spring feel for the live explode; per-part stiffness is `k` above.
export const SPRING = { lift: 0.9, damp: 0.82 };