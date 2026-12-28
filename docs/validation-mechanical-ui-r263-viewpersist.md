# Round 263 `viewpersist` lane validation

NOT RUN: this lane did not run `cargo test` / `cargo check` / `cargo build`,
`npm test` / `npm run build` / `tsc`, or any screenshot/browser command. All
verification below is for the main controller to execute.

Branch: `solidworks/r263-viewpersist` (worktree
`/home/zenglanmu/sources/rust/yacr-worktrees/r263-viewpersist`, based on
`cb8c6b213`).

## 1. Scope

`DRAWVIEW ... ROTATE <deg>` records were in-memory in
`Application::drawing_view_rotations` (r261) and therefore lost on reopen:
selecting a previously rotated view and running `DRAWMODELITEMS` fell back to
the unrotated projection. This lane persists the records in a new `.ymodel`
table `tables/drawing-view-rotations.json` (minor 99), restores them on archive
install, and clears them on document close/new. No undo state is persisted, no
new command id / i18n key / frontend change is introduced, and `DRAWMODELITEMS`
keeps its output formula.

## 2. Table format and validation

- Entry: `tables/drawing-view-rotations.json` (`TableKind::DrawingViewRotations`).
- Row: `{ layout: <LayoutId>, layer: <LayerId>, degrees: f64, center: [x, y] }`.
- Written only when the current document has at least one rotation record, in
  `BTreeMap` `(layout, layer)` order; rows belonging to another document id are
  filtered out.
- Writer refuses non-finite `degrees`/`center` values with
  `drawing.view_rotation_row: ... is not finite` (no invalid JSON number is
  emitted).
- Install decoder refuses non-object rows, missing or unknown keys, non-u64
  layout/layer, non-numeric/non-finite degrees/center, wrong-length center and
  duplicate `(layout, layer)` rows as `CadError::Unsupported` with prefix
  `drawing.view_rotation_row:` (archive-style refusal, no silent drop).
- `has_drawing_view_rotations()` is true only for a non-empty table; an absent or
  empty table never raises the tier.
- `.ymodel` `FORMAT_MINOR` 98 -> 99. `FORMAT_MINOR_DRAWING_VIEW_ROTATIONS = 99`;
  `document_minor` returns 99 only when `has_drawing_view_rotations()`.
  Documents without the table keep their old minor and bytes semantics (the
  table is not written at all).
- Read gate: an archive with minor < 99 carrying the rotation table is refused
  with `ymodel.unsupported_minor` (`drawing_view_rotations_gate.rs`); a minor-98
  archive without the table still opens. The shell-opening tier remains 98.
- Application wiring: SAVE (`snapshot_tables`) writes the table from
  `Application::drawing_view_rotations` filtered by `document.id`; OPEN
  (`HostController::install_snapshot`) validates and restores rows into the map
  for `self.document_id` after `reset_for_new_content`; existing reset/close/new
  paths clear the map; old archives without the table leave the map empty.

## 3. Pin tests updated (old -> new)

The 12 existing `FORMAT_MINOR` pins were updated exactly; assertions were not
loosened. Feature-specific minor pins (for example shell opening 98) were left
unchanged.

| File | Old | New |
|---|---:|---:|
| `crates/cad-store-zip/tests/pierce_ellipse_minor.rs` | `FORMAT_MINOR == 98` | `== 99` |
| `crates/cad-store-zip/tests/pierce_arc_minor.rs` | `FORMAT_MINOR == 98` (actual `FORMAT_MINOR`) | `== 99` |
| `crates/cad-store-zip/tests/tangent_constraint_minor.rs` | `FORMAT_MINOR == 98` | `== 99` |
| `crates/cad-store-zip/tests/symmetric_lines_minor.rs` | `FORMAT_MINOR == 98` | `== 99` |
| `crates/cad-store-zip/tests/midpoint_arc_minor.rs` | `FORMAT_MINOR == 98` | `== 99` |
| `crates/cad-store-zip/tests/fix_constraint_minor.rs` | `FORMAT_MINOR == 98` | `== 99` |
| `crates/cad-store-zip/tests/pierce_ellipse_arc_minor.rs` | `FORMAT_MINOR == 98` | `== 99` |
| `crates/cad-store-zip/tests/tangent_side_minor.rs` | `FORMAT_MINOR == 98` | `== 99` |
| `crates/cad-store-zip/tests/constraint_more_minor.rs` | `FORMAT_MINOR == 98` | `== 99` |
| `crates/cad-store-zip/tests/tangent_ellipse_minor.rs` | `FORMAT_MINOR == 98` | `== 99` |
| `crates/cad-store-zip/tests/pierce_constraint_minor.rs` | `FORMAT_MINOR == 98` | `== 99` |
| `crates/cad-store-zip/tests/symmetric_radials_minor.rs` | `FORMAT_MINOR == 98` | `== 99` |
| `crates/cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs` | `FORMAT_MINOR` pin `98`; message ended "shell `opening` face to 98" | pin `99`; message appends "persisted DRAWVIEW rotation records to 99" |
| `crates/cad-store-zip/src/minor.rs` `the_top_tier_is_the_format_minor` | top tier asserted `SHELL_OPENING == FORMAT_MINOR` (98) | top tier asserted `DRAWING_VIEW_ROTATIONS == FORMAT_MINOR` (99), plus `SHELL_OPENING == DRAWING_VIEW_ROTATIONS - 1` (98) |

`FORMAT_MINOR` constant: `crates/cad-domain/src/ymodel/mod.rs` 98 -> 99.

## 4. New tests

### `crates/cad-store-zip/tests/drawing_view_rotations_minor.rs` (6 tests)

1. `a_document_with_view_rotations_is_minor_ninety_nine` — three rows write
   minor 99 and round-trip unchanged.
2. `an_ordinary_document_keeps_the_lower_tier` — empty snapshot writes minor 4
   and no rotation table.
3. `an_empty_rotation_table_does_not_raise_the_tier` — present empty table is
   not a tier.
4. `a_minor_ninety_eight_archive_with_view_rotations_is_refused` — marker
   `unsupported_minor`, message names `drawing-view-rotations.json`, 99 and
   `DRAWVIEW`.
5. `a_minor_ninety_eight_archive_without_view_rotations_still_opens`.
6. `an_older_drawing_fixture_without_the_table_still_opens` — existing
   `docs/evidence/mechanical-ui-r96-2026-12-26/drawing-mechanical.ymodel`
   still decodes and has no rotation table.

Also updated `crates/cad-store-zip/src/read.rs` table-mirror test list and
`TABLE_ENTRIES` (47 -> 48 entries) for the new kind.

### `crates/cad-app/src/tests/drawing/model_items_rotated_persist.rs` (6 tests)

1. `rotated_view_record_survives_snapshot_and_reinstall` — host with a model
   line runs `MAKEDRAWING` + `DRAWVIEW FRONT ROTATE 90`; record `(90, (5,0))`
   is saved as one row and restored on install; `DRAWMODELITEMS` on the
   reopened host equals pre-save rotated output and differs from unrotated
   output; true length text `10.00` preserved.
2. `without_rotation_records_no_table_is_written` — unrotated view and
   other-document-only map entries produce no table.
3. `rotation_rows_are_sorted_and_filtered_to_the_current_document` — row order
   `(layout 1 layer 7, layout 2 layer 1, layout 2 layer 9)`; other doc excluded.
4. `malformed_rotation_rows_are_refused_on_install` — missing center/layout,
   non-numeric degrees, wrong center length/type, unknown key and duplicate
   `(layout, layer)` refused with `drawing.view_rotation_row` and map unchanged.
5. `non_finite_rotation_records_are_refused_on_save` — NaN degrees, inf center,
   NaN center refused with `drawing.view_rotation_row` and "not finite".
6. `close_and_new_clear_persisted_view_rotations` — install loads one record;
   `close_document()` and `new_blank_document()` clear the map.

## 5. Files and line counts (pre-rustfmt)

New:
- `crates/cad-app/src/app_drawing_view_rotations.rs` (121)
- `crates/cad-app/src/tests/drawing/model_items_rotated_persist.rs` (416)
- `crates/cad-db/src/snapshot/drawing_view_rotations_tier.rs` (19)
- `crates/cad-store-zip/src/read/drawing_view_rotations_gate.rs` (31)
- `crates/cad-store-zip/tests/drawing_view_rotations_minor.rs` (199)
- `docs/validation-mechanical-ui-r263-viewpersist.md`

Modified Rust:
- `crates/cad-domain/src/ymodel/mod.rs` (590)
- `crates/cad-db/src/scope/table_kind.rs` (321)
- `crates/cad-db/src/snapshot/mod.rs` (81)
- `crates/cad-db/src/snapshot/shard_snapshot.rs` (288)
- `crates/cad-store-zip/src/minor.rs` (419)
- `crates/cad-store-zip/src/minor/format_minor_plain.rs` (930)
- `crates/cad-store-zip/src/read.rs` (274)
- `crates/cad-store-zip/src/read/max_entry_bytes.rs` (998; only +1 table
  entry and a 4-line gate call — main controller should confirm `cargo fmt`
  keeps it <= 1000)
- `crates/cad-app/src/lib.rs` (615)
- `crates/cad-app/src/application.rs` (263)
- `crates/cad-app/src/lib/lib_document.rs` (357)
- `crates/cad-app/src/app_drawing_items_model.rs` (828)
- `crates/cad-app/src/host/snapshot/install_snapshot.rs` (461)
- `crates/cad-app/src/host/snapshot/max_export_records.rs` (457)
- `crates/cad-app/src/tests/drawing/mod.rs` (722)
- 13 cad-store-zip test files (pin updates as listed above)

Modified docs:
- `AGENTS.md` (rotation records now persisted, table minor 99)
- `docs/ymodel/reference.md`, `docs/ymodel/zh-CN/reference.md`
- `docs/ymodel/versioning.md`, `docs/ymodel/zh-CN/versioning.md`
- `docs/ymodel/README.md`, `docs/ymodel/zh-CN/README.md`
- `docs/ymodel/data-model.md`, `docs/ymodel/zh-CN/data-model.md`

No changes to `docs/compatibility.md` / `docs/mechanical-command-target.md`
(main controller owns those), no frontend/i18n/command-ID changes; i18n key
count stays 11105.

## 6. Main-controller verification commands (NOT RUN here)

```bash
cargo test -p cad-domain --locked
cargo test -p cad-db --locked
cargo test -p cad-store-zip --test drawing_view_rotations_minor --locked
cargo test -p cad-store-zip --locked
cargo test -p cad-app --lib model_items --locked
cargo test -p cad-app --locked
cargo check -p cad-domain -p cad-db -p cad-store-zip -p cad-app --all-targets --locked
cargo check --workspace --all-targets --locked
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-architecture.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py
python3 scripts/check-i18n.py
```

## 7. Risks / notes

- `max_entry_bytes.rs` is 998 lines before rustfmt; any formatting expansion
  would trip `check-file-size.py`. The new gate lives in its own module
  (`read/drawing_view_rotations_gate.rs`) for that reason.
- `rows_from_json` validation lives in `cad-app` (like BOM/drawing tables), so
  the store treats rows as opaque; a malformed row fails at archive install as
  `CadError::Unsupported` / `drawing.view_rotation_row`.
- Only non-empty tables raise minor 99; an explicitly present empty table is
  not considered a record set and keeps the document's lower minor.
- Rows are not filtered by live layout/layer existence on install (unlike BOM
  sheet checks); stale rows pointing at deleted layers remain inert map entries
  and cannot be selected by `DRAWMODELITEMS`.
- The r261 in-memory semantics for unselected/fallback and `ROTATE 0` are
  unchanged; only archives carrying the new table replay rotations.
- `docs/ymodel` `FORMAT_MINOR` reference values were stale (65) before this
  lane and were set to 99; versioning table rows 66-98 were already absent and
  were not backfilled.

## 主控验证修正（2026-12-29）

- `cargo fmt --all` 格式化 `app_drawing_view_rotations.rs`/`balloon_square_circle.rs`/`model_items_rotated_persist.rs`/`minor.rs`/`read.rs`/`drawing_view_rotations_minor.rs`；`cargo fmt --all -- --check` 通过。
- 主控验证：`cad-store-zip --test drawing_view_rotations_minor` 6 passed、`cad-store-zip` 全测试通过（test result ok）、`cad-domain --lib` 403、`cad-db --lib` 608、`cad-app --lib model_items` 55、`cad-app --lib` 5508 / 3 ignored、`cad-ui-core --lib` 1620 / 1 ignored、10-crate clippy、fmt、门禁（i18n 11106、file-size 7511、architecture 42）通过。
