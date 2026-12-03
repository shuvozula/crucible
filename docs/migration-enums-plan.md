# Migration ENUMs Approach — Plan

## Goal

Restructure the migration layer so that **PostgreSQL ENUM types** define the schema contract,
rather than VARCHAR columns. This means:

- If migrations compile → the ENUM types are correctly defined
- If migrations run → the DB matches those ENUM values exactly
- Successive migrations just reference existing ENUMs; they don't redefine them

This makes migrations **resilient to model changes** because the ENUMs capture the contract
once, and later migrations only add tables/columns that reference those ENUMs.

---

## Current State

The `consolidated_schema` (replacing `initial_schema`) currently:
- Uses `VARCHAR` / `INTEGER` columns for status fields (no database-level validation)
- Uses SeaORM `Table::create()` with `ColumnDef::new()` for every column
- When models evolve (e.g., `unit_of_measure: String` → `unit_of_measure_id: Option<i32>`),
  the consolidated_schema breaks because it references old model column names

## Target State

- **`m20240101_001_consolidated_schema`** — creates ALL PostgreSQL ENUM types first,
  then creates all MES tables using those ENUM types for status columns,
  then seeds all reference data
- **`m20250101_002_bom_prep_schema`** — creates new lookup tables + FK constraints,
  references existing ENUMs (never redefines them)
- **`m20250101_003_seed_data`** — seeds reference data for new lookup tables only

---

## ENUM Mapping (from model source code)

### Status ENUMs (database-level validation for status columns)

| ENUM name                | Column(s)                           | Values (from model / db_schema)                           |
|--------------------------|-------------------------------------|-----------------------------------------------------------|
| `asset_status_type`      | `assets.status`                     | 14 values (from `assets.rs` `all_statuses()`)              |
| `product_status_type`    | `products.status`                   | `active`, `inactive`, `discontinued`                       |
| `work_order_status_type` | `work_orders.status`                | `pending`, `approved`, `in_progress`, `completed`, `cancelled` |
| `manufacturing_order_status_type` | `manufacturing_orders.status` | `pending`, `approved`, `in_progress`, `completed`, `cancelled` |
| `production_run_status_type` | `production_runs.status`          | `planned`, `in_progress`, `completed`, `cancelled`         |
| `quality_control_status_type` | `quality_control_records.status`  | `pending`, `passed`, `failed`                              |
| `purchase_order_status_type` | `purchase_orders.status`          | `open`, `confirmed`, `received`, `partial`, `cancelled`    |
| `work_instruction_status_type` | `work_instructions.status`    | `draft`, `approved`, `active`, `obsolete`                 |
| `mbom_status_type`       | `mboms.status`                      | `draft`, `approved`, `active`                              |
| `supplier_status_type`   | `suppliers.status`                  | `active`, `inactive`, `qualified`, `blacklisted`           |

### Domain ENUMs

| ENUM name             | Column(s)                                  | Values                     |
|-----------------------|--------------------------------------------|----------------------------|
| `procurement_type_enum` | `assets.procurement_type` (new column)    | `buy`, `make`, `outsource` |
| `bom_level_type`      | `mbom_items.bom_level` (existing column)   | `final_product`, `sub_assembly`, `part` |

---

## File: `m20240101_001_consolidated_schema.rs`

### Structure

```
1. Create all PostgreSQL ENUM types via exec_raw_sql()
2. Create all tables using those ENUM types for status columns
3. Create indexes
4. Seed unit_of_measures data
5. Seed minimal asset data
```

### ENUMs to create (in order)

```sql
-- Status ENUMs
CREATE TYPE asset_status_type AS ENUM (
    'design_draft', 'design_under_review', 'released_as_prototype',
    'released_to_production', 'obsolete_design', 'planned_scheduled',
    'kitted_allocated', 'serialized_for_pre_production', 'queued_for_production',
    'work_in_progress', 'non_conformance', 'rework', 'quality_tests', 'completed'
);

CREATE TYPE product_status_type AS ENUM ('active', 'inactive', 'discontinued');
CREATE TYPE work_order_status_type AS ENUM ('pending', 'approved', 'in_progress', 'completed', 'cancelled');
CREATE TYPE manufacturing_order_status_type AS ENUM ('pending', 'approved', 'in_progress', 'completed', 'cancelled');
CREATE TYPE production_run_status_type AS ENUM ('planned', 'in_progress', 'completed', 'cancelled');
CREATE TYPE quality_control_status_type AS ENUM ('pending', 'passed', 'failed');
CREATE TYPE purchase_order_status_type AS ENUM ('open', 'confirmed', 'received', 'partial', 'cancelled');
CREATE TYPE work_instruction_status_type AS ENUM ('draft', 'approved', 'active', 'obsolete');
CREATE TYPE mbom_status_type AS ENUM ('draft', 'approved', 'active');
CREATE TYPE supplier_status_type AS ENUM ('active', 'inactive', 'qualified', 'blacklisted');

-- Domain ENUMs
CREATE TYPE procurement_type_enum AS ENUM ('buy', 'make', 'outsource');
CREATE TYPE bom_level_type AS ENUM ('final_product', 'sub_assembly', 'part');
```

### Tables to create (using ENUM types for status columns)

- `unit_of_measures` — id, code, name (no FK deps)
- `users` — id, username, email, password_hash, first_name, last_name, role, department, is_active, created_at, updated_at
- `products` — id, name, description, product_code, category, **status** (→ product_status_type), created_by, modified_by, created_at, updated_at
- `suppliers` — id, name, contact_person, email, phone, address, city, state, zip_code, country, **status** (→ supplier_status_type), created_at, updated_at
- `assets` — id, asset_code, name, product_id, description, category, **unit_of_measure_id** (i32), weight, dimensions, **status** (→ asset_status_type), created_at, updated_at
- `work_centers` — id, code, name, description, location, capacity, is_active, created_at, updated_at
- `work_instructions` — id, asset_id, product_id, version, title, description, content, **status** (→ work_instruction_status_type), created_by, approved_by, approved_at, effective_date, created_at, updated_at
- `work_instruction_steps` — id, work_instruction_id, step_number, description, required_tools, safety_precautions, quality_checkpoints, estimated_time, sequence_number, created_at, updated_at
- `work_orders` — id, work_order_number, work_instruction_id, work_center_id, product_id, asset_id, quantity, priority, **status** (→ work_order_status_type), planned_start_date, planned_end_date, actual_start_date, actual_end_date, assigned_to, notes, created_at, updated_at
- `manufacturing_orders` — id, mo_number, work_order_id, product_id, asset_id, quantity, **status** (→ manufacturing_order_status_type), planned_start_date, planned_end_date, actual_start_date, actual_end_date, work_center_id, assigned_to, notes, created_at, updated_at
- `production_runs` — id, manufacturing_order_id, work_center_id, operator_id, start_time, end_time, actual_quantity, **status** (→ production_run_status_type), notes, created_at, updated_at
- `purchase_orders` — id, po_number, supplier_name, supplier_id, order_date, delivery_date, **status** (→ purchase_order_status_type), total_amount, currency, notes, created_at, updated_at
- `purchase_order_items` — id, purchase_order_id, asset_id, product_id, quantity, unit_price, total_price, delivery_date, notes
- `mboms` — id, asset_id, product_id, version, description, effective_date, **status** (→ mbom_status_type), created_by, created_at, updated_at
- `mbom_items` — id, mbom_id, component_asset_id, quantity, **unit_of_measure_id** (i32), **bom_level** (int, cast from enum later), sequence_number, notes
- `quality_control_records` — id, production_run_id, asset_id, product_id, supplier_id, inspection_date, inspector_id, **status** (→ quality_control_status_type), findings, corrective_actions, created_at, updated_at

### Key changes from current consolidated_schema

1. **Status columns use ENUM types** via `exec_raw_sql("CREATE TYPE ...")` + column definition referencing the enum type
2. `assets.status` uses `asset_status_type` ENUM (not VARCHAR)
3. `assets.procurement_type` and `assets.version_id` **NOT added here** (handled in successive migration — see below)
4. `mbom_items.unit_of_measure` → `unit_of_measure_id` (i32 FK column)
5. `mbom_items.bom_level` stays INTEGER for now (enum type created, cast happens in migration)

### do_down()

- Drop all tables in reverse dependency order
- Drop all ENUM types (must be after tables)

---

## File: `m20250101_002_bom_prep_schema.rs`

This migration creates new tables and FK constraints, **referencing existing ENUMs from consolidated_schema**:

1. Create new lookup tables:
   - `vendors` (id, vendor_name, description, approved_vendor)
   - `reference_designators` (id, designator_code, category)
   - `asset_versions` (id, version_string, format_type, description)
   - `quality_control_records` — already exists in consolidated_schema, need FK constraints only

2. Add columns to existing tables:
   - `assets.procurement_type` (procurement_type_enum — references existing ENUM)
   - `assets.vendor_id` (i32 FK → vendors.id)
   - `assets.version_id` (i32 FK → asset_versions.id)
   - `mbom_items.reference_designator_id` (i32 FK → reference_designators.id)

3. Add FK constraints (via raw SQL):
   - `assets.vendor_id` → `vendors.id`
   - `assets.version_id` → `asset_versions.id`
   - `mbom_items.unit_of_measure_id` → `unit_of_measures.id`
   - `mbom_items.reference_designator_id` → `reference_designators.id`
   - `mbom_items.component_asset_id` → `assets.id`
   - `quality_control_records.*` FKs → production_runs, assets, products, suppliers, users

4. Add indexes for FK lookups

### Note on quality_control_records

The `quality_control_records` table is **already created in consolidated_schema**.
The m20250101_002 migration only adds FK constraints on it (not table creation).

### Key design principle

**This migration must NOT create any ENUM types.** It only:
- Creates new tables (no ENUM-dependent columns in lookup tables)
- Adds columns that USE existing ENUM types (via raw SQL ALTER TABLE)
- Adds FK constraints

If this migration compiles, it means all referenced ENUMs exist in the DB.

---

## File: `m20250101_003_seed_data.rs`

Seeds reference data for new lookup tables only:
- 10 vendors
- 60+ reference designators (across 7 categories)
- 9 asset versions (across 4 format types)

Run AFTER all schema migrations.

---

## Execution Order (Dependencies)

```
1. Write m20240101_001_consolidated_schema.rs  (ENUMs + all tables + seed)
2. Write m20250101_002_bom_prep_schema.rs     (new tables + FKs, referencing existing ENUMs)
3. Write m20250101_003_seed_data.rs           (seed data for new lookup tables)
4. Update mod.rs to register all 3 migrations
5. cargo check → cargo test
```

---

## What Changed from the Previous Approach

| Aspect | Old (VARCHAR) | New (ENUMs) |
|--------|---------------|-------------|
| Status columns | VARCHAR with application-level validation | PostgreSQL ENUM — DB-level validation |
| Schema contract | Implicit (code comments) | Explicit (CREATE TYPE in migration) |
| Migration resilience | Breaking changes when model columns change | Non-breaking — successive migrations reference same ENUMs |
| Validation | Application layer only | Database + application layer |
| Success criterion | "models match DB" | "enums compile + run → DB matches" |

---

## Files to Modify

| File | Action |
|------|--------|
| `backend/src/migration/m20240101_001_consolidated_schema.rs` | Write: ENUMs + all tables (status → ENUM types) |
| `backend/src/migration/m20250101_002_bom_prep_schema.rs` | Write: new tables + FK constraints (no ENUM creation) |
| `backend/src/migration/m20250101_003_seed_data.rs` | Write: seed data for lookup tables |
| `backend/src/migration/mod.rs` | Register 3 migrations |

---

## Status

- [x] Plan documented
- [ ] Write consolidated_schema with ENUMs
- [ ] Write m20250101_002 (new tables + FKs referencing existing ENUMs)
- [ ] Write m20250101_003 (seed data)
- [ ] Register in mod.rs
- [ ] cargo check + cargo test pass

---

## ENUM Values Reference (authoritative — from model source code)

```
asset_status_type: 14 values (all_statuses from assets.rs)
  design_draft, design_under_review, released_as_prototype,
  released_to_production, obsolete_design, planned_scheduled,
  kitted_allocated, serialized_for_pre_production, queued_for_production,
  work_in_progress, non_conformance, rework, quality_tests, completed

product_status_type: 3 values (from products.rs comment)
  active, inactive, discontinued

work_order_status_type: 5 values (from db_schemas/mes_schema.md)
  pending, approved, in_progress, completed, cancelled

manufacturing_order_status_type: 5 values (from test files)
  pending, approved, in_progress, completed, cancelled

production_run_status_type: 4 values (from production_runs.rs comment)
  planned, in_progress, completed, cancelled

quality_control_status_type: 3 values (from quality_control_records.rs comment)
  pending, passed, failed

purchase_order_status_type: 5 values (from db_schemas/mes_schema.md)
  open, confirmed, received, partial, cancelled

work_instruction_status_type: 4 values (from work_instructions test files)
  draft, approved, active, obsolete

mbom_status_type: 3 values (standard)
  draft, approved, active

supplier_status_type: 4 values (standard)
  active, inactive, qualified, blacklisted

procurement_type_enum: 3 values (from plan)
  buy, make, outsource

bom_level_type: 3 values (from BOMLevel enum in mbom_items.rs)
  final_product, sub_assembly, part
```
