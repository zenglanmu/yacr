# Round 60 — bounded model-document source views (`VIEWBASE` / `VIEWPROJ` / `VIEWUPDATE`)

Lane `viewbase`, branch `r60/viewbase` (based on `2ac9a40e1`). Date 2027-01-01.

## Delivered capability (bounded)

| command | syntax | behaviour |
|---|---|---|
| `VIEWBASE` | `VIEWBASE <FRONT\|BACK\|LEFT\|RIGHT\|TOP\|BOTTOM\|ISO\|DIMETRIC\|TRIMETRIC> [SCALE <factor>] [HIDDEN]` | Creates one **recorded** base view on the active paper sheet from the selected top-model exact sources. Writes `VIEW_BASE_<n>` (plus `VIEW_BASE_HIDDEN_<n>` + deterministic `DASHED` row when `HIDDEN`), derived LINE/CIRCLE/ARC/ELLIPSE/SPLINE/POINT rows, a paper viewport fitted to the derived rows at `SCALE`, and a paper label `VIEWBASE <dir>`. One transaction / one undo step. Records source entity ids, direction, scale, hidden flag, view layer, hidden layer, parent layer in `tables/drawing-view-records.json` (`.ymodel` minor **127**). |
| `VIEWPROJ` | `VIEWPROJ <DIRECTION> [SCALE <factor>] [HIDDEN]` | Creates `VIEW_PROJ_<n>` (+ `VIEW_PROJ_HIDDEN_<n>`) **re-derived from the parent view's recorded source entities** in the new direction (never copied from the 2D rows), a viewport and label `VIEWPROJ <dir>`, and records the parent layer. Parent = selected entities on one recorded view layer of the sheet, or the sheet's only recorded view when nothing is selected. One transaction / one undo step. |
| `VIEWUPDATE` | `VIEWUPDATE` (payload-free) | Rebuilds every recorded view of the document from its recorded sources' **current** exact geometry / HLR: replaces the derived rows on each copy layer, keeps layers, viewports, labels, layout and the recorded view-layer ids. One transaction / one undo step. Missing sources, non-exact bodies and missing layers are skipped with named diagnostics; a view with no usable/drawable source is left unchanged (still succeeds). Budget overruns are refused by name with zero writes (never a truncated subset). No records → `viewupdate.no_views` no-op report. |
| `VIEWDETAIL` / `VIEWSECTION` | unchanged | Kept as the existing named refusals (`viewdetail.unsupported` / `viewsection.unsupported`). The existing real `DETAILVIEW` / `SECTIONVIEW` commands remain the detail/section entry points; this lane does not delegate. |

### Direction and geometry paths

* Directions: the five `DRAWVIEW` side views, the plan `TOP` (identity
  projection; `DRAWVIEW` does not offer `TOP` as a projected side) and the three
  axonometric views (`ISO`, `DIMETRIC`, `TRIMETRIC`; same `projection_rotation`
  matrices as `DRAWVIEW`).
* Non-`HIDDEN`: the exact `DRAWVIEW` copy path. A selected `Body3d` must be
  `BodyExact::Exact`; its deduplicated neutral B-rep edges are expanded with
  `app_drawing_view_body::expand_source_with_stats` and projected with
  `app_drawing_view_curves::project_geometry` (equal-length projection, exact
  circle/arc/ellipse handling, depth edge-on collapse skipped). Drawable curves
  (`LINE`/`POLYLINE`/`POINT`/`CIRCLE`/`ARC`/`ELLIPSE`/`SPLINE`) are projected
  directly. Nothing falls back to display meshes.
* `HIDDEN`: the bounded `MAKE2D` hidden-line pass (`app_make2d::geom::collect_filtered`
  + `hlr::classify`) reused through `app_drawing_view_hlr::hidden_lines_filtered`,
  with the source predicate restricted to the selected/recorded source entity
  ids. The occlusion surface is the stored display tessellation (same precision
  boundary as `DRAWVIEW ... HIDDEN`); no exact B-rep HLR is invented. Output
  rows are paper-plane `LINE`s (`z = 0`): visible on the visible layer
  (draw_order 1000+i), hidden on the hidden layer (900+i).

### Layout / placement

* Active space must be a paper layout with at least one viewport (`drawing.no_sheet`
  / `drawing.no_view`, same gates as `DRAWVIEW`).
* The sheet may contain only the initial sheet view plus recorded source-view
  viewports (`layout.viewports.len() == 1 + active records`); a `DRAWVIEW` /
  `SECTIONVIEW` / `DETAILVIEW` / manual layout is refused by `viewbase.layout`
  (not rearranged).
* At most 4 recorded source views per sheet (5 viewports with the initial
  view); a fifth source view is refused by `viewbase.view_limit`.
* Bands: the initial viewport keeps the left band `(min_x, min_y)-(left_max, max_y)`
  and is re-fitted to the top-model bounds (scale 1); recorded views stack in
  the right column, top to bottom, separated by the A4-scaled `8 mm` gutter
  (A4: 1 view = full right band, 2 views = 61 mm bands, 3 views = …, 4 views =
  …). Each existing recorded view is re-fitted into its band keeping its own
  recorded `SCALE`. The new viewport freezes every other layer; each existing
  viewport freezes the new view layer(s).
* View label: paper-space `AcDbText` on layer 0 at the lower-left inside the
  view clip, height 4, draw_order `7100 + view number`; text
  `VIEWBASE <DIR>` / `VIEWPROJ <DIR>`.

### Budgets and named refusals (all zero writes before any publication)

| code | when |
|---|---|
| `viewbase.payload` / `viewproj.payload` / `viewupdate.payload` | wrong payload variant |
| `viewbase.argument` / `viewproj.argument` | unknown direction token (parser already refuses with the same code family) |
| `viewbase.scale` | scale not finite or outside `(0, 1000]` |
| `drawing.no_sheet` | active space is not a paper layout / layout missing |
| `drawing.no_view` | active paper layout has no viewport |
| `viewbase.layout` | sheet viewports ≠ initial view + recorded source views |
| `viewbase.view_limit` | more than 4 recorded source views on the sheet |
| `viewbase.selection` | `VIEWBASE` with no selection |
| `viewbase.foreign_document` / `viewproj.foreign_document` | selected entity belongs to another document |
| `viewbase.not_addressable` | sub-element / block member / non-model-space / drawing-copy-layer source |
| `viewbase.missing` | selected entity disappeared |
| `viewbase.not_exact` | selected `Body3d` is not `BodyExact::Exact` |
| `viewbase.unsupported_source` | source is neither an exact body nor a drawable curve (mesh/insert/text/…) |
| `viewbase.budget` | >64 source entities, or >5000 derived rows (visible+hidden) for one view, at create or at `VIEWUPDATE` |
| `drawing.view_hlr_budget` | MAKE2D HLR input/output budget (edges 2000 / triangles 4000 / pairs 1,000,000 / segments 5000) |
| `drawing.view_empty` | derived geometry empty at create; at `VIEWUPDATE` it becomes the `viewupdate.empty` skip |
| `viewproj.parent` | no/ambiguous parent (0 records and no selection, >1 records and no selection, non-view-layer selection, selection spanning two records) |
| `viewproj.source` | parent source missing / no longer a top-model exact body or drawable curve (hint: run `VIEWUPDATE` on the parent first) |
| `viewupdate.no_views` | (diagnostic, success no-op) no recorded views |
| `viewupdate.layer_missing` | (diagnostic skip) recorded view layer no longer exists (e.g. after undo) |
| `viewupdate.source_missing` | (diagnostic skip per source) source entity no longer exists or is no longer a top-model row |
| `viewupdate.skipped` | (diagnostic) view has no usable source; left unchanged |
| `viewupdate.empty` | (diagnostic) view produced no drawable geometry; left unchanged |
| `viewupdate.updated` / `viewupdate.rebuilt` | (diagnostic success) per rebuilt view and overall |

The HLR path's input/output budget errors and `drawing.view_empty` are returned
by the reused `app_drawing_view_hlr` helpers unchanged.

### Record lifecycle and persistence

* Runtime authority: `Application::drawing_view_records`
  (`BTreeMap<(DocumentId, LayoutId, LayerId), SourceViewRecord>`), keyed by the
  visible copy layer.
* Row shape: `{layout, layer, hidden_layer, direction, scale, hidden, sources,
  parent}`. Strict decoder: unknown/missing keys, non-finite numbers, invalid
  direction/scale, duplicate source ids, `hidden_layer` inconsistent with
  `hidden`, duplicate `(layout, layer)` rows and duplicate layer ids across
  records are refused on open (`viewbase.view_record_row: ...`).
* Save: `SnapshotInput` adds `tables/drawing-view-records.json` (TableKind
  `DrawingViewRecords`) only when at least one **active** record exists for the
  current document. A record whose view layer no longer exists (for example
  after undoing the creating command) is stale session state and is filtered
  out of the save; redo restores the layer and the record becomes active again.
  The record map itself is not patched by undo/redo (same model as the
  `DRAWVIEW` rotation records); `VIEWPROJ`/`VIEWUPDATE` ignore stale records.
* Install: `install_snapshot` decodes the table into the map after
  `reset_for_new_content`; document replacement/close clears the map.
* Minor: new table and tier `.ymodel` minor **127**
  (`FORMAT_MINOR_DRAWING_VIEW_RECORDS`, `cad_domain::ymodel::FORMAT_MINOR`
  126 → 127). A document without active records omits the table and keeps its
  lower minor. A ≤126 archive carrying the table is refused with
  `ymodel.unsupported_minor` naming the table and tier.

### Explicit boundaries / not implemented

* No associative auto-update: a source edit never touches a view until
  `VIEWUPDATE` runs (no dependency invalidation hook, no background job; the
  command is synchronous and bounded by the budgets above).
* HLR uses the stored display mesh, not exact B-rep visibility; no smooth-surface
  silhouette from exact geometry, no section/detail/half/break-out views.
* `VIEWBASE` accepts only selected top-model exact bodies or drawable curves
  (no mesh/block/annotation sources); one view's sources are limited to 64
  entities; `VIEWBASE`/`VIEWPROJ` do not accept a `ROTATE` option.
* A sheet layout that contains other view types is refused rather than mixed.
* `VIEWDETAIL`/`VIEWSECTION`/`VIEWDETAILSTYLE`/`VIEWSECTIONSTYLE` remain named
  refusals; `VIEWDETAIL`/`VIEWSECTION` do not delegate to `DETAILVIEW`/
  `SECTIONVIEW`.
* `VIEWUPDATE` has no selection filter: it rebuilds every recorded view of the
  current document (across layouts).

## Changed files

* `crates/cad-domain/src/ymodel/format_minor.rs` — `FORMAT_MINOR = 127` + doc.
* `crates/cad-db/src/scope/table_kind.rs` — `DrawingViewRecords`.
  `crates/cad-db/src/snapshot/shard_snapshot.rs` — row path.
  `crates/cad-db/src/snapshot/drawing_view_records_tier.rs` —
  `has_drawing_view_records`; `snapshot/mod.rs` registers the tier module.
* `crates/cad-store-zip/src/minor/format_minor_plain.rs` — tier constant/assert/
  `document_minor` branch; `crates/cad-store-zip/src/minor.rs` — doc table, top
  tier test, re-export; `read.rs`, `read/max_entry_bytes_table.rs` (TABLE_ENTRIES
  59 → 60), `read/max_entry_bytes_gate.rs`, new `read/drawing_view_records_gate.rs`.
  New test `crates/cad-store-zip/tests/drawing_view_records_minor.rs`.
  The 27 existing `crates/cad-store-zip/tests/*_minor.rs` files that pin the top
  tier (`assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 126)`) and the
  `archive_two_writes_of_one_snapshot_are_byte_identical` top-tier narrative
  were updated 126 → 127 (28 assertions) because `FORMAT_MINOR` moved with the
  new tier.
* `crates/cad-app/src/app_drawing_viewbase.rs` +
  `app_drawing_viewbase/{geometry,layout,records}.rs` — inputs, record codec,
  HLR/exact derivation, band layout and the three commands.
* `crates/cad-app/src/max_hidden.rs` — reusable HLR helpers made `pub(crate)`
  (`hidden_lines_filtered`, `hidden_lines_with_axes`, `hidden_axes_any`,
  `layer_row`, `hidden_dashed_linetype`, `hidden_layer_attributes`,
  `HiddenLines` fields); `DRAWVIEW` path unchanged.
* `crates/cad-app/src/command_id/ids.rs` — `ViewBase`, `ViewProjection`,
  `ViewUpdate`; `command_id/extended/refusal_names.rs` — the three removed
  (301 → 298 named refusals).
* `crates/cad-app/src/command_payload/command_payload_types.rs` — `ViewBase`,
  `ViewProjection`; `lib_reexports.rs` — `ViewBaseInput`/`ViewProjInput`.
* `crates/cad-app/src/application_edit_dispatch.rs`,
  `app_drawing/drawing_create/drawing_command_set.rs` — routing.
* `crates/cad-app/src/lib.rs`, `lib/lib_document.rs`, `application.rs`,
  `host/documents.rs`, `host/snapshot/max_export_records.rs`,
  `host/snapshot/install_snapshot.rs` — module, field, init/clear, save/install.
* `crates/cad-ui-core/src/session/commands/command_table/base.rs` — three rows;
  `argument_table.rs` — append `VIEWBASE`/`VIEWPROJ`;
  `drawing_arguments/drawtitle_argument_drawdim.rs` — parsers;
  `point_style/argument_command.rs` — dispatch arms.
* Tests: `crates/cad-app/src/tests/drawing/viewbase.rs`,
  `viewbase_helpers.rs`, `viewbase_proj.rs`, `viewbase_update.rs` (registered in
  `tests/drawing/mod.rs`); `crates/cad-app/src/tests/extended_refusal_names.rs`
  (298); `crates/cad-ui-core/src/session/tests/tests_commands/viewbase_arguments.rs`
  (registered in `tests_commands.rs`); `command_vocabulary.rs` (3 selectors);
  `command_normalization.rs` (EXPECTED_COMMAND_COUNT 466 → 469); `xclip.rs`
  (RefusalId 301 → 298).
* Frontend: `apps/desktop-ui/src/commands/set-delete.ts` (predicates),
  `argument-bom-grammar.ts` (2 rows), `test/helpers-host-names-a.ts` (3 host
  names), 20 count files 434 → 436, 3 full-key snapshots (+`VIEWBASE`,
  `VIEWPROJ` after `DETAILVIEW`), new `test/viewbase-argument.test.ts`.
* Docs: `docs/autocad-2026-command-coverage.md` (5 rows in both tables),
  `docs/compatibility.md` (3 rows), this file.

## Count changes

| counter | before | after |
|---|---|---|
| `CommandId` variants (`EXPECTED_COMMAND_COUNT`, `command_normalization.rs`) | 466 | **469** |
| `RefusalId::ALL` / `REFUSAL_TABLE` rows | 301 | **298** |
| `ARGUMENT_SELECTORS` rows | 434 | **436** (appended `VIEWBASE`, `VIEWPROJ`) |
| `ARGUMENT_COMMANDS` keys (frontend + 20 count tests + 3 snapshots) | 434 | **436** |
| `.ymodel` `FORMAT_MINOR` / top tier | 126 | **127** (new table `tables/drawing-view-records.json`) |
| `.ymodel` `TABLE_ENTRIES` (store-zip mirror) | 59 | **60** |
| i18n keys | 11544 | **11544 (unchanged)** — no new catalog rows/keys; `VIEWBASE`/`VIEWPROJ` are shared-base command-line commands |
| frontend command catalog / Help entries | unchanged | no catalog/ribbon rows added (the commands are reachable from the command line; host vocabulary advertises them) |

## Tests added (names; NOT RUN in this lane)

The lane instructions forbid running `cargo test`/`cargo check`/`cargo build`/
`clippy`/`npm`; the host/rust toolchain tests below were **NOT RUN** here and
must be run by the integrating lead. Only `rustfmt --check` (changed files) and
the python static gates were run.

* `crates/cad-app/src/tests/drawing/viewbase.rs`
  * `viewbase_creates_a_base_view_from_a_selected_line`
  * `viewbase_scale_only_changes_the_new_viewport_fit`
  * `viewbase_hidden_writes_the_dashed_hidden_layer`
  * `viewbase_refuses_non_exact_and_unsupported_sources_without_writing`
  * `viewbase_refuses_bad_directions_and_scales_by_name`
  * `viewbase_refuses_model_space_an_empty_sheet_and_a_foreign_layout`
  * `viewbase_refuses_copy_layer_sources_and_over_budget_inputs_without_writing`
* `crates/cad-app/src/tests/drawing/viewbase_proj.rs`
  * `viewproj_rederives_from_the_parent_sources_in_the_new_direction`
  * `viewproj_resolves_the_parent_from_a_selected_view_layer_entity`
  * `viewproj_hidden_reuses_the_parent_sources_and_the_dashed_row`
  * `viewproj_undo_removes_only_the_projected_view`
* `crates/cad-app/src/tests/drawing/viewbase_update.rs`
  * `viewupdate_rebuilds_recorded_views_from_changed_sources_in_one_step`
  * `viewupdate_skips_missing_and_erased_sources_and_leaves_the_view_unchanged`
  * `viewupdate_reports_stale_layers_and_an_empty_record_set_by_name`
  * `viewupdate_refuses_over_budget_rebuilds_without_writing`
  * `view_records_survive_snapshot_reinstall_and_drive_viewupdate`
* `crates/cad-ui-core/src/session/tests/tests_commands/viewbase_arguments.rs`
  * `viewbase_and_viewproj_are_admitted_typed_argument_selectors`
  * `viewbase_and_viewproj_accept_every_direction_scale_and_hidden`
  * `viewbase_and_viewproj_refuse_bad_forms_by_name`
* `crates/cad-store-zip/tests/drawing_view_records_minor.rs`
  * `a_document_with_view_records_is_minor_one_hundred_twenty_seven`
  * `an_ordinary_document_keeps_the_lower_tier`
  * `an_empty_view_record_table_does_not_raise_the_tier`
  * `a_minor_one_hundred_twenty_six_archive_with_view_records_is_refused`
  * `a_minor_one_hundred_twenty_six_archive_without_view_records_still_opens`
  * `an_older_drawing_fixture_without_the_table_still_opens`
* `apps/desktop-ui/test/viewbase-argument.test.ts`
  * `the argument table has the two new source-view rows and no VIEWUPDATE row`
  * `VIEWBASE/VIEWPROJ accept the nine directions, SCALE and HIDDEN in any order`
  * `typed VIEWBASE/VIEWPROJ lines are admitted; malformed or bare-argument lines stop locally`

## Verification actually run (this lane)

* `rustfmt --edition 2021 --config skip_children=true --check` on every changed
  `.rs` file (new `app_drawing_viewbase*`, changed cad-app/cad-db/cad-domain/
  cad-store-zip/cad-ui-core files and the new tests): clean. Note
  `max_hidden.rs` and `drawtitle_argument_drawdim.rs` keep their pre-existing
  leading blank line (only the rustfmt root-file convention differs; no other
  diff in the changed regions).
* `python3 scripts/check-file-size.py`: see the gate log in the commit/handoff
  (all new code files ≤ 1000 lines: `app_drawing_viewbase.rs` 938,
  `geometry.rs` 261, `layout.rs` 260, `records.rs` 234;
  `drawtitle_argument_drawdim.rs` 506; `viewbase*.rs` tests each < 1000).
* `python3 scripts/check-architecture.py`, `python3 scripts/check-file-naming.py`,
  `python3 scripts/check-command-docs.py`, `python3 scripts/check-i18n.py`: see
  the lane's gate run.
* **NOT RUN**: `cargo test -p cad-app viewbase`, `cargo test -p cad-ui-core
  viewbase`, `cargo test -p cad-store-zip --test drawing_view_records_minor`,
  `cargo check`, `cargo clippy`, `cargo fmt --all --check`, `npm test`,
  `npm run build`, and the full workspace gates. The integrating lead must run
  them (and re-run the frontend count/snapshot tests after merging the other
  lanes' counter changes).
* No screenshots/UI evidence: no ribbon/catalog entry was added; this lane has
  no rendering change.

## Merge notes for the lead

* Minor 127 and `FORMAT_MINOR` 126 → 127 are owned by this lane. A parallel lane
  also taking 127 must be reconciled by the lead (same tier value means both
  tables share minor 127 and `document_minor` must check both predicates; the
  read gates remain independent since each keys on its own table).
* Command counts: `CommandId` 466 → 469, `RefusalId` 301 → 298,
  `ARGUMENT_SELECTORS` 434 → 436, `ARGUMENT_COMMANDS` 434 → 436 (3 full-key
  snapshots + 20 count files + `helpers-host-names-a.ts`). Other lanes touching
  these tables must add their deltas on top.
* If another lane adds frontend catalog/ribbon rows for these commands, i18n
  keys `draw.kind.viewbase` / `draw.kind.viewproj` / `draw.kind.viewupdate`
  would have to be added (they do not exist at 11544) together with the Help
  count tests; this lane intentionally adds none.
* The `max_hidden.rs` helpers made `pub(crate)` keep the `DRAWVIEW` behavior
  byte-identical (the existing helper bodies are unchanged).
