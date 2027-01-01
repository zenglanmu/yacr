# Round 62 — bounded block-definition editor (`BEDIT` / `-BEDIT` / `BCLOSE`)

Lane `bedit-bclose`, branch `r62/bedit-bclose` (based on `ccd0e0a53`). Date 2027-01-01.

## 1. Delivered capability (bounded)

| command | syntax | behaviour |
|---|---|---|
| `BEDIT` | `BEDIT <block-name>` | Opens one named block definition for editing. **Work-only.** Bare command → `bedit.needs_block` (no dialog; it never guesses the first INSERT in the selection/drawing). |
| `-BEDIT` | `-BEDIT <block-name>` | The command-line spelling of the same begin (same session, same refusals). |
| `BCLOSE` | `BCLOSE SAVE\|DISCARD` | Closes the session. **Work-only.** Bare → `bclose.needs_option`, no session → `bclose.no_session`. |
| `BSAVE` / `BSAVEAS` | — | Unchanged stable named refusals (`bsave.unsupported` / `bsaveas.unsupported`, doc text now points to `BCLOSE SAVE`); no second block-write path was added. |

Both `BEDIT`/`-BEDIT` and `BCLOSE` moved out of the `ExtendedCommandId` refusal wrapper into
real `CommandId` variants (`BlockEdit`, `DashBlockEdit`, `BlockEditorClose`), the same graduation
`REFEDIT`/`REFCLOSE` did. `BSAVE`/`BSAVEAS` stay `ExtendedCommandId` (`BSave`/`BSaveAs`).

### Session semantics

* **Name resolution** (`bedit`): trimmed name; exact matches first, then ASCII-case-insensitive
  matches; a phase with exactly one match wins (so an exact spelling beats a case-variant
  duplicate). No match → `bedit.unknown_block`; more than one in the same phase →
  `bedit.ambiguous_block` (never the importer's last-wins duplicate). Unnamed blocks are not
  addressable by name. Multi-line / over-`MAX_TOOL_TEXT_CHARS` names → `bedit.invalid_name`.
* **Entry**: every member of the definition (including a member hidden by an active
  dynamic-visibility state) is copied into **model space** with fresh entity ids, its geometry
  **bit-for-bit in block coordinates** (the placement is the identity, no transform), its layer
  and its render attributes. One transaction / one undo step; selection becomes the copies. An
  empty definition starts a session with no copies and **no transaction**.
* **Session state** (`BlockEditSession`, derived only, never a second drawing): block id, resolved
  name, the **definition + metadata snapshot**, copy → member map, the begin entity-id snapshot,
  the **entity allocator watermark** (`next_entity_id`) and the captured member display states.
* **Editing**: ordinary commands work on the copies. Moving/editing a copy is written back to that
  member; deleting a copy deletes the member; a model-space entity created during the session
  (id ≥ the begin watermark) is adopted as a new member on `SAVE`; a row restored by UNDO/REDO
  during the session is **not** adopted (its id predates the watermark).
* **`BCLOSE SAVE`** (one transaction / one undo step, through
  `apply_drawing_changes_with_blocks_and_display`, the single block-table authority):
  * written members take the copy's geometry (same block coordinates), layer, planned draw order
    (clones re-sequenced inside the surviving member slots; adopted entities appended above the
    survivors in their own model-space order — the `REFCLOSE SAVE` rule, now shared through
    `app_refedit::planned_member_draw_orders`) and changed render attributes (visibility
    membership stays the block's);
  * members whose copy was deleted are deleted; adopted entities change `space` to
    `Block(block)`; every working copy is deleted from model space;
  * the block row is replaced with the member list exactly matching the post-batch block-space
    entities (`expected_block_members`), with the dynamic-visibility descriptor pruned to the
    surviving ids; **read-only dynamic parameter descriptors and the name/base-point metadata are
    preserved**; a `BlockPatch` (before/after) and the entity `DrawingPatch`es go into the undo
    record, so undo restores the pre-save definition and the copies in model space (the session
    itself is **not** resurrected);
  * the `ChangeSet` carries the member `Update`s, the member/clone `Delete`s and the adopted
    entity `Update`s, so the existing representation invalidation rebuilds every `INSERT`
    instance of the block (the reference rows themselves are unchanged).
* **`BCLOSE DISCARD`**: deletes the working copies (one transaction only when there is something
  to delete; otherwise no revision/no history), leaves the definition unchanged, clears the
  session; entities created during the session stay in model space.
* **Guards**: second `BEDIT` → `bedit.already_editing`; `REFEDIT` active → `bedit.refedit_active`
  (and `REFEDIT` while a block edit is active → `refedit.block_edit_active`); block definition
  redefined by another command while open → `bclose.block_changed` (nothing written, session
  kept so `DISCARD` can close it); `SAVE` (`CommandId::SaveDrawingAs`) while a session is active
  → `bedit.save_blocked`; xref block → `bedit.xref_block_unsupported`; self-referential
  definition → `bedit.self_reference`; an adopted self-reference → `bclose.self_reference`.
* **Nested blocks**: a nested `INSERT` member is copied unchanged as a reference (MOVE composes
  its placement); on save it moves back into the block as the same nested reference. The nested
  block is never opened or edited.
* **Viewer**: all three selectors are Work-only (`requires_work_mode`), so Viewer answers
  `PermissionDenied` before any payload handling.
* **Reconciliation**: after UNDO/REDO, a session whose working copies all vanished (e.g. undoing
  the `BEDIT` extraction) is dropped; a session with at least one surviving copy stays active;
  an empty-block session (no copies) is never reconciled away.

## 2. Refusal codes (all before any write; no revision, no history)

`bedit.needs_block`, `bedit.invalid_option`, `bedit.invalid_name`, `bedit.already_editing`,
`bedit.refedit_active`, `bedit.unknown_block`, `bedit.ambiguous_block`,
`bedit.xref_block_unsupported`, `bedit.self_reference`, `bedit.clone_failed`,
`bedit.order_exhausted`, `bedit.save_blocked`, `bclose.needs_option`, `bclose.invalid_option`,
`bclose.no_session`, `bclose.block_missing`, `bclose.block_changed`, `bclose.clone_failed`,
`bclose.self_reference`, `bclose.order_exhausted`.

The session argument layer maps out-of-grammar text lines to `bedit.invalid_name` /
`bclose.invalid_option` (`crates/cad-ui-core/src/session/block_edit_arguments.rs`); the front-end
predicate refuses them locally as `command.unsupported` first, exactly like `REFEDIT`.

## 3. Files changed

* `cad-app`: `src/app_block_edit.rs` + `src/app_block_edit/{begin,close}.rs` (new),
  `src/session_state/block_edit.rs` (new), `src/command_payload/block_edit_options.rs` (new,
  `BCloseOption`), `session_state.rs`, `session_state/session_state.rs`,
  `session_state/ortho_point.rs`, `command_payload.rs`, `command_payload/command_payload_types.rs`
  (`BEdit(String)`, `BClose(BCloseOption)`), `command_id/ids.rs` (+3 `CommandId`),
  `command_id/capabilities.rs` (+3 Work-only), `command_id/extended.rs` /
  `extended/selectors/selector.rs` / `extended/selectors_all.rs` (-3 `ExtendedCommandId`),
  `app_dispatch.rs`, `app_extended_refusals3.rs`, `application_view_dispatch.rs` (routing +
  `bedit.save_blocked`), `application_session_dispatch.rs` (reconcile), `app_refedit.rs` /
  `app_refedit/close.rs` (shared draw-order planner + prefix), `app_refedit/similarity_tolerance.rs`
  (`refedit.block_edit_active`), `lib.rs`, `set_measurement.rs`, tests
  (`tests/block_edit.rs`, `tests/block_edit/{session,save}.rs`, `tests/mod.rs`,
  `tests/extended_refusals3.rs`).
* `cad-ui-core`: `session/block_edit_arguments.rs` (new), `session/mod.rs`,
  `session/point_style/argument_command.rs`, `session/commands/helpers.rs` (selectors),
  `session/commands/argument_table.rs` (`ARGUMENT_SELECTORS` +3 after `-WBLOCK`),
  `session/commands/command_table/extended.rs` (3 rows now `CommandId::BlockEdit` /
  `DashBlockEdit` / `BlockEditorClose`), tests (`tests_commands.rs`,
  `tests_commands/block_edit_arguments.rs`, `tests_commands/command_vocabulary.rs`,
  `command_vocabulary/command_normalization.rs`, `snap_grid/the_snapunit_...rs`).
* Front-end: `src/commands/argument-block-edit-grammar.ts` (new), `argument-commands.ts`
  (spread after `WBLOCK_ARGUMENT_COMMANDS`), `command-text.ts` (`CASE_PRESERVING_ARGUMENTS`
  + `BEDIT`/`-BEDIT`), i18n hint **values** (`draw.kind.bedit.hint`, `draw.kind.dashbedit.hint`,
  `draw.kind.bclose.hint`, en + zh-CN; **no new keys**), `test/block-edit-argument.test.ts` (new),
  22 count tests `441→444`, 3 full key snapshots (`zoom-argument`, `point-display-sysvar`,
  `zoom-window-previous`; `"BEDIT","-BEDIT","BCLOSE"` between `"-WBLOCK"` and `"SPLINEDIT"`).
* Docs: `docs/autocad-2026-command-coverage.md` (alphabetical + numbered rows for `BEDIT`,
  `-BEDIT`, `BCLOSE`, `BSAVE`, `BSAVEAS`; totals table untouched as in prior rounds),
  `docs/compatibility.md` (3 Wave-3 rows + 2 `BSAVE*` rows + new
  `2027-01-01 BEDIT / BCLOSE` section), this file.

Counts: `ARGUMENT_COMMANDS` (front-end) **441→444**; Rust `ARGUMENT_SELECTORS` 323→**326**
(`check-command-docs.py`); `CommandId` **471→474**; `ExtendedCommandId::ALL` **441→438**;
`RefusalId::ALL` **296 (unchanged)**; `COMMAND_TABLE.len()+REFUSAL_TABLE.len()` unchanged;
i18n keys **11550 (unchanged, no new key)**; `.ymodel` FORMAT_MINOR **unchanged** (no new
persisted key: block definitions/member rows are existing data). No `len - N` tail offset moved
(the insertion is after `-WBLOCK` in the middle of both tables); no other R62 lane's files were
touched.

## 4. Tests added / changed (Rust NOT RUN)

cad-app (`crates/cad-app/src/tests/block_edit/`):

* `session.rs`: `bedit_copies_every_member_and_opens_a_session`,
  `bedit_resolves_names_exactly_then_case_insensitively`,
  `bedit_refuses_ambiguous_case_insensitive_matches`,
  `bedit_refuses_a_second_session_and_a_refedit_session`,
  `bedit_refuses_bare_and_bad_names_self_reference_and_xref_blocks_without_writing`,
  `bedit_blocks_save_until_bclose_and_viewer_mode_refuses_all_three`,
  `bclose_refuses_without_a_session_and_bare_needs_option`,
  `undo_of_bedit_drops_the_stale_session_and_bclose_no_longer_saves`.
* `save.rs`: `bclose_save_replaces_members_adopts_new_entities_and_is_one_undo_step`,
  `bclose_save_preserves_dynamic_visibility_and_read_only_dynamic_parameters`,
  `bclose_save_prunes_a_deleted_governed_member_from_the_visibility_descriptor`,
  `bclose_save_keeps_a_nested_insert_member_as_a_reference`,
  `bclose_discard_deletes_the_copies_and_keeps_the_definition`,
  `bclose_save_refuses_when_the_definition_changed_while_open`,
  `empty_block_opens_without_a_transaction_and_can_adopt_drawn_geometry`.
* `extended_refusals3.rs` updated: the three block-editor names left the Wave-3 refusal list
  (18 entries now); the payload-before-reason probe moved to `BCYCLEORDER`.

cad-ui-core (`tests_commands/block_edit_arguments.rs`):
`typed_bedit_and_bclose_forms_are_admitted_with_the_block_name_case_preserved`,
`a_bedit_or_bclose_argument_outside_the_grammar_is_refused_by_name_and_changes_nothing`,
`the_typed_forms_reach_the_command_layer_refusals`.

Status/count tests updated: `command_normalization_covers_every_variant` (474),
`the_snapunit_grammar_...` golden list, all 22 front-end count assertions, the 3 key snapshots.

## 5. Validation status

* **cargo test / cargo check / cargo build / cargo clippy / cargo fmt --all: NOT RUN** (this lane
  was forbidden from running cargo). Rust contract tests above are **NOT RUN**; this document is
  not a passing-test record. Only `rustfmt --edition 2021 --config skip_children=true` was run
  on every changed/new `.rs` file (parse/format OK).
* **npm: NOT RUN** (forbidden). Front-end pure-logic tests were run directly with `node --test`
  (v24.23.0, `--experimental-strip-types` default for `.ts`):
  * `block-edit-argument.test.ts` + `case-preserving-shared.test.ts` + `argument-shared.test.ts`
    + `argument-selector-rows.test.ts`: **81/81 pass**;
  * `zoom-argument.test.ts` + `point-display-sysvar.test.ts` + `zoom-window-previous.test.ts`
    + `extended-wave3.test.ts` + `extended-wave4.test.ts`: **33/33 pass** (after the i18n hints
    were given an explicit boundary sentence required by the Wave-3 hint contract);
  * `viewbase-argument.test.ts` + `viewdetail-viewsection-argument.test.ts` +
    `design-table-import-command.test.ts` + `table-list-exports.test.ts` +
    `revision-table-export.test.ts`: **20/20 pass** (count 444);
  * `bim-r15-registry.test.ts` / `bim-r45-registry.test.ts`: fail to load because the
    `plugins/ai-agent` submodule is absent in this worktree (`ERR_MODULE_NOT_FOUND`), an
    environment gap, not a change failure.
* Conformance harness (NOT run, not hand-edited): `docs/command-conformance/catalog.json`
  / `catalog-status.json` still carry the old `bedit.unsupported` / `-bedit.unsupported` /
  `bclose.unsupported` refusal records for these three names. They must be regenerated by the
  conformance harness (outside this lane's scope), like the `ATTEXT` lane noted for its specs.
* Static gates run in this worktree: `python3 scripts/check-file-size.py` (OK), `check-file-naming.py`
  (OK), `check-i18n.py` (OK, 11550 keys), `check-command-docs.py` (OK, 0 mismatches; argument
  selectors 326), `check-architecture.py` (OK).
* Evidence boundary: no GUI/GPU/pixel/real-device/native-carrier run. Web/Windows/macOS/Android/iOS
  **NOT VERIFIED**. Rust compile/tests are pending the integrator's run.

## 6. Explicit boundaries / not implemented

* No block-editor dialog, no separate editor space, no reference fade/lock/isolation: block
  instances and host objects stay visible and selectable; instances keep drawing the previous
  definition until `SAVE`; the copies overlay model-space geometry at the definition's
  coordinates.
* `BSAVE` / `BSAVEAS` stay stable named refusals; no save-without-close or save-as-new-block.
* All members are copied (not only visible ones); hidden dynamic-visibility members are editable
  and remain governed by the descriptor on save.
* A block whose definition already contains a reference to itself is refused
  (`bedit.self_reference`); a nested reference to another block is preserved as a reference.
* Adoption is limited to model-space entities created during the session
  (id ≥ begin watermark); entities created in paper space or other blocks are not adopted, and
  pre-existing model-space objects are never pulled in implicitly (unlike `REFSET ADD` + `REFEDIT`).
* Undo/redo of `BEDIT`/`BCLOSE` reconciles/clears the derived session; undo of `BCLOSE SAVE`
  restores the pre-save definition and copies in model space but does not resurrect the session.
* The block-definition row comparison is exact (`BlockDefinition` + metadata); a definition
  changed by any other command while open is `bclose.block_changed`.
* The code-size gate, naming gate, doc gate, i18n gate and architecture gate pass statically;
  Rust type/borrow correctness was only reviewed by hand plus `rustfmt` parsing.
