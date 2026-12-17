# Genealogy Search & Filter DSL

> Approved plan, 2026-12-17. Branch: `feature/search-geneology`.

## Context

The genealogy tree-table (`frontend/src/components/AssetGenealogyTree.tsx`) renders the
asset forest client-side (`buildGenealogyForest` in `frontend/src/utils/genealogy.ts`) with
columns Asset | Procurement | Category | Status | BOM Level | BOM Qty | On Hand (page mode;
widget mode is trimmed). The user wants:

1. **Substring search on asset name.**
2. **A small DSL** over every column: `procurement = Buy | Make`, `category = ...`, etc.,
   with `<`, `<=`, `>`, `>=` comparisons for BOM Qty and On-Hand.
3. **Context-preserving results**: matches keep their full ancestor chain up to the roots;
   hidden (non-matching) branches collapse to an inline cloud marker `☁ (X children)`.
4. **Expression chips**: each committed DSL expression renders as a colored, clickable
   graphic with an `×` to remove. Operators colored: `>` `>=` green font on light-green bg,
   `<` `<=` red; `=` values colored from the existing bubble palettes.

## Confirmed decisions

- **Irrelevant roots** (no match anywhere below): user chose **show root + cloud** — every
  root renders while a filter is active; a root with zero matches renders as just the root
  row plus one `☁ (X children)` row, X = total hidden descendant count.
- **Scope**: search UI on the **genealogy page only** (`rootId == null` in the shared
  component). The Edit-Asset widget is untouched.
- **Clouds are static** labels (count in a `title` tooltip) — no click-to-expand (user
  delegated the graphic; static is the smallest thing that works).
- **Chips AND together** (implicit). `|` inside a value list = OR. No `&&`/OR between chips.
- **Chip click** = move its source text back into the input for editing (chip removed;
  re-commit via Enter). `×` removes.
- Skipped (named): `!=` operator, `&&` multi-expression in one commit, search in the
  widget, match-substring highlighting inside row names, backend changes (none needed —
  everything is client-side off the existing bulk endpoints).

## DSL grammar

```
expr   := field op value ( "|" value )*
op     := "=" | ">" | ">=" | "<" | "<="
field  := name | code | procurement | category | status | bomLevel | "BOM Qty" | "On Hand"
```

- Field aliases (case-insensitive, spaces/underscores/camel normalized): `procurement`/`proc`,
  `category`/`cat`, `status`, `bomlevel`/`bom_level`/`level`/`bom`, `qty`/`quantity`/`bom_qty`,
  `onhand`/`on_hand`/`stock`/`inventory`, `name`, `code`.
- `=` on enum fields matches **case-insensitively against key OR label OR short label**
  (e.g. `status = released_to_production` and `status = Released to Production` both work;
  values come from `ASSET_STATUSES`/`ASSET_CATEGORIES`/`PROCUREMENT_TYPES`/`BOM_LEVEL_LABELS`).
- `=` on `name`/`code` = case-insensitive substring.
- `>` `>=` `<` `<=` only valid on `qty` (edge `node.quantity`; roots carry none → no match)
  and `onHand` (inventory map, uncounted = 0). Values must parse as finite numbers.
- Bare box text (no operator) = live name substring; Enter commits it as a name chip.
- Text that parses as a DSL expression filters **live** as you type; Enter commits the chip
  and clears the box. Unparseable on Enter → inline error
  (`Can't parse — e.g. procurement = Buy | Make`), box keeps the text.

## Chip visuals

- Chip shell: `rounded-full border border-[#3f3f46] bg-[#27272a] px-2 py-0.5 text-[11px]`,
  field label dim (`text-[#a1a1aa]`), `×` button (`aria-label="Remove filter …"`).
- Operator glyph: `>` `>=` → `text-[#34d399]` on `rgba(52,211,153,0.12)`; `<` `<=` →
  `text-[#f87171]` on `rgba(248,113,113,0.12)`; `=` neutral.
- Values: reuse **`LabelBubble`** (`frontend/src/components/LabelBubble.tsx`) with the palettes
  the tree already imports — `PROCUREMENT_COLORS`, `CATEGORY_MAP`, `STATUS_COLORS`,
  `BOM_LEVEL_COLORS` (resolve typed value → canonical key by key/label lookup). Numeric and
  name/code values render as plain neutral text.
- Name chip: `🔍 term` in the neutral shell.
- Right of the chip row: `N matches` count (`text-xs text-[#71717a]`), counting asset-node
  occurrences passing the predicate.

## Filtered tree rendering

- `filterGenealogy(forest, pred)` (pure, in `genealogySearch.ts`):
  - keeps a node iff it matches **or** has a matching descendant;
  - every cut child branch → `CloudNode { kind: 'cloud', uid: <branchUid>#hidden, count, children: [] }`,
    count = hidden nodes in that branch;
  - **roots always render** (user decision): a root with no match becomes
    `{...root, children: [cloud(root whole subtree)]}`;
  - matched nodes keep all children, cut ones becoming clouds.
- `CloudNode` is added to the `AssetGenealogyNode` union in `genealogy.ts` with an empty
  `children` array so `visibleRows`, `flattenNodes`, `findGenealogyNode` work unchanged.
- While filtering: rows = `visibleRows(filteredForest, allUids)` (force-expanded — the kept
  chain is already minimal); chevrons hidden (nothing to collapse); cloud rows render
  `☁ (X children)` in the tree cell with `title` tooltip, metadata cells `—`, row not
  clickable-to-visit. Clearing the filter restores the normal `expanded` behavior.
- Zero matches: all roots + clouds render, `0 matches` count communicates the empty result.
- Highlight/entry logic (`highlightId`, sessionStorage focus) untouched — it reads the
  unfiltered forest.

## Files

| File | Change |
|---|---|
| `frontend/src/utils/genealogySearch.ts` | **New**: `parseGenealogyQuery`, `chipToText` (round-trip for click-to-edit), `buildFilterPredicate(chips, liveQuery, stock)`, `filterGenealogy`, field alias + label maps |
| `frontend/src/utils/genealogySearch.test.ts` | **New**: vitest suite (below) |
| `frontend/src/utils/genealogy.ts` | **Modify**: add `CloudNode` to the union (~5 lines) |
| `frontend/src/components/AssetGenealogyTree.tsx` | **Modify**: search bar + chips + match count + parse error (page mode only); filtered-rows switch; cloud row branch in `GenealogyRow`; frozen-chevron flag on `TreeState` |
| Unchanged | `AssetGenealogy.tsx`, `Assets.tsx`, `App.tsx`, backend, `package.json` (vitest already present, `npm test` = `vitest run`) |

## Tests (vitest, `genealogySearch.test.ts`)

- Parser: every field alias; `|` multi-values; case-insensitivity; comparison ops rejected on
  non-numeric fields and non-numeric values; unknown field / empty value → `null`.
- Predicate: enum match by key vs label vs short; `>=` boundary includes equal; qty missing on
  roots → no match; onHand defaults 0 for uncounted; name substring; multiple chips AND.
- `filterGenealogy`: ancestor chain preserved; cut branch → cloud with exact count; irrelevant
  root → root + single whole-subtree cloud; matched leaf's children → clouds; diamond asset
  counted per occurrence; cloud uids unique (React keys).
- `chipToText` → re-parse → equivalent chip (click-to-edit round-trip).

## Verification

All npm commands in the devcontainer (`sh -c` form, `/workspace` paths):

```bash
docker exec crucible-dev-container sh -c "cd /workspace/frontend && npm test"
docker exec crucible-dev-container sh -c "cd /workspace/frontend && npm run build"   # tsc + vite
```

Manual smoke (`npm run dev`, port 3000): open `/asset-genealogy/{id}` → type `rocket`
(live substring) → Enter (name chip) → `procurement = Buy | Make` (chip, colored bubbles) →
`onHand > 0`, `bom qty >= 2` (green/red ops) → `×` removes, chip click re-edits → ancestor
chains + `☁ (X children)` counts, irrelevant roots shown with cloud, `0 matches` state,
widget on Edit-Asset unchanged. Then reindex per CLAUDE.md:

```bash
docker compose -f /Users/shuvo/projects/claude-code-indexer/docker-compose.yml up -d --force-recreate qdrant-indexer && docker wait qdrant-code-indexer
```

No git commits unless asked.
