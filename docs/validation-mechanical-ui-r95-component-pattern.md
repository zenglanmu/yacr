# Round 95 — mechanical Assembly linear component pattern

## Scope

Adds one real assembly edit command, `COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>`,
and its mechanical Assembly UI surface (ribbon button + left tray panel). It is the
first slice of the official Linear Component Pattern: copies of the selected
model-space `INSERT` components. There is no new schema/format minor and no new
persistent table; copies are ordinary `DbEntity` rows.

## Files

Implementation:

- `crates/cad-app/src/command_payload/payload_extra/component_pattern.rs`
  - `ComponentPatternInput { count, offset }`.
- `crates/cad-app/src/command_payload.rs`
  - `CommandPayload::ComponentPattern(ComponentPatternInput)`.
- `crates/cad-app/src/command_id/ids.rs`
  - `CommandId::ComponentPattern`.
- `crates/cad-app/src/command_id/capabilities.rs`
  - marks the command Work-only (Viewer/read-only refused by `SessionState::authorize`).
- `crates/cad-app/src/app_assembly.rs`
  - `Application::component_pattern`: selection validation, copy placement,
    one transaction / one undo step.
- `crates/cad-app/src/application_edit_dispatch.rs`,
  `crates/cad-app/src/app_drawing/drawing_create/drawing_command.rs`
  - route `CommandId::ComponentPattern` to the handler.
- `crates/cad-app/src/lib.rs`
  - re-export `ComponentPatternInput`.

Session grammar and command table:

- `crates/cad-ui-core/src/session/assembly_arguments.rs`
  - `parse_componentpattern_argument`, `CadSession::componentpattern_argument`.
- `crates/cad-ui-core/src/session/commands/argument_table.rs` + `commands.rs`
  - `COMPONENTPATTERN_SELECTOR`, admitted in `ARGUMENT_SELECTORS`.
- `crates/cad-ui-core/src/session/point_style/argument_command.rs`
  - dispatch the selector to the assembly grammar.
- `crates/cad-ui-core/src/session/commands/command_table/base.rs`
  - `("COMPONENTPATTERN", CommandId::ComponentPattern)` row.
- `crates/cad-ui-core/src/session/tests/tests_commands/command_vocabulary.rs`
  - selector mapping row; expected command count 360 -> 361.

Frontend:

- `apps/desktop-ui/src/domains/mechanical/component-pattern.ts`
  - pure `componentPatternCommand(count, dx, dy, dz)` builder.
- `apps/desktop-ui/src/domains/mechanical/ComponentPatternPanel.tsx`
  - count/dx/dy/dz fields, local refusal, one `cad_command` dispatch, host
    refusal shown verbatim.
- `apps/desktop-ui/src/domains/mechanical/ribbon.ts`
  - Assembly Components panel gains `mechanical.component_pattern` using
    `SHELL_ACTIONS.componentPattern` and the existing `arrayrect` icon.
- `apps/desktop-ui/src/domains/mechanical/tray.ts`
  - appends `assembly.pattern` (`kind: componentPattern`).
- `apps/desktop-ui/src/domains/ui/slots.ts`, `registry.ts`, `tray-body.tsx`
  - `componentPattern` tray kind and body case.
- `apps/desktop-ui/src/ribbon/actions.ts`, `chrome/panel-actions.ts`
  - `SHELL_ACTIONS.componentPattern`; focuses `assembly.pattern`.
- `apps/desktop-ui/src/commands/catalog.ts`, `argument-commands.ts`,
  `command-domains.ts`
  - catalog row, typed argument grammar, mechanical-only admission.
- `crates/cad-ui-core/i18n/{en,zh-CN}.json`
  - paired keys: `draw.kind.componentpattern`, `assembly.panel.pattern`,
    `componentpattern.{hint,invalid,apply,count,dx,dy,dz}`.

Tests and fixtures:

- `crates/cad-app/src/tests/assembly.rs`
  - exact placements, fresh ids, source retention, attribute/block/layer/space
    preservation, one transaction/undo, dirty selection refusals, Viewer refusal.
- `crates/cad-ui-core/src/session/tests/tests_commands/assembly_arguments.rs`
  - typed grammar success/failure, command table/Work authorization.
- `apps/desktop-ui/test/mechanical-component-pattern.test.ts`
  - pure builder, tray/ribbon wiring, panel IPC/refusal wiring, domain admission,
    argument grammar parity, paired i18n keys, source file size.
- Exact-count updates only:
  - `command_normalization_covers_every_variant.rs` (360 -> 361)
  - `helpers-host-names-a.ts` (host vocabulary mirror)
  - `fixtures/mechanical-2024.json` (tray order gains `assembly.pattern`)
  - `zoom-argument.test.ts`, `point-display-sysvar.test.ts`,
    `zoom-window-previous.test.ts` (ARGUMENT_COMMANDS key snapshot gains
    `COMPONENTPATTERN`)
  - `mechanical-help-center.test.ts`, `mechanical-help-simplified.test.ts`,
    `mechanical-simplified-commandmanager.test.ts` (Help Center rows 157,
    candidates 124, hidden candidates 115; the new action has no hint key)
  - `ui-copy-clean-batch5.test.ts` (draw.kind labels 875)
  - `ui-copy-clean-batch10.test.ts` (LABEL_COUNT 875 + recomputed label digests)

## Command semantics

`COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>`

- Selection: one or more directly addressable model-space `INSERT` components.
  Duplicate refs are collapsed by entity id; selection order is preserved.
- `count`: total instances including the retained source, integer `2..=64`.
- Copies `i = 1..count-1` use
  `transform = source.transform * Transform3::translation(i * (dx, dy, dz))`.
  Each copy is a fresh entity id with the source layer, space, block definition,
  attributes and type key; draw order appends after the current model-space max.
- Sources are retained. All copies commit in one transaction and one undo step.
- No schema/format minor, no new persistent table.
- A selection containing an invalid member (non-INSERT, paper/block-space
  INSERT, missing entity, foreign document, sub-element, or block-instance path)
  refuses the whole command before any write.

### Refusal codes

- `componentpattern.payload` — wrong payload shape.
- `componentpattern.count` — count not an integer in `2..=64`.
- `componentpattern.offset` — non-finite offset, zero vector, or non-finite step.
- `componentpattern.selection` — empty selection.
- `componentpattern.not_component` — selection contains a non-INSERT / non-model-
  space / sub-element / instance-member target.
- `componentpattern.cap` — produced copies exceed `MAX_ARRAY_ENTITIES`.
- `componentpattern.transform` — a placed transform matrix is non-finite.
- Viewer / read-only: `PermissionDenied` via the Work-only authorization gate.

### Typed grammar

- Rust: `parse_componentpattern_argument` in
  `crates/cad-ui-core/src/session/assembly_arguments.rs` (LINEAR mode
  case-insensitive, exactly five tokens, digit-only count 2..=64, finite
  dx/dy/dz, non-zero vector).
- TS: `ARGUMENT_COMMANDS.COMPONENTPATTERN.parse` mirrors the same token shape.
- Malformed line refusal codes: `componentpattern.argument`,
  `componentpattern.count`, `componentpattern.offset`.

## Validation

All validation below is **NOT RUN** by this sub-agent. The main controller must
run it.

```bash
# Rust (cad-app)
cargo test -p cad-app assembly --locked -- --test-threads=1
cargo test -p cad-app component_pattern --locked -- --test-threads=1

# Rust (cad-ui-core)
cargo test -p cad-ui-core assembly_arguments --locked -- --test-threads=1
cargo test -p cad-ui-core command_normalization_covers_every_variant --locked

# Frontend
(cd apps/desktop-ui && node --test test/mechanical-component-pattern.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-help-center.test.ts test/mechanical-help-simplified.test.ts test/mechanical-simplified-commandmanager.test.ts test/zoom-argument.test.ts test/point-display-sysvar.test.ts test/zoom-window-previous.test.ts test/ui-copy-clean-batch5.test.ts test/ui-copy-clean-batch10.test.ts test/assembly-domain.test.ts test/mechanical-entrypoints.test.ts test/mechanical-domain.test.ts)
(cd apps/desktop-ui && npm test && npm run build)

# Static gates (stdlib-only, no compile/test):
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-i18n.py
python3 scripts/check-command-docs.py
```

### Status of sub-agent inspection

- NOT RUN: `cargo test`, `cargo build`, `cargo check`, `cargo clippy`,
  `cargo fmt --check`, `npm test`, `npm run build`, `npx tsc`, screenshots.
- The sub-agent ran only the stdlib static gates above after staging
  (`check-file-size.py`, `check-file-naming.py`, `check-i18n.py`,
  `check-command-docs.py`) plus `node --check` on the new TS test; all exited 0.
  These are not a substitute for the controller's compile/test/build gates.
- NOT VERIFIED: Rust compile-time exhaustiveness for the new `CommandId` and
  `CommandPayload` variants. The known exhaustive `CommandId` map is
  `command_vocabulary.rs` (updated). `CommandPayload` has wildcard arms in the
  inspected dispatch sites; the controller should still compile and confirm.
- NOT VERIFIED: real UI rendering, host IPC, GPU, and platform behavior.

## Risks / controller notes

1. The composed copy transform follows the requested rule
   `source.transform * translation(step * offset)`. For a scaled/rotated source
   this differs from `Transform3 * source.transform`; the cad-app test pins the
   requested rule explicitly.
2. Adding `draw.kind.componentpattern` changes the `draw.kind.*` label digest in
   `ui-copy-clean-batch10.test.ts` (digest recomputed from the two catalogs) and
   the Help Center total (157). If the controller decides not to expose the new
   command in the Help Center, those count updates must be revisited.
3. `CommandId::ComponentPattern` is Work-only; the Viewer refusal is tested in
   `crates/cad-app/src/tests/assembly.rs`. No new command alias was added.
