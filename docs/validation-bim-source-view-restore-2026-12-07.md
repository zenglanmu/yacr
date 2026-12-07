# Validation — open imported source views + plan authoring elevation (2026-12-07)

Status label: **Linux Wayland real-GPU GUI run + contract + real-sample decode evidence.**
Windows / macOS / Android / Web are **NOT VERIFIED**. The GUI frames are layout/interaction
evidence, not pixel or performance acceptance. The counts below are one local, uncommitted RVT
sample, not a product acceptance.

## What changed

- ADR-0115: `tables/source-views.json` rows may carry a derived `view` (`ViewCamera` +
  `WorkPlane`), `.ymodel` minor **59**. A row restores either a named view (`restore`) or a
  derived camera (`view`).
- `cad-connector-rvt` derives the camera from the source view's own `View.plane`. An active crop
  uses the crop centre/extent; a crop-less view is fitted to the decoded document bounds. Only a
  **canonical world-XY plan** (`right=+X`, `up=+Y`, `m_viewDir=+Z`, not a reflected ceiling plan)
  is mapped; sections/elevations/drafting stay informational because the 2D path is world-XY and
  the 3D path is perspective-only.
- The plan render path is `ProjectionKind::TwoD` → `Camera2d { center = target,
  world_per_px = scale }`, a true axis-aligned orthographic plan. It does **not** use a 3D camera
  at finite or infinite distance, so there is no perspective/edge deformation. The trade-off is
  that the 2D path cannot rotate or mirror the plane.
- New `VIEWSOURCE <id>` command applies the derived camera and work plane (view-only; no write,
  no revision, no undo entry, no named-view row).
- New `LEVELEDIT <name> ELEVATION <value>|NAME <new>|DELETE` command moves, renames or deletes a
  native level's datum LINE, label TEXT and BIM `Level Data` psets in one revision/undo step.
  Hosted elements do not follow (native elements carry no level reference).
- `cad_status.sourceSurfaces[]` gains `hasView`; the project browser sends `VIEWSOURCE <id>` for
  derived rows and keeps `VIEW RESTORE <name>` for 3D camera rows.
- The typed `WALL` form uses the active work plane's elevation instead of hardcoding `z = 0`, so
  a wall drawn in an opened source plan starts on that level. A selected LINE keeps its own z.
- The BIM Architecture tab's Model panel now carries `bim.model_line` (`LINE`), so a wall
  baseline can be drawn and turned into a `WALL` without switching to the annotate tab first.
- **GUI-found fixes:** the first GUI run showed a source row click did nothing because the
  frontend typed-argument admission had no `VIEWSOURCE` entry; it now has one (and is in the
  document-scoped list). The same run opened `Architectural Plan` as **BOT** because
  `View.plane.look` is `m_viewDir` (toward the viewer); the derived camera now uses its negation
  and the plan opens as **TOP**.

## Contract evidence (commands run this round)

| Command | Result |
|---|---|
| `cargo test -p cad-domain --lib source_surface --locked` | **5 passed** (JSON round trip, derived-view/restore exclusivity, sheet/viewport rules, duplicate + unknown field refusals, and a minor-58 row without `view` decoding as no derived camera) |
| `cargo test -p cad-db --lib source_surfaces --locked` | **2 passed** (snapshot round trip; empty table writes no entry) |
| `cargo test -p cad-store-zip --test bim_minor --locked` | **10 passed** (minor 58 metadata round trip; minor 59 derived-camera round trip) |
| `cargo test -p cad-store-zip --test archive --locked` | **18 passed** (manifest pins `FORMAT_MINOR` = 59; byte-identical two-write archive) |
| `cargo test -p cad-connector-rvt --lib source_views --locked` | **1 passed** (synthetic catalog: a plan with a plane + crop yields a derived orthographic camera/work plane) |
| `cargo test -p cad-connector-rvt --lib --locked` | **49 passed** (the whole connector suite; the real-sample test is skipped without `YACR_TEST_RVT`) |
| `cargo test -p cad-app --lib viewsource --locked` | **1 passed** (`VIEWSOURCE` applies camera + work plane, writes nothing; unknown id and no-camera rows refuse by name) |
| `cargo test -p cad-app --lib drawing::architecture --locked` | **13 passed** (including the typed-`WALL`-uses-the-source-plan-elevation test, the two `LEVELEDIT` tests, and the level-propagation test; see `docs/validation-bim-level-propagation-2026-12-07.md`) |
| `cargo test -p cad-app --lib leveledit --locked` | **3 passed** (move/rename/delete in one undo; unknown/duplicate/non-finite refusals write nothing; the level-propagation test also matches the filter and is detailed in `docs/validation-bim-level-propagation-2026-12-07.md`) |
| `cargo test -p cad-ui-core --lib view_arguments --locked` | **10 passed** (`VIEWSOURCE <id>` and `LEVELEDIT` grammars; existing view grammar) |
| `cargo test -p cad-ui-core --lib command_vocabulary --locked` | **27 passed** (command count 321, selector exactly once) |
| `cargo test -p cad-ui-core --lib --locked` | **1059 passed, 1 ignored** (including the native and imported `CadLevelStatus` projection tests) |
| `(cd apps/desktop-ui && npm test)` | **2299 passed** (tsc + Node tests; the BIM dock test asserts `VIEWSOURCE 10`, and the view suite asserts the typed admission) |
| `cargo check --workspace --all-targets --locked` | passed |
| `cargo fmt --all -- --check` | passed |
| `cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-connector-rvt -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings` | passed |
| `python3 scripts/check-architecture.py` | passed (41 packages, acyclic) |
| `python3 scripts/check-file-size.py` | passed (5304 files, limit 1000 lines) |
| `python3 scripts/check-i18n.py` | passed (4303 keys, 2 catalogs) |
| `python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py` | passed (0 mismatches; 7 tests) |

## Real sample (local, untracked)

`YACR_TEST_RVT=/home/zenglanmu/sources/rust/yacr/fixtures/unpublic/rmeadvancedsampleproject.rvt cargo
test -p cad-connector-rvt --lib a_real_project_imports_bim_when_YACR_TEST_RVT_is_set --locked -- --nocapture`
passed and reported:

```
real RVT BIM: elements=6932 levels=4 types=90 materials=0 element_psets=45822
source_views=157 source_sheets=8 source_viewports=22 named_views=9 derived_views=75
```

**75 of 157** non-sheet source views now carry a derived camera. The crop-less **canonical world-XY plan** views the old rule discarded are included; the test
asserts `Architectural Plan` has a derived view and `Architectural Section` does **not** (a section
cannot use the world-XY 2D path). The remaining rows are 3D views without a usable target,
sections/elevations/drafting, schedules, legends and other records with no readable plane, and stay
informational. `named_views=9` is unchanged (3D camera + target).

## GUI verification (Linux Wayland, real GPU)

Run: real `target/debug/yacr --open fixtures/unpublic/rmeadvancedsampleproject.rvt` on the live
GNOME Wayland session (Vulkan Quadro P620; the host reports
`backend=Some("vulkan") adapter=Some("Quadro P620")`). This is a **debug build**; the frames are
layout/interaction evidence, not pixel or performance acceptance. The project browser was driven
with **AT-SPI accessibility actions** (`press` on the row button), not synthetic DOM events:
`ydotool` pointer motion arrived but its button events do not reach the WebView in this session.

| Step | Evidence | Fact |
|---|---|---|
| BIM domain, project browser | `docs/evidence/bim-source-view-restore-2026-12-07/01-bim-source-views.png` | Properties + project browser; `视图` 167. Only **canonical world-XY plan** rows show **源视图 · 可打开** (`Architectural Plan`, `Architectural Reflected Ceiling Plan`, `Mechanical Ceiling`, `Electrical Plan`). Sections/elevations (`North - Mech`, `East - Mech`, `West - Mech`, `Architectural Section`, `Architectural Elevation`, `Mechanical Elevation`) stay plain **源视图** — they are not mapped to the 2D path. Architecture ribbon has 墙/门/窗/模型线/楼板/屋顶/房间/标高/轴网. |
| Before the sign fix | `.../02-before-sign-fix-bot.png` | Pressing `Architectural Plan` applied `VIEWSOURCE`, but the ViewCube read **BOT**: `View.plane.look` was used as the camera look instead of its negation. |
| After the sign fix + plan-only filter | `.../03-after-sign-fix-top.png` | `Architectural Plan` opens in **2D** mode with ViewCube **TOP**; status bar `选择 2D 模型`; the work plane is the source plan plane. The render path is `ProjectionKind::TwoD` → `Camera2d { center = target, world_per_px = scale }` (a true axis-aligned orthographic plan), **not** a 3D camera at finite/infinite distance, so there is no edge deformation. |
| Add a level | `.../04-level-created.png` | Pressing the **标高** ribbon button (`LEVEL`, bare form) created `Level 1 @ 0` (datum line + label + BIM identity) without leaving the opened plan. |
| Level manager (empty) | `.../05-level-manager-empty.png` | The BIM tray's **标高** panel reads `cad_status.levels`; the empty state says `没有标高。`; it offers elevation/name + Add and states that moving a level does not move hosted elements. |
| Add from the panel | `.../06-level-manager-added.png` | Pressing **新增** (default elevation `0`, empty name) sent `LEVEL 0`; the host auto-named `Level 1`; the row appeared and the canvas label `Level 1 @ 0` was created. |
| Delete from the panel | `.../07-level-manager-deleted.png` | Pressing the **row's** 删除 (distinct from the Modify tab's 删除/`ERASE`) sent `LEVELEDIT Level 1 DELETE`; the row and canvas label disappeared and the empty state returned. |
| Imported RVT level (read-only) | `.../08-level-manager-imported.png` | The RVT sample's `Level 1` is listed with **导入 · RVT**; elevation/name inputs and 应用/改名 are disabled. The hint says native levels are editable, imported definitions are read-only, and moving a level does not move imported geometry. |

The first GUI run also found the frontend admission gap: a derived row's `VIEWSOURCE <id>` was
refused locally before IPC. After adding the grammar entry, the same AT-SPI press applied the view.
The same run initially showed section/elevation rows as openable; they were restricted to plain
informational rows once the 2D path was checked, because `Camera2d` is world-XY only and the 3D
path has no orthographic projection.

## Level editing (`LEVELEDIT`)

`LEVEL <elevation> [name]` adds a level. `LEVELEDIT <name> ELEVATION <value>` / `NAME <new-name>` /
`DELETE` moves, renames or deletes the datum LINE, label TEXT and BIM `Level Data` psets in one
revision/undo step. Names match case-insensitively; the label is resolved by its exact
`"<name> @ <elevation>"` text.

The BIM tray now has a **标高** manager panel. It reads `cad_status.levels` (the host's native
`level` BIM elements **and** imported `BimDefinition::Level` rows) and sends the ordinary commands: **新增** → `LEVEL <elevation> [name]`, row
**应用** → `LEVELEDIT <name> ELEVATION <value>`, **改名** → `LEVELEDIT <name> NAME <new-name>`,
**删除** → `LEVELEDIT <name> DELETE`. The GUI run drove Add and Delete through the panel; the
elevation/name inputs are covered by the pure frontend model tests (this WebView session does not
expose `EditableText`, so typed input was not scripted).

**Imported levels are listed read-only.** An RVT/IFC level is a
`BimDefinition::Level { name, elevation, source }` row referenced by BIM elements, not a native
datum LINE/TEXT. The panel shows it with `source`/`editable=false` and disables the inputs and
actions. `LEVELEDIT` resolves native `level` elements only; editing an imported definition would be
metadata-only and could not move the imported preview geometry (there is no per-level transform).

**Remaining limits:**
- Hosted elements do not follow: native elements carry no level reference (`BimElement.level=None`),
  so moving a level does not move walls/floors/doors.
- Imported RVT/IFC level definitions are listed read-only; they are not `LEVELEDIT` targets.
- A hand-edited label text, an unknown/ambiguous name, a duplicate name, or a non-finite elevation
  is a named refusal and writes nothing.

## Not verified

- Pixel/performance acceptance; the GUI run is a debug build on a real GPU and only proves layout
  and command wiring. A release/package rebuild was not run this round.
- Windows/macOS/Android/Web runtime.
- The derived camera is not a Revit-authored camera: view range clipping, crop clipping, V/G
  overrides, annotation, sheet content, phases and templates are not applied. The orthographic
  scale is fitted to an 800-logical-pixel reference (or the source drawing scale at 96 DPI when
  no bounds exist).
- Sections/elevations/drafting source views, and rotated/mirrored plans, stay informational:
  the 2D path is world-XY and there is no orthographic 3D render path.
- The level manager's Add/Delete path is GUI-verified; its elevation/name input fields were not
  scripted (the WebView session exposes no `EditableText`). Moving a level does not move hosted
  elements; imported RVT/IFC level definitions are listed read-only and are not editable.
- Full workspace test suite: **NOT RUN** (only the changed crates and the frontend suite).
