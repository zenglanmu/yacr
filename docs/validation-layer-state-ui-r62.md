# Round 62 lane `layer-state-ui` validation (2027-01-01)

Scope: the `cad_status.layerStates` status projection, the frontend status
parser/types, and the Layer States Manager's row summary. The manager dialog
itself already existed (entry in the Layers palette, `LayerStatesDialog.tsx`,
typed `cad_layer_states` read, `LAYERSTATE`/`LAYERSTATESAVE` command funnel);
this lane reuses it and adds the layer-count/restore-mask summary and the
capacity hint. No host wire command, command table entry, argument selector,
refusal table or `.ymodel` minor version was changed.

## Delivered

- `crates/cad-ui-core/src/session/status/cad_layer_states.rs`: the additive
  `CadLayerStates` / `CadLayerStateStatus` wire blocks
  (`states: [{name, description, layerCount, restoreMask?}]`, `capacity`).
- `CadStatus::layer_states` (`Option`, skipped when absent) and
  `CadSession::snapshot` projects the live session store
  (`SessionState::layer_states`) in save order. A live session always
  publishes the block: an empty store is a real `states: []` with
  `capacity: 32`. A probe/unsupported status without a session omits the block.
  The store has no current-state fact, so the block has no `current` key.
- Frontend: `cad-status-types.ts` (`CadLayerStates`, `CadLayerStateStatus`),
  `layout-tabs.ts` (`CadStatus.layerStates?`), the strict-when-present
  `cad-status-parse-layer-states.ts` validator called from `cad-status-parse.ts`,
  and the tolerant `layerStatesOf` / `layerStateCapacityOf` readers.
- Layer States Manager: each existing row now renders a second line with the
  layer count and restore mask (`layerStateRowSummaryOf`, preferring the live
  status block and falling back to the typed `cad_layer_states` row). A notice
  appears when the store is at its 32-state capacity. The official four list
  columns, every existing New/Update/Edit/Rename/Delete/Import/Export/Restore
  action, two-step delete confirmation, focus trap, Escape/IME handling and
  aria wiring are unchanged. No new host command is sent.
- i18n: three new keys in `crates/cad-ui-core/i18n/{en,zh-CN}.json`
  (`layers.states.row_layer_count`, `layers.states.row_restore_mask`,
  `layers.states.limit_reached`); both catalogs now have 11553 keys. The 44
  frontend count assertions were updated from 11550 to 11553.

## Tests added (NOT RUN in this lane)

Rust (`crates/cad-ui-core/src/session/tests/tests_layer_states.rs`):

- `a_live_session_publishes_the_layer_states_block_and_no_session_omits_it`
- `the_layer_states_projection_follows_save_rename_restore_and_delete`
- `the_layer_states_projection_follows_the_store_cap`
- `a_new_document_clears_the_projected_layer_states`
- `the_layer_states_status_block_serializes_its_camel_case_shape`

Rust (`crates/cad-ui-core/src/session/tests/tests_commands/layerstate_file.rs`):
the existing `.las` export/import round-trip test now also asserts the
`cad_status.layerStates` block after the imported baseline.

Frontend (`apps/desktop-ui/test/layer-states-status.test.ts`):

- `an absent layerStates block keeps parsing and means "not published"`
- `a present layerStates block carries the store summary in save order`
- `a malformed layerStates block is a parse refusal, never a coerced empty store`
- `the manager row summary prefers the live status block and falls back to the typed row`
- `the status block is validated and the manager renders the layer count and mask summary`
- `the new manager copy exists in both catalogs with matching placeholders`
- `the manager entry and real restore/delete/save dispatch are unchanged`

## Evidence

| Gate | Result |
|---|---|
| `cargo test -p cad-ui-core layer_states` | **NOT RUN** (lane rule forbids cargo test/build/check/clippy) |
| `npm test` / `tsc --noEmit` | **NOT RUN** (lane rule forbids npm) |
| `rustfmt --edition 2021 --config skip_children=true` on changed `.rs` | RUN (see lane report) |
| Python static gates (`check-i18n.py`, `check-file-size.py`, `check-architecture.py`, `check-command-docs.py`, `check-file-naming.py`) | RUN; results in the lane report |
| GUI / GPU / pixels / real device | **NOT VERIFIED** |

The manager was not rendered in a browser in this lane. The existing manager
entry point is the Layers palette's **Layer States Manager** button; the new
summary line and capacity notice are covered by source-contract tests, not by
a runtime screenshot. Windows/macOS/Android/Web are **NOT VERIFIED**.
