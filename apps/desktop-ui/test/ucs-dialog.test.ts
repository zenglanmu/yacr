// UCS dialog contract: three tabs, Named UCSs real model/menu/Details dialog,
// the six Orthographic presets real through typed `UCS` lines with a host-read
// current row, the Settings icon `On` switch real through `UCSICON`, and the
// still-pending Depth / Relative to / Reset / remaining settings placeholders.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { isUcsArgument } from '../src/commands/argument-ucs-grammar.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  UCS_ICON_SETTINGS_ROWS,
  UCS_NAMED_MENU_IDS,
  UCS_NAMED_MENU_ORDER,
  UCS_ORTHO_DEPTH_PLACEHOLDER,
  UCS_ORTHO_MENU_IDS,
  UCS_ORTHO_MENU_ORDER,
  UCS_ORTHO_ROWS,
  UCS_ORTHO_TOLERANCE,
  UCS_SETTINGS_ROWS,
  UCS_TABS,
  UCS_WORLD_PLANE,
  ucsCurrentNameKey,
  ucsDetailsOf,
  ucsDialogRows,
  ucsIconCommand,
  ucsIconVisible,
  ucsIsUnnamed,
  ucsIsWorldName,
  ucsNamedContextMenu,
  ucsOrthoCurrentKey,
  ucsOrthoPlane,
  ucsOrthoRow,
  ucsOrthoSetCurrentCommand,
  ucsOrthographicContextMenu,
  ucsPlaneMatchesPreset,
  ucsRowIsCurrent,
  ucsSetCurrentCommand,
} from '../src/cad/ucs-manager.ts';
import { CJK, PRESET_COMMANDS, en, named, planeOf, status, unnamedUcs, worldUcs, zh } from "./official-tabs.ts";

test('UcsManagerDialog source pins tabs, modal/focus mechanics, pending placeholders and footer', async () => {
  const dialog = await readModule('components/UcsManagerDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="ucs-manager-heading"'));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}'));
  assert.ok(dialog.includes('const requestClose = useCallback(() => {'));
  assert.ok(dialog.includes('if (busy) return;'));
  assert.ok(dialog.includes('useState<UcsTabId>(\'named\')'), 'Named UCSs is the default tab');
  assert.ok(dialog.includes('role="tablist"'));
  assert.ok(dialog.includes('role="tab"'));
  assert.ok(dialog.includes('role="tabpanel"'));
  assert.ok(dialog.includes('aria-selected={tab === item.id}'));
  for (const key of ['ArrowLeft', 'ArrowRight', 'Home', 'End']) {
    assert.ok(dialog.includes(`'${key}'`), key);
  }
  assert.ok(dialog.includes('window.addEventListener(\'keydown\''));
  assert.ok(dialog.includes('firstTabRef.current?.focus({ preventScroll: true })'));
  assert.ok(dialog.includes('restore.focus({ preventScroll: true })'));
  assert.ok(dialog.includes('role="alert"'));
  assert.ok(dialog.includes('ucsDialogRows(shell.status)'));
  assert.ok(dialog.includes('ucsSetCurrentCommand('));
  assert.ok(dialog.includes('ucsDeleteCommand('));
  assert.ok(dialog.includes('ucsSaveCommand('));
  assert.ok(dialog.includes('ucsNameErrorKey('));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('ucsNamedContextMenu('));
  assert.ok(dialog.includes('ucsOrthographicContextMenu('));
  assert.ok(dialog.includes('<ContextMenu'));
  assert.ok(dialog.includes('openNamedMenu'));
  assert.ok(dialog.includes('openOrthoMenu'));
  assert.ok(dialog.includes('openMenuFromKeyboard'));
  assert.ok(dialog.includes('ucsRowIsCurrent(row, activeName)'));
  assert.ok(dialog.includes('aria-current={current ? \'true\' : undefined}'));
  assert.ok(dialog.includes('UCS_ORTHO_ROWS.map'));
  assert.ok(dialog.includes('UCS_ICON_SETTINGS_ROWS.map'));
  assert.ok(dialog.includes('UCS_SETTINGS_ROWS.map'));
  assert.ok(dialog.includes('data-pending="true"'));
  assert.ok(dialog.includes('ucs_manager.pending.orthographic'));
  assert.equal(dialog.includes('ucs_manager.pending.ortho_menu'), false,
    'the ortho menu pending sentence stays in the model');
  assert.ok(dialog.includes('ucs_manager.pending.settings'));
  assert.ok(dialog.includes('ucs_manager.ortho_note'));
  assert.ok(dialog.includes('ucs_manager.ortho_already_current'));
  assert.ok(dialog.includes('ucs_manager.ortho_preset_section'));
  assert.ok(dialog.includes('ucs_manager.settings.icon_note'));
  assert.ok(dialog.includes('ucs_manager.details_preset_note'));
  assert.ok(dialog.includes('ucs_manager.settings.icon_unreadable'));
  assert.ok(dialog.includes('ucs_manager.pending.world_protected'));
  assert.ok(dialog.includes('ucs_manager.pending.unnamed_current'));
  assert.ok(dialog.includes('ucs_manager.current_ucs'));
  assert.ok(dialog.includes('ucs_manager.names_list'));
  assert.ok(dialog.includes('ucs_manager.save_current'));
  assert.ok(dialog.includes('ucs_manager.set_current'));
  assert.ok(dialog.includes('ucs_manager.details'));
  assert.ok(dialog.includes('ucs_manager.delete_confirm'));
  assert.ok(dialog.includes('ucs_manager.ok_note'));
  assert.ok(dialog.includes('<UcsDetailsDialog'));
  assert.ok(dialog.includes('label={details.label}'));
  assert.ok(dialog.includes('openDetails'));
  assert.ok(dialog.includes('openOrthoDetails'));
  // Orthographic Set Current and the icon On switch are real: the dialog reads
  // the host's plane/icon state and submits the model's typed command lines.
  assert.ok(dialog.includes('ucsOrthoCurrentKey(shell.status)'));
  assert.ok(dialog.includes('ucsOrthoRow(orthoSelectedKey)'));
  assert.ok(dialog.includes('ucsOrthoSetCurrentCommand(orthoSelectedKey)'));
  assert.ok(dialog.includes('ucsOrthoPlane(orthoSelectedRow)'));
  assert.ok(dialog.includes('ucsIconVisible(shell.status)'));
  assert.ok(dialog.includes('ucsIconCommand(visible)'));
  assert.ok(dialog.includes('data-ortho-set-current="true"'));
  assert.ok(dialog.includes('data-ortho-current={current ? \'true\' : undefined}'));
  assert.ok(dialog.includes('data-settings-live="true"'));
  assert.ok(dialog.includes('checked={iconVisible === true}'));
  assert.ok(dialog.includes('disabled={disabled || iconVisible === null}'));
  assert.ok(dialog.includes('disabled={disabled || orthoSelectedKey === null || orthoIsCurrent}'));
  // No literal command line is submitted from the component: every line comes
  // from the model (the named UCS helpers and the two new preset/icon helpers).
  assert.equal(/submitCommand\(\s*['"`]UCSICON/.test(dialog), false,
    'the icon command comes from the model');
  assert.equal(/submitCommand\(\s*['"`]UCS 3POINT/.test(dialog), false,
    'the preset commands come from the model');
  assert.equal(dialog.includes('aria-disabled="true"'), false, 'no ortho row is a disabled placeholder');
  assert.ok(dialog.includes('dialog.options.ok'));
  assert.ok(dialog.includes('dialog.options.cancel'));
  assert.ok(dialog.includes('dialog.options.help'));
  assert.ok(dialog.includes('dialog.options.help_pending'));
  assert.ok(dialog.includes('import \'./ucs-manager.css\''));
  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK');
  // Real Named actions still go through the host command funnel; no fabricated
  // rename command or local mutation of the named UCS table.
  assert.equal(/submitCommand\(\s*['"`]UCS RENAME/.test(dialog), false);
  assert.equal(/submitCommand\(\s*['"`]UCSMAN RENAME/.test(dialog), false);
});

test('UCS Details dialog source is read-only and shows Name/Origin/axes/Relative To World', async () => {
  const details = await readModule('components/UcsDetailsDialog.tsx');
  assert.ok(details.includes('createPortal('));
  assert.ok(details.includes('role="dialog"'));
  assert.ok(details.includes('aria-modal="true"'));
  assert.ok(details.includes('aria-labelledby="ucs-details-heading"'));
  assert.ok(details.includes('ucsDetailsOf(plane)'));
  for (const key of ['ucs_manager.details_title', 'ucs_manager.name', 'ucs_manager.origin',
    'ucs_manager.x_axis', 'ucs_manager.y_axis', 'ucs_manager.z_axis', 'ucs_manager.relative_to',
    'ucs_manager.details_relative_note', 'dialog.options.close']) {
    assert.ok(details.includes(`'${key}'`), key);
  }
  assert.ok(details.includes('details.nameKey !== null ? t(details.nameKey) : details.name'));
  assert.ok(details.includes('label ?? (details.nameKey !== null ? t(details.nameKey) : details.name)'));
  assert.ok(details.includes('t(noteKey)'));
  assert.ok(details.includes('noteKey = \'ucs_manager.details_relative_note\''));
  assert.ok(details.includes('t(details.relativeToKey)'));
  assert.ok(details.includes('closeRef.current?.focus({ preventScroll: true })'));
  assert.ok(details.includes('restore.focus({ preventScroll: true })'));
  assert.ok(details.includes('event.stopImmediatePropagation()'));
  assert.ok(details.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.equal(details.includes('submitCommand'), false, 'details dialog never edits state');
  assert.equal(CJK.test(details), false, 'no hardcoded CJK');
  assert.equal(en['ucs_manager.details_title'], 'UCS Details');
  assert.equal(en['ucs_manager.relative_to'], 'Relative To');
  assert.equal(en['ucs_manager.name'], 'Name');
  assert.equal(en['ucs_manager.origin'], 'Origin');
  assert.equal(en['ucs_manager.x_axis'], 'X Axis');
  assert.equal(en['ucs_manager.y_axis'], 'Y Axis');
  assert.equal(en['ucs_manager.z_axis'], 'Z Axis');
  assert.equal(typeof en['ucs_manager.details_relative_note'], 'string');
  assert.equal(typeof zh['ucs_manager.details_relative_note'], 'string');
});
