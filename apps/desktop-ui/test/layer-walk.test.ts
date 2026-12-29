// Layer Walk dialog model, filter store + bare LAYWALK selector contract.
//
// The Rust command lane remains the authority for the override write, PURGE
// LAYER and LAYERSTATE SAVE; this suite pins the local keep-set, command
// grammar, wildcard filter, session saved filters, shortcut menu and
// chrome-surface wiring.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import {
  LAYER_WALK_MENU_IDS,
  LAYER_WALK_MENU_ORDER,
  LAYER_WALK_MENU_PENDING_IDS,
  LAYER_WALK_PURGE_COMMAND,
  LAYER_WALK_RESTORE_COMMAND,
  LAYER_WALK_RESTORE_ON_EXIT_DEFAULT,
  LAYER_WALK_SAVE_STATE_PREFIX,
  isLayerWalkDialogCommand,
  layerWalkApplyNeedsRestore,
  layerWalkCloseAction,
  layerWalkCommand,
  layerWalkContextMenu,
  layerWalkCopyFilterText,
  layerWalkErrorKey,
  layerWalkHoldSelection,
  layerWalkInitialSelection,
  layerWalkInspectTarget,
  layerWalkInvertSelection,
  layerWalkKeptNames,
  layerWalkReleaseAll,
  layerWalkReleaseSelection,
  layerWalkRowKept,
  layerWalkSaveStateCommand,
  layerWalkSelectUnreferenced,
  layerWalkSelectedNames,
  layerWalkUnreferencedNames,
} from '../src/layers/layer-walk.ts';
import {
  createLayerWalkFilterStore,
  layerWalkFilterNameValid,
  layerWalkFilterNamed,
  layerWalkFilterPatternValid,
  layerWalkFilterRows,
  layerWalkVisibleRows,
  sessionLayerWalkFilters,
} from '../src/layers/layer-walk-filter.ts';
import { en, layer, zh } from "./bare-dialog-selector.ts";

test('the Layer Walk dialog mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/LayerWalkDialog.tsx');
  const model = await readModule('layers/layer-walk.ts');
  const filterModel = await readModule('layers/layer-walk-filter.ts');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('sharedLayersStore()'));
  assert.ok(dialog.includes('layerWalkCommand(keepNames)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('await store.load()'));
  assert.ok(dialog.includes("import './layer-walk.css'"));
  assert.ok(dialog.includes("t('layer_walk.title_count', { count: state.layers.length })"));
  assert.ok(dialog.includes('layerWalkContextMenu({'));
  assert.ok(dialog.includes('ContextMenu'));
  assert.ok(dialog.includes('onContextMenu'));
  assert.ok(dialog.includes('LAYER_WALK_MENU_IDS.holdSelection'));
  assert.ok(dialog.includes('LAYER_WALK_MENU_IDS.releaseSelection'));
  assert.ok(dialog.includes('LAYER_WALK_MENU_IDS.invertSelection'));
  assert.ok(dialog.includes('layerWalkInvertSelection'));
  assert.ok(dialog.includes('layerWalkRowKept'));
  assert.ok(dialog.includes("t('layer_walk.always_show')"));
  assert.ok(dialog.includes('onDoubleClick'));
  assert.ok(dialog.includes("'*'"));
  assert.ok(dialog.includes('restoreOnExit'));
  assert.ok(dialog.includes("t('layer_walk.restore_on_exit')"));
  assert.ok(dialog.includes('useState(LAYER_WALK_RESTORE_ON_EXIT_DEFAULT)'));
  assert.ok(dialog.includes('setRestoreOnExit(event.target.checked)'));
  assert.ok(dialog.includes('layerWalkCloseAction({'));
  assert.ok(dialog.includes('layerWalkApplyNeedsRestore(state.layers, keepNames)'));
  assert.ok(dialog.includes('LAYER_WALK_RESTORE_COMMAND'));
  assert.ok(dialog.includes("t('layer_walk.restore_failed')"));
  assert.ok(dialog.includes('requestClose'));
  assert.ok(dialog.includes('restoreNow'));
  assert.ok(dialog.includes("t('layer_walk.invert_selection')"));
  assert.ok(dialog.includes("t('layer_walk.select_objects')"));
  assert.ok(dialog.includes("t('layer_walk.purge')"));
  assert.ok(dialog.includes('data-pending="true"'));
  // Real Filter, Purge, Save Layer State, Copy as Filter, Select Unreferenced, Inspect.
  assert.ok(dialog.includes('layerWalkVisibleRows'));
  assert.ok(dialog.includes('layerWalkFilterPatternValid'));
  assert.ok(dialog.includes('sessionLayerWalkFilters'));
  assert.ok(dialog.includes('filterEnabled'));
  assert.ok(dialog.includes('filterPattern'));
  assert.ok(dialog.includes("t('layer_walk.filter')"));
  assert.ok(dialog.includes("t('layer_walk.filter_invalid')"));
  assert.ok(dialog.includes("t('layer_walk.filter_list')"));
  assert.ok(dialog.includes('applySavedFilter'));
  assert.ok(dialog.includes('LAYER_WALK_PURGE_COMMAND'));
  assert.ok(dialog.includes('PURGE LAYER'));
  assert.ok(dialog.includes("t('layer_walk.purge_confirm')"));
  assert.ok(dialog.includes('layerWalkSaveStateCommand'));
  assert.ok(dialog.includes('LAYERSTATE SAVE'));
  assert.ok(dialog.includes('readLayerStates'));
  assert.ok(dialog.includes('writeClipboardText'));
  assert.ok(dialog.includes('layerWalkCopyFilterText'));
  assert.ok(dialog.includes('layerWalkSelectUnreferenced'));
  assert.ok(dialog.includes('layerWalkUnreferencedNames'));
  assert.ok(dialog.includes('layerWalkInspectTarget'));
  assert.equal(dialog.includes("t('layer_walk.inspect_reference')"), false);
  assert.equal(dialog.includes("t('layer_walk.inspect_used')"), false);
  assert.equal(dialog.includes("t('layer_walk.inspect_unreferenced')"), false);
  assert.ok(dialog.includes('layerAttributes(inspectLayer)'));
  assert.equal(dialog.includes("t('layer_walk.inspect_hint')"), false);
  assert.ok(dialog.includes("t('layer_walk.select_objects_pending')"));
  assert.equal(dialog.includes("t('layer_walk.pending_placeholders')"), false);
  assert.equal(dialog.includes('layer-walk__hint'), false, 'no long body explanation');
  assert.equal(dialog.includes('layer-walk__pending-note'), false, 'no pending placeholder note');
  assert.equal(dialog.includes('layer-walk__inspect-hint'), false, 'no inspect implementation note');
  assert.ok(dialog.includes("title={t('layer_walk.hint')}"), 'Apply carries the short behavior tooltip');
  assert.match(
    dialog,
    /disabled\s+data-pending="true"\s+title=\{t\('layer_walk\.select_objects_pending'\)\}/,
  );
  assert.equal(dialog.includes("t('layer_walk.filter_pending')"), false);
  assert.equal(dialog.includes("t('host.poll_not_ready')"), false, 'no host implementation wording');
  // Clicking a row name only highlights the row; Apply stays the explicit commit.
  const rowButtonStart = dialog.indexOf('className="layer-walk__name-button"');
  assert.ok(rowButtonStart >= 0);
  const rowButton = dialog.slice(rowButtonStart, dialog.indexOf('</button>', rowButtonStart));
  assert.ok(rowButton.includes('onClick={event => selectRow(layer.name, event)}'));
  assert.equal(rowButton.includes('apply()'), false);
  assert.equal(rowButton.includes('submitCommand'), false);
  assert.ok(model.includes("export const LAYER_WALK_PURGE_COMMAND = 'PURGE LAYER';"));
  assert.ok(model.includes("export const LAYER_WALK_SAVE_STATE_PREFIX = 'LAYERSTATE SAVE ';"));
  assert.ok(filterModel.includes('export function createLayerWalkFilterStore'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK in dialog');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(model), false, 'no hardcoded CJK in model');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(filterModel), false, 'no hardcoded CJK in filter model');
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly layerWalk: boolean'));
  assert.ok(surfaces.includes('export function openLayerWalk()'));
  assert.ok(surfaces.includes('export function closeLayerWalk()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.layerWalk ? <LayerWalkDialog onClose={closeLayerWalk} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openLayerWalk,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'layerWalk': openLayerWalk(); break;"));
  for (const catalog of [zh, en]) {
    for (const key of ['layer_walk.title', 'layer_walk.hint', 'layer_walk.current_layer',
      'layer_walk.title_count', 'layer_walk.layer_list', 'layer_walk.invert_selection',
      'layer_walk.always_show', 'layer_walk.restore_on_exit', 'layer_walk.restore_on_exit_hint',
      'layer_walk.filter', 'layer_walk.filter_placeholder', 'layer_walk.filter_input',
      'layer_walk.filter_hint', 'layer_walk.filter_invalid', 'layer_walk.filter_list',
      'layer_walk.filter_list_empty', 'layer_walk.filter_name_label',
      'layer_walk.filter_name_placeholder', 'layer_walk.filter_name_invalid',
      'layer_walk.filter_pattern_invalid', 'layer_walk.filter_apply_aria',
      'layer_walk.filter_saved', 'layer_walk.filter_updated', 'layer_walk.filter_deleted',
      'layer_walk.filter_delete_failed', 'layer_walk.unreferenced_count',
      'layer_walk.unreferenced_selected', 'layer_walk.unreferenced_none',
      'layer_walk.purge', 'layer_walk.purge_confirm', 'layer_walk.purge_removed',
      'layer_walk.purge_none', 'layer_walk.purge_failed', 'layer_walk.purge_unavailable',
      'layer_walk.layer_state_name_label', 'layer_walk.layer_state_name_placeholder',
      'layer_walk.layer_state_name_invalid', 'layer_walk.layer_state_unavailable',
      'layer_walk.copy_filter_done', 'layer_walk.copy_filter_failed', 'layer_walk.copy_filter_empty',
      'layer_walk.inspect_title', 'layer_walk.inspect_close',
      'layer_walk.restore_failed',
      'layer_walk.select_objects', 'layer_walk.select_objects_pending',
      'layer_walk.menu.hold_selection', 'layer_walk.menu.release_selection',
      'layer_walk.menu.release_all', 'layer_walk.menu.select_all',
      'layer_walk.menu.clear_all', 'layer_walk.menu.invert_selection',
      'layer_walk.menu.select_unreferenced', 'layer_walk.menu.save_layer_state',
      'layer_walk.menu.inspect', 'layer_walk.menu.copy_as_filter',
      'layer_walk.menu.save_current_filter', 'layer_walk.menu.delete_current_filter',
      'layer_walk.override_count', 'layer_walk.hidden', 'layer_walk.select_all',
      'layer_walk.clear_all', 'layer_walk.apply', 'layer_walk.restore',
      'layer_walk.error.none', 'layer_walk.error.name', 'layer_walk.error.failed',
      'layers.states.saved', 'layers.states.write_failed', 'layers.states.name_empty',
      'layers.states.read_failed', 'layers.color', 'layers.color.aci', 'layers.linetype',
      'layers.lineweight', 'layers.transparency', 'layers.current',
      'layers.overridden_marker', 'layers.locked', 'layers.frozen', 'layers.off',
      'layers.no_plot', 'tool.cancel', 'draw.kind.laywalk', 'draw.kind.laywalk.hint']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.match(en['layer_walk.title_count'], /\{count\}/);
  assert.match(en['layer_walk.title_count'], /layers/i);
  assert.match(en['layer_walk.filter_apply_aria'], /\{name\}/);
  assert.match(en['layer_walk.filter_apply_aria'], /\{pattern\}/);
  assert.match(zh['layer_walk.filter_apply_aria'], /\{name\}/);
  assert.match(zh['layer_walk.filter_apply_aria'], /\{pattern\}/);
});

test('Inspect aligns to official layer-table attributes without the non-official object count', async () => {
  const dialog = await readModule('components/LayerWalkDialog.tsx');
  assert.ok(dialog.includes('layerAttributes(inspectLayer)'));
  assert.equal(dialog.includes("t('layer_walk.inspect_reference')"), false);
  assert.equal(dialog.includes("t('layer_walk.inspect_used')"), false);
  assert.equal(dialog.includes("t('layer_walk.inspect_unreferenced')"), false);
  for (const catalog of [zh, en]) {
    for (const key of [
      'layer_walk.inspect_reference',
      'layer_walk.inspect_used',
      'layer_walk.inspect_unreferenced',
      'layer_walk.inspect_hint',
    ]) {
      assert.equal(key in catalog, false, key);
    }
  }
  assert.equal(dialog.includes('layer-walk__inspect-hint'), false);
});

test('Layer Walk copy is short, user-facing and free of development wording', () => {
  const devTone = /auto\s*cad|2024|this build|not model|placeholder|\(pending\)|\bhost\b|\bbuild\b/i;
  for (const catalog of [zh, en]) {
    for (const [key, value] of Object.entries(catalog)) {
      if (!key.startsWith('layer_walk.')) continue;
      assert.equal(devTone.test(value), false, `${key}: ${value}`);
      assert.ok(value.length <= 120, `${key} stays short`);
    }
    for (const key of [
      'layer_walk.inspect_hint', 'layer_walk.pending_placeholders', 'layer_walk.filter_pending',
      'layer_walk.menu.pending.copy_as_filter', 'layer_walk.menu.pending.delete_current_filter',
      'layer_walk.menu.pending.inspect', 'layer_walk.menu.pending.save_current_filter',
      'layer_walk.menu.pending.save_layer_state', 'layer_walk.menu.pending.select_unreferenced',
    ]) {
      assert.equal(key in catalog, false, `drops stale ${key}`);
    }
  }
  assert.match(zh['layer_walk.hint'], /应用/);
  assert.match(en['layer_walk.hint'], /Apply/);
  assert.equal(zh['layer_walk.select_objects_pending'], '当前不可用');
  assert.equal(en['layer_walk.select_objects_pending'], 'Unavailable');
  assert.ok(en['layer_walk.restore_on_exit_hint'].length <= 80, 'the Restore on Exit tooltip stays short');
  assert.equal(/LAYUNISO|宿主|host|build/i.test(
    zh['layer_walk.restore_on_exit_hint'] + en['layer_walk.restore_on_exit_hint'],
  ), false);
});
