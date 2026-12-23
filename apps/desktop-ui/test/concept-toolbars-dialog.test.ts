// The concept Toolbars window and its chrome-local preference store.
//
// The store contract is shared with the toolbar surfaces: the nine rows cover
// the seven real tool groups plus the Getting Started and Large Tool Set
// surfaces, all visible by default, and every setter notifies subscribers only
// when the snapshot actually changes. The window itself is source-checked for
// its tab/dialog wiring and its measured stylesheet values.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  CONCEPT_TOOLBAR_CHOICES,
  conceptToolbarPrefsSnapshot,
  conceptToolbarVisible,
  resetConceptToolbarVisibility,
  setConceptToolbarLargeIcons,
  setConceptToolbarTooltips,
  setConceptToolbarVisible,
  subscribeConceptToolbarPrefs,
} from '../src/domains/concept/toolbar-prefs.ts';
import {
  closeConceptToolbarsDialog,
  conceptToolbarsDialogOpen,
  openConceptToolbarsDialog,
  subscribeConceptToolbarsDialog,
} from '../src/domains/concept/dialogs.ts';
import { CONCEPT_TOOLBAR } from '../src/domains/concept/toolbar.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';

const FIXTURE = new URL('./fixtures/sketchup-2026-toolbars-dialog.json', import.meta.url);

async function fixture() {
  return JSON.parse(await readFile(FIXTURE, 'utf8'));
}

function restoreDefaults() {
  resetConceptToolbarVisibility();
  setConceptToolbarLargeIcons(false);
  setConceptToolbarTooltips(true);
  closeConceptToolbarsDialog();
}

const BANNED = /SketchUp|Trimble|未建模|not implemented|\bpending\b|\bADR\b|\bcontract\b|\breference\b/i;

test('toolbar preferences default to every toolbar visible, small icons and tooltips on', () => {
  restoreDefaults();
  assert.deepEqual(conceptToolbarPrefsSnapshot(), { hidden: [], largeIcons: false, tooltips: true });
  for (const choice of CONCEPT_TOOLBAR_CHOICES) {
    assert.equal(conceptToolbarVisible(choice.id), true, `${choice.id} must start visible`);
  }
});

test('visibility changes notify once and keep the snapshot stable between changes', () => {
  restoreDefaults();
  let calls = 0;
  const off = subscribeConceptToolbarPrefs(() => { calls += 1; });
  const first = conceptToolbarPrefsSnapshot();

  setConceptToolbarVisible('concept.drawing', false);
  assert.equal(conceptToolbarVisible('concept.drawing'), false);
  assert.notEqual(conceptToolbarPrefsSnapshot(), first, 'a change replaces the snapshot');
  assert.equal(calls, 1);
  const changed = conceptToolbarPrefsSnapshot();
  assert.equal(conceptToolbarPrefsSnapshot(), changed, 'no change keeps the same snapshot');
  assert.deepEqual(changed, { hidden: ['concept.drawing'], largeIcons: false, tooltips: true });

  setConceptToolbarVisible('concept.drawing', false);
  assert.equal(calls, 1, 'hiding an already hidden toolbar is a no-op');
  assert.equal(conceptToolbarPrefsSnapshot(), changed);

  setConceptToolbarVisible('gettingStarted', false);
  setConceptToolbarVisible('largeToolSet', false);
  assert.deepEqual(conceptToolbarPrefsSnapshot().hidden, [
    'concept.drawing',
    'gettingStarted',
    'largeToolSet',
  ]);

  setConceptToolbarVisible('concept.drawing', true);
  assert.equal(conceptToolbarVisible('concept.drawing'), true);
  assert.deepEqual(conceptToolbarPrefsSnapshot().hidden, ['gettingStarted', 'largeToolSet']);

  const beforeUnknown = conceptToolbarPrefsSnapshot();
  setConceptToolbarVisible('concept.missing', false);
  assert.equal(conceptToolbarPrefsSnapshot(), beforeUnknown, 'an unknown id never changes state');

  off();
  const afterOff = calls;
  setConceptToolbarVisible('concept.views', false);
  assert.equal(calls, afterOff, 'unsubscribed listeners stop receiving notifications');
  restoreDefaults();
});

test('reset restores every toolbar to visible without touching the options', () => {
  restoreDefaults();
  setConceptToolbarVisible('concept.edit', false);
  setConceptToolbarVisible('largeToolSet', false);
  setConceptToolbarLargeIcons(true);
  setConceptToolbarTooltips(false);
  resetConceptToolbarVisibility();
  assert.deepEqual(conceptToolbarPrefsSnapshot(), { hidden: [], largeIcons: true, tooltips: false });
  let calls = 0;
  const off = subscribeConceptToolbarPrefs(() => { calls += 1; });
  resetConceptToolbarVisibility();
  assert.equal(calls, 0, 'resetting an already default visibility list does not notify');
  off();
  restoreDefaults();
});

test('icon and tooltip options update immediately and ignore identical writes', () => {
  restoreDefaults();
  let calls = 0;
  const off = subscribeConceptToolbarPrefs(() => { calls += 1; });
  const first = conceptToolbarPrefsSnapshot();

  setConceptToolbarLargeIcons(true);
  assert.equal(conceptToolbarPrefsSnapshot().largeIcons, true);
  assert.equal(calls, 1);
  const second = conceptToolbarPrefsSnapshot();
  assert.notEqual(second, first);
  setConceptToolbarLargeIcons(true);
  assert.equal(calls, 1);
  assert.equal(conceptToolbarPrefsSnapshot(), second);

  setConceptToolbarTooltips(false);
  assert.equal(conceptToolbarPrefsSnapshot().tooltips, false);
  assert.equal(calls, 2);
  setConceptToolbarTooltips(false);
  assert.equal(calls, 2);
  off();
  restoreDefaults();
});

test('the nine rows cover the real toolbar groups plus the two fixed tool sets', async () => {
  const fx = await fixture();
  assert.deepEqual(CONCEPT_TOOLBAR_CHOICES.map(choice => choice.id), fx.toolbarChoices);
  assert.equal(CONCEPT_TOOLBAR_CHOICES.length, 9);

  const ids = new Set(CONCEPT_TOOLBAR_CHOICES.map(choice => choice.id));
  assert.ok(ids.has('gettingStarted'));
  assert.ok(ids.has('largeToolSet'));

  const expected = new Set();
  for (const group of CONCEPT_TOOLBAR) {
    if (group.id === 'concept.getting_started') expected.add('gettingStarted');
    else expected.add(group.id);
  }
  expected.add('largeToolSet');
  assert.deepEqual([...ids].sort(), [...expected].sort());

  const keys = new Set(CONCEPT_TOOLBAR_CHOICES.map(choice => choice.labelKey));
  assert.ok(keys.has('concept.toolbar.getting_started'));
  assert.ok(keys.has('concept.toolbars.large_tool_set'));
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.ok(catalog[key], `${locale} is missing ${key}`);
      assert.doesNotMatch(catalog[key], BANNED, `${locale} ${key} uses development wording`);
    }
  }
});

test('the Toolbars dialog open state notifies only on transitions', () => {
  restoreDefaults();
  assert.equal(conceptToolbarsDialogOpen(), false);
  let calls = 0;
  const off = subscribeConceptToolbarsDialog(() => { calls += 1; });
  openConceptToolbarsDialog();
  assert.equal(conceptToolbarsDialogOpen(), true);
  assert.equal(calls, 1);
  openConceptToolbarsDialog();
  assert.equal(calls, 1, 'opening an open window is a no-op');
  closeConceptToolbarsDialog();
  assert.equal(conceptToolbarsDialogOpen(), false);
  assert.equal(calls, 2);
  closeConceptToolbarsDialog();
  assert.equal(calls, 2, 'closing a closed window is a no-op');
  off();
});

test('View > Toolbars opens the window through the shell action table', async () => {
  restoreDefaults();
  assert.equal(SHELL_ACTIONS.conceptToolbars, 'conceptToolbars');
  assert.equal(typeof PANEL_ACTIONS.conceptToolbars, 'function');
  PANEL_ACTIONS.conceptToolbars();
  assert.equal(conceptToolbarsDialogOpen(), true);
  closeConceptToolbarsDialog();

  const view = CONCEPT_MENUS.find(tab => tab.id === 'view');
  const panel = view?.panels.find(entry => entry.id === 'concept.view.interface');
  const item = panel?.items.find(entry => entry.id === 'TOOLBAR');
  assert.equal(item?.action, SHELL_ACTIONS.conceptToolbars);
  assert.equal(item?.labelKey, 'concept.toolbars.menu');
  assert.equal(item?.command, undefined, 'the menu opens the window, not the router command');
  assert.equal(item?.pendingKey, undefined);

  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    assert.ok(catalog['concept.toolbars.menu']);
    for (const key of Object.keys(catalog).filter(name => name.startsWith('concept.toolbars.'))) {
      assert.doesNotMatch(catalog[key], BANNED, `${locale} ${key} uses development wording`);
    }
  }
});

test('the shell mounts the concept dialog host next to the other chrome surfaces', async () => {
  const shell = await readModule('shell/ShellChrome.tsx');
  assert.match(shell, /import \{ ConceptDialogs \} from '\.\.\/domains\/concept\/ConceptToolbarsDialog\.tsx';/);
  assert.match(shell, /<ChromeSurfaces \/>\s*<ConceptDialogs \/>/);
});

test('the dialog exposes tab semantics, keyboard close and the real custom actions', async () => {
  const source = await readModule('domains/concept/ConceptToolbarsDialog.tsx');
  const hook = await readModule('domains/concept/useToolbarsDialogState.ts');
  const list = await readModule('domains/concept/ToolbarsDialogList.tsx');
  const editor = await readModule('domains/concept/ToolbarsDialogEditor.tsx');
  assert.match(source, /role="dialog"/);
  assert.match(source, /aria-modal="true"/);
  assert.match(source, /role="tablist"/);
  assert.match(source, /role="tab"/);
  assert.match(source, /role="tabpanel"/);
  assert.match(hook, /event\.key !== 'Escape'/);
  assert.match(hook, /event\.stopPropagation\(\)/);
  assert.match(source, /closeConceptToolbarsDialog\(\)/);
  assert.match(hook, /tabRefs\.current\.toolbars\?\.focus\(\)/);
  assert.match(source, /<ConceptPreferencesDialog \/>/);
  assert.match(source, /<ConceptModelInfoDialog \/>/);
  assert.match(source, /<ManageTraysDialog \/>/);
  assert.match(source, /\{open \? <ConceptToolbarsDialog \/> : null\}/);
  assert.match(source, /document\.body,\n  \);/);
  assert.match(hook, /visible: conceptToolbarVisible\(choice\.id\)/);
  assert.match(hook, /function toggleBuiltinToolbar\(id: ConceptToolbarId, checked: boolean\): void/);
  assert.match(hook, /setConceptToolbarVisible\(id, checked\)/);
  assert.match(list, /onToggleBuiltin\(row\.id, event\.target\.checked\)/);
  assert.match(source, /setConceptToolbarLargeIcons\(false\)/);
  assert.match(source, /setConceptToolbarLargeIcons\(true\)/);
  assert.match(source, /setConceptToolbarTooltips\(event\.target\.checked\)/);
  assert.match(source, /onResetAll=\{resetAllToolbars\}/);
  assert.match(list, /onClick=\{onResetAll\}/);
  assert.match(hook, /resetConceptToolbarVisibility\(\)/);
  assert.match(hook, /resetCustomToolbarVisibility\(\)/);
  assert.match(source, /canManageCustom=\{canManageCustom\}/);
  assert.match(list, /aria-describedby=\{canManageCustom \? undefined : 'concept-toolbars-custom-hint'\}/);
  assert.match(list, /id="concept-toolbars-custom-hint"/);

  assert.match(source, /onNew=\{openNew\}/);
  assert.match(source, /onRename=\{openRename\}/);
  assert.match(source, /onDelete=\{openDelete\}/);
  assert.match(source, /onEditTools=\{openEditTools\}/);
  assert.match(list, /onClick=\{onNew\}/);
  assert.match(list, /onClick=\{onRename\}/);
  assert.match(list, /onClick=\{onDelete\}/);
  assert.match(list, /onClick=\{onEditTools\}/);
  assert.match(hook, /mode: 'tools'/);
  assert.match(hook, /setCustomToolbarTools\(editor\.id, tools\)/);
  assert.match(editor, /t\('concept\.toolbars\.edit_tools_title'\)/);
  assert.match(list, /disabled=\{!canManageCustom\}/);
  assert.match(hook, /createCustomToolbar\(editor\.name, tools\)/);
  assert.match(hook, /renameCustomToolbar\(editor\.id, editor\.name\)/);
  assert.match(hook, /deleteCustomToolbar\(editor\.id\)/);
  for (const file of [source, list, editor]) {
    assert.equal(file.includes("title={t('concept.toolbars.unavailable')}"), false);
  }
});

test('the tool editor offers an ordered tool list with real move buttons', async () => {
  const source = await readModule('domains/concept/ConceptToolbarsDialog.tsx');
  const hook = await readModule('domains/concept/useToolbarsDialogState.ts');
  const list = await readModule('domains/concept/ToolbarsDialogList.tsx');
  const editor = await readModule('domains/concept/ToolbarsDialogEditor.tsx');
  assert.match(source, /orderedEditorTools\(editor\.tools\)/);
  assert.match(source, /onMoveTool=\{shiftEditorTool\}/);
  assert.match(editor, /<ol\s+className="concept-toolbars__order-list"\s+aria-label=\{t\('concept\.toolbars\.order_label'\)\}/);
  assert.match(editor, /className="concept-toolbars__order-row"/);
  assert.match(editor, /className="concept-toolbars__order-name"/);
  assert.match(editor, /className="concept-toolbars__order-button"/);
  assert.ok(editor.includes("aria-label={`${t('concept.toolbars.move_up')} ${label}`}"));
  assert.ok(editor.includes("aria-label={`${t('concept.toolbars.move_down')} ${label}`}"));
  assert.ok(editor.includes("title={t('concept.toolbars.move_up')}"));
  assert.ok(editor.includes("title={t('concept.toolbars.move_down')}"));
  assert.match(editor, /disabled=\{index === 0\}/);
  assert.match(editor, /disabled=\{index === list\.length - 1\}/);
  assert.match(editor, /onClick=\{\(\) => onMoveTool\(id, 'up'\)\}/);
  assert.match(editor, /onClick=\{\(\) => onMoveTool\(id, 'down'\)\}/);
  assert.match(hook, /moveEditorTool\(current\.tools, id, direction\)/);
  assert.match(editor, /orderedTools\.length === 0/);
  assert.match(editor, /t\('concept\.toolbars\.order_empty'\)/);
  assert.match(editor, /t\('concept\.toolbars\.order_hint'\)/);
  for (const file of [source, list, editor]) {
    assert.equal(file.includes('disabled={editor.tools.length === 0}'), false,
      'an empty selection stays creatable and savable');
    assert.equal(file.includes('draggable'), false, 'ordering uses buttons, not drag promises');
  }

  // Moving only edits the draft; Cancel closes without writing and Save is the
  // one place that hands the order to the store.
  const shiftStart = hook.indexOf('function shiftEditorTool');
  const shiftEnd = hook.indexOf('function submitEditor');
  assert.ok(shiftStart > 0 && shiftEnd > shiftStart);
  const shiftSource = hook.slice(shiftStart, shiftEnd);
  assert.match(shiftSource, /setEditor\(/);
  assert.equal(shiftSource.includes('setCustomToolbarTools'), false);
  assert.equal(shiftSource.includes('createCustomToolbar'), false);
  assert.match(source, /onCancel=\{closeEditor\}/);
  assert.match(editor, /onClick=\{onCancel\}/);
  assert.match(hook, /createCustomToolbar\(editor\.name, tools\)/);
  assert.match(hook, /setCustomToolbarTools\(editor\.id, tools\)/);

  for (const key of [
    'concept.toolbars.order_label',
    'concept.toolbars.order_hint',
    'concept.toolbars.order_empty',
    'concept.toolbars.move_up',
    'concept.toolbars.move_down',
  ]) {
    for (const locale of ['zh-CN', 'en']) {
      const catalog = await readCatalog(locale);
      assert.ok(catalog[key], `${locale} is missing ${key}`);
      assert.doesNotMatch(catalog[key], BANNED, `${locale} ${key} uses development wording`);
    }
  }
});

test('the new concept files avoid product branding and development wording', async () => {
  for (const file of [
    'domains/concept/toolbar-prefs.ts',
    'domains/concept/dialogs.ts',
    'domains/concept/ConceptToolbarsDialog.tsx',
    'domains/concept/useToolbarsDialogState.ts',
    'domains/concept/ToolbarsDialogList.tsx',
    'domains/concept/ToolbarsDialogEditor.tsx',
    'domains/concept/custom-toolbars.ts',
    'domains/concept/ConceptCustomToolbars.tsx',
    'domains/concept/toolbars-dialog.css',
    'domains/concept/ManageTraysDialog.tsx',
    'domains/concept/useManageTraysState.ts',
    'domains/concept/ManageTraysChrome.tsx',
    'domains/concept/ManageTraysList.tsx',
    'domains/concept/ManageTraysDock.tsx',
    'domains/concept/ManageTraysPanels.tsx',
    'domains/concept/ConceptCustomTrays.tsx',
    'domains/concept/useCustomTrayMenu.ts',
    'domains/concept/CustomTrayPanel.tsx',
    'domains/concept/CustomTrayMenu.tsx',
    'domains/concept/manage-trays-dialog.ts',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains wording that must stay out of the UI`);
  }
});

test('the Toolbars window uses the measured desktop geometry and colors', async () => {
  const fx = await fixture();
  const css = await readModule('domains/concept/toolbars-dialog.css');

  assert.match(css, new RegExp(`width:\\s*min\\(${fx.window.width}px, calc\\(100vw - 32px\\)\\)`));
  assert.match(css, new RegExp(`height:\\s*${fx.window.height}px`));
  assert.match(css, new RegExp(`border:\\s*1px solid ${fx.borders.window}`));
  assert.match(css, new RegExp(`height:\\s*${fx.title.height}px[\\s\\S]*?background:\\s*${fx.title.background}`));
  assert.match(css, new RegExp(`background:\\s*${fx.backgrounds.client}`));
  assert.match(css, new RegExp(`border:\\s*1px solid ${fx.borders.panel}[\\s\\S]*?background:\\s*${fx.backgrounds.panel}`));
  assert.match(css, new RegExp(`height:\\s*${fx.tabs.shellHeight}px`));
  assert.match(css, new RegExp(`height:\\s*${fx.tabs.height}px[\\s\\S]*?background:\\s*${fx.tabs.inactiveBackground}`));
  assert.match(css, new RegExp(`\\.concept-toolbars__tab\\.is-active \\{[\\s\\S]*?background:\\s*${fx.tabs.activeBackground}`));

  assert.match(css, new RegExp(`height:\\s*${fx.list.height}px[\\s\\S]*?background:\\s*${fx.backgrounds.list}[\\s\\S]*?border:\\s*1px solid ${fx.borders.list}`));
  assert.match(css, new RegExp(`height:\\s*${fx.list.rowHeight}px`));
  assert.match(css, new RegExp(`\\.concept-toolbars__check \\{[\\s\\S]*?width:\\s*${fx.list.checkboxSize}px[\\s\\S]*?height:\\s*${fx.list.checkboxSize}px[\\s\\S]*?accent-color:\\s*${fx.list.checkboxAccent}`));
  assert.match(css, new RegExp(`scrollbar-color:\\s*${fx.list.scrollbarThumb}\\s+${fx.list.scrollbarTrack}`));

  assert.match(css, new RegExp(`\\.concept-toolbars__actions \\{[\\s\\S]*?width:\\s*${fx.button.width}px`));
  assert.match(css, new RegExp(`\\.concept-toolbars__button \\{[\\s\\S]*?width:\\s*${fx.button.width}px[\\s\\S]*?height:\\s*${fx.button.height}px[\\s\\S]*?border:\\s*1px solid ${fx.button.border}[\\s\\S]*?background:\\s*${fx.button.background}`));
  assert.match(css, new RegExp(`\\.concept-toolbars__button:disabled \\{[\\s\\S]*?background:\\s*${fx.button.disabledBackground}[\\s\\S]*?color:\\s*${fx.button.disabledText}`));
  assert.match(css, new RegExp(`\\.concept-toolbars__footer \\.concept-toolbars__button \\{[\\s\\S]*?width:\\s*${fx.button.closeWidth}px`));
});
