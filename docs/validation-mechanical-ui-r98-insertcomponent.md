# Round 98 — mechanical UI "Insert Component" tray panel (lane `insertcomponent`)

Branch: `solidworks/r98-insertcomponent` (worktree
`/home/zenglanmu/sources/rust/yacr-worktrees/r98-insertcomponent`, based on main
`9d657caa6`).

## Scope

The mechanical Assembly ribbon's **Insert Component** row no longer dispatches a
value-less `INSERTCOMPONENT`. Both the Assembly Components row
(`mechanical.insert_component`) and the Simplified Basic Assembly Tools row
(`mechanical.basic.insert_component`) now open a real left-tray panel
(`assembly.insert`, kind `assemblyInsert`). The panel lists the document's
**named** block definitions, lets the user select one and type an insertion point
(X, Y), and dispatches the already-typed host line:

```
INSERTCOMPONENT <name> <x> <y>
```

No backend, IPC, schema, command id or persistent storage change is made. The
typed command and its Rust/TS grammar already exist (`assembly_arguments.rs` /
`argument-assembly-grammar.ts`); the panel only builds the typed line and sends
it through the existing `cad_command` funnel.

## Data source

- `blocksOf(shell.status)` (`apps/desktop-ui/src/cad/cad-status-shape.ts`) reads
  the real `cad_status.blocks` wire rows (`CadBlockStatus { name, memberCount,
  basePoint }`).
- Only blocks with a non-empty trimmed `name` are listed. `INSERTCOMPONENT` names
  a block by its tokens, so an unnamed (or control-character-named) block cannot
  be addressed and is not offered. The panel's empty state says so instead of
  inventing rows.
- Each row shows the name, `memberCount` and, when the host reported one, the
  stored base point `(x, y, z)`.
- Rows are deduplicated by trimmed name and sorted by name
  (`insertComponentBlocks`); the first definition wins on a duplicate trimmed
  name.

## Panel behaviour

- **No document** (`shell.status?.documentLabel === null`, including a missing
  status): the panel shows its no-document status line; block list, X/Y inputs
  and the Insert button are disabled/absent.
- **Document with no named blocks**: the panel shows its no-blocks status line
  (honest about unnamed blocks) and keeps every control disabled; no fake rows.
- **Named blocks**: a selectable list of block rows (a pressed button uses
  `aria-pressed` plus a mechanical-scoped pressed style), X and Y number inputs
  (default `0`) and an Insert button.
- **Local validation before IPC**: no selected block → `assembly.insert.invalid.select`;
  unusable coordinates (not finite plain decimals) → `assembly.insert.invalid.coords`.
  The panel shows the advisory inline and the Insert button is disabled; the
  `run` handler re-checks before dispatching, so an invalid draft never reaches
  `cad_command`.
- **Dispatch**: one `invoke('cad_command', { command })` with the exact
  `INSERTCOMPONENT <name> <x> <y>` line (Z is fixed to 0 by the host grammar).
- **Host refusal**: a non-accepted answer is rethrown with the host's own
  `error`/`reason`/`message` text and rendered in a `role="alert"` paragraph
  verbatim; no UI-side rewording.
- **Success**: the panel does not fabricate a component row, tree row or history
  row; the model stays authoritative and the next `cad_status` poll reflects the
  host commit. The user's block selection and X/Y values are kept.

Deliberately not implemented in this slice (honest boundaries):

- no drag-and-drop placement, no viewport point picking (the insertion point is
  typed), no Z coordinate input (host places at Z = 0);
- no thumbnail/preview rendering for block definitions;
- no new IPC channel, command id, storage key, `.ymodel` table or format minor;
- no local undo/history entry — the host owns the transaction and undo.

## Files changed

New:

- `apps/desktop-ui/src/domains/mechanical/insert-component.ts`
  - pure `insertComponentCommand(name, xText, yText)`,
    `insertComponentBlocks(blocks)`, `insertComponentValidationKey(name, x, y)`.
- `apps/desktop-ui/src/domains/mechanical/InsertComponentPanel.tsx`
  - the real panel body (block list, X/Y inputs, local validation, one
    `cad_command` dispatch, verbatim host refusal).
- `apps/desktop-ui/src/domains/mechanical/mechanical-insert-component.css`
  - tiny stylesheet scoped to `:root[data-domain="mechanical"]`; reuses
    `drawing-fields` / `assembly-mates` classes.
- `apps/desktop-ui/test/mechanical-insert-component.test.ts`
  - builder/validation/list contracts, panel source contract, action/tray/body/
    registry wiring, `INSERTCOMPONENT` catalog/domain/grammar retention, paired
    i18n keys, CSS scope, file-size ceiling.
- `docs/validation-mechanical-ui-r98-insertcomponent.md` (this file).

Wiring / data:

- `apps/desktop-ui/src/ribbon/actions.ts`
  - `SHELL_ACTIONS.insertComponent = 'insertComponent'`.
- `apps/desktop-ui/src/chrome/panel-actions.ts`
  - `insertComponent: () => focusTrayPanel('assembly.insert')`.
- `apps/desktop-ui/src/domains/mechanical/ribbon.ts`
  - `mechanical.insert_component` and `mechanical.basic.insert_component` now
    use `action: SHELL_ACTIONS.insertComponent` (labelKey/icon/large retained;
    `command` removed).
- `apps/desktop-ui/src/domains/mechanical/tray.ts`
  - appends `{ id: 'assembly.insert', titleKey: 'assembly.panel.insert',
    kind: 'assemblyInsert' }` last.
- `apps/desktop-ui/src/domains/ui/slots.ts`, `registry.ts`, `tray-body.tsx`
  - `assemblyInsert` kind union/whitelist and body case rendering
    `<InsertComponentPanel />`.
- `crates/cad-ui-core/i18n/{en,zh-CN}.json`
  - paired keys: `assembly.panel.insert`, `assembly.insert.{hint,no_document,
    no_blocks,blocks,members,base_point,x,y,apply,invalid.select,invalid.coords}`.

Test updates forced by the changed ribbon dispatch token:

- `apps/desktop-ui/test/mechanical-simplified-commandmanager.test.ts`
  - `BASIC_ASSEMBLY_ROWS` entry for `mechanical.basic.insert_component` now
    expects `action: SHELL_ACTIONS.insertComponent` (no command).
- `apps/desktop-ui/test/mechanical-help-simplified.test.ts`
  - `INSERTCOMPONENT` left the command-row loop; `SHELL_ACTIONS.insertComponent`
    entered the action-row loop (Help Center row unchanged in count; the row
    keeps its normal-ribbon first occurrence).
- `apps/desktop-ui/test/assembly-domain.test.ts`
  - the Assembly tab command list no longer contains `INSERTCOMPONENT`; the
    `mechanical.insert_component` row is pinned as the shell action with no
    command.
- `apps/desktop-ui/test/fixtures/mechanical-2024.json`
  - tray order appends `assembly.insert`.

Unchanged on purpose:

- `INSERTCOMPONENT` remains in `commands/catalog-draw-annotate.ts`,
  `commands/command-domains.ts` (mechanical-only), `commands/argument-assembly-grammar.ts`,
  the Rust command table/session grammar and `test/helpers-host-names-a.ts`
  (the host vocabulary mirror still expects the command).
- `mechanical-entrypoints.test.ts` is not modified: it only requires ≥ 100
  distinct real commands. Removing one command row from the ribbon/Simplified
  surfaces lowers that count by one; a static read of the ribbon/menu/heads-up
  rows (after the change) yields 108 distinct commands once the seven
  `GEOMCONSTRAINT <kind>` rows replace their template token, so the threshold
  remains satisfied. The main controller must confirm by running the suite.
- `mechanical-help-center.test.ts` row/hint counts are expected unchanged
  (158 rows; the replaced row has the same label/hint-key shape): the dedup
  entry switches from `command:INSERTCOMPONENT` to `action:insertComponent`,
  one-for-one. The main controller must confirm by running the suite.

## Validation commands (main controller)

All commands below are **NOT RUN** by this sub-agent.

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r98-insertcomponent

# Frontend targeted suites
(cd apps/desktop-ui && node --test \
  test/mechanical-insert-component.test.ts \
  test/assembly-domain.test.ts \
  test/mechanical-simplified-commandmanager.test.ts \
  test/mechanical-help-simplified.test.ts \
  test/mechanical-help-center.test.ts \
  test/mechanical-component-pattern.test.ts \
  test/mechanical-entrypoints.test.ts \
  test/mechanical-domain.test.ts \
  test/replace-component-panel.test.ts \
  test/mechanical-hole.test.ts)

# Full frontend type check + tests + production build
(cd apps/desktop-ui && npm test && npm run build)

# Static gates
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
```

No Rust source changed, so no new Rust test is required; the existing
`cad-ui-core` assembly grammar tests remain the backend contract for the typed
line.

## Evidence boundary (all NOT RUN)

- NOT RUN: any `cargo test` / `cargo build` / `cargo check` / `cargo clippy` /
  `cargo fmt --check`.
- NOT RUN: `npm test`, `npm run build`, `npx tsc`, any `node --test` suite.
- NOT RUN: any browser/desktop UI render, screenshot, DOM, GPU or pixel check.
- NOT VERIFIED: that the panel's React component compiles under `tsc` and that
  the new test file passes under Node's type stripping — the code was written
  against the existing patterns but no build/test command was executed here.
- NOT VERIFIED: the exact post-change Help Center entry count and the distinct
  command count in `mechanical-entrypoints.test.ts` (static reasoning only).
- NOT VERIFIED: host IPC acceptance of a real `INSERTCOMPONENT <name> <x> <y>`
  dispatch from the panel; no live UI run was performed.

## Risks / controller notes

1. **Help Center dispatch kind changed**: `mechanical.insert_component` is now
   an `action` Help Center entry (was a `command` entry). `mechanical-help-simplified.test.ts`
   was updated accordingly; any other assertion looking up
   `mechanicalHelpEntryFor('command', 'INSERTCOMPONENT')` would now return
   `null` (none was found by grep).
2. **Distinct command count** in `mechanical-entrypoints.test.ts` drops by one
   but remains above the `100` floor; verify the actual count with the test.
3. **Grammar strictness**: the builder emits plain decimal coordinates (no
   exponent) so the produced line is admitted by the shared
   `INSERTCOMPONENT` argument grammar. A value whose `String(number)` becomes an
   exponent (for example `1e21`) is refused locally with
   `assembly.insert.invalid.coords` even though the Rust `f64` parser would
   accept it; this mirrors the frontend grammar's stricter decimal shape.
4. **Names with irregular whitespace**: a block name with leading/trailing
   spaces is trimmed for the line, and a name with internal runs of whitespace or
   control characters cannot round-trip through the host's whitespace token
   split; control-character names are filtered out of the list, while internal
   whitespace runs are sent verbatim and would be refused by the host. The panel
   displays the host refusal verbatim.
5. **CSS import**: `mechanical-insert-component.css` is imported only by the
   panel component, matching the existing mechanical panel stylesheets; every
   rule is scoped with `:root[data-domain="mechanical"]`.
6. **No Unicode digits/numbers**: non-ASCII digits fail the shared decimal
   check, as with the other typed mechanical builders.
