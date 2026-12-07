# Validation — native level association and component propagation (2026-12-07)

Status label: **contract evidence only for the new move path.** The level manager
panel was GUI-verified separately (`docs/validation-bim-source-view-restore-2026-12-07.md`),
but this propagation slice has **no GUI run**. Windows/macOS/Android/Web are
**NOT VERIFIED**; the full workspace suite is **NOT RUN**.

## What changed

- Native architecture elements created at a level elevation carry a `Level` pset
  (`Id` = level entity id, `Name`, `BaseOffset` relative). Doors/windows copy it
  from the host wall.
- `LEVELEDIT ELEVATION` translates every associated native entity by the same
  delta in one revision/undo step: the level datum, wall/slab/column/framing
  bodies, room boundary/label, and hosted door/window leaves (including older
  openings linked by `Opening Data.Host`).
- Absolute psets move with the geometry: wall `Dimensions.BaseOffset`,
  beam/brace `Identity Data.StartZ/EndZ`. The relative `Level.BaseOffset` and
  `Sill` stay unchanged.
- `LEVELEDIT NAME` updates the associated `Level.Name`; `DELETE` refuses a level
  with associated components (`leveledit.in_use`).
- Bodies move through the exact `BrepPlacement` and the stored display cache;
  the stale `kernel_record` sidecar is dropped. An unsupported geometry variant
  refuses the whole edit before anything is staged.

## Contract evidence (run this round)

| Command | Result |
|---|---|
| `cargo test -p cad-app --lib leveledit_moves_associated_wall_and_hosted_door_in_one_undo --locked` | **1 passed** (level at 0; typed wall and hosted door carry `Level.Id`; elevation 3.5 moves both bodies and the wall `BaseOffset`; one undo restores bodies/psets; rename updates `Level.Name`; delete refuses `leveledit.in_use`) |
| `cargo test -p cad-app --lib drawing::architecture --locked` | **13 passed** (the new propagation test plus the existing architecture contracts) |
| `cargo test -p cad-ui-core --lib --locked` | **1059 passed, 1 ignored** |
| `(cd apps/desktop-ui && npm test)` | **2299 passed** |
| `cargo check --workspace --all-targets --locked` | passed |
| `cargo fmt --all -- --check` | passed |
| `cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-connector-rvt -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings` | passed |

The real RVT sample remains at **75/157 canonical plan source views**; this slice
does not change source-view decoding.

## Not verified

- **GUI for the propagation path: NOT RUN.** The existing GUI evidence covers the
  level manager panel (add/delete) and source views, not drawing a wall at a
  level and watching it follow an elevation change.
- Imported `BimDefinition::Level` rows remain read-only; imported preview
  geometry has no per-level transform.
- An element created before the `Level` pset existed does not follow; generic
  `MOVE` does not refresh `Level.BaseOffset`. There is no reassignment command
  yet.
- A hand-edited room label is not found by the generated-text lookup.
- Windows/macOS/Android/Web runtime are **NOT VERIFIED**.
- Full workspace test suite: **NOT RUN**.
