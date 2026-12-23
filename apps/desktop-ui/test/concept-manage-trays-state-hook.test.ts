// Concept Manage Trays state hook (round 194).
//
// `useManageTraysState.ts` owns the shared state, refs, store subscriptions,
// focus/keyboard effects, derived tray selection, panel rows and the
// new/rename validation actions; `ManageTraysDialog.tsx` keeps the rendered
// titlebar/list/dock/panels, the delete confirmation, the event wiring and the
// self-gating export. This suite pins the export/call boundary, the exact
// import sets, the no-cycle rule, state/effect ownership, effect ordering, the
// original beginNew/validation order, the line budget and the copy catalogs.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const DIALOG = 'domains/concept/ManageTraysDialog.tsx';
const HOOK = 'domains/concept/useManageTraysState.ts';
const CHROME = 'domains/concept/ManageTraysChrome.tsx';
const LIST = 'domains/concept/ManageTraysList.tsx';
const DOCK = 'domains/concept/ManageTraysDock.tsx';
const PANELS = 'domains/concept/ManageTraysPanels.tsx';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|\bpending\b|not implemented|\bstub\b|\bADR\b|\bcontract\b|参考实现/i;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

test('the state hook is exported once and the window imports and uses it', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);

  assert.match(hook, /export function useManageTraysState\(/);
  assert.ok(dialog.includes("import { useManageTraysState } from './useManageTraysState.ts';"));
  assert.equal(dialog.split('useManageTraysState(').length - 1, 1, 'one hook call site in the window');
  assert.ok(dialog.includes('} = useManageTraysState();'));
  assert.ok(dialog.indexOf('} = useManageTraysState();') < dialog.indexOf('function selectTray(id: string): void {'),
    'the state hook is called before the window handlers');
  assert.ok(dialog.indexOf('function selectTray(id: string): void {') < dialog.indexOf('  return ('),
    'the window handlers stay before the rendered JSX');

  // The named export, host import path and self-gating stay in the window.
  assert.match(dialog, /export function ManageTraysDialog\(\)/);
  assert.match(dialog, /if \(!open\) return null;/);
  assert.match(dialog, /const open = useSyncExternalStore\(/);
  assert.ok(dialog.indexOf('function ManageTraysWindow()') < dialog.indexOf('export function ManageTraysDialog()'));
  assert.ok(dialog.indexOf('export function ManageTraysDialog()') < dialog.indexOf('const open = useSyncExternalStore('));
  assert.doesNotMatch(hook, /export function ManageTraysDialog\(/);
  assert.equal((hook.match(/export function useManageTraysState\(/g) ?? []).length, 1, 'hook export is declared once');
  const host = await readModule('domains/concept/ConceptToolbarsDialog.tsx');
  assert.match(host, /import \{ ManageTraysDialog \} from '\.\/ManageTraysDialog\.tsx';/);
  assert.match(host, /<ManageTraysDialog \/>/);

  // The hook renders nothing: no JSX, no views, no CSS side-effect import.
  assert.doesNotMatch(hook, /<\/[A-Za-z]/, 'the hook renders no JSX');
  assert.doesNotMatch(hook, /<ManageTrays/, 'the hook renders no window regions');
  assert.doesNotMatch(hook, /\.css['"]/, 'the hook mounts no stylesheet');
  for (const view of ['ManageTraysChrome', 'ManageTraysList', 'ManageTraysDock', 'ManageTraysPanels']) {
    assert.ok(!hook.includes(`./${view}`), `the hook does not import ${view}`);
  }
  assert.doesNotMatch(hook, /from ['"]\.\/ManageTraysDialog\.tsx['"]/, 'the hook does not import the window');
  for (const file of [
    'domains/concept/manage-trays-dialog.ts',
    'domains/concept/tray-layout.ts',
    'domains/concept/tray-storage.ts',
    'domains/concept/tray-names.ts',
    'domains/concept/ManageTraysChrome.tsx',
    'domains/concept/ManageTraysList.tsx',
    'domains/concept/ManageTraysDock.tsx',
    'domains/concept/ManageTraysPanels.tsx',
  ]) {
    assert.ok(!(await readModule(file)).includes('useManageTraysState'), `${file}: no cycle to the state hook`);
  }
  assert.ok(dialog.includes("import './concept-manage-trays.css';"));
  assert.ok(dialog.includes("import './concept-docked-trays.css';"));
});

test('the hook imports only its state boundary with explicit extensions and no IPC', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);

  assert.deepEqual(importSet(hook), [
    '../../context.ts',
    './manage-trays-dialog.ts',
    './tray-layout.ts',
    './tray-names.ts',
    'react',
  ]);
  for (const match of hook.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, `explicit extension for ${match[1]}`);
  }
  assert.doesNotMatch(hook, /^import ['"]/m, 'the hook has no side-effect import');
  assert.ok(hook.includes("import { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';"));
  assert.ok(hook.includes("import { useI18n } from '../../context.ts';"));
  assert.ok(hook.includes("from './manage-trays-dialog.ts';"));
  assert.ok(hook.includes("from './tray-layout.ts';"));
  assert.ok(hook.includes("import { suggestConceptTrayName } from './tray-names.ts';"));

  for (const [name, source] of [['window', dialog], ['hook', hook]] as const) {
    for (const forbidden of [
      '@tauri-apps', 'invoke(', 'cad_command', 'cad_set_', 'localStorage',
      'sessionStorage', 'createPortal', 'useShell',
    ]) {
      assert.ok(!source.includes(forbidden), `${name} must not contain ${forbidden}`);
    }
  }
  assert.doesNotMatch(hook, /^import ['"]/m, 'the hook has no side-effect import');
  // The window keeps its two stylesheet side-effect imports.
  assert.equal((dialog.match(/^import '\.\/[^']+\.css';$/gm) ?? []).length, 2);
  // Only strippable TypeScript: no enum or namespace syntax in either module.
  for (const [name, source] of [['window', dialog], ['hook', hook]] as const) {
    assert.doesNotMatch(source, /\benum\b/, `${name}: no enum`);
    assert.doesNotMatch(source, /\bnamespace\b/, `${name}: no namespace`);
  }
});

test('the hook owns the shared state, refs, store reads, memo and derived selection', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);

  for (const needle of [
    "const [newName, setNewName] = useState('');",
    'const [renameId, setRenameId] = useState<string | null>(null);',
    "const [renameName, setRenameName] = useState('');",
    'const [error, setError] = useState<string | null>(null);',
    'const firstCheckRef = useRef<HTMLInputElement | null>(null);',
    'const newInputRef = useRef<HTMLInputElement | null>(null);',
    'const renameInputRef = useRef<HTMLInputElement | null>(null);',
    'const deleteButtonRef = useRef<HTMLButtonElement | null>(null);',
    'const confirmRef = useRef<HTMLElement | null>(null);',
    'const confirmCancelRef = useRef<HTMLButtonElement | null>(null);',
    'const confirmPreviousFocusRef = useRef<HTMLElement | null>(null);',
    'const layout = useSyncExternalStore(',
    'const selectedId = useSyncExternalStore(',
    'const newInputOpen = useSyncExternalStore(',
    'const pendingDeleteId = useSyncExternalStore(',
    'const trays = layout.trays;',
    'const requestedCustom = selectedId === CONCEPT_DEFAULT_TRAY_ID',
    'const effectiveSelectedId = selectedId === CONCEPT_DEFAULT_TRAY_ID || requestedCustom !== undefined',
    'const selectedCustom = effectiveSelectedId === CONCEPT_DEFAULT_TRAY_ID',
    'const pendingDeleteTray = pendingDeleteId === null',
    'const deleteConfirmOpen = pendingDeleteTray !== undefined;',
    'const renameTray = renameId === null',
    'const rows = useMemo(',
    '() => manageTraysPanelRows(effectiveSelectedId),',
    '[layout, effectiveSelectedId],',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }

  assert.equal((hook.match(/\buseState(?:<|\()/g) ?? []).length, 4, 'hook owns four state cells');
  assert.equal((hook.match(/\buseRef(?:<|\()/g) ?? []).length, 7, 'hook owns seven refs');
  assert.equal((hook.match(/\buseEffect\(/g) ?? []).length, 8, 'hook owns eight effects');
  assert.equal((hook.match(/\buseSyncExternalStore\(/g) ?? []).length, 4, 'hook owns four store subscriptions');
  assert.equal((hook.match(/\buseMemo\(/g) ?? []).length, 1, 'hook owns the row memo');
  assert.equal((dialog.match(/\buseState(?:<|\()/g) ?? []).length, 0, 'window has no state cell');
  assert.equal((dialog.match(/\buseRef(?:<|\()/g) ?? []).length, 0, 'window has no ref');
  assert.equal((dialog.match(/\buseEffect\(/g) ?? []).length, 0, 'window has no effect');
  assert.equal((dialog.match(/\buseMemo\(/g) ?? []).length, 0, 'window has no memo');
  assert.equal((dialog.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'window keeps only the open flag');

  // The four store subscriptions preserve their original order and read the
  // live chrome-local stores, never a local copy.
  const layoutAt = hook.indexOf('const layout = useSyncExternalStore(');
  const selectedAt = hook.indexOf('const selectedId = useSyncExternalStore(');
  const newInputAt = hook.indexOf('const newInputOpen = useSyncExternalStore(');
  const pendingDeleteAt = hook.indexOf('const pendingDeleteId = useSyncExternalStore(');
  assert.ok(layoutAt > 0 && layoutAt < selectedAt && selectedAt < newInputAt && newInputAt < pendingDeleteAt);
  for (const storeRead of [
    'subscribeConceptTrayLayout,',
    'conceptTrayLayoutSnapshot,',
    'subscribeManageTraysSelection,',
    'manageTraysSelectedTrayId,',
    'subscribeManageTraysNewInput,',
    'manageTraysNewInputOpen,',
    'subscribeManageTraysDeleteConfirm,',
    'manageTraysDeleteConfirmTrayId,',
  ]) {
    assert.ok(hook.includes(storeRead), storeRead);
  }
});

test('the hook owns new/rename validation while the window keeps selection, dock and confirm wiring', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);

  for (const needle of [
    'function submitNew(): void {',
    'function submitRename(): void {',
    "const name = newName.trim();",
    "if (name === '') {",
    "t('concept.trays.name_required')",
    'if (conceptTrayNameTaken(name)) {',
    "t('concept.trays.name_taken')",
    'const id = createConceptTray(name);',
    'if (id === null) {',
    'closeManageTraysNewInput();',
    'setError(null);',
    'selectManageTraysTray(id);',
    'const name = renameName.trim();',
    'if (name === renameTray.name) {',
    'if (conceptTrayNameTaken(name) || !renameConceptTray(renameTray.id, name)) {',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.equal((hook.match(/createConceptTray\(/g) ?? []).length, 1);
  assert.equal((hook.match(/renameConceptTray\(/g) ?? []).length, 1);
  assert.doesNotMatch(dialog, /createConceptTray|renameConceptTray|conceptTrayNameTaken|suggestConceptTrayName/);
  assert.doesNotMatch(dialog, /concept\.trays\.name_(required|taken)/);

  // The window keeps the rendered wiring and the selection/dialog/dock actions.
  for (const needle of [
    'function selectTray(id: string): void {',
    'function beginNew(): void {',
    'function beginRename(): void {',
    'function beginDelete(): void {',
    'function confirmDelete(): void {',
    'function cancelNew(): void {',
    'function cancelRename(): void {',
    'function setSelectedTrayVisible(visible: boolean): void {',
    'function setSelectedTrayDock(dock: ConceptTrayDock): void {',
    'function setDefaultTrayDock(dock: ConceptDefaultTrayDock): void {',
    'function toggleTrayPanel(panelId: string, visible: boolean): void {',
    'selectManageTraysTray(id);',
    'openManageTraysNewInput();',
    'requestManageTraysDelete(selectedCustom.id);',
    'confirmManageTraysDelete()',
    'setConceptTrayVisible(selectedCustom.id, visible);',
    'setConceptTrayDock(selectedCustom.id, dock);',
    'setConceptDefaultTrayDock(dock);',
    'setConceptTrayPanel(effectiveSelectedId, panelId, visible);',
    "t('concept.trays.delete_failed')",
    'if (pendingDeleteTray === undefined) return;',
    'if (!confirmManageTraysDelete()) {',
    'onNew={beginNew}',
    'onRename={beginRename}',
    'onDelete={beginDelete}',
    'onSetVisible={setSelectedTrayVisible}',
    'onSetDock={setSelectedTrayDock}',
    'onSetDefaultDock={setDefaultTrayDock}',
    'onTogglePanel={toggleTrayPanel}',
    'onClick={confirmDelete}',
  ]) {
    assert.ok(dialog.includes(needle), needle);
  }
  assert.doesNotMatch(hook, /deleteConceptTray\(/);
  assert.doesNotMatch(dialog, /deleteConceptTray\(/);
  assert.doesNotMatch(hook, /requestManageTraysDelete|confirmManageTraysDelete|setConceptTrayVisible|setConceptTrayDock|setConceptTrayPanel|setConceptDefaultTrayDock/);
  assert.equal((dialog.match(/function beginNew\(\)/g) ?? []).length, 1);
  assert.equal((hook.match(/function beginNew\(\)/g) ?? []).length, 0);
});

test('the original beginNew, validation and effect ordering are preserved', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);

  // beginNew clears the armed delete, draft rename and error before opening
  // the inline form; the same call order stays in the window.
  const beginNew = dialog.slice(dialog.indexOf('function beginNew'), dialog.indexOf('function beginRename'));
  assert.match(beginNew, /cancelManageTraysDelete\(\);/);
  assert.match(beginNew, /setRenameId\(null\);/);
  assert.match(beginNew, /setError\(null\);/);
  assert.match(beginNew, /openManageTraysNewInput\(\);/);
  assert.ok(
    beginNew.indexOf('cancelManageTraysDelete()') < beginNew.indexOf('setRenameId(null)')
      && beginNew.indexOf('setRenameId(null)') < beginNew.indexOf('setError(null)')
      && beginNew.indexOf('setError(null)') < beginNew.indexOf('openManageTraysNewInput()'),
    'beginNew keeps its original call order',
  );

  // submitNew/submitRename keep validation before the store write and the
  // success cleanup after it.
  const submitNew = hook.slice(hook.indexOf('function submitNew'), hook.indexOf('function submitRename'));
  assert.ok(submitNew.indexOf("const name = newName.trim();") < submitNew.indexOf('conceptTrayNameTaken(name)'));
  assert.ok(submitNew.indexOf('conceptTrayNameTaken(name)') < submitNew.indexOf('createConceptTray(name)'));
  assert.ok(submitNew.indexOf('createConceptTray(name)') < submitNew.indexOf('closeManageTraysNewInput()'));
  assert.ok(submitNew.indexOf('closeManageTraysNewInput()') < submitNew.indexOf('selectManageTraysTray(id)'));
  const submitRename = hook.slice(hook.indexOf('function submitRename'));
  assert.ok(submitRename.indexOf('const name = renameName.trim();') < submitRename.indexOf('if (name === renameTray.name)'));
  assert.ok(submitRename.indexOf('if (name === renameTray.name)') < submitRename.indexOf('conceptTrayNameTaken(name) || !renameConceptTray'));
  assert.ok(submitRename.indexOf('conceptTrayNameTaken(name) || !renameConceptTray') < submitRename.indexOf('setRenameId(null);\n    setError(null);\n  }'));

  // Hook call order: i18n, stores, state, refs, derived rows, then the eight
  // effects in the original sequence.
  const order = [
    "const { t } = useI18n();",
    'const layout = useSyncExternalStore(',
    'const selectedId = useSyncExternalStore(',
    'const newInputOpen = useSyncExternalStore(',
    'const pendingDeleteId = useSyncExternalStore(',
    "const [newName, setNewName] = useState('');",
    'const [renameId, setRenameId] = useState<string | null>(null);',
    "const [renameName, setRenameName] = useState('');",
    'const [error, setError] = useState<string | null>(null);',
    'const firstCheckRef = useRef<HTMLInputElement | null>(null);',
    'const rows = useMemo(',
    'useEffect(() => {',
    "if (event.key === 'Tab' && deleteConfirmOpen) {",
    'firstCheckRef.current?.focus();',
    'setNewName(suggestConceptTrayName(t));',
    'if (newInputOpen) newInputRef.current?.focus();',
    'if (renameId !== null) renameInputRef.current?.focus();',
    'if (pendingDeleteId !== null && pendingDeleteTray === undefined) {',
    'confirmPreviousFocusRef.current = previous instanceof HTMLElement ? previous : null;',
    '}, [effectiveSelectedId]);',
  ];
  let previous = -1;
  for (const marker of order) {
    const at = hook.indexOf(marker);
    assert.ok(at > previous, `expected ${marker} after the previous marker`);
    previous = at;
  }
  for (const deps of [
    '}, [deleteConfirmOpen]);',
    '}, []);',
    '}, [newInputOpen]);',
    '}, [renameId]);',
    '}, [pendingDeleteId, pendingDeleteTray]);',
    '}, [effectiveSelectedId]);',
  ]) {
    assert.ok(hook.includes(deps), deps);
  }
  assert.equal((hook.match(/\}, \[deleteConfirmOpen\]\);/g) ?? []).length, 2);
  assert.equal((hook.match(/\}, \[newInputOpen\]\);/g) ?? []).length, 2);

  // Focus/keyboard rules keep their guards.
  for (const needle of [
    "window.addEventListener('keydown', onKeyDown, true);",
    "window.removeEventListener('keydown', onKeyDown, true);",
    "if (event.key !== 'Escape' || event.isComposing) return;",
    "if (target instanceof HTMLElement && target.dataset.conceptTrayEdit === 'true') return;",
    'event.preventDefault();',
    'event.stopPropagation();',
    "if (event.key === 'Tab' && deleteConfirmOpen) {",
    'const focusable = Array.from(dialog.querySelectorAll<HTMLButtonElement>(\'button:not([disabled])\'));',
    'const fallback = deleteButtonRef.current !== null && !deleteButtonRef.current.disabled',
    'if (focusable !== null && focusable.isConnected) focusable.focus();',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
});

test('the split files stay in their line bands, render the same DOM and carry no brand copy', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);
  const chrome = await readModule(CHROME);
  const list = await readModule(LIST);
  const dock = await readModule(DOCK);
  const panels = await readModule(PANELS);

  const dialogLines = physicalLines(dialog);
  const hookLines = physicalLines(hook);
  assert.ok(dialogLines >= 280 && dialogLines <= 360, `ManageTraysDialog.tsx is ${dialogLines} lines`);
  assert.ok(hookLines > 0 && hookLines <= 1000, `useManageTraysState.ts is ${hookLines} lines`);
  for (const [name, source] of [
    ['ManageTraysChrome.tsx', chrome],
    ['ManageTraysList.tsx', list],
    ['ManageTraysDock.tsx', dock],
    ['ManageTraysPanels.tsx', panels],
  ] as const) {
    const lines = physicalLines(source);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }

  for (const [name, source] of [
    ['ManageTraysDialog.tsx', dialog],
    ['useManageTraysState.ts', hook],
    ['ManageTraysChrome.tsx', chrome],
    ['ManageTraysList.tsx', list],
    ['ManageTraysDock.tsx', dock],
    ['ManageTraysPanels.tsx', panels],
  ] as const) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }

  // The window still renders the regions and the nested delete confirmation in
  // their original document order.
  for (const needle of [
    'className="concept-manage-trays-layer"',
    'className="concept-manage-trays"',
    'role="dialog"',
    'aria-modal="true"',
    'aria-labelledby="concept-manage-trays-title"',
    '<ManageTraysTitlebar onClose={closeManageTraysDialog} />',
    '<ManageTraysList',
    '<ManageTraysDock',
    '<ManageTraysPanels',
    '<ManageTraysActions',
    'className="concept-manage-trays__confirm-layer"',
    'role="alertdialog"',
    'aria-labelledby="concept-manage-trays-delete-title"',
    'aria-describedby="concept-manage-trays-delete-message"',
    'ref={confirmRef}',
    'ref={confirmCancelRef}',
    'onClick={cancelManageTraysDelete}',
    "t('concept.trays.delete_confirm_message', { name: pendingDeleteTray.name })",
    "t('concept.trays.delete_confirm_title')",
    "t('concept.trays.delete_confirm')",
    "t('concept.trays.delete_cancel')",
  ]) {
    assert.ok(dialog.includes(needle), needle);
  }
  assert.ok(dialog.indexOf('<ManageTraysTitlebar') < dialog.indexOf('<ManageTraysList'));
  assert.ok(dialog.indexOf('<ManageTraysList') < dialog.indexOf('<ManageTraysDock'));
  assert.ok(dialog.indexOf('<ManageTraysDock') < dialog.indexOf('<ManageTraysPanels'));
  assert.ok(dialog.indexOf('<ManageTraysPanels') < dialog.indexOf('<ManageTraysActions'));
  assert.ok(dialog.indexOf('<ManageTraysActions') < dialog.indexOf('concept-manage-trays__confirm-layer'));

  // Every copy key the two modules render exists in both catalogs.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set<string>();
  for (const source of [dialog, hook]) {
    for (const match of source.matchAll(/t\('([^']+)'/g)) keys.add(match[1]);
  }
  for (const key of [
    'concept.trays.name_required',
    'concept.trays.name_taken',
    'concept.trays.delete_failed',
    'concept.trays.delete_confirm_title',
    'concept.trays.delete_confirm_message',
    'concept.trays.delete_confirm',
    'concept.trays.delete_cancel',
    'concept.trays.dialogs',
  ]) {
    assert.ok(keys.has(key), `the split keeps t('${key}')`);
  }
  for (const key of keys) {
    assert.ok(key.startsWith('concept.trays.'), key);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
});
