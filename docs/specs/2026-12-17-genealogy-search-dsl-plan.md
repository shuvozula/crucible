# Genealogy Search & Filter DSL — As-Built Plan

> Completed 2026-12-17. Branch: `feature/search-geneology`.
> Approved spec: `docs/specs/2026-12-17-genealogy-search-dsl.md`. This file records what was
> actually built and where it deviates from the spec.

## What shipped

Client-side search and a small filter DSL on the asset genealogy tree-table (page mode only;
the Edit-Asset widget is untouched). No backend changes, no new dependencies.

1. **Substring search** — typing in the search box live-filters asset names (case-insensitive).
   Text that parses as a DSL expression live-filters by that expression instead; until it
   parses, whatever is typed stays a name substring.
2. **DSL** — `field op value ("|" value)*` with `=`, `>`, `>=`, `<`, `<=`. Fields: name, code,
   procurement, category, status, BOM level (`level` / `bom` / `bom_level`), BOM Qty
   (`qty` / `bom_qty` / `quantity`) and On Hand (`on_hand` / `stock` / `inventory`). Field
   aliases are case- and separator-insensitive. `|` is an OR list inside one expression;
   committed expressions AND together; `&` joins multiple expressions in one commit (item 7).
   Comparisons are only accepted on BOM Qty / On Hand and
   only with finite numeric values; everything else unparseable yields an inline error
   ("Can't parse — e.g. procurement = Buy | Make") and the text stays in the box.
3. **Context-preserving results** — a node survives when it matches or has a matching
   descendant, so every match keeps its full ancestor chain to the roots. Match-free child
   branches collapse to one inline cloud row `☁ (X children)` (static label, count in the
   `title` tooltip; X = hidden subtree size). Every root renders while a filter is active;
   a root with no match anywhere renders as the root row plus one whole-subtree cloud
   (descendants only).
4. **Expression chips** — Enter commits the box text: DSL parses to a chip, bare text becomes
   a `🔍 term` name chip. Chips render as colored pills with a dim field label, an operator
   glyph (`>`/`>=` green on light green, `<`/`<=` red on light red, `=` neutral) and value
   bubbles reusing the existing palettes (PROCUREMENT_COLORS / CATEGORY_MAP / STATUS_COLORS /
   BOM_LEVEL_COLORS) when the value resolves to a known enum option. Click a chip to put its
   text back in the box for editing; `×` removes it. A `N matches` counter sits at the right
   of the chip row.
5. **Match glow** (same-day follow-up) — rows the active filter matches directly get a gentle
   emerald background tint (`bg-emerald-400/10`, a touch stronger on hover). Kept-for-context
   ancestors and cloud rows stay plain; a selected row keeps its violet treatment.
6. **Autocomplete** (same-day follow-up) — the search box is a combobox: while a field token
   is typed it completes field keys (`proc` → `Procurement`, exact normalized aliases win
   outright, so `bom` only ever offers BOM Level); once `field =` is under way it completes
   canonical enum values (per-`|`-segment, prefix-narrowed, capped at 10; an already-canonical
   value closes the dropdown). Inserts are **bare** — the DSL has no quoting, so quoted
   completion was not needed (the user's premise); `name`/`code`/`qty`/`onHand` and comparison
   ops complete nothing. ArrowUp/Down move the highlight, Tab/Enter accept only a highlighted
   option (Enter otherwise commits as before), Escape/blur close, mouse picks use
   `onMouseDown` + `preventDefault` (no focus race). Full ARIA combobox/listbox wiring.
   No asset-name suggestions — the forest is client data, but name completion would leak
   every asset name into a dropdown; skipped (one-line addition if wanted).
7. **`&` expression joining** (same-day follow-up) — `&` in the box joins several expressions
   into one Enter: each part parses like standalone box text (DSL expression or bare name
   terms) and every part becomes its own chip. Any unparseable part rejects the whole text
   (inline error, text kept) — so a trailing `&` or `&&` errors, and `&` is reserved inside
   values like `|`. The live box honors it too (parts AND with committed chips), and the
   autocomplete operates on the last `&`-separated segment with absolute splice offsets.
8. **Chip persistence** (same-day follow-up) — committed chips are stored in localStorage
   (`genealogy-filter-chips`) as their chip texts and re-parsed on mount through the same
   round-trip as click-to-edit, so the bubbles survive page navigation (visiting an asset
   and coming back, refresh). Stale or malformed entries drop silently; when storage is
   unavailable the filters just start empty. Only chips persist — live box text and parse
   errors do not.

## Files

| File | Change |
|---|---|
| `frontend/src/utils/genealogySearch.ts` | **New**: `parseGenealogyQuery`, `chipToText`, `bareTextToChip`, `parseExpressionList` (`&` joining), `storeChips` / `readChips` (persistence round-trip), `resolveEnumValue`, `buildFilterPredicate(chips, liveQuery, stock)`, `filterGenealogy(forest, pred)`, `suggestGenealogyQuery` + `GenealogySuggestion` (`replaceStart`/`replaceEnd` ranges the component splices on accept), `enumOptions`, `FIELD_LABELS` + alias maps. Pure logic, no React. |
| `frontend/src/utils/genealogySearch.test.ts` | **New**: 37 vitest cases — parser (aliases, OR lists, all five ops, rejections), predicate (enum by key/label/short, boundary `>=`/`<=` vs `>`/`<`, qty never matches roots, uncounted onHand = 0, substring OR, chip AND, live-box semantics incl. `&` joins), `filterGenealogy` (ancestor chains, cloud counts, irrelevant roots, diamonds per occurrence, uid uniqueness), `chipToText` / `bareTextToChip` round-trips (incl. pipe-bearing values), `parseExpressionList` (joins, all-or-nothing rejection, per-chip round-trip), `suggestGenealogyQuery` (field completion, exact-alias-wins, bare enum inserts, per-segment narrowing with exact offsets, last-`&`-segment, cap 10, non-candidates), chip persistence (text round-trip; malformed/stale entries drop). |
| `frontend/src/utils/genealogy.ts` | **Modified**: added `CloudNode { kind: 'cloud'; count }` to the `AssetGenealogyNode` union. Children stay empty so `visibleRows` / `flattenNodes` / `findGenealogyNode` work unchanged. |
| `frontend/src/components/AssetGenealogyTree.tsx` | **Modified**: search bar + chips + match count + parse error (page mode, `rootId == null`); filtered-rows switch (matches force-expanded, chevrons frozen via `st.filtering`); cloud-row branch in `GenealogyRow` (non-clickable, metadata cells `—`); `GenealogyFilterChip` component; match glow (a `matchUids` set on `TreeState` tints directly-matched rows emerald); autocomplete combobox (dropdown listbox, `suggestOpen`/`activeSuggest` state, keyboard + ARIA wiring); chip persistence (`CHIP_STORAGE_KEY`, lazy `readChips` init + write `useEffect`, try/catch both directions). |
| Unchanged | `AssetGenealogy.tsx`, `Assets.tsx`, `App.tsx`, backend, `package.json`. |

## Decisions and deviations from the spec

- **Cloud uids are path-joined** (`<node.uid>#hidden`, e.g. `1/3#hidden`), so React keys stay
  unique even when two roots have children that would share a bare uid. Root-level clouds are
  `1#hidden` / `7#hidden` since root uids carry no path.
- **Cloud counts**: a cut internal branch counts its whole subtree (branch head included);
  an irrelevant root's whole-subtree cloud counts descendants only (the root row stays
  visible). A diamond asset is counted per occurrence because uids are path-joined.
- **Deviation (degenerate case)**: an isolated root that hides nothing (no children) renders
  bare instead of root + an empty `☁ (0 children)` cloud — the `hidden > 0` guard in
  `filterGenealogy`. Covered by a test.
- **Enum `=` matching** accepts the node's raw key, display label, backend short label, or the
  canonical option label, all normalized (case and separators dropped), so `status = completed`
  and `status = Released to Production` both work.
- **Same-day fix (review finding)**: bare box text is now split on `|` at commit time
  (`bareTextToChip`, empty parts dropped) instead of becoming one literal name chip. Before,
  a pipe-bearing term broke the click-to-edit round-trip — `proc |` re-committed as
  `Name = proc |`, which the parser rejects (lost filter + false "Can't parse"), and
  `foo|bar` silently changed meaning from one substring to an OR list. Splitting at commit
  makes both paths consistent; a literal `|` inside a name is not expressible (the DSL has no
  escaping) and never was.
- **No quoting in autocomplete**: the DSL parser keeps values verbatim and multi-word bare
  values work (`status = Released to Production`), so suggestions insert bare tokens; there
  is nothing to quote. Value suggestions insert canonical labels (`Buy (Off-the-shelf)`),
  which parse identically to the short forms.
- Skipped as planned: `!=`, widget search, name highlighting, click-to-expand clouds,
  backend changes. `&&` between expressions stays unsupported — a single `&` ships (item 7)
  and `&&` leaves an empty middle part, which is a parse error by design. Also skipped in
  autocomplete: operator (`>=`/`<`) steering, asset-name suggestions, cursor-position-aware
  replacement.

## Verification

Run in the devcontainer (`sh -c` form, `/workspace` paths):

- `npm test` — 74/74 passed across 5 files (incl. the pre-existing `genealogy.test.ts`;
  `genealogySearch.test.ts` grew 22 → 37 with the autocomplete, `&`-joining and persistence
  cases).
- `npm run build` (tsc + vite) — clean.

Manual smoke per the spec: `/asset-genealogy/{id}` → live substring → Enter →
`procurement = Buy | Make` → `onHand > 0` / `bom qty >= 2` → chip edit / `×` → cloud counts
and `0 matches` state; Edit-Asset widget unchanged. `&` + persistence smoke:
`procurement = Buy | Make & on hand > 0` → Enter → two chips; visit an asset, navigate back
→ both chips still present (localStorage `genealogy-filter-chips`). Autocomplete smoke (not yet run in a
browser — no testing-library infra exists, so the dropdown is verified by types, build and
pure-logic tests only): type `proc` → dropdown shows `Procurement` → Tab accepts → type
`= ` → three procurement values → ArrowDown + Enter inserts `Buy (Off-the-shelf)` → Enter
commits the chip; Escape and click-outside close the dropdown.