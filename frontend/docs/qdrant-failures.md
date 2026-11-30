# Qdrant Vector Search — Known Failure Modes

Documented during `feature/units_of_measure` session. These are patterns where Qdrant's vector search returned stale, irrelevant, or incorrectly-numbered results, forcing fallback to the `Read` tool. Use this to improve the indexing script.

---

## 1. Stale Index After In-Session Edits

**Symptom:** After editing a file (Edit/Write tool), subsequent Qdrant queries for that file return the **old content** from before the edit.

**Example:** After adding `unitOfMeasures` to `api.ts` and `UnitOfMeasure` to `types/index.ts`, Qdrant still returned the pre-edit content — missing the new property/type entirely.

**Root cause:** The indexing script runs once (at session start or after manual reindex). It doesn't listen for filesystem changes (inotify/fsevents).

**Fix needed:** Have the indexing script also index **uncommitted git diffs** (`git diff`) when on a branch, not just the committed tree. Or poll for file mtime changes and re-index affected files.

---

## 2. Backend/Docs Files Returned Instead of Frontend Targets

**Symptom:** Searching for a frontend file (e.g., `frontend/src/services/api.ts`) returns unrelated backend files (e.g., `backend/lcov.info`, `backend/src/models/manufacturing_orders.rs`) and documentation (`docs/api/mes_crud_endpoints.md`) instead.

**Example queries that failed:**
- `frontend/src/services/api.ts } }; const STAT_MODULES` → returned backend coverage data
- `frontend/src/services/api.ts productionRuns manufacturingOrders } workInstructions };` → returned backend Rust models

**Pattern:** Qdrant seems biased toward **larger files by byte size**. The `api.ts` file (~127 lines, ~4KB) was consistently outranked by backend files 10x larger.

**Fix needed:** Add a file-type weight or path-prefix filter. When the query contains `frontend/`, demote or exclude `backend/` and `docs/` results. Or add a "project zone" to each indexed chunk.

---

## 3. Qdrant Returns Pre-Diff (Git Branch) State

**Symptom:** When on a feature branch with committed changes, Qdrant returns the content from the base branch (e.g., `main`), not the current branch.

**Example:** The `api.ts` file on `feature/units_of_measure` already had 9 STAT_MODULES entries, but Qdrant said it had 8 (the `main` count). Queries for `unitOfMeasures` in `api.ts` returned empty results because the diff hadn't been applied to the index.

**Fix needed:** Before indexing, the script should detect the current branch and run `git diff <merge-base> -- <file-paths>` to include uncommitted changes in the index. The index should reflect the **current working tree**, not the last commit.

---

## 4. Structural/Pattern Queries Return No Results

**Symptom:** Queries containing exact structural patterns (brackets, commas, variable names, specific syntax) return **no relevant results**.

**Example queries that failed:**
- `frontend/src/services/api.ts } }; const STAT_MODULES = [ { id: 'asset'` — the full object structure with exact characters
- `frontend/src/services/api.ts productionRuns.manufacturingOrders } }; const STAT_MODULES`
- `frontend/src/services/api.ts line 40 41 42 43 44 45 46 47 48 49 50 closing brace` — explicit line numbers

**Pattern:** When the query contains code-structural markers (braces, brackets, commas, punctuation), Qdrant fails to match. This suggests the chunking tokenizer **strips structural tokens**, leaving only alphanumeric words.

**Fix needed:** Ensure the chunking preserves structural delimiters or maps them to searchable tokens. Consider adding structural markers (e.g., `{`, `};`, `[`) as searchable n-grams.

---

## 5. Line Range Inaccuracies

**Symptom:** Results claim "lines X-Y" but the actual content shown doesn't match those line numbers, or the content extends beyond/shortens from the claimed range.

**Example:** A result claimed `lines 61-100` but the actual content was `moduleStats` + `buildStatCards` + part of `moduleNavigator`, which corresponded to lines 61-85 in the actual file — off by ~15 lines.

**Pattern:** Off-by errors seem more pronounced in files with dense code (short lines with no blank lines between blocks).

**Fix needed:** Improve the line-number anchoring in the chunker. The current approach may split on semantic boundaries (function declarations) rather than actual line numbers.

---

## 6. Repeated Identical Results Across Different Queries

**Symptom:** Multiple different queries for the same target file return the **exact same 3-4 results**, regardless of query phrasing.

**Pattern:** Qdrant uses a small top-K (likely 4) with no diversity. If the top-4 results from the vector match dominate, diverse-but-correct results from other vectors are never surfaced.

**Fix needed:** Increase top-K or add query-aware diversity (MMR-like reranking). Or implement a "query intent classifier" that filters results by expected project zone before ranking.

---

## 7. Reindex Delay Without Progress Feedback

**Symptom:** After running reindex, the docker container returns `0` immediately, but the index isn't actually populated yet. Subsequent queries during the reindex window return stale results.

**Fix needed:** Have the reindex script wait for the indexer to report success (or check an index-health endpoint) before returning. The current `docker wait` only waits for the container to stop, not for the indexing to complete.

---

## Summary: Priority Fixes for Indexing Script

| Priority | Issue | Fix |
|----------|-------|-----|
| P0 | #1 Stale index after edits | Index uncommitted git diffs (`git diff`) |
| P0 | #3 Pre-diff state | Index current working tree, not last commit |
| P1 | #2 Backend/Docs bleed | Add path-prefix filtering when querying |
| P1 | #4 Structural token loss | Preserve delimiters in chunking |
| P2 | #5 Line number inaccuracy | Fix chunk-to-line anchoring |
| P2 | #6 No diversity in top-K | Increase K or add MMR reranking |
| P3 | #7 No reindex progress | Wait for index health, not just container exit |
