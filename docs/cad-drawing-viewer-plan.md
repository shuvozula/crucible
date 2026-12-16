# Plan — Display seeded CAD drawings in the frontend

## Context

`d20261215_027_seed_cad_drawings` backfills `assets.cad_drawing` (BLOB) +
`assets.cad_drawing_filename` for all 63 elemental parts from
`backend/src/migration/cad/*.step` on every recreated DB. The serving path
already exists:

- `GET /api/assets/{id}/drawing` (`backend/src/api/assets.rs`,
  `get_asset_drawing` handler; 404 when no blob) →
  `services/assets_service.rs::get_asset_drawing` returns blob + filename.

What the UI does today (`frontend/src/pages/Assets.tsx` ~lines 551–566):

- The "CAD Drawing" detail row (filename + "Download current drawing" link)
  is gated behind `isMake` — **purchased assets with drawings show nothing**.
- There is no preview, gallery, or 3D view; download hands the browser a
  `.step` file.
- `.FCStd` is FreeCAD-proprietary (zip: Document.xml + BREP) and stays the
  authoring master on disk; `.step` is the neutral format the browser can
  render.

Goal: every asset that has a drawing shows it, and the STEP geometry renders
in-browser.

## Step 1 — Relax the `isMake` gate (Assets.tsx)

Show the CAD Drawing `DetailRow` whenever `asset.cadDrawingFilename` is set,
regardless of procurement type (Make **and** purchased COTS). Minimal edit:
change the conditional wrapping the row from `isMake &&` to a
drawing-exists check; keep the upload fields in the Add-Asset wizard and edit
form Make-only (they're authoring UX, not display).

## Step 2 — In-browser STEP viewer

New component (e.g. `frontend/src/components/CadViewer.tsx`):

1. `fetch(/api/assets/${asset.id}/drawing)` → ArrayBuffer of the `.step` blob.
2. Tessellate with **occt-import-js** (OpenCascade compiled to WASM; converts
   STEP → triangle meshes, ~7 KB/part output) — new dependency.
3. Render with **three.js** + `OrbitControls` (pan/zoom/rotate) in a small
   canvas (modal or inline card in the detail view) — new dependency unless
   already present (verify `frontend/package.json`; genealogy added
   `@xyflow/react`, so three.js is most likely NOT installed yet).
4. Auto-frame the mesh (fit bounding box to camera); handle 404 /
   parse-failure with the existing "—" fallback.

Mount point: replace/augment the detail-row download link with a "View 3D"
action that opens the viewer; keep the download link.

## Verification

- Fresh DB + `migrate up` → open a Make asset (e.g. ASSET-048 upper stage) and
  a purchased asset (e.g. a hex bolt) detail pages: both show the CAD Drawing
  row; viewer renders recognizable geometry with orbit controls.
- An asset with no drawing (ASSET-001…018 are deleted; any asset outside the
  63) still shows "—", no crash.
- `npm run build` in the devcontainer passes with the new deps.

## Out of scope

- `.FCStd` rendering in-browser (proprietary; authoring master only).
- Subassembly / full-rocket composed drawings from `bom_children` (future
  step; catalog already carries the child codes).
- Changing what the migration stores or the backend route's shape.