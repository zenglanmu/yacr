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

const DIALOG = 'domains/concept/ManageTraysDialog.tsx';
const HOOK = 'domains/concept/useManageTraysState.ts';
const CHROME = 'domains/concept/ManageTraysChrome.tsx';
const LIST = 'domains/concept/ManageTraysList.tsx';
const DOCK = 'domains/concept/ManageTraysDock.tsx';
const PANELS = 'domains/concept/ManageTraysPanels.tsx';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|\bpending\b|not implemented|\bstub\b|\bADR\b|\bcontract\b|参考实现/i;
const VIEW_NAMES = ['ManageTraysChrome', 'ManageTraysList', 'ManageTraysDock', 'ManageTraysPanels'];

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

test('the Manage Trays window keeps its entry and mounts the extracted views', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);
  const chrome = await readModule(CHROME);
  const list = await readModule(LIST);
  const dock = await readModule(DOCK);
  const panels = await readModule(PANELS);

  // The public entry and the dialog host import path stay the same.
  assert.match(dialog, /export function ManageTraysDialog\(\)/);
  assert.match(dialog, /if \(!open\) return null;/);
  assert.ok(dialog.includes("import { useManageTraysState } from './useManageTraysState.ts';"));
  assert.equal(dialog.split('useManageTraysState(').length - 1, 1, 'one hook call site');
  assert.match(hook, /export function useManageTraysState\(/);
  assert.doesNotMatch(hook, /export function ManageTraysDialog\(/);
  assert.doesNotMatch(hook, /from ['"]\.\/ManageTraysDialog\.tsx['"]/);
  const host = await readModule('domains/concept/ConceptToolbarsDialog.tsx');
  assert.match(host, /import \{ ManageTraysDialog \} from '\.\/ManageTraysDialog\.tsx';/);
  assert.match(host, /<ManageTraysDialog \/>/);

  // Every view is imported by name, rendered exactly once and no longer
  // defined inline in the window module.
  assert.ok(dialog.includes("import { ManageTraysActions, ManageTraysTitlebar } from './ManageTraysChrome.tsx';"));
  assert.ok(dialog.includes("import { ManageTraysDock } from './ManageTraysDock.tsx';"));
  assert.ok(dialog.includes("import { ManageTraysList } from './ManageTraysList.tsx';"));
  assert.ok(dialog.includes("import { ManageTraysPanels } from './ManageTraysPanels.tsx';"));
  for (const [name, tag] of [
    ['titlebar', '<ManageTraysTitlebar'],
    ['list', '<ManageTraysList'],
    ['dock', '<ManageTraysDock'],
    ['panels', '<ManageTraysPanels'],
    ['actions', '<ManageTraysActions'],
  ] as const) {
    assert.equal(dialog.split(tag).length - 1, 1, `one ${name} render site`);
  }
  assert.doesNotMatch(dialog, /export function ManageTraysTitlebar\(/);
  assert.doesNotMatch(dialog, /export function ManageTraysActions\(/);
  assert.doesNotMatch(dialog, /export function ManageTraysList\(/);
  assert.doesNotMatch(dialog, /export function ManageTraysDock\(/);
  assert.doesNotMatch(dialog, /export function ManageTraysPanels\(/);
  assert.match(chrome, /export function ManageTraysTitlebar\(/);
  assert.match(chrome, /export function ManageTraysActions\(/);
  assert.match(list, /export function ManageTraysList\(/);
  assert.match(dock, /export function ManageTraysDock\(/);
  assert.match(panels, /export function ManageTraysPanels\(/);

  // The document order of the rendered regions stays titlebar, body with the
  // tray list, dock controls, panel checklist and the action column, then the
  // confirmation step.
  const titlebar = dialog.indexOf('<ManageTraysTitlebar');
  const listAt = dialog.indexOf('<ManageTraysList');
  const dockAt = dialog.indexOf('<ManageTraysDock');
  const panelsAt = dialog.indexOf('<ManageTraysPanels');
  const actionsAt = dialog.indexOf('<ManageTraysActions');
  const confirmAt = dialog.indexOf('concept-manage-trays__confirm-layer');
  assert.ok(titlebar > 0 && listAt > titlebar, 'the titlebar renders before the body');
  assert.ok(listAt < dockAt && dockAt < panelsAt && panelsAt < actionsAt, 'the body regions keep their order');
  assert.ok(actionsAt < confirmAt, 'the confirmation nests after the body');

  // The window keeps the stylesheets; the views rely on it and mount none.
  assert.ok(dialog.includes("import './concept-manage-trays.css';"), 'the window keeps the stylesheet');
  assert.ok(dialog.includes("import './concept-docked-trays.css';"), 'the window keeps the dock stylesheet');
  for (const [name, source] of [
    ['chrome', chrome],
    ['list', list],
    ['dock', dock],
    ['panels', panels],
  ] as const) {
    assert.ok(!source.includes('.css'), `${name}: relies on the window stylesheet`);
    assert.doesNotMatch(source, /createPortal/, `${name}: the window host owns the portal`);
  }
  assert.doesNotMatch(dialog, /createPortal/, 'the window host owns the portal');
  assert.doesNotMatch(hook, /createPortal/, 'the hook renders no portal');

  // The old inline shapes are gone from the window body.
  for (const removed of [
    'className="concept-manage-trays__titlebar"',
    'className="concept-manage-trays__actions"',
    'className="concept-manage-trays__edit"',
    'data-concept-tray-edit="true"',
    'className="concept-manage-trays__dock-options"',
    'data-manage-trays-dock="default"',
    'checked={row.visible}',
    'role="list"',
    'role="group"',
  ]) {
    assert.ok(!dialog.includes(removed), `window body must not inline ${removed}`);
  }
});

test('the tray list keeps the real Default/named rows, inline forms and error line', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);
  const list = await readModule(LIST);

  for (const needle of [
    'className="concept-manage-trays__column"',
    'id="concept-manage-trays-trays-label"',
    'className="concept-manage-trays__label"',
    "t('concept.trays.trays')",
    'className="concept-manage-trays__list"',
    'role="list"',
    'aria-labelledby="concept-manage-trays-trays-label"',
    '<div role="listitem">',
    "className={`concept-manage-trays__tray${effectiveSelectedId === CONCEPT_DEFAULT_TRAY_ID ? ' is-selected' : ''}`}",
    "aria-current={effectiveSelectedId === CONCEPT_DEFAULT_TRAY_ID ? 'true' : undefined}",
    'onClick={() => onSelectTray(CONCEPT_DEFAULT_TRAY_ID)}',
    "{t('concept.trays.default_tray')}",
    '{trays.map(tray => (',
    'key={tray.id} role="listitem"',
    "className={`concept-manage-trays__tray${effectiveSelectedId === tray.id ? ' is-selected' : ''}`}",
    "aria-current={effectiveSelectedId === tray.id ? 'true' : undefined}",
    'onClick={() => onSelectTray(tray.id)}',
    '{tray.name}',
    '{newInputOpen ? (',
    'className="concept-manage-trays__edit"',
    'onSubmit={event => {',
    'onSubmitNew();',
    'ref={newInputRef}',
    'className="concept-manage-trays__input"',
    'data-concept-tray-edit="true"',
    "aria-label={t('concept.trays.name_label')}",
    "placeholder={t('concept.trays.name_label')}",
    'value={newName}',
    'onChange={event => onNewNameChange(event.target.value)}',
    "if (event.key !== 'Escape') return;",
    'event.preventDefault();',
    'event.stopPropagation();',
    'onCancelNew();',
    'className="concept-manage-trays__edit-actions"',
    'className="concept-manage-trays__small-button"',
    "{t('concept.trays.create')}",
    "{t('concept.trays.cancel')}",
    "{t('concept.trays.apply_name')}",
    ': renameTray !== undefined ? (',
    'ref={renameInputRef}',
    'value={renameName}',
    'onChange={event => onRenameNameChange(event.target.value)}',
    'onCancelRename();',
    'onSubmitRename();',
    '{error !== null ? (',
    '<p role="alert" className="concept-manage-trays__error">{error}</p>',
  ]) {
    assert.ok(list.includes(needle), needle);
  }

  // The window binds its shared list state, refs and handlers explicitly.
  for (const needle of [
    'trays={trays}',
    'effectiveSelectedId={effectiveSelectedId}',
    'newInputOpen={newInputOpen}',
    'newName={newName}',
    'renameTray={renameTray}',
    'renameName={renameName}',
    'error={error}',
    'newInputRef={newInputRef}',
    'renameInputRef={renameInputRef}',
    'onSelectTray={selectTray}',
    'onNewNameChange={setNewName}',
    'onSubmitNew={submitNew}',
    'onCancelNew={cancelNew}',
    'onRenameNameChange={setRenameName}',
    'onSubmitRename={submitRename}',
    'onCancelRename={cancelRename}',
  ]) {
    assert.ok(dialog.includes(needle), needle);
  }
  assert.match(hook, /const trays = layout\.trays;/);
  assert.match(hook, /const renameTray = renameId === null/);
  assert.match(hook, /const \[newName, setNewName\] = useState\(''\);/);
  assert.match(hook, /const \[renameName, setRenameName\] = useState\(''\);/);
  assert.match(hook, /const \[error, setError\] = useState<string \| null>\(null\);/);
});

test('the dock view keeps the show checkbox and both dock radiogroups', async () => {
  const dialog = await readModule(DIALOG);
  const dock = await readModule(DOCK);

  for (const needle of [
    'checked={selectedCustom.visible}',
    'onChange={event => onSetVisible(event.target.checked)}',
    "t('concept.trays.show_tray')",
    'className="concept-manage-trays__row concept-manage-trays__window-row"',
    'className="concept-manage-trays__dock"',
    'role="radiogroup"',
    "aria-label={t('concept.trays.dock_label')}",
    'className="concept-manage-trays__dock-options"',
    "key={entry.dock ?? 'float'}",
    'role="radio"',
    'aria-checked={selectedCustom.dock === entry.dock}',
    'className="concept-manage-trays__dock-option"',
    'onClick={() => onSetDock(entry.dock)}',
    'className="concept-manage-trays__dock concept-manage-trays__dock--default"',
    'data-manage-trays-dock="default"',
    'key={entry.dock}',
    'aria-checked={defaultDock === entry.dock}',
    'onClick={() => onSetDefaultDock(entry.dock)}',
    "labelKey: 'concept.trays.dock_left'",
    "labelKey: 'concept.trays.dock_right'",
    "labelKey: 'concept.trays.dock_float'",
    't(entry.labelKey)',
  ]) {
    assert.ok(dock.includes(needle), needle);
  }

  // The window keeps the live Default Tray getter and every store write.
  for (const needle of [
    'selectedCustom={selectedCustom}',
    'defaultDock={conceptDefaultTrayDock()}',
    'onSetVisible={setSelectedTrayVisible}',
    'onSetDock={setSelectedTrayDock}',
    'onSetDefaultDock={setDefaultTrayDock}',
    'function setSelectedTrayVisible(visible: boolean): void {',
    'setConceptTrayVisible(selectedCustom.id, visible);',
    'function setSelectedTrayDock(dock: ConceptTrayDock): void {',
    'setConceptTrayDock(selectedCustom.id, dock);',
    'function setDefaultTrayDock(dock: ConceptDefaultTrayDock): void {',
    'setConceptDefaultTrayDock(dock);',
    'setConceptTrayVisible,',
    'setConceptTrayDock,',
    'conceptDefaultTrayDock,',
    'setConceptDefaultTrayDock,',
  ]) {
    assert.ok(dialog.includes(needle), needle);
  }
  assert.doesNotMatch(dialog, /useState[^\n]*[Dd]ock/, 'no local dock copy');
  assert.doesNotMatch(dock, /useState/, 'the dock view holds no local dock copy');
  for (const [name, source] of [['window', dialog], ['dock', dock]] as const) {
    assert.doesNotMatch(source, /@tauri-apps|\binvoke\(|cad_command/, `${name}: no host IPC`);
  }
});

test('the panel checklist keeps the real grouped checkbox rows and first-check focus', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);
  const panels = await readModule(PANELS);

  for (const needle of [
    'className="concept-manage-trays__list"',
    'role="group"',
    'aria-labelledby="concept-manage-trays-dialogs-label"',
    '{rows.map((row, index) => (',
    'key={row.id} className="concept-manage-trays__row"',
    'ref={index === 0 ? firstCheckRef : undefined}',
    'type="checkbox"',
    'className="concept-manage-trays__check"',
    'checked={row.visible}',
    'onChange={event => onTogglePanel(row.id, event.target.checked)}',
    'className="concept-manage-trays__row-label"',
    '{row.title ?? t(row.titleKey)}',
  ]) {
    assert.ok(panels.includes(needle), needle);
  }

  for (const needle of [
    'rows={rows}',
    'firstCheckRef={firstCheckRef}',
    'onTogglePanel={toggleTrayPanel}',
    'function toggleTrayPanel(panelId: string, visible: boolean): void {',
    'setConceptTrayPanel(effectiveSelectedId, panelId, visible);',
    "id=\"concept-manage-trays-dialogs-label\"",
    "{t('concept.trays.dialogs')}",
  ]) {
    assert.ok(dialog.includes(needle), needle);
  }
  for (const needle of [
    'const rows = useMemo(',
    '() => manageTraysPanelRows(effectiveSelectedId),',
    '[layout, effectiveSelectedId],',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.match(hook, /firstCheckRef\.current\?\.focus\(\);/);
  assert.match(hook, /if \(previous instanceof HTMLElement && previous\.isConnected\) previous\.focus\(\);/);
});

test('the chrome view keeps the title bar and the action column contract', async () => {
  const dialog = await readModule(DIALOG);
  const chrome = await readModule(CHROME);

  for (const needle of [
    'className="concept-manage-trays__titlebar"',
    '<h2 id="concept-manage-trays-title" className="concept-manage-trays__title">',
    "{t('concept.trays.title')}",
    'className="concept-manage-trays__close-x"',
    "aria-label={t('concept.trays.close')}",
    "title={t('concept.trays.close')}",
    '<Icon name="close" size={12} />',
    'className="concept-manage-trays__actions"',
    "t('concept.trays.new')",
    "t('concept.trays.rename')",
    "t('concept.trays.delete')",
    "t('concept.trays.close')",
    "const defaultFixed = t('concept.trays.default_fixed');",
    'title={canManageCustom ? undefined : defaultFixed}',
    'disabled={!canManageCustom}',
    'ref={deleteButtonRef}',
    'onClick={onNew}',
    'onClick={onRename}',
    'onClick={onDelete}',
    'className="concept-manage-trays__button concept-manage-trays__button--close"',
    'onClick={onClose}',
  ]) {
    assert.ok(chrome.includes(needle), needle);
  }
  assert.equal((chrome.match(/title=\{canManageCustom \? undefined : defaultFixed\}/g) ?? []).length, 2,
    'Rename and Delete share the disabled hint');
  assert.equal((chrome.match(/disabled=\{!canManageCustom\}/g) ?? []).length, 2,
    'Rename and Delete are disabled for Default Tray');
  assert.equal((chrome.match(/aria-checked=/g) ?? []).length, 0, 'the chrome renders no dock control');

  for (const needle of [
    '<ManageTraysTitlebar onClose={closeManageTraysDialog} />',
    'canManageCustom={selectedCustom !== undefined}',
    'deleteButtonRef={deleteButtonRef}',
    'onNew={beginNew}',
    'onRename={beginRename}',
    'onDelete={beginDelete}',
    'onClose={closeManageTraysDialog}',
    'function beginNew(): void {',
  ]) {
    assert.ok(dialog.includes(needle), needle);
  }
  assert.equal((dialog.match(/onClose=\{closeManageTraysDialog\}/g) ?? []).length, 2,
    'the close-x and Close both bind the dialog close');
});

test('the views import only their display boundary and have no cycle back', async () => {
  const dialog = await readModule(DIALOG);
  const chrome = await readModule(CHROME);
  const list = await readModule(LIST);
  const dock = await readModule(DOCK);
  const panels = await readModule(PANELS);

  assert.deepEqual(importSet(chrome), [
    '../../context.ts',
    '../../icons.tsx',
    'react',
  ]);
  assert.deepEqual(importSet(list), [
    '../../context.ts',
    './tray-layout.ts',
    'react',
  ]);
  assert.deepEqual(importSet(dock), [
    '../../context.ts',
    './tray-layout.ts',
  ]);
  assert.deepEqual(importSet(panels), [
    '../../context.ts',
    './manage-trays-dialog.ts',
    'react',
  ]);

  for (const [name, source] of [
    ['chrome', chrome],
    ['list', list],
    ['dock', dock],
    ['panels', panels],
  ] as const) {
    for (const match of source.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
      assert.match(match[1], /\.(ts|tsx)$/, `${name}: explicit ${match[1]}`);
    }
    assert.doesNotMatch(source, /^import ['"]/m, `${name}: no side-effect import`);
  }

  // Type-only imports stay type-only; only the Default Tray id is a value
  // import from the layout helper, and the panel row type is erased.
  assert.ok(chrome.includes("import type { RefObject } from 'react';"));
  assert.doesNotMatch(chrome, /^import \{[^}]*\} from ['"]react['"]/m,
    'the chrome only imports a type from react');
  assert.ok(list.includes("import type { RefObject } from 'react';"));
  assert.ok(list.includes("import { CONCEPT_DEFAULT_TRAY_ID } from './tray-layout.ts';"));
  assert.ok(list.includes("import type { ConceptTray } from './tray-layout.ts';"));
  assert.ok(dock.includes("import type {\n  ConceptDefaultTrayDock,\n  ConceptTray,\n  ConceptTrayDock,\n} from './tray-layout.ts';"));
  assert.ok(panels.includes("import type { RefObject } from 'react';"));
  assert.ok(panels.includes("import type { ManageTraysPanelRow } from './manage-trays-dialog.ts';"));
  assert.doesNotMatch(panels, /^import \{[^}]*\} from ['"]react['"]/m,
    'the panels only import a type from react');
  assert.doesNotMatch(dock, /^import \{[^}]*\} from ['"]\.\/tray-layout\.ts['"]/m,
    'the dock only imports types from the layout helper');

  // No view imports the window or a sibling view.
  for (const [name, source] of [
    ['chrome', chrome],
    ['list', list],
    ['dock', dock],
    ['panels', panels],
  ] as const) {
    assert.ok(!source.includes("from './ManageTraysDialog.tsx'"), `${name}: no window import`);
    assert.ok(!source.includes('useManageTraysState'), `${name}: no state hook import`);
    for (const other of VIEW_NAMES) {
      assert.ok(!source.includes(`./${other}`), `${name}: no sibling import of ${other}`);
    }
  }

  // No helper, store or sibling module imports a view back.
  for (const file of [
    'domains/concept/manage-trays-dialog.ts',
    'domains/concept/tray-layout.ts',
    'domains/concept/tray-storage.ts',
    'domains/concept/tray-names.ts',
  ]) {
    const source = await readModule(file);
    for (const view of VIEW_NAMES) {
      assert.ok(!source.includes(view), `${file}: no cycle to ${view}`);
    }
    assert.ok(!source.includes('useManageTraysState'), `${file}: no cycle to the state hook`);
  }

  // The window imports every view by name.
  assert.match(dialog, /import \{ useManageTraysState \} from '\.\/useManageTraysState\.ts';/);
  assert.match(dialog, /import \{ ManageTraysActions, ManageTraysTitlebar \} from '\.\/ManageTraysChrome\.tsx';/);
  assert.match(dialog, /import \{ ManageTraysDock \} from '\.\/ManageTraysDock\.tsx';/);
  assert.match(dialog, /import \{ ManageTraysList \} from '\.\/ManageTraysList\.tsx';/);
  assert.match(dialog, /import \{ ManageTraysPanels \} from '\.\/ManageTraysPanels\.tsx';/);
  assert.match(dialog, /import type \{ ConceptDefaultTrayDock, ConceptTrayDock \} from '\.\/tray-layout\.ts';/);
});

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
