# Validation — BIM structural framing + component schedule (2026-12-06)

Status label: **Linux native Wayland has a real run; Windows / macOS / Android / Web are NOT VERIFIED.**
The GUI evidence below is **one bounded GNOME/Mutter session**, not a GPU/pixel/performance acceptance.

## Environment

- Host: Linux, GNOME/Mutter Wayland (`WAYLAND_DISPLAY=wayland-0`,
  `XDG_RUNTIME_DIR=/run/user/1000`), scale=1; the session was unlocked with
  `loginctl unlock-sessions` before capture (Mutter refuses ScreenCast while the
  lock screen is active).
- Binary: `target/release/yacr`
  (`cargo build --release --locked -p app-linux --bin yacr --features tauri/custom-protocol`).
- UI: `apps/desktop-ui` `npm run build` output embedded through the Tauri custom protocol.
- Screenshots: `scripts/screencast-capture.py` (same-UID Mutter ScreenCast); six key frames are
  committed under `docs/evidence/bim-framing-2026-12-06/`.
- GPU: the host log reports `vulkan adapter=Quadro P620 device_type=discrete_gpu`, so this is a
  real GPU render, not software.
- Input: **AT-SPI accessibility actions** (`doAction` on the real buttons/page tabs/row select
  buttons). In this session `ydotool` pointer motion reached the WebView, but button and key
  events did not (the session also auto-locked mid-run until the lock settings were turned off).
  The frames are real rendered results of real UI actions; they are not synthetic DOM events and
  not a fake marker.
- Fixtures: `fixtures/ifc/synthetic-wall-semantics.ifc` (two walls with BIM semantics) and a local
  `/tmp/yacr-framing/one-line.dxf` with one `LINE` (0,0)–(40,0). Nothing from the local DXF is
  committed.

## Contract / unit evidence (run before the GUI)

| Command | Result |
|---|---|
| `cargo test -p cad-app --lib drawing::framing --locked -- --test-threads=1` | **7 passed** (beam, angled brace, column, bare-line defaults, no-modeler refusal, invalid input/selection refusals, and the snapshot/`bim`-block persistence contract) |
| `cargo test -p cad-app --lib drawing::architecture --locked -- --test-threads=1` | **9 passed** (the existing architecture suite still green) |
| `cargo test -p cad-ui-core framing_typed_arguments_parse --locked -- --test-threads=1` | **1 passed** (typed argument parses and reaches the host gate) |
| `cargo test -p cad-ui-core command_normalization_covers_every_variant --locked -- --test-threads=1` | **14 passed**, command count 319 |
| `(cd apps/desktop-ui && npm test)` | **2272 passed** (`tsc --noEmit` + Node tests) |
| `cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings` | passed |
| `python3 scripts/check-architecture.py` / `check-file-size.py` / `check-i18n.py` / `check-command-docs.py` | all passed |

## GUI walkthrough

### A. BIM schedule on imported IFC

1. Launch `target/release/yacr --open fixtures/ifc/synthetic-wall-semantics.ifc`.
   The document opens in the **BIM** domain with a Revit-style ribbon, the left Properties /
   Project Browser dock and the schedule tray.
2. The schedule panel (`明细表`) was already open in the dock; the project browser's
   `打开构件明细表` leaf focused it.
3. The schedule shows `2 个构件`, category `IfcWall` count 2, rows `Wall A` (Level 0) and
   `Wall B` (Level 1).
4. Pressing the first row's `选择` selected the wall: the 3D view highlights it and Properties
   reports `1 个图元`, `IfcTessellatedMesh`.

### B. BEAM on a selected LINE

1. Launch `target/release/yacr --open /tmp/yacr-framing/one-line.dxf`.
2. Press `选择全部` (the selected LINE is the only entity), switch the application domain to
   `建筑信息模型`, open the `结构` tab.
3. Press `梁`: the beam body appears as a thick solid along the selected LINE; the line remains
   selected.
4. The live schedule reports `1 个构件`, category `beam`, name `Beam 1`, pager
   `第 1-1 个，共 1 个`.

### Observed frames

| Step | Evidence frame | Fact |
|---|---|---|
| IFC opened in BIM domain | `docs/evidence/bim-framing-2026-12-06/01-ifc-bim-open.png` | Real GPU; two shaded walls; BIM ribbon/dock |
| Live component schedule | `.../02-schedule-walls.png` | 2 `IfcWall` components, Level 0/1 rows, select controls |
| Structure ribbon live rows | `.../03-structure-ribbon.png` | `梁`/`支撑`/`柱` live; truss explicitly pending |
| Schedule row selects a wall | `.../04-schedule-select-wall.png` | Wall A highlighted; Properties `IfcTessellatedMesh` |
| BEAM created from selected LINE | `.../05-beam-created.png` | Thick solid over the line, line still selected |
| Schedule reflects BEAM | `.../06-schedule-beam.png` | 1 component, category `beam`, `Beam 1` |

### Persistence

- The commands commit through the same `apply_entity_changes_with_bim` path as `WALL`: the entity
  row and its `bim` block are one revision/undo step. The new contract
  `beam_identity_is_in_the_document_snapshot_the_ymodel_writer_encodes` reads the
  `DocumentSnapshot` the `.ymodel` writer encodes and asserts the element payload carries
  `bim.category = "beam"`, `bim.name`, and `evidence = "declared"`.
- `cad-store-zip`'s existing `bim_minor` contract round-trips a real archive's element `bim` block
  (`write → read`, minor 7). The new commands add **no** new table or field, so they need no new
  format minor; a BIM-bearing document is still written at the existing BIM tier (7, or higher
  only for other features).
- **Not run this round**: a GUI `SAVE` → reopen of a BEAM/BRACE/COLUMN document. The UI evidence
  covers creation + schedule; persistence is snapshot/archive-contract evidence, not a saved-file
  GUI round trip.

### What was not clicked in the GUI

- `BRACE` and `COLUMN` were not exercised through the real UI in this session; their exact-solid
  geometry, BIM identity, no-modeler refusal and invalid-input refusals are covered by the seven
  `cad-app::drawing::framing` contracts above.
- The typed command forms (`BEAM …`, `COLUMN …`) are wired and unit-tested in
  `cad-ui-core`/the React grammar; the GUI run used the ribbon's bare forms because this session's
  OS keyboard injection was unavailable.

## Not verified in this round

- Windows/macOS/Android/Web runtime, real-GPU pixels, performance and golden images: **NOT RUN / NOT VERIFIED**.
- `BEAM`/`BRACE`/`COLUMN` with curved sections, joins, connections, tapered members, rebar or
  node design: not modelled (named limits, not defects hidden behind success).
- The schedule is not a Revit parameterised schedule: no field picker, sort, formula, total or
  saved definition; counts come from the unfiltered summary and rows from the current page.
- Full workspace test suite and full gate matrix: **NOT RUN** (only the changed crates and the
  frontend suite were run).
