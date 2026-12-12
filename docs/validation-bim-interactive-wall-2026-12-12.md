# Validation — BIM interactive wall placement (2026-12-12)

Status label: **Linux Wayland real-GPU GUI interaction (tool start) + contract evidence.**
Windows / macOS / Android / Web are **NOT VERIFIED**. The GUI check is one local run, not a
pixel or performance acceptance.

## What changed

- The bare `WALL` selector with **no selected LINE** now starts a two-point interactive capture
  instead of refusing with `wall.selection`.
- The capture reuses the LINE two-point state machine (a wall baseline is a LINE) but records
  `CommandId::Wall` and is fixed at exactly two points. On confirm, the session projects
  `DrawIntent::Line` to `DrawIntent::Wall`, and the host maps it to the ordinary `WALL`
  command with the declared default thickness (`0.2`) and height (`3.0`).
- With one selected LINE, bare `WALL` still creates the wall immediately; the typed
  `WALL <x1> <y1> <x2> <y2> <thickness> <height> [name]` form is unchanged.
- A carrier without an exact-solid modeler refuses **before** the capture starts with
  `unsupported-runtime: solid-modeler`.
- A bare `MULTIPLE` repeats the wall capture as a wall (not a LINE). An explicit
  `MULTIPLE WALL` named target remains refused by `multiple.not_repeatable`; that admission
  does not yet treat `Wall` as a named repeatable target.

## Contract evidence (commands run this round)

| Command | Result |
|---|---|
| `cargo test -p cad-app --lib bare_wall_without_a_selection_starts_the_two_point_capture --locked` | **1 passed** (bare WALL starts a capture recorded as `Wall`, two points, confirm writes one wall body with its BIM identity) |
| `cargo test -p cad-app --lib multiple_wall_reopens_the_wall_capture_not_the_line_capture --locked` | **1 passed** (bare `MULTIPLE` + `WALL` reopens a wall capture) |
| `cargo test -p cad-app --lib drawing::architecture --locked` | **15 passed** (existing typed WALL / DOOR / FLOOR / ROOF / LEVEL / ROOM paths unchanged) |
| `cargo test -p cad-app --lib multiple --locked` | **35 passed** |
| `cargo check -p cad-app --all-targets --locked` | passed |
| `cargo build --locked -p app-linux --bin yacr --features tauri/custom-protocol` | passed |

## GUI check (Linux Wayland, real GPU)

Run: `target/debug/yacr --open fixtures/unpublic/rmeadvancedsampleproject.rvt` (and the final
binary re-checked with `fixtures/ifc/synthetic-wall-semantics.ifc`) on the live GNOME Wayland
session (Vulkan Quadro P620). The UI was driven through **AT-SPI actions** (press the BIM
ribbon `墙` button), not synthetic DOM events.

| Fact | Evidence |
|---|---|
| The RVT project browser still lists **源视图 · 可打开** plan rows; pressing `Architectural Plan` opens a true `2D` top view (`选择 2D 模型`, ViewCube `TOP`). | `docs/evidence/bim-source-view-restore-2026-12-07/03-after-sign-fix-top.png` (prior round) and a fresh run this round. |
| The BIM View tab `平面` preset also enters `2D` (`选择 2D 模型`, ViewCube `TOP`). | Fresh run this round; screenshot in the session log, not promoted to a product claim. |
| Pressing `墙` with nothing selected no longer produces `wall.selection`; the command bar opens and the two-point capture starts. | AT-SPI press + accessible-tree diff: the error notification is absent; a `命令` entry appears. |

## Not verified / boundaries

- The two-point commit was exercised through the host contract test; the GUI run did not click
  the native canvas (the AT-SPI session has no pointer action on the native CAD surface), so the
  GUI check proves the tool starts, not the final click rendering.
- Doors/windows still require selecting their host wall first. Family loading, type parameters
  and Revit-style "place component" remain NOT IMPLEMENTED.
- Pixel/performance acceptance and every non-Linux carrier: **NOT VERIFIED**.
