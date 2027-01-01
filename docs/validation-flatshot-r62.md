# FLATSHOT Round 62 validation (2027-01-01)

Lane `flatshot` (worktree `r62-flatshot`, branch `r62/flatshot`). Scope:
`crates/cad-app` handler/projection/block write, `cad-ui-core` command/refusal
vocabulary, frontend catalog/copy sync, docs.

## What changed

- `crates/cad-app/src/app_flatshot.rs` — new `FLATSHOT` handler (`CommandId::FlatShot`):
  - selection validation: non-empty, same document, top-level (no instance path /
    sub-element), model space, `Body3d` (any `BodyKind`) or `Mesh`; any other
    selected entity refuses the whole command (`flatshot.unsupported_source`,
    mixed selections included; no silent skip);
  - view direction from the live viewport camera of `command.viewport`
    (`view_basis().right/up/-forward`); missing viewport or degenerate basis
    refuses (`flatshot.view_unavailable`); no world-top fallback;
  - shared bounded HLR: `app_drawing_view_hlr::hidden_lines_with_axes` restricted
    to the selected entities (budgets `MAX_HIDDEN_EDGES=2000`,
    `MAX_HIDDEN_TRIANGLES=4000`, `MAX_HIDDEN_PAIRS=1_000_000`,
    `MAX_HIDDEN_SEGMENTS=5000`; refusals `drawing.view_hlr_budget` /
    `drawing.view_empty`, zero write, no truncation);
  - new block `FLATSHOT` (fallback `FLATSHOT_2..FLATSHOT_10000`, base point =
    projected XY bounds centre) + one model-space `INSERT` (same insertion point,
    identity transform, active layer); members are `LINE` rows at `z=0`
    (hidden members first on `FLATSHOT_HIDDEN`, visible on `FLATSHOT_VISIBLE`;
    layer-name fallback `_2.._10000`); hidden layer references the drawing's
    `DASHED` linetype (reuse existing row case-insensitively with its spelling
    and pattern, otherwise create the deterministic `[0.5, -0.25]` / cycle
    `0.75` row in the same transaction, like `DRAWVIEW HIDDEN`);
  - one combined database batch (block row, member rows, INSERT, two layer rows,
    optional linetype row), one `DrawingUndoRecord` (block/layer/entity/linetype
    patches), `publish_candidate_with_linetypes`; source entities untouched;
    success diagnostic `flatshot.created`; selection becomes the new `INSERT`.
  - boundaries: output is `LINE` segments only (stored display tessellation /
    edge cache HLR; no exact `ARC`/`CIRCLE` members), static / non-associative;
    no `REPLACE` (delete sources) or `EXPORT` (file) options, no dialog; bare
    selector only (`FLATSHOT <arg>` is not in `ARGUMENT_SELECTORS` and never
    reaches the command layer); mixed selections refuse as a whole.
- `crates/cad-app/src/command_id/ids.rs` — `CommandId::FlatShot` (Work-only).
- `crates/cad-app/src/command_id/capabilities.rs` — `FlatShot` in the work-mode set.
- `crates/cad-app/src/application_session_dispatch.rs` — dispatch arm.
- `crates/cad-app/src/lib.rs` — `mod app_flatshot;`.
- `crates/cad-app/src/command_id/extended/refusal_names.rs` — `Flatshot` removed
  (`RefusalId::ALL` 296 → 295) and doc counts updated.
- `crates/cad-ui-core/src/session/commands/command_table/base.rs` — `FLATSHOT`
  row (append) added to `COMMAND_TABLE`.
- `crates/cad-ui-core/src/session/commands/refusal_table.rs` — `FLATSHOT` row
  removed (`REFUSAL_TABLE` 296 → 295).
- `crates/cad-ui-core/src/session/tests/tests_commands/command_vocabulary.rs` —
  `FlatShot => "FLATSHOT"` selector contract.
- `crates/cad-ui-core/src/session/tests/tests_commands/command_vocabulary/command_normalization.rs`
  — `EXPECTED_COMMAND_COUNT` 471 → 472.
- `crates/cad-ui-core/src/session/tests/tests_commands/xclip.rs` — `RefusalId`
  count 296 → 295.
- `crates/cad-app/src/tests/extended_refusal_names.rs` — count 296 → 295.
- `crates/cad-app/src/tests/drawing/flatshot.rs` (new) + registration in
  `crates/cad-app/src/tests/drawing/mod.rs`.
- `apps/desktop-ui/src/commands/catalog-refusals.ts` — FLATSHOT row removed
  (181 → 180 header count).
- `apps/desktop-ui/src/commands/catalog-extended.ts` — FLATSHOT row appended
  (same id/labelKey/icon/group; display-only).
- `apps/desktop-ui/test/extended-wave17.test.ts` — BATCH 180 → 179 (FLATSHOT
  graduated), hint counts 171 → 170 in comments.
- `apps/desktop-ui/test/ui-copy-clean-batch7.test.ts` — KEYS 171 → 170
  (`draw.kind.flatshot.hint` no longer the unavailable sentence).
- `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` — only the existing
  `draw.kind.flatshot.hint` value updated (key set/labels unchanged; 11550 keys).
- `docs/autocad-2026-command-coverage.md`, `docs/compatibility.md` — FLATSHOT
  rows + Round 62 note.

## Contract tests written (NOT RUN in this lane)

`crates/cad-app/src/tests/drawing/flatshot.rs`:

| test | what it asserts |
| --- | --- |
| `flatshot_top_view_writes_block_visible_hidden_lines_and_one_undo_step` | top-view box: `FLATSHOT` block with 8 members (4 visible top perimeter + 4 hidden bottom), base point (5,5,0), `FLATSHOT_VISIBLE` default / `FLATSHOT_HIDDEN` = DASHED, deterministic DASHED row `[0.5,-0.25]` cycle `0.75`, INSERT identity/active layer/selection, member type/space/z=0, source unchanged, revision +1, entity count +9, one undo removes INSERT/members/block/layers/DASHED, redo restores |
| `flatshot_uses_the_live_camera_view_direction` | ISO camera (eye 10,10,10; up +Z) projects the wire edge `(0,0,0)-(10,0,0)` to `(0,0)-(-10/√2,-10/√6)`; no occluders => no hidden member |
| `flatshot_reuses_an_existing_dashed_row_and_never_overwrites_it` | existing `dashed` row `[2.0,-1.0]` is reused by actual spelling, stored unchanged, no row added, undo keeps it |
| `flatshot_avoids_taken_block_and_layer_names` | taken `FLATSHOT` block/layer names get `_2` suffixes; pre-existing block/layer untouched |
| `flatshot_refuses_empty_non_3d_and_mixed_selections_without_writing` | `flatshot.selection`, `flatshot.unsupported_source` (line-only and mixed), `flatshot.missing`; zero write each |
| `flatshot_refuses_paper_space_and_non_addressable_references` | `flatshot.not_model_space`, `flatshot.not_addressable` (sub-element and instance path), `flatshot.foreign_document`; zero write |
| `flatshot_refuses_a_missing_or_degenerate_view_basis_without_writing` | unknown viewport id and eye==target camera => `flatshot.view_unavailable`; zero write |
| `flatshot_refuses_an_over_budget_projection_without_writing` | 2001 display edges => `drawing.view_hlr_budget` with `2001 edge segments`; zero write, no block/DASHED |
| `flatshot_is_work_only` | Viewer mode => `PermissionDenied`; zero write |

Vocabulary/tests updated: `cad-ui-core` `command_vocabulary` (`FlatShot =>
"FLATSHOT"`, `EXPECTED_COMMAND_COUNT` 472), `xclip` refusal count 295,
`cad-app` `extended_refusal_names` count 295.

## Commands actually run

| command | result |
| --- | --- |
| `rustfmt --edition 2021 --config skip_children=true <changed .rs>` | OK (exit 0) |
| `python3 scripts/check-file-size.py` | OK: 9419 code files, limit 1000 lines |
| `python3 scripts/check-architecture.py` | OK: 42 packages, acyclic, core boundaries intact |
| `python3 scripts/check-file-naming.py` | OK: no `part<digits>` segments |
| `python3 scripts/check-command-docs.py` | OK: 0 mismatches |
| `python3 scripts/check-i18n.py` | OK: 11550 keys, 2 catalogs, keys/placeholders consistent |

## NOT RUN (honest evidence boundary)

Per the lane rules this worktree was **not** allowed to run `cargo test`,
`cargo check`, `cargo build`, `clippy` or `npm test`/`npm run build`. All Rust
tests above and the frontend tests/tsc are **written but NOT RUN** here; the
integrator must run them after merge. No real GPU, real host window, pixel,
performance or non-Linux carrier evidence exists for this lane. HLR accuracy is
the existing display-tessellation sampling (same as `MAKE2D`/`DRAWVIEW HIDDEN`),
not an analytic B-rep HLR.
