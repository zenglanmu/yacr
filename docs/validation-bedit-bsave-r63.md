# Round 63 — block-editor saves: `BSAVE` / `BSAVEAS`

Lane `bedit-bsave`, branch `r63/bedit-bsave` (based on `ed4ba29e4`). Date 2027-01-01.

## 1. Delivered capability (bounded)

| command | syntax | behaviour |
|---|---|---|
| `BSAVE` | `BSAVE` (no payload) | Writes the active `BEDIT` working set back into the edited block definition and **keeps the editor open** on freshly rebuilt working copies. **Work-only.** No payload beyond `None` (`bsave.invalid_option`). |
| `BSAVEAS` | `BSAVEAS <new-name>` | Saves the active working set as a **new named block definition** (fresh block id/member ids; the original definition is untouched) and switches the session to the new block. **Work-only**, typed argument (`ARGUMENT_SELECTORS` row right after `BCLOSE`, before `SPLINEDIT`). |

Both stay `ExtendedCommandId` variants (`BSave`/`BSaveAs`) and are routed by
`Application::block_save_command` into `crate::app_block_edit::save`
(`crates/cad-app/src/app_block_edit/save.rs`). They no longer answer the Wave 4
refusals `bsave.unsupported` / `bsaveas.unsupported`.

### BSAVE semantics

* Pre-write validation reuses the `BCLOSE SAVE` rules with `bsave.*` codes:
  session/document match (`bsave.no_session`), stored definition + metadata
  snapshot comparison (`bsave.block_changed`, zero write, session kept), working
  copy/member space checks (`bsave.clone_failed`), adopted self-reference
  (`bsave.self_reference`), draw-order plan (`bsave.order_exhausted`), missing
  block (`bsave.block_missing`).
* One transaction / one undo step through
  `DrawingDatabase::apply_drawing_changes_with_blocks_and_display`:
  surviving members take the copies' geometry (block coordinates), layer,
  slot-permuted draw order and changed render attributes; members whose copy was
  deleted are deleted and pruned from the dynamic-visibility descriptor; adopted
  model-space entities move into the block at the appended draw order; the block
  row is replaced (metadata/name/base point and the read-only dynamic-parameter
  side table untouched); every old working copy is deleted.
* **Baseline rebuild in the same transaction**: one fresh model-space working
  copy is allocated per saved member (in the saved definition's member order,
  above every model-space draw order), carrying the member's geometry, layer and
  post-batch render attributes. The session is updated in place: definition +
  metadata snapshot, `clone_of` (new copy → member), `preexisting`,
  `next_entity_id` watermark (above the new copies), `members`, and the selection
  becomes the rebuilt copies. A changed member set (adopted/deleted) therefore
  continues with correctly mapped copies; the next `BCLOSE SAVE` writes the
  second round of edits back.
* The `ChangeSet` carries the member `Update`s/`Delete`s, the adopted entity
  `Update` (space move), the old-copy `Delete`s and the rebuilt-copy `Insert`s,
  so the existing representation invalidation rebuilds every `INSERT` instance.
  A `BlockPatch` (before/after) and the entity `DrawingPatch`es go into the undo
  record.
* **Zero changes** (all member rows equal to the stored rows, no render
  attribute change, block row equal to the stored row): `bsave.unchanged` named
  no-op — no transaction, no revision, no history, no session change, the
  original working copies stay mapped.
* **Undo/redo**: undo restores the pre-save block definition/member rows and the
  pre-save working copies in model space, removes the rebuilt copies and moves
  the adopted entity back to model space. The rebuilt copies vanish, so
  `reconcile_block_edit` drops the derived session after UNDO/REDO (the R62
  `BEDIT` undo precedent). Redo restores the saved definition without a session;
  `BCLOSE SAVE` then answers `bclose.no_session`.
* Diagnostics: `bsave.applied` (with block id/name and changed row count),
  `bsave.unchanged`.

### BSAVEAS semantics

* Payload: `CommandPayload::BSaveAs(String)`; bare `BSAVEAS` →
  `bsaveas.needs_name`; any other payload → `bsaveas.invalid_option`; no session
  → `bsaveas.no_session`.
* New-name grammar mirrors `BLOCK`'s: trimmed, non-empty, single-line, at most
  `MAX_TOOL_TEXT_CHARS`, no AutoCAD-illegal punctuation (`bsaveas.invalid_name`);
  a name that resolves in the drawing (exact or ASCII-case-insensitive, the
  `block_by_name` rule) → `bsaveas.name_exists`. No write on any refusal.
* Pre-write validation is the shared plan with `bsaveas.*` codes
  (`block_changed`, `clone_failed`, `order_exhausted`, `block_missing`); an
  adopted entity that references the **original** block is allowed (the new
  block id is not yet referenced by anything, so no self-reference check applies).
* One transaction / one undo step:
  * surviving working copies become **fresh member rows** (fresh entity ids
    copying the copy's geometry/layer/render attributes) in the new block;
  * adopted model-space entities move into the new block (same id, planned draw
    order) — the original member rows are never rewritten;
  * new block row: `id = allocate_block_id()`, `metadata = { name: new-name,
    base_point: original base point (origin if the original had no metadata) }`,
    `dynamic_visibility = None` (a runtime-created block cannot carry a
    descriptor: `cad-db` `block.dynamic_visibility_unsupported`);
  * old working copies are deleted and fresh working copies are rebuilt from the
    new block's members; the session switches to the new block
    (`block`, `block_name`, `definition`, `metadata`, `clone_of`, `preexisting`,
    `next_entity_id`, `members`) and the selection becomes the rebuilt copies;
  * `BlockPatch` before `None` / after `Some(new_block_row)`.
* **Original block definition and its member rows are unchanged.** The original
  block's dynamic-visibility descriptor and read-only dynamic-parameter side
  table stay with the original; they are not copied to the new block.
* Diagnostic `bsaveas.applied` names the new block name and id.
* **Undo/redo**: undo removes the new block definition and its member rows,
  restores the old working copies and moves the adopted entities back to model
  space; the rebuilt copies vanish, so the derived session is dropped by
  `reconcile_block_edit`. Redo restores the new definition without a session.

### Boundaries (declared)

* No dialog, no separate editor space, no reference fade/lock/isolation (the R62
  boundaries are unchanged). Instances draw the old definition until the write
  succeeds; the rebuilt working copies overlay model/block coordinates.
* `BSAVEAS` new definitions are plain blocks: the dynamic-visibility descriptor
  (and the read-only dynamic parameter descriptors) stay on the original block.
* Undo/redo of `BSAVE`/`BSAVEAS` drops the derived editing session (sessions are
  not undoable state, same as `BEDIT`/`BCLOSE SAVE`); a new `BEDIT` reopens it.
* No `.ymodel` FORMAT_MINOR change: block rows/member entities/block patches are
  existing persisted data.

## 2. Refusal codes (all before any write; no revision, no history)

`bsave.no_session`, `bsave.invalid_option`, `bsave.block_missing`,
`bsave.block_changed`, `bsave.clone_failed`, `bsave.self_reference`,
`bsave.order_exhausted`; `bsave.unchanged` is a successful no-op diagnostic, not a
refusal.

`bsaveas.needs_name`, `bsaveas.invalid_option`, `bsaveas.no_session`,
`bsaveas.invalid_name`, `bsaveas.name_exists`, `bsaveas.block_missing`,
`bsaveas.block_changed`, `bsaveas.clone_failed`, `bsaveas.order_exhausted`.

The session argument layer (`cad-ui-core::session::block_edit_arguments`) maps a
`BSAVEAS` tail outside the name grammar to `bsaveas.invalid_name` before any
dispatch; the front-end predicate refuses the same shape locally as
`command.unsupported` first. `BSAVE` has no argument form.

Viewer mode: both selectors are Work-only (`ExtendedCommandId::requires_work_mode`
now includes `BSave`/`BSaveAs`), so `SessionState::authorize` answers
`PermissionDenied` before any payload handling. Existing `BEDIT`-active `SAVE`
still answers `bedit.save_blocked` (unchanged).

## 3. Files changed

* `cad-app`:
  * `src/app_block_edit.rs` (module doc, `mod save`, `block_save_command`),
    `src/app_block_edit/save.rs` (**new**, BSAVE/BSAVEAS implementation),
  * `src/app_dispatch.rs` (route `BSave`/`BSaveAs` to the block-editor save),
    `src/app_extended_refusals4.rs` (two refusal arms removed),
  * `src/command_payload/command_payload_types.rs` (`BSaveAs(String)`),
  * `src/command_id/extended/selectors/requires_work_mode.rs` (both Work-only),
  * tests: `src/tests/block_edit.rs` (new module + `save_block`/`save_block_as`
    helpers), `src/tests/block_edit/bsave.rs` (**new**), `src/tests/extended_refusals4.rs` (9→7 refusals).
* `cad-ui-core`:
  * `src/session/commands/helpers.rs` (`BSAVEAS_SELECTOR`),
  * `src/session/commands/argument_table.rs` (`ARGUMENT_SELECTORS` +1 after
    `BCLOSE`, before `SPLINEDIT`; 326→**327**),
  * `src/session/block_edit_arguments.rs` (`parse_bsaveas_name_argument`,
    `invalid_bsaveas_name_reason`, `bsaveas_argument`),
  * `src/session/point_style/argument_command.rs` (dispatch arm),
    `src/session/mod.rs` (re-exports),
  * tests: `tests_commands/block_edit_arguments.rs` (typed forms),
    `tests_commands/snap_grid/the_snapunit_...rs` (golden list `"BSAVEAS"`
    between `"BCLOSE"` and `"SPLINEDIT"`),
    `tests_commands/extended_vocabulary.rs` (`expected_work` +2).
* Front-end:
  * `src/commands/argument-block-edit-grammar.ts` (`isBSaveAsNameArgument`,
    `BSAVEAS` row after `BCLOSE`),
  * `src/commands/command-text.ts` (`BSAVEAS` case-preserving tail),
  * i18n **values** only: `draw.kind.bsave.hint` / `draw.kind.bsaveas.hint`
    (zh-CN + en; 11554 keys unchanged, no new key),
  * tests: `test/block-edit-argument.test.ts` (BSAVEAS grammar/admission),
    `test/extended-wave4.test.ts` (`BSAVE`/`BSAVEAS` moved from REFUSALS to
    REAL_EDITS; hints assert one transaction + honest boundary),
    **22** count assertions `ARGUMENT_COMMANDS` 444→**445**
    (`bim-r15/16/17/18/19-detail-level/20/21/22/23/25/26/27/28/31/36/45/52-registry`,
    `design-table-import-command`, `revision-table-export`, `table-list-exports`,
    `viewbase-argument`, `viewdetail-viewsection-argument`), and **3** full key
    snapshots (`zoom-argument`, `point-display-sysvar`,
    `zoom-window-previous`: `"BSAVEAS"` inserted between `"BCLOSE"` and
    `"SPLINEDIT"`).
* Docs: `docs/autocad-2026-command-coverage.md` (alphabetical + numbered
  `BSAVE`/`BSAVEAS` rows), `docs/compatibility.md` (Wave 4 rows, matrix rows,
  new `2027-01-01 BSAVE / BSAVEAS` section), this file.

Counts: `CommandId` **475 unchanged**; `ExtendedCommandId::ALL` / `RefusalId::ALL`
**294 unchanged** (both stay extended, neither in `RefusalId`); Rust
`ARGUMENT_SELECTORS` 326→**327**; front-end `ARGUMENT_COMMANDS` 444→**445**
(main merge with flatshot: **446**); i18n **11554 unchanged** (hint values only);
`.ymodel` FORMAT_MINOR unchanged; no `len - N` tail offset moved (insertion is
between `BCLOSE` and `SPLINEDIT` in the middle of the tables).

## 4. Tests added / changed (Rust NOT RUN)

cad-app (`crates/cad-app/src/tests/block_edit/bsave.rs`):

* `bsave_writes_back_rebuilds_the_session_and_bclose_save_still_works` — member
  write-back (geometry/layer/draw order), adopted entity, deleted member, rebuilt
  copies/session mapping/selection/watermark, ChangeSet rows, `bsave.applied`,
  then edit the rebuilt copy and `BCLOSE SAVE` writes the second round.
* `bsave_without_changes_is_a_named_noop` — `bsave.unchanged` with no revision,
  no undo, no ChangeSet, same copies; also after a real save and on an empty block.
* `bsave_undo_restores_the_pre_save_state_and_drops_the_session` — undo restores
  the pre-save definition/copies/adopted entity and drops the session
  (`bclose.no_session` afterwards); redo restores the saved state, no session.
* `bsave_preserves_dynamic_visibility_and_read_only_dynamic_parameters` — the
  descriptor/parameters survive the first BSAVE; deleting the rebuilt governed
  copy and saving again prunes the descriptor.
* `bsaveas_creates_a_new_block_and_switches_the_session` — original block
  unchanged; new block id 2, fresh member ids, adopted entity moved, metadata
  name/base point, no descriptor; session switched with rebuilt copies; ChangeSet
  inserts/updates/deletes; `bsaveas.applied`; post-BSAVEAS edit + `BCLOSE SAVE`
  writes the new block only.
* `bsaveas_undo_removes_the_new_block_and_drops_the_session` — undo removes the
  new definition/members, restores old copies, drops the session; redo restores
  the new block, no session.
* `bsaveas_from_a_dynamic_block_creates_a_plain_new_block` — both members copied
  to a plain new block; original descriptor/parameters stay with the original.
* `bsave_and_bsaveas_refuse_bad_payloads_names_and_no_session_without_writing` —
  `bsave.no_session`, `bsaveas.no_session`, `bsaveas.needs_name`,
  `bsave.invalid_option`, `bsaveas.invalid_option`, `bsaveas.invalid_name`
  (empty/multi-line/illegal/over-long), `bsaveas.name_exists` (exact + ci); zero
  revision/undo, session kept, no new block.
* `bsave_and_bsaveas_are_work_only_and_refuse_a_changed_definition` — Viewer
  `PermissionDenied` for both; `bsave.block_changed` / `bsaveas.block_changed`
  zero write, session kept, `DISCARD` closes.
* `bsave_refuses_an_adopted_self_reference_while_bsaveas_allows_a_reference_to_the_original` —
  an adopted `INSERT` of the edited block is `bsave.self_reference` (zero
  write, session kept); `BSAVEAS` creates a new block whose members include that
  nested reference to the original block (different block id, no cycle).

Other Rust test changes: `tests/extended_refusals4.rs` REFUSALS 9→7 (BSAVE/
BSAVEAS removed, the payload-before-reason probe still uses `BSCALE`);
`tests_commands/block_edit_arguments.rs` typed `BSAVEAS` forms + no-session/bare
refusals; golden selector list + `extended_vocabulary.rs` work-mode list.

## 5. Validation status

* **cargo test / cargo check / cargo build / cargo clippy / cargo fmt --all: NOT
  RUN** (this lane is forbidden to run cargo). Rust contract tests above are
  **NOT RUN**; this document is not a passing-test record. `rustfmt --edition
  2021 --config skip_children=true` was run on every changed/new `.rs` file
  (parse/format OK).
* **npm: NOT RUN** (forbidden). Front-end pure-logic tests were run directly
  with `node --test` (v24.23.0, native `.ts` type stripping):
  * `block-edit-argument.test.ts` + `case-preserving-shared.test.ts` +
    `argument-shared.test.ts` + `argument-selector-rows.test.ts`: **81/81 pass**;
  * `extended-wave4.test.ts` + `zoom-argument.test.ts` +
    `point-display-sysvar.test.ts` + `zoom-window-previous.test.ts`: **29/29
    pass**;
  * `viewbase-argument.test.ts` + `viewdetail-viewsection-argument.test.ts` +
    `design-table-import-command.test.ts` + `revision-table-export.test.ts` +
    `table-list-exports.test.ts`: **20/20 pass** (count 445); `bim-r19-detail-level.test.ts`:
    **4/4 pass** (count 445);
  * `command-suggestions.test.ts`: **29/29 pass**;
  * the other **16** modified count files (`bim-r15/16/17/18/20/21/22/23/25/26/27/28/31/36/45/52-registry.test.ts`)
    fail to **load** because the `plugins/ai-agent` submodule is absent in this
    worktree (`ERR_MODULE_NOT_FOUND` for `plugins/ai-agent/src/domains/command-ownership.ts`),
    an environment gap, not a change failure.
* Static gates run in this worktree: `python3 scripts/check-file-size.py` (OK),
  `check-file-naming.py` (OK), `check-i18n.py` (OK, 11554 keys),
  `check-command-docs.py` (OK, 0 mismatches; argument selectors 327),
  `check-architecture.py` (OK).
* Conformance harness (NOT run, not hand-edited): `docs/command-conformance/catalog.json`
  / `catalog-status.json` still carry the old `bsave.unsupported` /
  `bsaveas.unsupported` records. They must be regenerated by the conformance
  harness (outside this lane's scope), like R62 noted for BEDIT/BCLOSE.
* Evidence boundary: no GUI/GPU/pixel/real-device/native-carrier run. Web/Windows/
  macOS/Android/iOS **NOT VERIFIED**. Rust compile/tests are pending the
  integrator's run.

## 6. Explicit boundaries / not implemented

* No block-editor dialog, no separate editor space, no reference fade/lock or
  isolation; `BSAVE` rebuilds working copies at their block coordinates, so they
  overlay model-space geometry.
* `BSAVEAS` creates a plain block (no dynamic-visibility descriptor); the
  original block's descriptor and read-only dynamic parameters are not copied.
  A new block whose definition should be a dynamic block still needs its
  descriptor through the existing dynamic-block write paths (not part of this
  lane).
* `BSAVE`/`BSAVEAS` undo/redo restores the drawing state only; the derived
  session is dropped by reconciliation (no session resurrection). Redo does not
  re-establish editing; a fresh `BEDIT` is required.
* A member whose working copy is not in model space (or whose member row is gone
  or no longer a member of the block) is refused by name before any write, same
  as `BCLOSE SAVE`.
* `BSAVE` adopts exactly the model-space entities whose id is at or above the
  session's begin watermark and that are not working copies (the R62 rule); after
  `BSAVE` the watermark is the allocator position above the rebuilt copies, so a
  second round adopts only entities created after the first save.
* Block definitions/member rows are existing persisted data; no new `.ymodel`
  minor and no new i18n key were added.
