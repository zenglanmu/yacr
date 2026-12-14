# Validation — mechanical real commands, tranche 5 (2026-12-14)

Scope: `SLOT`, the `MIRROR3D`/`ROTATE3D` refusal-to-real graduation,
`FEATUREDELETE`, `FEATUREREORDER`, `WELDCUTLIST`, `SHEETLIST`, `MATLIST`.
Counting rules and cumulative totals are in `docs/mechanical-command-target.md`.

## Delivered behaviour

- `SLOT <x1> <y1> <x2> <y2> <width>` — two parallel LINEs plus two semicircular
  ARCs in model space, active layer, one transaction / one undo step. Refuses
  non-finite points, non-positive width and coincident endpoints before writing.
- `MIRROR3D X|Y|Z` — reflect the current selection across a world coordinate
  plane and keep the source (MIRROR semantics), reusing the existing mirror
  write path (INSERT/body/arc/ellipse/dimension/text). One transaction / one
  undo.
- `ROTATE3D X|Y|Z <deg>` — rotate the current selection in place about a world
  axis through the origin (payload may carry an API base point), one
  transaction / one undo.
- `FEATUREDELETE <order>` — delete the base extrude (body plus every applied row
  for that target) or remove a downstream cut/shell row and replay the remaining
  chain, replacing the body in one transaction / one undo. Row edits are session
  metadata: undo restores geometry, not the rows (same rule as
  `FEATURESUPPRESS`/`ROLLBACK`).
- `FEATUREREORDER <order> <new_order>` — swap two non-base rows on the same
  target and replay the chain; equal orders are an unchanged no-op. Undo restores
  the rebuilt body geometry, not the swapped order values.
- `WELDCUTLIST <x> <y>` — static paper table derived from
  `session.weldment_members` (label + line length grouped with quantity).
- `SHEETLIST <x> <y>` — static paper table of `drawing.layouts()` (index, name,
  entity count).
- `MATLIST <x> <y>` — static paper table of `drawing.materials()` (name, colour,
  transparency).
  The three table commands write grid LINEs + TEXT on paper, layer 0, in
  distinct draw-order bands below the BOM band (`900..=999`), one transaction /
  one undo each, and replace their own previous table on the active sheet.
- `BOMEXPORT <path.csv>` — write the active sheet's BOM rows (and the document's
  extra/derived columns for an ordinary table) to a CSV file through the host
  user-named-file channel; RFC 4180 quoting, no drawing mutation, and a stable
  `unsupported-runtime: bom-export` on a carrier without a filesystem.

Every new command is reachable from the mechanical ribbon/tray or an admitted
typed command line; the panels show the host refusal verbatim and never turn a
pending row into a button.

## Evidence

| Command | Result |
|---|---|
| `cargo test -p cad-app slot --locked` | 0 — 11 passed (2 new `slot::` tests) |
| `cargo test -p cad-app mirror3d --locked` | 0 — 3 passed |
| `cargo test -p cad-app rotate3d --locked` | 0 — 3 passed |
| `cargo test -p cad-app feature_delete --locked` | 0 — 3 passed |
| `cargo test -p cad-app feature_reorder --locked` | 0 — 3 passed |
| `cargo test -p cad-app weldcutlist --locked` | 0 — 5 passed (`WELDCUTLIST`/`SHEETLIST`/`MATLIST`) |
| `cargo test -p cad-ui-core bom_export --locked` | 0 — 4 passed (host write, refusals, runtime marker) |
| `cargo test -p cad-app drawing --locked` | 0 — drawing test suite passed |
| `cargo test -p cad-app extrude_profile --locked` | 0 — 40 passed |
| `cargo test -p cad-ui-core commands --locked` | 0 — 470 passed |
| `cargo test -p cad-domain --lib --locked` | 0 — 315 passed |
| `cargo clippy -p cad-app -p cad-domain -p cad-ui-core --all-targets --locked -- -D warnings` | 0 |
| `cargo fmt --all -- --check` | 0 |
| `cd apps/desktop-ui && npm test` | 0 — 2509 passed |
| `cd apps/desktop-ui && npx tsc --noEmit` | 0 |
| `python3 scripts/check-file-size.py` | 0 — `ids.rs`/`command_payload.rs` kept at 1000 lines |
| `python3 scripts/check-file-naming.py` | 0 |
| `python3 scripts/check-architecture.py` | 0 — 41 packages, boundaries intact |
| `python3 scripts/check-i18n.py` | 0 — 4544 keys |
| `python3 scripts/check-command-docs.py` | 0 — 0 mismatches |
| `git diff --check` | 0 |

## Files (main)

- `crates/cad-app/src/app_drawing/drawing_create/create_slot.rs`
- `crates/cad-app/src/app_drawing/drawing_transform.rs` (`mirror3d_selection`,
  `rotate3d_selection`)
- `crates/cad-app/src/app_feature_delete.rs`, `app_feature_reorder.rs`
- `crates/cad-app/src/app_drawing_paper_tables.rs`
- `crates/cad-app/src/command_payload/payload_extra/{draw3,feature_order,paper_table}.rs`
- `crates/cad-app/src/tests/drawing/{slot,mirror3d,rotate3d,weldcutlist}.rs`
- `crates/cad-app/src/tests/drawing/extrude_profile/{feature_delete,feature_reorder}.rs`
- `crates/cad-ui-core/src/session/{draw3_grammar,draw3_arguments}.rs`
- `crates/cad-ui-core/src/session/drawing_arguments/{feature_history_argument,paper_table_argument}.rs`
- `crates/cad-ui-core/src/session/bom_export.rs`
- `apps/desktop-ui/src/domains/mechanical/{slot,transform3d,feature-ops}.ts`
- `apps/desktop-ui/src/domains/mechanical/{SketchSlotPanel,Transform3DPanel,FeatureOpsPanel}.tsx`
- `apps/desktop-ui/src/domains/drawing/{tables.ts,DrawingTablesPanel.tsx}`
- i18n: `crates/cad-ui-core/i18n/{en,zh-CN}.json` (new `draw.kind.*`,
  `slot.*`, `transform3d.*`, `feature.ops.*`, `drawing.tables.*` keys).

## NOT RUN / boundaries

- Full `cargo test --workspace --locked` and the other workspace-wide gates.
- Real GUI interaction, screenshots/goldens, GPU/pixel/performance.
- Windows/macOS/Android/Web runtime; evidence is Linux unit/contract only.
- `MIRROR3D`/`ROTATE3D` are typed world-plane/world-axis transforms; there is no
  three-point plane or interactive axis/base pick.
