// Concept Toolbars dialog split structure (round 180).
//
// The Toolbars window binds the shared state hook (round 192 moved the state
// owners, both store subscriptions, the editor draft, keyboard/focus effects
// and custom-toolbar writes into `useToolbarsDialogState.ts`), keeps the save
// and cancel funnel wiring, and renders the toolbar list and editor modal from
// their display-only modules. This suite pins that boundary, the named
// exports, the exact import sets and the no-cycle rule so neither view grows
// back into the window or writes shared state directly.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const DIALOG = 'domains/concept/ConceptToolbarsDialog.tsx';
const HOOK = 'domains/concept/useToolbarsDialogState.ts';
const LIST = 'domains/concept/ToolbarsDialogList.tsx';
const EDITOR = 'domains/concept/ToolbarsDialogEditor.tsx';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

test('the Toolbars window keeps its public entry and mounts the extracted list and editor', async () => {
  const dialog = await readModule(DIALOG);
  const list = await readModule(LIST);
  const editor = await readModule(EDITOR);

  // The host keeps both named exports and the shell still reaches it through
  // the same module path.
  assert.match(dialog, /export function ConceptToolbarsDialog\(\)/);
  assert.match(dialog, /export function ConceptDialogs\(\)/);
  const shell = await readModule('shell/ShellChrome.tsx');
  assert.match(shell, /import \{ ConceptDialogs \} from '\.\.\/domains\/concept\/ConceptToolbarsDialog\.tsx';/);
  assert.match(shell, /<ConceptDialogs \/>/);

  // Both views are imported by name, rendered once, and no longer defined in
  // the window module.
  assert.ok(dialog.includes("import { ToolbarsDialogList } from './ToolbarsDialogList.tsx';"));
  assert.ok(dialog.includes("import { ToolbarsDialogEditor } from './ToolbarsDialogEditor.tsx';"));
  assert.equal(dialog.split('<ToolbarsDialogList').length - 1, 1, 'one list render site');
  assert.equal(dialog.split('<ToolbarsDialogEditor').length - 1, 1, 'one editor render site');
  assert.doesNotMatch(dialog, /export function ToolbarsDialogList\(/);
  assert.doesNotMatch(dialog, /export function ToolbarsDialogEditor\(/);
  assert.match(list, /export function ToolbarsDialogList\(/);
  assert.match(editor, /export function ToolbarsDialogEditor\(/);

  // The window keeps the stylesheet and the one-way import boundary.
  assert.ok(dialog.includes("import './toolbars-dialog.css';"), 'the window keeps the stylesheet');
  assert.ok(!list.includes('toolbars-dialog.css'), 'the list relies on the window stylesheet');
  assert.ok(!editor.includes('toolbars-dialog.css'), 'the editor relies on the window stylesheet');
  assert.ok(!list.includes('ToolbarsDialogEditor'), 'the list does not mount the editor');
  assert.ok(!editor.includes('ToolbarsDialogList'), 'the editor does not mount the list');
  assert.doesNotMatch(list, /from ['"][^'"]*ConceptToolbarsDialog[^'"]*['"]/);
  assert.doesNotMatch(editor, /from ['"][^'"]*ConceptToolbarsDialog[^'"]*['"]/);
});

test('the list view keeps the real toolbar rows, visibility toggles and actions', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);
  const list = await readModule(LIST);

  for (const needle of [
    'className="concept-toolbars__list"',
    "aria-label={t('concept.toolbars.list_label')}",
    '{builtinRows.map(row => {',
    '{customRows.map(row => {',
    'const checkboxId = `concept-toolbars-check-${row.id}`;',
    "const rowSelected = selected?.kind === 'builtin' && selected.id === row.id;",
    "const rowSelected = selected?.kind === 'custom' && selected.id === row.id;",
    'className={`concept-toolbars__row${rowSelected ? \' is-selected\' : \'\'}`}',
    'onPointerDown={() => onSelectBuiltin(row.id)}',
    'onPointerDown={() => onSelectCustom(row.id)}',
    'id={checkboxId}',
    'type="checkbox"',
    'className="concept-toolbars__check"',
    'checked={row.visible}',
    'onFocus={() => onSelectBuiltin(row.id)}',
    'onFocus={() => onSelectCustom(row.id)}',
    'onToggleBuiltin(row.id, event.target.checked);',
    'onToggleCustom(row.id, event.target.checked);',
    'htmlFor={checkboxId}',
    'className="concept-toolbars__check-label"',
    '{t(row.labelKey)}',
    '{row.name}',
    'className="concept-toolbars__actions"',
    'className="concept-toolbars__button concept-toolbars__button--reset"',
    "title={t('concept.toolbars.reset_hint')}",
    'disabled={!selectedIsHidden}',
    'onClick={onResetSelected}',
    "t('concept.toolbars.reset')",
    'onClick={onResetAll}',
    "t('concept.toolbars.reset_all')",
    'onClick={onNew}',
    "t('concept.toolbars.new')",
    "title={canManageCustom ? undefined : t('concept.toolbars.select_custom_hint')}",
    "aria-describedby={canManageCustom ? undefined : 'concept-toolbars-custom-hint'}",
    'disabled={!canManageCustom}',
    'onClick={onRename}',
    "t('concept.toolbars.rename')",
    'onClick={onEditTools}',
    "t('concept.toolbars.edit_tools')",
    'onClick={onDelete}',
    "t('concept.toolbars.delete')",
    'id="concept-toolbars-custom-hint"',
    'className="sr-only"',
  ]) {
    assert.ok(list.includes(needle), needle);
  }

  // The window binds the shared rows and every callback explicitly.
  for (const needle of [
    'builtinRows={builtinRows}',
    'customRows={customRows}',
    'selected={selected}',
    'selectedIsHidden={selectedIsHidden}',
    'canManageCustom={canManageCustom}',
    'onSelectBuiltin={selectBuiltinToolbar}',
    'onToggleBuiltin={toggleBuiltinToolbar}',
    'onSelectCustom={selectCustomToolbar}',
    'onToggleCustom={toggleCustomToolbar}',
    'onResetSelected={resetSelected}',
    'onResetAll={resetAllToolbars}',
    'onNew={openNew}',
    'onRename={openRename}',
    'onEditTools={openEditTools}',
    'onDelete={openDelete}',
  ]) {
    assert.ok(dialog.includes(needle), needle);
  }
  assert.match(hook, /const builtinRows = CONCEPT_TOOLBAR_CHOICES\.map\(choice => \(\{/);
  assert.match(hook, /visible: conceptToolbarVisible\(choice\.id\)/);
  assert.match(hook, /const customRows = custom\.toolbars\.map\(toolbar => \(\{/);
  assert.match(hook, /visible: isCustomToolbarVisible\(toolbar\.id\)/);

  // The list itself never reads either store.
  for (const forbidden of [
    'CONCEPT_TOOLBAR_CHOICES',
    'conceptToolbarVisible',
    'isCustomToolbarVisible',
    'customToolbarsSnapshot',
    'conceptToolbarPrefsSnapshot',
    'useSyncExternalStore',
  ]) {
    assert.ok(!list.includes(forbidden), `list must not own ${forbidden}`);
  }
});

test('the editor view keeps the real custom-toolbar editor DOM and callbacks', async () => {
  const dialog = await readModule(DIALOG);
  const editor = await readModule(EDITOR);

  for (const needle of [
    'className="concept-toolbars__modal-layer"',
    'onPointerDown={onLayerPointerDown}',
    'ref={editorRef}',
    'tabIndex={-1}',
    'className="concept-toolbars__modal"',
    'role="dialog"',
    'aria-modal="true"',
    'aria-labelledby="concept-toolbars-editor-title"',
    '<h3 id="concept-toolbars-editor-title" className="concept-toolbars__modal-title">',
    "t('concept.toolbars.new_title')",
    "t('concept.toolbars.edit_tools_title')",
    "t('concept.toolbars.rename_title')",
    "t('concept.toolbars.delete_title')",
    "t('concept.toolbars.delete_message', { name: editor.name })",
    'className="concept-toolbars__field"',
    'className="concept-toolbars__field-label"',
    "t('concept.toolbars.name_label')",
    'ref={inputRef}',
    'type="text"',
    'className="concept-toolbars__input"',
    'value={editor.name}',
    'maxLength={64}',
    "placeholder={t('concept.toolbars.name_placeholder')}",
    'onChange={event => onNameChange(event.target.value)}',
    'onKeyDown={onNameKeyDown}',
    'className="concept-toolbars__tool-fieldset"',
    "t('concept.toolbars.tools_label')",
    "t('concept.toolbars.tools_hint')",
    'className="concept-toolbars__tool-list"',
    'CONCEPT_CUSTOM_TOOLBAR_TOOLS.map(tool => (',
    'className="concept-toolbars__tool-option"',
    'checked={editor.tools.includes(tool.id)}',
    'onChange={() => onToggleTool(tool.id)}',
    'itemLabel(t, tool.item)',
    "t('concept.toolbars.order_label')",
    "t('concept.toolbars.order_hint')",
    'orderedTools.length === 0',
    "t('concept.toolbars.order_empty')",
    'className="concept-toolbars__order-list"',
    'orderedTools.map((id, index, list) => {',
    'const item = customToolbarToolItem(id);',
    'if (item === null) return null;',
    'const label = itemLabel(t, item);',
    'className="concept-toolbars__order-row"',
    'className="concept-toolbars__order-name"',
    'title={label}',
    'className="concept-toolbars__order-button"',
    'aria-label={`${t(\'concept.toolbars.move_up\')} ${label}`}',
    'aria-label={`${t(\'concept.toolbars.move_down\')} ${label}`}',
    "title={t('concept.toolbars.move_up')}",
    "title={t('concept.toolbars.move_down')}",
    'disabled={index === 0}',
    'disabled={index === list.length - 1}',
    "onClick={() => onMoveTool(id, 'up')}",
    "onClick={() => onMoveTool(id, 'down')}",
    'errorText !== null',
    'className="concept-toolbars__error"',
    'role="alert"',
    '{errorText}',
    'className="concept-toolbars__modal-actions"',
    'onClick={onCancel}',
    "t('concept.toolbars.cancel')",
    'onClick={onSubmit}',
    "t('concept.toolbars.create')",
    "t('concept.toolbars.save')",
    "t('concept.toolbars.delete_confirm')",
  ]) {
    assert.ok(editor.includes(needle), needle);
  }

  for (const needle of [
    'editor={editor}',
    'orderedTools={orderedTools}',
    'errorText={editorError !== null ? customToolbarErrorText(t, editorError) : null}',
    'editorRef={editorRef}',
    'inputRef={editorInputRef}',
    'onCancel={closeEditor}',
    'onSubmit={submitEditor}',
    'onNameChange={changeEditorName}',
    'onNameKeyDown={onEditorNameKeyDown}',
    'onToggleTool={toggleEditorTool}',
    'onMoveTool={shiftEditorTool}',
    'onLayerPointerDown={onEditorLayerPointerDown}',
  ]) {
    assert.ok(dialog.includes(needle), needle);
  }
});

test('the split views import only their display boundary and have no cycle back', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);
  const list = await readModule(LIST);
  const editor = await readModule(EDITOR);

  assert.deepEqual(importSet(list), [
    '../../context.ts',
    './toolbar-prefs.ts',
  ]);
  assert.deepEqual(importSet(editor), [
    '../../context.ts',
    '../../ribbon/ribbon-model.ts',
    './custom-toolbars.ts',
    'react',
  ]);

  for (const [name, source] of [['list', list], ['editor', editor]] as const) {
    for (const match of source.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
      assert.match(match[1], /\.(ts|tsx)$/, `${name}: explicit ${match[1]}`);
    }
    assert.doesNotMatch(source, /^import ['"]/m, `${name}: no side-effect import`);
    assert.doesNotMatch(source, /useI18n\(\).*store/);
  }
  assert.ok(list.includes("import { useI18n } from '../../context.ts';"));
  assert.ok(list.includes("import type { ConceptToolbarId } from './toolbar-prefs.ts';"));
  assert.doesNotMatch(list, /^import \{[^}]*\} from ['"]\.\/toolbar-prefs\.ts['"]/m,
    'the list only imports the row-id type from the prefs helper');
  assert.ok(editor.includes("import { useI18n } from '../../context.ts';"));
  assert.ok(editor.includes("import { itemLabel } from '../../ribbon/ribbon-model.ts';"));
  assert.ok(editor.includes('CONCEPT_CUSTOM_TOOLBAR_TOOLS,'));
  assert.ok(editor.includes('customToolbarToolItem,'));
  assert.ok(editor.includes("import type { CustomToolbarToolMove } from './custom-toolbars.ts';"));
  assert.ok(editor.includes("import type { KeyboardEvent, PointerEvent, RefObject } from 'react';"));
  assert.doesNotMatch(editor, /^import \{[^}]*\} from ['"]react['"]/m,
    'the editor only imports types from react');

  // No helper, store or sibling imports either view back.
  for (const file of [
    'domains/concept/dialogs.ts',
    'domains/concept/toolbar-prefs.ts',
    'domains/concept/custom-toolbars.ts',
    'ribbon/ribbon-model.ts',
  ]) {
    const source = await readModule(file);
    assert.ok(!source.includes('ToolbarsDialogList'), `${file}: no cycle to the list`);
    assert.ok(!source.includes('ToolbarsDialogEditor'), `${file}: no cycle to the editor`);
  }
  assert.match(dialog, /import \{ ToolbarsDialogList \} from '\.\/ToolbarsDialogList\.tsx';/);
  assert.match(dialog, /import \{ ToolbarsDialogEditor \} from '\.\/ToolbarsDialogEditor\.tsx';/);
  assert.match(hook, /import type \{ ToolbarsDialogSelection \} from '\.\/ToolbarsDialogList\.tsx';/);
  assert.match(hook, /import type \{ ToolbarsDialogEditorState \} from '\.\/ToolbarsDialogEditor\.tsx';/);
});

test('the views are display-only and the window keeps every state owner and handler', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);
  const list = await readModule(LIST);
  const editor = await readModule(EDITOR);

  // No hooks, state, refs, stores, shell, commands, IPC, storage, listeners or
  // global DOM access in either view.
  for (const [name, source] of [['list', list], ['editor', editor]] as const) {
    assert.equal((source.match(/\buseState(?:<|\()/g) ?? []).length, 0, `${name}: no state`);
    assert.equal((source.match(/\buseEffect\(/g) ?? []).length, 0, `${name}: no effects`);
    assert.equal((source.match(/\buseRef(?:<|\()/g) ?? []).length, 0, `${name}: no refs`);
    assert.doesNotMatch(source, /\buse(SyncExternalStore|Memo|Reducer|Callback|LayoutEffect)\b/);
    for (const forbidden of [
      'useShell', 'shell.', 'invoke(', 'cad_command', 'cad_set_', 'localStorage',
      'sessionStorage', 'createPortal', 'addEventListener', 'window.', 'document.',
      'setEditor', 'setSelected(', 'setTab', 'setEditorError',
      'setConceptToolbarVisible', 'setCustomToolbarVisible',
      'setConceptToolbarLargeIcons', 'setConceptToolbarTooltips',
      'resetConceptToolbarVisibility', 'resetCustomToolbarVisibility',
      'createCustomToolbar', 'renameCustomToolbar', 'deleteCustomToolbar',
      'setCustomToolbarTools', 'moveEditorTool', 'orderedEditorTools',
      'subscribeCustomToolbars', 'customToolbarsSnapshot',
      'subscribeConceptToolbarPrefs', 'conceptToolbarPrefsSnapshot',
    ]) {
      assert.ok(!source.includes(forbidden), `${name} must not contain ${forbidden}`);
    }
  }

  // Every shared state owner, effect, ref, store read and store write is
  // owned by the state hook; the window keeps the binding and the markup.
  for (const needle of [
    "const [tab, setTab] = useState<ToolbarsDialogTabId>('toolbars');",
    'const [selected, setSelected] = useState<Selection | null>(null);',
    'const [editor, setEditor] = useState<EditorState | null>(null);',
    'const [editorError, setEditorError] = useState<CustomToolbarError | null>(null);',
    'const tabRefs = useRef<Record<ToolbarsDialogTabId, HTMLButtonElement | null>>({ toolbars: null, options: null });',
    'const dialogRef = useRef<HTMLElement | null>(null);',
    'const editorRef = useRef<HTMLElement | null>(null);',
    'const editorInputRef = useRef<HTMLInputElement | null>(null);',
    'const editorReturnFocusRef = useRef<HTMLElement | null>(null);',
    'const prefs = useSyncExternalStore(',
    'const custom = useSyncExternalStore(',
    'const editorMode = editor?.mode ?? null;',
    'function closeEditor(): void {',
    'function onEditorNameKeyDown(event: ReactKeyboardEvent<HTMLInputElement>): void {',
    'function onEditorLayerPointerDown(event: ReactPointerEvent<HTMLDivElement>): void {',
    'function selectBuiltinToolbar(id: ConceptToolbarId): void {',
    'function toggleBuiltinToolbar(id: ConceptToolbarId, checked: boolean): void {',
    'function selectCustomToolbar(id: string): void {',
    'function toggleCustomToolbar(id: string, checked: boolean): void {',
    'function resetSelected(): void {',
    'function resetAllToolbars(): void {',
    'function openEditor(next: EditorState): void {',
    'function openNew(): void {',
    'function openRename(): void {',
    'function openEditTools(): void {',
    'function openDelete(): void {',
    'function changeEditorName(name: string): void {',
    'function toggleEditorTool(id: string): void {',
    'function shiftEditorTool(id: string, direction: CustomToolbarToolMove): void {',
    'function submitEditor(): void {',
    'setConceptToolbarVisible(id, checked);',
    'setCustomToolbarVisible(id, checked);',
    'setConceptToolbarVisible(selected.id, true);',
    'setCustomToolbarVisible(selected.id, true);',
    'resetConceptToolbarVisibility();',
    'resetCustomToolbarVisibility();',
    'createCustomToolbar(editor.name, tools)',
    'renameCustomToolbar(editor.id, editor.name)',
    'deleteCustomToolbar(editor.id)',
    'setCustomToolbarTools(editor.id, tools)',
    'moveEditorTool(current.tools, id, direction)',
    'orderedEditorTools(editor.tools)',
    'setConceptToolbarVisible(selected.id, true)',
    "window.addEventListener('keydown', onKeyDown, true);",
    "if (event.key !== 'Escape' || event.isComposing) return;",
    'if (editor !== null) closeEditor();',
    'else closeConceptToolbarsDialog();',
    'tabRefs.current.toolbars?.focus();',
    'editorRef.current?.focus();',
    'editorInputRef.current?.focus();',
    'if (target instanceof HTMLElement && target.isConnected) target.focus();',
    'if (event.key === \'Enter\') {',
    'event.preventDefault();',
    'submitEditor();',
    'if (event.target === event.currentTarget) closeEditor();',
    'visible: conceptToolbarVisible(choice.id),',
    'visible: isCustomToolbarVisible(toolbar.id),',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }

  // The window keeps the error mapping, the ordered-tool render slice, the
  // options-page setters and the host's open flag plus flush effect.
  for (const needle of [
    'function customToolbarErrorText(t: Translator, error: CustomToolbarError): string {',
    'const orderedTools = editor !== null && (editor.mode === \'new\' || editor.mode === \'tools\')',
    'setConceptToolbarLargeIcons(false)',
    'setConceptToolbarLargeIcons(true)',
    'setConceptToolbarTooltips(event.target.checked)',
    'const open = useSyncExternalStore(',
  ]) {
    assert.ok(dialog.includes(needle), needle);
  }
  assert.ok(dialog.includes('} = useToolbarsDialogState();'), 'the window binds the state hook');
  assert.equal(dialog.split('useToolbarsDialogState(').length - 1, 1, 'one state hook call site');
  assert.ok(!dialog.includes('export function useToolbarsDialogState('), 'the hook is not redefined');

  assert.equal((dialog.match(/\buseState(?:<|\()/g) ?? []).length, 0, 'the window keeps no state hooks');
  assert.equal((dialog.match(/\buseRef(?:<|\()/g) ?? []).length, 0, 'the window keeps no refs');
  assert.equal((dialog.match(/\buseEffect\(/g) ?? []).length, 1, 'the window keeps only the host flush');
  assert.equal((dialog.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'the window keeps only the open flag');
  assert.equal((hook.match(/\buseState(?:<|\()/g) ?? []).length, 4, 'four dialog state owners in the hook');
  assert.equal((hook.match(/\buseRef(?:<|\()/g) ?? []).length, 5, 'five focus/editor refs in the hook');
  assert.equal((hook.match(/\buseEffect\(/g) ?? []).length, 3, 'Escape and both focus effects in the hook');
  assert.equal((hook.match(/\buseSyncExternalStore\(/g) ?? []).length, 2, 'both store reads in the hook');
  assert.equal(
    (dialog.match(/\buseState(?:<|\()/g) ?? []).length
      + (hook.match(/\buseState(?:<|\()/g) ?? []).length
      + (list.match(/\buseState(?:<|\()/g) ?? []).length
      + (editor.match(/\buseState(?:<|\()/g) ?? []).length,
    4,
    'the split keeps exactly the four existing dialog state components',
  );
});

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);
  const list = await readModule(LIST);
  const editor = await readModule(EDITOR);

  const dialogLines = physicalLines(dialog);
  const hookLines = physicalLines(hook);
  const listLines = physicalLines(list);
  const editorLines = physicalLines(editor);
  assert.ok(dialogLines >= 320 && dialogLines <= 420, `ConceptToolbarsDialog.tsx is ${dialogLines} lines`);
  assert.ok(hookLines > 0 && hookLines <= 1000, `useToolbarsDialogState.ts is ${hookLines} lines`);
  assert.ok(listLines > 0 && listLines <= 1000, `ToolbarsDialogList.tsx is ${listLines} lines`);
  assert.ok(editorLines > 0 && editorLines <= 1000, `ToolbarsDialogEditor.tsx is ${editorLines} lines`);
  assert.ok(dialogLines < 1000, 'window body under the code-file ceiling');

  for (const [name, source] of [
    ['ConceptToolbarsDialog.tsx', dialog],
    ['useToolbarsDialogState.ts', hook],
    ['ToolbarsDialogList.tsx', list],
    ['ToolbarsDialogEditor.tsx', editor],
  ]) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }

  // Every literal copy key the three modules render exists in both catalogs.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set<string>();
  for (const source of [dialog, list, editor]) {
    for (const match of source.matchAll(/t\('([^']+)'/g)) keys.add(match[1]);
  }
  assert.ok(keys.size > 0, 'the dialog renders catalog copy');
  for (const key of keys) {
    assert.ok(key.startsWith('concept.toolbars.'), key);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
});
