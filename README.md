<div align="center">

# ⬢ CrucibleOS

**Manufacturing execution for the shop floor — assets, BOMs, work orders and inventory in one place.**

![Rust](https://img.shields.io/badge/Rust-1.99-8b5cf6?style=for-the-badge&labelColor=18181b)
![React](https://img.shields.io/badge/React-18-38bdf8?style=for-the-badge&labelColor=18181b)
![PostgreSQL](https://img.shields.io/badge/PostgreSQL-15-a78bfa?style=for-the-badge&labelColor=18181b)
![k3d](https://img.shields.io/badge/deploy-k3d-d946ef?style=for-the-badge&labelColor=18181b)

</div>

---

## 🧭 What it is

CrucibleOS is a full-stack MES that tracks a product from design through to the
shop floor: the asset registry, bill of materials, inventory cages and lots,
work centers and stations, work instructions, and the work orders that move
material between them.

| Domain | What it covers |
| --- | --- |
| **Assets & BOMs** | Asset registry, multi-level BOMs, cost roll-up, genealogy trees, CAD drawings |
| **Inventory** | Cages, lots, per-lot ledger, allocation and floor-plan positioning |
| **Production** | Work centers, stations, work orders, instructions, manufacturing orders, production runs |
| **Tooling** | Equipment registry, tool assignment to centers, QR-labelled instances |

---

## 🧱 Stack

| Layer | Technology |
| --- | --- |
| **Backend** | Rust 1.99 · Actix-web 4 · SeaORM 2 · PostgreSQL 15 + PostGIS |
| **Frontend** | React 18 · TypeScript · Vite · Tailwind · React Flow |
| **Deploy** | k3d · Kubernetes · kustomize |

---

## 🛠️ Development setup

Everything runs **inside the devcontainer** — Rust and Node are not installed on
the host.

```bash
docker compose -f .devcontainer/docker-compose.yml up -d
```

The container is named `crucible-dev-container` and mounts the repo at
`/workspace`. Run every build command through it:

```bash
docker exec crucible-dev-container sh -c "<command>"
```

> **`docker exec` has no `-c` flag.** Use `sh -c "..."` — the `-c` form fails.

### 🦀 Backend

All cargo commands run from `/workspace/backend`.

| Command | What it does |
| --- | --- |
| `cargo check` | Fast type-check, no binary produced |
| `cargo build` | Debug build |
| `cargo test` | Full integration suite — **needs Docker**, spins up PostGIS via testcontainers |
| `cargo run --bin crucible-backend` | Run the API on `:8080` |
| `cargo cov` | Coverage summary |
| `cargo cov-html` | Coverage as browsable HTML |
| `cargo cov-lcov` | Coverage → `lcov.info` |

The `cov*` commands are cargo aliases written to `$CARGO_HOME/config.toml` by
`.devcontainer/setup-container.sh`; they wrap `cargo-llvm-cov` and exclude
`tests/` and `migration/` from the report.

```bash
docker exec crucible-dev-container sh -c "cd /workspace/backend && cargo test"
```

> With two binaries in the crate (`crucible-backend` and `migrate`), `cargo run`
> always needs `--bin`.

### ⚛️ Frontend

All npm commands run from `/workspace/frontend`.

| Command | What it does |
| --- | --- |
| `npm install` | Install dependencies |
| `npm run dev` | Vite dev server on `:3000`, proxies `/api` → backend |
| `npm run build` | `tsc && vite build` → `dist/` |
| `npm run lint` | ESLint 9 (flat config) |
| `npm test` | Vitest |

```bash
docker exec crucible-dev-container sh -c "cd /workspace/frontend && npm run build"
```

### 🗄️ Database migrations

Migrations live in `backend/src/migration/` and run as a dedicated binary:

```bash
docker exec crucible-dev-container sh -c \
  "cd /workspace/backend && cargo run --bin migrate up"
```

Seed migrations (`d*`) and schema migrations (`m*`) share that chain, so a fresh
database comes up fully populated.

---

## 🚀 Deployment

### Dev setup

```bash
./deployment/deploy.sh
```

The script is idempotent and does four things:

1. Creates the k3d cluster **`crucible-k8s`** from `deployment/k3d-config.yaml`
   if it doesn't already exist.
2. Builds and pushes four images to the local registry at **`localhost:5001`** —
   backend, DB migration, frontend, and a native **arm64 PostGIS** (upstream
   `postgis/postgis` is amd64-only, so this one is built locally for Apple
   Silicon nodes).
3. Applies `deployment/overlays/dev` through kustomize.
4. Waits for the `crucible-db-migration` job to complete.

Then reach the app:

```bash
kubectl port-forward svc/crucible-frontend-svc 3000:80
kubectl port-forward svc/crucible-backend-svc  8080:8080
```

→ **http://localhost:3000**

### 🧹 Teardown

```bash
./deployment/teardown.sh
```

Deletes the `crucible-k8s` cluster, then removes the Kubernetes resources.

---

## 📁 Repository layout

```
backend/      Rust API, services, models and the migration chain
frontend/     React application
deployment/   k3d manifests, Dockerfiles, deploy.sh and teardown.sh
docs/         design specs and architecture notes
.devcontainer/  devcontainer definition and setup script
```

---

<div align="center">

**CrucibleOS** · built with Rust, React and a lot of shop-floor opinion

</div>