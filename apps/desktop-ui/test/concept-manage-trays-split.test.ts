// Concept Manage Trays dialog split structure (round 181, state hook round 194).
//
// `useManageTraysState` keeps every shared state owner, the four store
// subscriptions, the draft names, the focus refs, the keyboard handling and
// the new/rename validation; the window keeps the rendered regions, the
// delete confirmation, the selection/dock handlers and the export. The tray
// list, dock controls, panel checklist and chrome live in display-only
// siblings; this suite pins that boundary, the named exports, the rendered
// DOM contract, the exact import sets, the no-cycle rule, the state ownership
// and the line headroom so no view grows back into the window or writes the
// shared stores directly.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { BANNED, CHROME, DIALOG, DOCK, HOOK, LIST, PANELS, VIEW_NAMES, importSet, physicalLines } from "./window-keeps.ts";

test('the views are display-only and the state hook keeps every shared owner and handler', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);
  const chrome = await readModule(CHROME);
  const list = await readModule(LIST);
  const dock = await readModule(DOCK);
  const panels = await readModule(PANELS);
  const views = [['chrome', chrome], ['list', list], ['dock', dock], ['panels', panels]] as const;

  // No hooks, state, refs, stores, shell, commands, IPC, storage, listeners or
  // global DOM access in any view.
  for (const [name, source] of views) {
    assert.equal((source.match(/\buseState(?:<|\()/g) ?? []).length, 0, `${name}: no state`);
    assert.equal((source.match(/\buseEffect\(/g) ?? []).length, 0, `${name}: no effects`);
    assert.equal((source.match(/\buseRef(?:<|\()/g) ?? []).length, 0, `${name}: no refs`);
    assert.doesNotMatch(source, /\buse(SyncExternalStore|Memo|Reducer|Callback|LayoutEffect)\b/);
    for (const forbidden of [
      'useShell', 'invoke(', 'cad_command', 'cad_set_', 'localStorage',
      'sessionStorage', 'createPortal', 'addEventListener', 'window.', 'document.',
      'setNewName', 'setRenameId', 'setRenameName', 'setError',
      'setConceptTrayVisible', 'setConceptTrayDock', 'setConceptDefaultTrayDock',
      'setConceptTrayPanel', 'createConceptTray', 'renameConceptTray',
      'requestManageTraysDelete', 'confirmManageTraysDelete', 'cancelManageTraysDelete',
      'selectManageTraysTray', 'subscribeManageTrays', 'subscribeConceptTrayLayout',
      'manageTraysPanelRows', 'conceptTrayLayoutSnapshot',
    ]) {
      assert.ok(!source.includes(forbidden), `${name} must not contain ${forbidden}`);
    }
  }

  // The state hook owns every shared state owner, effect, ref and store read.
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
    'const effectiveSelectedId = selectedId === CONCEPT_DEFAULT_TRAY_ID || requestedCustom !== undefined',
    'const selectedCustom = effectiveSelectedId === CONCEPT_DEFAULT_TRAY_ID',
    'const pendingDeleteTray = pendingDeleteId === null',
    'const deleteConfirmOpen = pendingDeleteTray !== undefined;',
    'function submitNew(): void {',
    'function submitRename(): void {',
    'createConceptTray(name)',
    'renameConceptTray(renameTray.id, name)',
    'suggestConceptTrayName(t)',
    "conceptTrayNameTaken(name)",
    'window.addEventListener(\'keydown\', onKeyDown, true);',
    "window.removeEventListener('keydown', onKeyDown, true);",
    "if (event.key === 'Tab' && deleteConfirmOpen) {",
    "dialog.querySelectorAll<HTMLButtonElement>('button:not([disabled])')",
    "if (event.key !== 'Escape' || event.isComposing) return;",
    "if (target instanceof HTMLElement && target.dataset.conceptTrayEdit === 'true') return;",
    'firstCheckRef.current?.focus();',
    'previous.isConnected) previous.focus()',
    'setNewName(suggestConceptTrayName(t));',
    'newInputRef.current?.focus();',
    'renameInputRef.current?.focus();',
    'if (pendingDeleteId !== null && pendingDeleteTray === undefined) {',
    'confirmPreviousFocusRef.current = previous instanceof HTMLElement ? previous : null;',
    'confirmCancelRef.current?.focus();',
    'const fallback = deleteButtonRef.current !== null && !deleteButtonRef.current.disabled',
    'if (focusable !== null && focusable.isConnected) focusable.focus();',
    'if (name === \'\') {',
    "t('concept.trays.name_required')",
    "t('concept.trays.name_taken')",
    'if (name === renameTray.name) {',
    'if (conceptTrayNameTaken(name) || !renameConceptTray(renameTray.id, name)) {',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }

  // The window keeps the rendered wiring and the selection/dock/delete handlers.
  for (const needle of [
    'const open = useSyncExternalStore(',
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
    'closeManageTraysDialog();',
    'cancelManageTraysDelete();',
    'closeManageTraysNewInput();',
    "t('concept.trays.delete_failed')",
    'if (pendingDeleteTray === undefined) return;',
    'if (!confirmManageTraysDelete()) {',
  ]) {
    assert.ok(dialog.includes(needle), needle);
  }

  // The confirmation stays a nested modal step inside the window.
  for (const needle of [
    'className="concept-manage-trays__confirm-layer"',
    'role="alertdialog"',
    'ref={confirmRef}',
    'aria-labelledby="concept-manage-trays-delete-title"',
    'aria-describedby="concept-manage-trays-delete-message"',
    'ref={confirmCancelRef}',
    'onClick={cancelManageTraysDelete}',
    'onClick={confirmDelete}',
    "t('concept.trays.delete_confirm_message', { name: pendingDeleteTray.name })",
  ]) {
    assert.ok(dialog.includes(needle), needle);
  }
  assert.doesNotMatch(dialog, /deleteConceptTray\(/);
  assert.doesNotMatch(hook, /deleteConceptTray\(/);

  assert.equal((dialog.match(/\buseState(?:<|\()/g) ?? []).length, 0, 'the window owns no state');
  assert.equal((dialog.match(/\buseRef(?:<|\()/g) ?? []).length, 0, 'the window owns no ref');
  assert.equal((dialog.match(/\buseEffect\(/g) ?? []).length, 0, 'the window owns no effect');
  assert.equal((dialog.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'the open flag stays in the window');
  assert.equal((dialog.match(/\buseMemo\(/g) ?? []).length, 0, 'the window owns no memo');
  assert.equal((hook.match(/\buseState(?:<|\()/g) ?? []).length, 4, 'four state owners in the hook');
  assert.equal((hook.match(/\buseRef(?:<|\()/g) ?? []).length, 7, 'seven focus/input refs in the hook');
  assert.equal((hook.match(/\buseEffect\(/g) ?? []).length, 8, 'eight effects in the hook');
  assert.equal((hook.match(/\buseSyncExternalStore\(/g) ?? []).length, 4, 'four store reads in the hook');
  assert.equal((hook.match(/\buseMemo\(/g) ?? []).length, 1, 'the row memo in the hook');

  const total = (regex: RegExp): number =>
    [dialog, hook, chrome, list, dock, panels].reduce((sum, source) => sum + (source.match(regex) ?? []).length, 0);
  assert.equal(total(/\buseState(?:<|\()/g), 4, 'the split keeps exactly the four existing dialog state components');
  assert.equal(total(/\buseRef(?:<|\()/g), 7, 'the split keeps exactly the seven existing refs');
  assert.equal(total(/\buseEffect\(/g), 8, 'the split keeps exactly the eight existing effects');
  assert.equal(total(/\buseSyncExternalStore\(/g), 5, 'the split keeps exactly the five existing store reads');
  assert.equal(total(/\buseMemo\(/g), 1, 'the split keeps exactly the one existing memo');
});

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);
  const chrome = await readModule(CHROME);
  const list = await readModule(LIST);
  const dock = await readModule(DOCK);
  const panels = await readModule(PANELS);

  const dialogLines = physicalLines(dialog);
  assert.ok(dialogLines >= 280 && dialogLines <= 360, `ManageTraysDialog.tsx is ${dialogLines} lines`);
  for (const [name, source] of [
    ['useManageTraysState.ts', hook],
    ['ManageTraysChrome.tsx', chrome],
    ['ManageTraysList.tsx', list],
    ['ManageTraysDock.tsx', dock],
    ['ManageTraysPanels.tsx', panels],
  ] as const) {
    const lines = physicalLines(source);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
  assert.ok(dialogLines < 1000, 'window body under the code-file ceiling');

  const sources = [
    ['ManageTraysDialog.tsx', dialog],
    ['useManageTraysState.ts', hook],
    ['ManageTraysChrome.tsx', chrome],
    ['ManageTraysList.tsx', list],
    ['ManageTraysDock.tsx', dock],
    ['ManageTraysPanels.tsx', panels],
  ] as const;
  for (const [name, source] of sources) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }

  // Every literal copy key the six modules render exists in both catalogs.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set<string>();
  for (const [, source] of sources) {
    for (const match of source.matchAll(/t\('([^']+)'/g)) keys.add(match[1]);
  }
  assert.ok(keys.size > 0, 'the dialog renders catalog copy');
  for (const key of [
    'concept.trays.title',
    'concept.trays.trays',
    'concept.trays.dialogs',
    'concept.trays.default_tray',
    'concept.trays.new',
    'concept.trays.rename',
    'concept.trays.delete',
    'concept.trays.close',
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

  // The dynamic dock and panel label keys also exist in both catalogs.
  const dockKeys = [...new Set([...dock.matchAll(/labelKey: '([^']+)'/g)].map(match => match[1]))].sort();
  assert.deepEqual(dockKeys, [
    'concept.trays.dock_float',
    'concept.trays.dock_left',
    'concept.trays.dock_right',
  ]);
  for (const key of dockKeys) {
    assert.ok((zh[key] ?? '').trim().length > 0, `zh-CN ${key}`);
    assert.ok((en[key] ?? '').trim().length > 0, `en ${key}`);
  }
});
