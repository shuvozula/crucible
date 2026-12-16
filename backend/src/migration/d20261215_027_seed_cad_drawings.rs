/// Backfills `assets.cad_drawing` / `cad_drawing_filename` from the STEP files
/// in `backend/src/migration/cad`: one `.step` per asset code (the filename
/// prefix before
/// the first `_`). STEP is the neutral ISO format a web viewer can tessellate;
/// the `.FCStd` siblings are FreeCAD authoring masters and stay out of the DB
/// (no web tooling parses them).
///
/// Folder resolution: `CAD_DIR` env override, else
/// `<manifest dir>/src/migration/cad` — the drawings live inside the migration
/// module so the migration image (which copies backend/src) carries them with
/// no extra plumbing; see deployment/Dockerfile.db.migration.
///
/// Idempotent: UPDATE keyed on asset_code, so re-runs converge. Assets with no
/// `.step` file (the five pruned aggregates, purchased leaves without a model)
/// keep a NULL cad_drawing.

use std::path::{Path, PathBuf};

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Where the STEP catalog lives: `CAD_DIR` if set, else this crate's
/// `src/migration/cad` (the manifest dir is backend/).
fn cad_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("CAD_DIR") {
        return PathBuf::from(dir);
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/migration/cad")
}

/// `(asset code, filename, bytes)` per `.step` in the CAD folder, sorted.
fn step_files(dir: &Path) -> Vec<(String, String, Vec<u8>)> {
    let entries = std::fs::read_dir(dir).unwrap_or_else(|e| {
        panic!("CAD drawings folder {} unreadable: {e} — set CAD_DIR", dir.display())
    });
    let mut out: Vec<(String, String, Vec<u8>)> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "step"))
        .map(|p| {
            let fname = p.file_name().unwrap().to_string_lossy().into_owned();
            let code = fname.split('_').next().unwrap().to_string();
            let bytes = std::fs::read(&p).unwrap_or_else(|e| panic!("reading {}: {e}", p.display()));
            (code, fname, bytes)
        })
        .collect();
    out.sort();
    out
}

/// Lowercase hex — the only safe way to put binary in an unprepared SQL string.
fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let files = step_files(&cad_dir());
        if files.is_empty() {
            panic!("no .step files found in {}", cad_dir().display());
        }
        let sql: String = files
            .iter()
            .map(|(code, fname, bytes)| {
                format!(
                    "UPDATE assets SET cad_drawing = decode('{h}', 'hex'), \
                     cad_drawing_filename = '{f}' WHERE asset_code = '{c}';",
                    h = hex(bytes),
                    f = fname,
                    c = code
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        exec_raw_sql(manager, &sql).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let codes: Vec<String> = step_files(&cad_dir()).into_iter().map(|(c, ..)| c).collect();
        let list = codes.iter().map(|c| format!("'{c}'")).collect::<Vec<_>>().join(", ");
        exec_raw_sql(
            manager,
            &format!(
                "UPDATE assets SET cad_drawing = NULL, cad_drawing_filename = NULL \
                 WHERE cad_drawing IS NOT NULL AND asset_code IN ({list});"
            ),
        )
        .await
    }
}