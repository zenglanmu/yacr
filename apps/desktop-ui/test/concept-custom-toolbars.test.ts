// Custom toolbars in the concept profile: the persisted store, the Toolbars
// window's New / Rename / Delete wiring, the top-chrome renderer and the
// bilingual copy.
//
// The store contract is exercised directly. The React wiring is source-checked
// because these suites run plain Node without a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  CONCEPT_CUSTOM_TOOLBAR_TOOLS,
  createCustomToolbar,
  customToolbarToolItem,
  customToolbarsSnapshot,
  deleteCustomToolbar,
  isCustomToolbarToolId,
  isCustomToolbarVisible,
  moveEditorTool,
  orderedEditorTools,
  removeCustomToolbarTool,
  renameCustomToolbar,
  resetCustomToolbarVisibility,
  resetCustomToolbars,
  setCustomToolbarTools,
  setCustomToolbarVisible,
  subscribeCustomToolbars,
} from '../src/domains/concept/custom-toolbars.ts';
import {
  CONCEPT_TOOLBAR,
  CONCEPT_TOOL_ICON_PX,
  CONCEPT_TOOL_ICON_PX_LARGE,
} from '../src/domains/concept/toolbar.ts';

const FIXTURE = new URL('./fixtures/concept-custom-toolbars.json', import.meta.url);
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|\bpending\b|not implemented|\bADR\b|\bcontract\b|\bstub\b|\breference\b/i;

async function fixture() {
  return JSON.parse(await readFile(FIXTURE, 'utf8'));
}

function restoreEmpty() {
  resetCustomToolbars();
}

test('the custom toolbar store starts empty and ignores no-op writes', () => {
  restoreEmpty();
  const initial = customToolbarsSnapshot();
  assert.deepEqual(initial, { toolbars: [], hidden: [] });
  let calls = 0;
  const off = subscribeCustomToolbars(() => { calls += 1; });
  resetCustomToolbars();
  resetCustomToolbarVisibility();
  setCustomToolbarVisible('custom.missing', false);
  assert.equal(deleteCustomToolbar('custom.missing'), false);
  assert.equal(customToolbarsSnapshot(), initial);
  assert.equal(calls, 0, 'unknown and no-op writes never notify');
  off();
});

test('creating a custom toolbar trims the name, keeps real tool order and starts visible', () => {
  restoreEmpty();
  const before = customToolbarsSnapshot();

  assert.deepEqual(createCustomToolbar('   ', ['LINE']), { ok: false, error: 'name_required' });
  assert.deepEqual(createCustomToolbar('x'.repeat(65), []), { ok: false, error: 'name_invalid' });
  assert.deepEqual(createCustomToolbar('bad\u0000name', []), { ok: false, error: 'name_invalid' });
  assert.deepEqual(createCustomToolbar('My Tools', ['LINE', 'LINE']), { ok: false, error: 'tool_duplicate' });
  assert.deepEqual(createCustomToolbar('My Tools', ['NOT_A_TOOL']), { ok: false, error: 'tool_unknown' });
  assert.equal(customToolbarsSnapshot(), before, 'refused creates leave the snapshot untouched');

  const created = createCustomToolbar('  My Tools  ', ['LINE', 'CIRCLE', 'ARC']);
  assert.equal(created.ok, true);
  assert.match(created.id, /^custom\.\d+$/);
  const snapshot = customToolbarsSnapshot();
  assert.notEqual(snapshot, before);
  assert.deepEqual(snapshot.toolbars, [{
    id: created.id,
    name: 'My Tools',
    tools: ['LINE', 'CIRCLE', 'ARC'],
  }]);
  assert.deepEqual(snapshot.hidden, []);
  assert.equal(isCustomToolbarVisible(created.id), true);
  assert.equal(Object.isFrozen(snapshot), true);
  assert.equal(Object.isFrozen(snapshot.toolbars), true);
  assert.equal(Object.isFrozen(snapshot.toolbars[0]), true);
  assert.equal(Object.isFrozen(snapshot.toolbars[0].tools), true);

  assert.deepEqual(createCustomToolbar('my tools', ['LINE']), { ok: false, error: 'name_duplicate' });
  const second = createCustomToolbar('Second', []);
  assert.equal(second.ok, true);
  assert.notEqual(second.id, created.id);
  assert.deepEqual(customToolbarsSnapshot().toolbars[1].tools, [], 'an empty custom toolbar is allowed');
  assert.equal(isCustomToolbarVisible(second.id), true);
  restoreEmpty();
});

test('rename, visibility, tools and delete publish once per real change', () => {
  restoreEmpty();
  const created = createCustomToolbar('Tools', ['LINE']);
  const other = createCustomToolbar('Other', ['CIRCLE']);
  assert.equal(created.ok, true);
  assert.equal(other.ok, true);
  const id = created.id;

  let calls = 0;
  const off = subscribeCustomToolbars(() => { calls += 1; });
  const start = customToolbarsSnapshot();

  assert.deepEqual(renameCustomToolbar(id, ' Tools '), { ok: true });
  assert.deepEqual(setCustomToolbarTools(id, ['LINE']), { ok: true });
  assert.deepEqual(removeCustomToolbarTool(id, 'ARC'), { ok: true });
  setCustomToolbarVisible(id, true);
  assert.equal(customToolbarsSnapshot(), start, 'identical writes keep the snapshot identity');
  assert.equal(calls, 0);

  assert.deepEqual(renameCustomToolbar(id, 'Renamed'), { ok: true });
  assert.equal(calls, 1);
  const renamed = customToolbarsSnapshot();
  assert.notEqual(renamed, start);
  assert.equal(renamed.toolbars[0].name, 'Renamed');
  assert.equal(renamed.hidden, start.hidden, 'rename keeps the hidden list');

  setCustomToolbarVisible(id, false);
  assert.equal(calls, 2);
  const hidden = customToolbarsSnapshot();
  assert.deepEqual(hidden.hidden, [id]);
  assert.equal(isCustomToolbarVisible(id), false);
  assert.equal(isCustomToolbarVisible(other.id), true);
  setCustomToolbarVisible(id, false);
  assert.equal(calls, 2);
  assert.equal(customToolbarsSnapshot(), hidden);

  setCustomToolbarVisible(id, true);
  assert.equal(calls, 3);
  assert.deepEqual(customToolbarsSnapshot().hidden, []);

  assert.deepEqual(setCustomToolbarTools(id, ['LINE', 'CIRCLE']), { ok: true });
  assert.equal(calls, 4);
  assert.deepEqual(customToolbarsSnapshot().toolbars[0].tools, ['LINE', 'CIRCLE']);
  const beforeInvalid = customToolbarsSnapshot();
  assert.deepEqual(setCustomToolbarTools(id, ['LINE', 'LINE']), { ok: false, error: 'tool_duplicate' });
  assert.deepEqual(setCustomToolbarTools(id, ['NOPE']), { ok: false, error: 'tool_unknown' });
  assert.deepEqual(setCustomToolbarTools('custom.404', ['LINE']), { ok: false, error: 'not_found' });
  assert.equal(customToolbarsSnapshot(), beforeInvalid);
  assert.equal(calls, 4);

  assert.deepEqual(removeCustomToolbarTool(id, 'CIRCLE'), { ok: true });
  assert.equal(calls, 5);
  assert.deepEqual(customToolbarsSnapshot().toolbars[0].tools, ['LINE']);

  setCustomToolbarVisible(id, false);
  const beforeDelete = customToolbarsSnapshot();
  assert.equal(deleteCustomToolbar('custom.404'), false);
  assert.equal(customToolbarsSnapshot(), beforeDelete);
  assert.equal(deleteCustomToolbar(id), true);
  assert.deepEqual(customToolbarsSnapshot().hidden, [], 'delete removes the visibility entry');
  assert.equal(customToolbarsSnapshot().toolbars.length, 1);
  assert.equal(isCustomToolbarVisible(id), false);
  assert.deepEqual(renameCustomToolbar(id, 'Gone'), { ok: false, error: 'not_found' });
  off();
  restoreEmpty();
});

test('reset restores visibility without deleting and the full reset clears toolbars', () => {
  restoreEmpty();
  const first = createCustomToolbar('First', ['LINE']);
  const second = createCustomToolbar('Second', ['CIRCLE']);
  assert.equal(first.ok, true);
  assert.equal(second.ok, true);
  setCustomToolbarVisible(first.id, false);
  setCustomToolbarVisible(second.id, false);

  let calls = 0;
  const off = subscribeCustomToolbars(() => { calls += 1; });
  resetCustomToolbarVisibility();
  assert.equal(calls, 1);
  assert.deepEqual(customToolbarsSnapshot().hidden, []);
  assert.equal(isCustomToolbarVisible(first.id), true);
  assert.equal(isCustomToolbarVisible(second.id), true);
  assert.equal(customToolbarsSnapshot().toolbars.length, 2, 'visibility reset keeps custom toolbars');
  resetCustomToolbarVisibility();
  assert.equal(calls, 1, 'an already visible set is a no-op');

  setCustomToolbarVisible(first.id, false);
  assert.equal(calls, 2);
  resetCustomToolbars();
  assert.equal(calls, 3);
  assert.deepEqual(customToolbarsSnapshot(), { toolbars: [], hidden: [] });
  resetCustomToolbars();
  assert.equal(calls, 3, 'resetting an empty store does not notify');

  const recreated = createCustomToolbar('First', ['LINE']);
  assert.equal(recreated.ok, true, 'a name is reusable after the full reset');
  off();
  restoreEmpty();
});

test('editing tools keeps the toolbar name and visibility, allows an empty set and refuses bad ids', () => {
  restoreEmpty();
  const created = createCustomToolbar('Editable', ['LINE', 'CIRCLE']);
  assert.equal(created.ok, true);
  const id = created.id;
  setCustomToolbarVisible(id, false);
  const before = customToolbarsSnapshot();
  assert.deepEqual(before.hidden, [id]);

  let calls = 0;
  const off = subscribeCustomToolbars(() => { calls += 1; });
  assert.deepEqual(setCustomToolbarTools(id, ['ARC', 'LINE']), { ok: true });
  assert.equal(calls, 1);
  assert.deepEqual(customToolbarsSnapshot().toolbars[0], {
    id,
    name: 'Editable',
    tools: ['ARC', 'LINE'],
  });
  assert.deepEqual(customToolbarsSnapshot().hidden, [id], 'editing tools keeps visibility');

  const edited = customToolbarsSnapshot();
  assert.deepEqual(setCustomToolbarTools(id, ['ARC', 'LINE']), { ok: true });
  assert.deepEqual(setCustomToolbarTools(id, ['NOT_A_TOOL']), { ok: false, error: 'tool_unknown' });
  assert.deepEqual(setCustomToolbarTools(id, ['LINE', 'LINE']), { ok: false, error: 'tool_duplicate' });
  assert.deepEqual(setCustomToolbarTools('custom.404', ['LINE']), { ok: false, error: 'not_found' });
  assert.equal(customToolbarsSnapshot(), edited);
  assert.equal(calls, 1, 'identical and refused edits never notify');

  assert.deepEqual(setCustomToolbarTools(id, []), { ok: true });
  assert.equal(calls, 2);
  assert.deepEqual(customToolbarsSnapshot().toolbars[0], {
    id,
    name: 'Editable',
    tools: [],
  });
  assert.deepEqual(customToolbarsSnapshot().hidden, [id]);

  assert.deepEqual(setCustomToolbarTools(id, ['CIRCLE']), { ok: true });
  assert.equal(calls, 3);
  assert.deepEqual(customToolbarsSnapshot().toolbars[0].tools, ['CIRCLE']);
  off();
  restoreEmpty();
});

test('custom toolbar tools are exactly the real non-pending toolbar items', () => {
  const expected = new Map();
  for (const item of CONCEPT_TOOLBAR.flatMap(group => [...group.items])) {
    if (typeof item.pendingKey === 'string') continue;
    if (!expected.has(item.id)) expected.set(item.id, item);
  }
  assert.deepEqual(CONCEPT_CUSTOM_TOOLBAR_TOOLS.map(tool => tool.id), [...expected.keys()]);
  assert.equal(
    new Set(CONCEPT_CUSTOM_TOOLBAR_TOOLS.map(tool => tool.id)).size,
    CONCEPT_CUSTOM_TOOLBAR_TOOLS.length,
    'tool ids are unique',
  );
  for (const tool of CONCEPT_CUSTOM_TOOLBAR_TOOLS) {
    assert.equal(tool.id, tool.item.id);
    assert.equal(tool.item, expected.get(tool.id), `${tool.id} is the registered toolbar item`);
    assert.equal(tool.item.pendingKey, undefined, `${tool.id} is not a pending row`);
    assert.equal(isCustomToolbarToolId(tool.id), true);
    assert.equal(customToolbarToolItem(tool.id), tool.item);
    const tokens = [tool.item.command, tool.item.standardView, tool.item.viewPreset, tool.item.action]
      .filter(value => typeof value === 'string');
    assert.equal(tokens.length, 1, `${tool.id} carries exactly one dispatch token`);
  }
  assert.equal(isCustomToolbarToolId('NOT_A_TOOL'), false);
  assert.equal(customToolbarToolItem('NOT_A_TOOL'), null);
  assert.ok(CONCEPT_CUSTOM_TOOLBAR_TOOLS.some(tool => tool.id === 'LINE'));
  assert.ok(CONCEPT_CUSTOM_TOOLBAR_TOOLS.some(tool => tool.id === 'concept.select'));
  assert.equal(CONCEPT_TOOL_ICON_PX, 20);
  assert.equal(CONCEPT_TOOL_ICON_PX_LARGE, 24);
});

test('editor order helpers keep the chosen sequence and stop at both ends', () => {
  assert.deepEqual(orderedEditorTools([]), []);
  assert.deepEqual(orderedEditorTools(['ARC', 'LINE', 'CIRCLE']), ['ARC', 'LINE', 'CIRCLE']);
  assert.deepEqual(
    orderedEditorTools(['ARC', 'NOT_A_TOOL', 'LINE', 'ARC', 'CIRCLE']),
    ['ARC', 'LINE', 'CIRCLE'],
    'unknown ids and duplicates are dropped without re-sorting',
  );

  assert.deepEqual(moveEditorTool([], 'LINE', 'up'), [], 'an empty list stays empty');
  assert.deepEqual(moveEditorTool([], 'LINE', 'down'), []);
  assert.deepEqual(moveEditorTool(['LINE', 'CIRCLE'], 'LINE', 'up'), ['LINE', 'CIRCLE'],
    'the first tool cannot move up');
  assert.deepEqual(moveEditorTool(['LINE', 'CIRCLE'], 'CIRCLE', 'down'), ['LINE', 'CIRCLE'],
    'the last tool cannot move down');
  assert.deepEqual(moveEditorTool(['LINE'], 'LINE', 'up'), ['LINE']);
  assert.deepEqual(moveEditorTool(['LINE'], 'LINE', 'down'), ['LINE']);
  assert.deepEqual(moveEditorTool(['LINE', 'CIRCLE'], 'ARC', 'up'), ['LINE', 'CIRCLE'],
    'an unknown id leaves the order untouched');
  assert.deepEqual(moveEditorTool(['LINE', 'CIRCLE', 'ARC'], 'CIRCLE', 'up'),
    ['CIRCLE', 'LINE', 'ARC']);
  assert.deepEqual(moveEditorTool(['LINE', 'CIRCLE', 'ARC'], 'CIRCLE', 'down'),
    ['LINE', 'ARC', 'CIRCLE']);
  assert.deepEqual(moveEditorTool(['LINE', 'CIRCLE', 'LINE', 'ARC'], 'LINE', 'down'),
    ['CIRCLE', 'LINE', 'ARC'], 'duplicates are cleaned before the move');
  const input = ['LINE', 'CIRCLE'];
  moveEditorTool(input, 'LINE', 'down');
  assert.deepEqual(input, ['LINE', 'CIRCLE'], 'the source order is never mutated');
});

test('creating and saving tools preserve the editor order exactly', () => {
  restoreEmpty();
  const created = createCustomToolbar('Ordered', ['ARC', 'LINE', 'CIRCLE']);
  assert.equal(created.ok, true);
  if (!created.ok) return;
  assert.deepEqual(customToolbarsSnapshot().toolbars[0].tools, ['ARC', 'LINE', 'CIRCLE']);

  let calls = 0;
  const off = subscribeCustomToolbars(() => { calls += 1; });
  assert.deepEqual(setCustomToolbarTools(created.id, ['CIRCLE', 'ARC', 'LINE']), { ok: true });
  assert.equal(calls, 1);
  assert.deepEqual(customToolbarsSnapshot().toolbars[0].tools, ['CIRCLE', 'ARC', 'LINE'],
    'setTools keeps the order chosen in the editor');
  assert.deepEqual(setCustomToolbarTools(created.id, ['CIRCLE', 'ARC', 'LINE']), { ok: true });
  assert.equal(calls, 1, 'saving the identical order is a no-op');
  off();
  restoreEmpty();
});

test('the Toolbars window wires New, Rename and Delete to the custom toolbar store', async () => {
  const source = await readModule('domains/concept/ConceptToolbarsDialog.tsx');
  const hook = await readModule('domains/concept/useToolbarsDialogState.ts');
  const list = await readModule('domains/concept/ToolbarsDialogList.tsx');
  const editor = await readModule('domains/concept/ToolbarsDialogEditor.tsx');
  assert.match(hook, /import \{[\s\S]*?createCustomToolbar,[\s\S]*?\} from '\.\/custom-toolbars\.ts';/);
  assert.match(hook, /const custom = useSyncExternalStore\(\s*subscribeCustomToolbars,\s*customToolbarsSnapshot,\s*customToolbarsSnapshot,\s*\);/);
  assert.match(hook, /createCustomToolbar\(editor\.name, tools\)/);
  assert.match(hook, /renameCustomToolbar\(editor\.id, editor\.name\)/);
  assert.match(hook, /deleteCustomToolbar\(editor\.id\)/);
  assert.match(hook, /visible: isCustomToolbarVisible\(toolbar\.id\)/);
  assert.match(hook, /function toggleCustomToolbar\(id: string, checked: boolean\): void/);
  assert.match(hook, /setCustomToolbarVisible\(id, checked\)/);
  assert.match(list, /onToggleCustom\(row\.id, event\.target\.checked\)/);
  assert.match(list, /checked=\{row\.visible\}/);
  assert.match(hook, /mode: 'new'/);
  assert.match(hook, /mode: 'rename'/);
  assert.match(hook, /mode: 'delete'/);
  assert.match(source, /onNew=\{openNew\}/);
  assert.match(source, /onRename=\{openRename\}/);
  assert.match(source, /onDelete=\{openDelete\}/);
  assert.match(source, /onEditTools=\{openEditTools\}/);
  assert.match(list, /onClick=\{onNew\}/);
  assert.match(list, /onClick=\{onRename\}/);
  assert.match(list, /onClick=\{onDelete\}/);
  assert.match(list, /onClick=\{onEditTools\}/);
  assert.match(hook, /setCustomToolbarTools,/);
  assert.equal(source.includes('customToolbarToolItem,'), false,
    'the tool-item lookup lives in the editor view');
  assert.match(editor, /customToolbarToolItem,/);
  assert.match(hook, /moveEditorTool,/);
  assert.match(hook, /orderedEditorTools,/);
  assert.match(hook, /mode: 'tools'/);
  assert.match(hook, /tools: \[\.\.\.selectedCustom\.tools\]/);
  assert.match(hook, /setCustomToolbarTools\(editor\.id, tools\)/);
  assert.match(hook, /editor\.mode === 'tools'/);
  assert.match(hook, /current\.mode !== 'new' && current\.mode !== 'tools'/);
  assert.match(source, /canManageCustom=\{canManageCustom\}/);
  assert.match(list, /disabled=\{!canManageCustom\}/);
  assert.match(list, /title=\{canManageCustom \? undefined : t\('concept\.toolbars\.select_custom_hint'\)\}/);
  assert.match(list, /aria-describedby=\{canManageCustom \? undefined : 'concept-toolbars-custom-hint'\}/);
  assert.match(list, /id="concept-toolbars-custom-hint"/);
  assert.match(editor, /role="alert"/);
  assert.match(source, /customToolbarErrorText\(t, editorError\)/);
  assert.match(editor, /CONCEPT_CUSTOM_TOOLBAR_TOOLS\.map\(tool => \(/);
  assert.match(editor, /itemLabel\(t, tool\.item\)/);
  assert.match(hook, /function shiftEditorTool\(id: string, direction: CustomToolbarToolMove\): void/);
  assert.match(hook, /moveEditorTool\(current\.tools, id, direction\)/);
  assert.match(editor, /orderedTools\.length === 0/);
  assert.match(editor, /t\('concept\.toolbars\.order_empty'\)/);
  assert.match(editor, /<ol\s+className="concept-toolbars__order-list"\s+aria-label=\{t\('concept\.toolbars\.order_label'\)\}/);
  assert.match(editor, /orderedTools\.map\(\(id, index, list\) => \{/);
  assert.match(editor, /className="concept-toolbars__order-name"/);
  assert.match(editor, /className="concept-toolbars__order-button"/);
  assert.ok(editor.includes("aria-label={`${t('concept.toolbars.move_up')} ${label}`}"));
  assert.ok(editor.includes("aria-label={`${t('concept.toolbars.move_down')} ${label}`}"));
  assert.match(editor, /disabled=\{index === 0\}/);
  assert.match(editor, /disabled=\{index === list\.length - 1\}/);
  assert.match(source, /onMoveTool=\{shiftEditorTool\}/);
  assert.match(editor, /onClick=\{\(\) => onMoveTool\(id, 'up'\)\}/);
  assert.match(editor, /onClick=\{\(\) => onMoveTool\(id, 'down'\)\}/);
  for (const file of [source, hook, list, editor]) {
    assert.equal(file.includes('disabled={editor.tools.length === 0}'), false,
      'an empty tool selection can still be created or saved');
  }

  const toggleStart = hook.indexOf('function toggleEditorTool');
  const toggleEnd = hook.indexOf('function shiftEditorTool');
  assert.ok(toggleStart > 0 && toggleEnd > toggleStart);
  const toggleSource = hook.slice(toggleStart, toggleEnd);
  assert.match(toggleSource, /current\.tools\.filter\(tool => tool !== id\)/,
    'unchecking removes only that tool and keeps the others in order');
  assert.match(toggleSource, /\[\.\.\.current\.tools, id\]/,
    'checking appends the tool at the end of the chosen order');

  const shiftStart = hook.indexOf('function shiftEditorTool');
  const shiftEnd = hook.indexOf('function submitEditor');
  assert.ok(shiftStart > 0 && shiftEnd > shiftStart);
  const shiftSource = hook.slice(shiftStart, shiftEnd);
  assert.match(shiftSource, /setEditor\(/);
  assert.equal(shiftSource.includes('createCustomToolbar'), false,
    'moving a tool only edits the local draft');
  assert.equal(shiftSource.includes('setCustomToolbarTools'), false,
    'moving a tool writes nothing until Save');
  assert.match(editor, /t\('concept\.toolbars\.delete_message', \{ name: editor\.name \}\)/);
  assert.match(source, /onResetAll=\{resetAllToolbars\}/);
  assert.match(list, /onClick=\{onResetAll\}/);
  assert.match(hook, /resetConceptToolbarVisibility\(\)/);
  assert.match(hook, /resetCustomToolbarVisibility\(\)/);
  assert.equal(source.includes('resetCustomToolbars('), false,
    'Reset All restores visibility without deleting custom toolbars');
  assert.match(hook, /if \(editor !== null\) closeEditor\(\)/);
  assert.match(hook, /else closeConceptToolbarsDialog\(\)/);
  assert.match(hook, /if \(target instanceof HTMLElement && target\.isConnected\) target\.focus\(\)/);
  for (const file of [source, hook, list, editor]) {
    assert.equal(file.includes("title={t('concept.toolbars.unavailable')}"), false);
  }

  const openToolsStart = hook.indexOf('function openEditTools');
  const openTools = hook.slice(openToolsStart, hook.indexOf('function openDelete'));
  assert.ok(openToolsStart > 0);
  assert.match(openTools, /openEditor\(\{/);
  assert.equal(openTools.includes('setCustomToolbarTools'), false,
    'opening the tools editor copies the current tools without writing');

  assert.match(source, /onEditTools=\{openEditTools\}/);
  const editAction = list.indexOf('onClick={onEditTools}');
  assert.ok(editAction > 0);
  const editButton = list.slice(list.lastIndexOf('<button', editAction), list.indexOf('</button>', editAction));
  assert.match(editButton, /disabled=\{!canManageCustom\}/,
    'Edit Tools is enabled only for a selected custom toolbar');
  assert.match(editButton, /title=\{canManageCustom \? undefined : t\('concept\.toolbars\.select_custom_hint'\)\}/);
  assert.match(editButton, /aria-describedby=\{canManageCustom \? undefined : 'concept-toolbars-custom-hint'\}/);
  assert.match(editButton, /t\('concept\.toolbars\.edit_tools'\)/);

  assert.match(source, /onCancel=\{closeEditor\}/, 'Cancel closes the editor without writing');
  assert.match(editor, /onClick=\{onCancel\}/, 'Cancel closes the editor without writing');
  assert.match(editor, /className="concept-toolbars__modal"[\s\S]*?role="dialog"[\s\S]*?aria-modal="true"[\s\S]*?aria-labelledby="concept-toolbars-editor-title"/);
  assert.match(editor, /<h3 id="concept-toolbars-editor-title"/);
  assert.match(editor, /className="concept-toolbars__tool-option"[\s\S]*?type="checkbox"/);
  for (const file of [source, hook, list, editor]) {
    assert.equal(file.includes('invoke('), false, 'the dialog edits local custom toolbar state only');
    assert.equal(file.includes('pendingKey'), false, 'the dialog renders no placeholder rows');
  }

  const listStart = list.indexOf('<ul className="concept-toolbars__list"');
  const customRows = list.indexOf('{customRows.map(row => {');
  const listEnd = list.indexOf('</ul>', listStart);
  assert.ok(listStart > 0 && customRows > listStart && customRows < listEnd,
    'custom rows join the same scrollable toolbar list');

  assert.match(source, /\{open \? <ConceptToolbarsDialog \/> : null\}/);
  assert.match(source, /<ConceptPreferencesDialog \/>/);
  assert.match(source, /<ConceptModelInfoDialog \/>/);
  assert.match(source, /<ManageTraysDialog \/>/);
  assert.match(source, /document\.body,\n  \);/);
});

test('custom toolbars render shared top-bar buttons beneath Getting Started', async () => {
  const renderer = await readModule('domains/concept/ConceptCustomToolbars.tsx');
  assert.match(renderer, /import \{ TopToolButton \} from '\.\/ConceptTopToolbar\.tsx';/);
  assert.match(renderer, /subscribeCustomToolbars/);
  assert.match(renderer, /customToolbarsSnapshot/);
  assert.match(renderer, /useSyncExternalStore\(/);
  assert.match(renderer, /subscribeConceptToolbarPrefs/);
  assert.match(renderer, /prefs\.largeIcons \? CONCEPT_TOOL_ICON_PX_LARGE : CONCEPT_TOOL_ICON_PX/);
  assert.match(renderer, /tooltips=\{prefs\.tooltips\}/);
  assert.match(renderer, /custom\.hidden\.includes\(toolbar\.id\)/);
  assert.match(renderer, /customToolbarToolItem\(id\)/);
  assert.match(renderer, /<TopToolButton[\s\S]*?item=\{item\}[\s\S]*?iconSize=\{iconSize\}[\s\S]*?tooltips=\{prefs\.tooltips\}/);
  assert.match(renderer, /aria-label=\{toolbar\.name\}/);
  assert.match(renderer, /className="concept-custom-toolbar__name"/);
  assert.equal(renderer.includes('canCommand('), false, 'the custom renderer never re-derives admission');
  assert.equal(renderer.includes('invoke('), false, 'the custom renderer never calls the host directly');
  assert.equal(renderer.includes('pendingKey'), false, 'no placeholder button shape');
  assert.equal(renderer.includes('tools.length'), false, 'an empty toolbar still renders its named row');
  assert.match(renderer, /currentDomain\(shell\.status\) !== 'concept'/);

  const top = await readModule('domains/concept/ConceptTopToolbar.tsx');
  assert.match(top, /export function TopToolButton\(/);
  assert.match(top, /itemEnabled\(shell, item\)/);
  assert.match(top, /runItem\(shell, item\)/);
  assert.match(top, /unavailable\(t, item, shell\)/);

  const chrome = await readModule('domains/chrome.tsx');
  assert.match(chrome, /import \{ ConceptCustomToolbars \} from '\.\/concept\/ConceptCustomToolbars\.tsx';/);
  assert.match(chrome, /<DomainMenuBar \/><ConceptTopToolbar \/><ConceptCustomToolbars \/>/);
});

test('the fixture names real tools and the new copy exists in both catalogs', async () => {
  const fx = await fixture();
  for (const id of [...fx.toolbar.tools, ...fx.emptyToolbar.tools]) {
    assert.equal(isCustomToolbarToolId(id), true, `${id} must be a real toolbar tool`);
  }
  assert.equal(fx.emptyToolbar.tools.length, 0);

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalog key sets match');
  for (const key of fx.i18nKeys) {
    assert.ok(zh[key], `zh-CN is missing ${key}`);
    assert.ok(en[key], `en is missing ${key}`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} uses brand or developer wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} uses brand or developer wording`);
  }
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of Object.keys(catalog).filter(name => name.startsWith('concept.toolbars.'))) {
      assert.doesNotMatch(catalog[key], BANNED, `${locale} ${key} uses brand or developer wording`);
    }
  }
});

test('custom toolbar layout and editor selectors match the stylesheet', async () => {
  const fx = await fixture();
  const css = await readCss();
  const dialogCss = await readModule('domains/concept/toolbars-dialog.css');

  for (const selector of [fx.selectors.container, fx.selectors.name]) {
    assert.ok(css.includes(`${selector} {`), `${selector} is styled`);
  }
  const nameRule = css.slice(css.indexOf(`${fx.selectors.name} {`));
  assert.match(nameRule, /line-height:\s*34px/);
  assert.match(nameRule, /text-overflow:\s*ellipsis/);
  assert.match(nameRule, /white-space:\s*nowrap/);

  for (const selector of [fx.selectors.modal, fx.selectors.modalLayer, fx.selectors.error]) {
    assert.ok(dialogCss.includes(`${selector} {`), `${selector} is styled`);
  }
  for (const selector of [
    fx.selectors.toolList,
    fx.selectors.toolOption,
    fx.selectors.orderList,
    fx.selectors.orderRow,
    fx.selectors.orderButton,
  ]) {
    assert.ok(dialogCss.includes(`${selector} {`), `${selector} is styled`);
  }
  assert.match(dialogCss, /\.concept-toolbars__modal \{[\s\S]*?max-height:\s*calc\(100dvh - 32px\)/);
  assert.match(dialogCss, /\.concept-toolbars__modal-layer \{[\s\S]*?z-index:\s*71/);
  assert.match(dialogCss, /\.concept-toolbars__error \{[\s\S]*?color:\s*#b3261e/);
  assert.match(dialogCss, /\.concept-toolbars__tool-list \{[\s\S]*?overflow-y:\s*auto/);
  assert.match(dialogCss, /\.concept-toolbars__order-list \{[\s\S]*?overflow-y:\s*auto/);
  assert.match(dialogCss, /\.concept-toolbars__order-name \{[\s\S]*?text-overflow:\s*ellipsis/);
  assert.match(dialogCss, /\.concept-toolbars__order-button \{[\s\S]*?height:\s*18px/);
  assert.match(dialogCss, /\.concept-toolbars__order-button:disabled \{[\s\S]*?cursor:\s*not-allowed/);

  for (const file of [
    'domains/concept/custom-toolbars.ts',
    'domains/concept/ConceptCustomToolbars.tsx',
    'domains/concept/ConceptToolbarsDialog.tsx',
    'domains/concept/useToolbarsDialogState.ts',
    'domains/concept/ToolbarsDialogList.tsx',
    'domains/concept/ToolbarsDialogEditor.tsx',
    'domains/concept/toolbars-dialog.css',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains wording that must stay out of the UI`);
  }
});
