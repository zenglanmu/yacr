# Validation — RVT source views/sheets/viewports (2026-12-06)

Status label: **Linux Wayland has a real RVT import run; Windows / macOS / Android / Web are
NOT VERIFIED.** The GUI frames are layout/run evidence, not pixel or performance acceptance.

## What is imported

`rvt` 0.27.0 already exposes `research::views` behind the already-enabled
`unstable-research` feature. No upstream patch is used. `decode_to_glb` reads the catalog from
the **same open `RevitFile`** after `run_export`, and stores **metadata only** in
`tables/source-views.json`:

- `kind`: `view` | `sheet` | `viewport`
- `name`, `number` (sheets), `parent` (a viewport's sheet id), `class`
- `is_3d` (only for a `DBView3d`), `has_camera` (a source fact, **not** a stored camera)
- `source` (`rvt`)

The source table itself stores no camera. A 3D view whose camera **and target** are readable
additionally becomes a real Yacr named view: eye/target/up are converted from feet to metres, the
vertical FOV uses the documented 45° default (`rvt` does not expose it), and `saved_2d_camera` is a
fitted plan fallback used only when switching back to 2D. The source row's `restore` points at that
named view, so the row dispatches the ordinary `VIEW RESTORE`. Rows without a target (and all
plan/section/schedule/legend rows) are informational and carry no command. An unreadable catalog is reported as
`import.rvt.views.unavailable`; an over-cap catalog as
`import.rvt.views.budget_exceeded`; a stored catalog records
`import.rvt.views.stored` with the real counts.

## Format

- `tables/source-views.json`, `FORMAT_MINOR` **58** (previously 57).
- The table is written only when it holds a row; an ordinary document stays at its lower minor.
- A pre-58 reader refuses the unknown table (`unsupported_minor`), never silently drops rows.

## Contract evidence (run this round)

| Command | Result |
|---|---|
| `cargo test -p cad-domain --lib source_surface` | **3 passed** (JSON round trip, viewport/sheet rules, duplicate + unknown field refusals) |
| `cargo test -p cad-db --lib source_surfaces` | **2 passed** (snapshot round trip; empty table writes no entry) |
| `cargo test -p cad-store-zip --test bim_minor imported_source_surfaces` | **1 passed** (real archive writes minor 58 and reads the table back) |
| `cargo test -p cad-connector-rvt --lib source_views` | **1 passed** (synthetic catalog maps views/sheets/viewports; a camera+target view becomes a 45° perspective named view) |
| `cargo test -p cad-ui-core --lib` | **1034 passed, 1 ignored** |
| `(cd apps/desktop-ui && npm test)` | **2272 passed** (tsc + Node tests) |
| `cargo check --workspace --all-targets --locked` | passed |
| `cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-connector-rvt -p cad-ui-core --all-targets --locked -- -D warnings` | passed |
| `cargo fmt --all -- --check` | passed |
| `python3 scripts/check-architecture.py` / `check-file-size.py` / `check-i18n.py` | passed |

## Real sample (local, untracked)

`YACR_TEST_RVT=fixtures/unpublic/rmeadvancedsampleproject.rvt cargo test -p cad-connector-rvt
--lib a_real_project_imports_bim_when ...` passed and reported:

```
elements=6932 levels=4 types=90 materials=0 element_psets=45822
source_views=157 source_sheets=8 source_viewports=22 named_views=9
```

`source_views` excludes the 8 sheet records (they are emitted from `catalog.sheets`); total source
rows = 157 + 8 + 22 = **187**; 9 camera-bearing 3D views with a target became named views. This is a code-contract observation on one local sample, not a
real-project acceptance, and the sample is not committed.

## GUI walkthrough

Real Linux Wayland run (`--open fixtures/unpublic/rmeadvancedsampleproject.rvt`); the host log
reports `vulkan adapter=Quadro P620 device_type=discrete_gpu` (real GPU).

| Step | Evidence frame | Fact |
|---|---|---|
| RVT opened; project browser source rows | `docs/evidence/bim-rvt-source-views-2026-12-06/01-rvt-source-views.png` | BIM domain; `视图` count **167** = model space + **9 imported named views** (`RVT · 3D Duct & Equipment`, …) + **157 source views** (`North - Mech`, `East - Mech`, `West - Mech`, `Architectural Plan`, …); source rows meta `源视图` / `源三维视图 · 带相机`. |
| Source sheets | `.../02-rvt-source-sheets.png` | Collapsing `视图` shows `图纸` count **8**: `E601 · Panel Schedules`, `E301 · North Level 1 - Lighting Plan`, `M601 · Duct Sections`, `M701 · Mechanical Schedules`, `E201 · Unnamed`, `M100 · MECHANICAL LEGEND`, `E101`/`E102 · Electrical Power Riser Diagram`, meta `源图纸`, with viewport children. |
| Restore a source 3D camera | `.../03-rvt-source-restore.png` | Pressing source row `3D Duct & Equipment` applied `RVT · 3D Duct & Equipment`: the 3D camera moved from the exterior overview to the interior duct view. The source row's `restore` is a real `VIEW RESTORE`, not a local mirror. |

Plan/section/schedule source rows are plain tree rows; the 9 camera-bearing 3D rows with a target
carry a real `VIEW RESTORE` command. The 22 placed viewports are
children of their sheet, and the 161 source viewport records include internal viewports that are
not stored. Input was AT-SPI accessibility actions (section collapse/open), not synthetic DOM
events.

## Not verified

- Windows/macOS/Android/Web runtime; real macOS/Windows RVT decoding; vendor measurement/coordination.
- Source-view restore is limited to 3D views with a real target; the FOV is a 45° default and the
  saved plan camera is a fitted fallback, not Revit-authored data. Plan/section/schedule rows do
  not restore a camera.
- Revit view crop, scale, V/G overrides, phases, templates and sheet title-block fields beyond
  the stored identity.
- Full workspace test suite: **NOT RUN** (only the changed crates and the frontend suite).
