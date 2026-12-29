// Outliner panel parity: the local name filter over the host's real rows, the
// safe behaviour while filtering, the stylesheet metrics fixture and the
// bilingual copy. Node tests have no DOM, so component assertions scan source.

import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

import {
  collapseAllOutlinerRows,
  expandAllOutlinerRows,
  filterOutlinerRows,
  outlinerCollapsibleKeys,
  outlinerEraseSelectionCommand,
  outlinerPanelRows,
  outlinerRowIcon,
  outlinerRowKey,
  outlinerZoomSelectionCommand,
  parseOutlinerAnswer,
} from '../src/domains/concept/outliner.ts';
import { readCatalog, readModule } from './helpers.ts';
import { ROWS } from "./empty-blank.ts";

test('the row menu dispatches the existing handlers and never adds a second path', async () => {
  const source = await readModule('domains/ui/outliner-body.tsx');
  assert.match(source, /buildOutlinerRowMenu\(menuRow, \{/);
  assert.match(source, /selection: hostSelection,/);
  assert.match(source, /canCommand: name => shell\.canCommand\(name\),/);
  assert.match(source, /selectedIds: selectedOutlinerIds\(rows, selected\),/);
  assert.match(source, /renaming: renaming === rowMenu\.key,/);
  // Every menu branch calls the handler that already owns the real funnel.
  assert.match(source, /case OUTLINER_MENU_ITEMS\.zoom:\s*zoomToSelection\(\);/);
  assert.match(source, /case OUTLINER_MENU_ITEMS\.erase:\s*eraseSelection\(\);/);
  assert.match(source, /case OUTLINER_MENU_ITEMS\.rename:\s*beginRename\(target\);/);
  assert.match(source, /case OUTLINER_MENU_ITEMS\.visibility:\s*if \(target\.hidden\) show\(target\);\s*else hide\(target\);/);
  assert.match(source, /case OUTLINER_MENU_ITEMS\.group:\s*groupSelected\(\);/);
  assert.match(source, /case OUTLINER_MENU_ITEMS\.removeFromGroup:\s*removeFromGroup\(target\);/);
  // Close before dispatch so a refusal cannot leave the menu over the tree.
  assert.match(source, /const runRowMenu = \(item: OutlinerMenuItem\) => \{[\s\S]*?setRowMenu\(null\);[\s\S]*?switch \(item\.id\)/);
  // No fake item, direct command invoke or local confirmation.
  assert.doesNotMatch(source, /invoke\(\s*['"]/);
  assert.doesNotMatch(source, /window\.confirm|globalThis\.confirm/);
  assert.doesNotMatch(source, /cad_command/);
});

test('the row context menu stylesheet is scoped with neutral disabled states', async () => {
  const css = await readModule('domains/concept/concept-outliner-panel.css');
  assert.ok(css.includes('.concept-outlinerpanel__menu'));
  assert.match(css, /concept-outlinerpanel__menu \.concept-tray__menu-item\[aria-disabled='true'\]/);
  assert.match(css, /concept-outlinerpanel__menu-separator/);
  assert.match(css, /concept-outlinerpanel__menu \.concept-tray__menu-item\.is-active/);
  assert.match(css, /cursor: not-allowed;/);
  assert.match(css, /background: transparent;/);
  assert.doesNotMatch(css, /url\(|data:image|SketchUp|Trimble|2026|2027/i);
});

test('F2 and name double-click open the existing rename editor only for real renamable rows', async () => {
  const source = await readModule('domains/ui/outliner-body.tsx');
  const rowSource = await readModule('domains/ui/outliner-row.tsx');
  const menuSource = await readModule('domains/ui/outliner-row-menu.tsx');
  const headerSource = await readModule('domains/ui/outliner-body-header.tsx');
  const listSource = await readModule('domains/ui/outliner-list.tsx');
  // The row gate is the concept outliner model's pure check, using the same
  // GROUPEDIT admission and addressable-name rule as the rename button.
  assert.match(source, /outlinerRowRenamable,/);
  assert.match(
    source,
    /const canRenameRow = \(row: OutlinerRow\) =>\s*outlinerRowRenamable\(row, shell\.canCommand\('GROUPEDIT'\)\);/,
  );
  // F2 lives on the row and only fires for a focused row/name, never from a
  // text field or another nested control.
  assert.match(source, /onRowKeyDown=\{rowRenameKeyDown\}/);
  assert.match(rowSource, /onKeyDown=\{event => onRowKeyDown\(row, event\)\}/);
  const keyBody = source.slice(
    source.indexOf('const rowRenameKeyDown ='),
    source.indexOf('const rowRenameDoubleClick ='),
  );
  assert.ok(keyBody.includes("event.key !== 'F2'"));
  assert.ok(keyBody.includes('event.nativeEvent.isComposing'));
  assert.ok(keyBody.includes('event.keyCode === 229'));
  assert.ok(keyBody.includes('if (!canRenameRow(row) || !renameKeyTargetAllowed(event.target)) return;'));
  assert.ok(keyBody.includes('event.preventDefault();'));
  assert.ok(keyBody.includes('event.stopPropagation();'));
  assert.ok(keyBody.includes('beginRename(row);'));
  assert.ok(keyBody.indexOf('event.preventDefault();') < keyBody.indexOf('beginRename(row);'));
  assert.ok(!keyBody.includes('setRenaming('));
  assert.ok(!keyBody.includes('setRenameValue('));
  assert.ok(!keyBody.includes('invoke('));
  assert.ok(!keyBody.includes('runCommand'));
  assert.ok(!keyBody.includes('submitCommand'));
  // Toggle/eye/move/remove/rename buttons and text fields keep their keys; only
  // the row itself or its own name reaches the rename handler.
  const targetBody = source.slice(
    source.indexOf('const renameKeyTargetAllowed ='),
    source.indexOf('const rowRenameKeyDown ='),
  );
  assert.ok(targetBody.includes("if (target.closest('input, textarea, select') !== null) return false;"));
  assert.ok(targetBody.includes("const button = target.closest('button');"));
  assert.ok(targetBody.includes("button === null || button.classList.contains('concept-outlinerpanel__name')"));
  // Double-click is wired only on the row name (selectable button and member
  // span) and reuses beginRename once; the row keeps selection, drag,
  // context menu and collapse gestures.
  assert.equal(
    rowSource.split('onDoubleClick={event => onNameDoubleClick(row, event)}').length - 1,
    2,
  );
  const clickBody = source.slice(
    source.indexOf('const rowRenameDoubleClick ='),
    source.indexOf('const removeFromGroup ='),
  );
  assert.ok(clickBody.includes('if (!canRenameRow(row)) return;'));
  assert.ok(clickBody.includes('event.preventDefault();'));
  assert.ok(clickBody.includes('event.stopPropagation();'));
  assert.ok(clickBody.includes('beginRename(row);'));
  assert.ok(clickBody.indexOf('event.preventDefault();') < clickBody.indexOf('beginRename(row);'));
  assert.ok(!clickBody.includes('setRenaming('));
  assert.ok(!clickBody.includes('invoke('));
  assert.ok(!clickBody.includes('runCommand'));
  // The second click of a rename double-click no longer selects, so selection
  // happens at most once; keyboard activation (detail 0) still selects.
  assert.ok(listSource.includes('canRename={canRenameRow(row)}'));
  assert.ok(rowSource.includes('if (canRename && event.detail >= 2) return;'));
  assert.ok(rowSource.includes('onSelect(row, event.ctrlKey || event.metaKey || event.shiftKey)'));
  assert.ok(rowSource.includes('onClick={() => onToggle(row)}'));
  assert.ok(rowSource.includes('onContextMenu={event => onOpenMenu(row, event)}'));
  assert.ok(rowSource.includes("draggable={!filtering && row.kind !== 'group' && row.selectable}"));
  // A renamable name keeps advertising F2; a selected erasable row also
  // advertises Delete, and a row with neither shortcut keeps no attribute.
  assert.ok(listSource.includes("canRenameRow(row) ? 'F2' : null"));
  assert.ok(listSource.includes("rowDeletable ? 'Delete' : null"));
  assert.ok(rowSource.includes("aria-keyshortcuts={rowShortcuts === '' ? undefined : rowShortcuts}"));
  assert.ok(headerSource.includes("<p className=\"concept-panel__hint\">{t('concept.outliner.rename_f2_hint')}</p>"));
  assert.ok(headerSource.includes("<p className=\"concept-panel__hint\">{t('concept.outliner.delete_hint')}</p>"));
  // Enter saves, Escape cancels and focus moves to the prefilled field with its
  // text selected; the existing rename button and handlers are unchanged.
  assert.ok(rowSource.includes("if (event.key === 'Enter') onCommitRename(row);"));
  assert.ok(rowSource.includes("if (event.key === 'Escape') onCancelRename();"));
  assert.ok(source.includes('onCommitRename={commitRename}'));
  assert.ok(source.includes('onCancelRename={() => setRenaming(null)}'));
  assert.ok(source.includes('if (renaming !== null) renameInputRef.current?.focus();'));
  assert.ok(rowSource.includes('onFocus={event => { event.currentTarget.select(); }}'));
  assert.ok(rowSource.includes('onClick={() => onBeginRename(row)}'));
  assert.ok(source.includes('onBeginRename={beginRename}'));
  // No new command, state or IPC path: the shortcuts reuse beginRename and the
  // existing GROUPEDIT gate, and the body still never invokes a command itself.
  assert.doesNotMatch(source, /invoke\(\s*['"]/);
  assert.doesNotMatch(source, /cad_command/);
  const bodyStateCalls = (source.match(/useState[(<]/g) ?? []).length;
  const menuStateCalls = (menuSource.match(/useState[(<]/g) ?? []).length;
  const rowStateCalls = (rowSource.match(/useState[(<]/g) ?? []).length;
  assert.equal(bodyStateCalls, 13, 'no rename shortcut state in the body');
  // The overlay owns only its placement and active-row index state.
  assert.equal(menuStateCalls, 2, 'only the row menu overlay state');
  // The row renderer is presentational and owns no state of its own.
  assert.equal(rowStateCalls, 0, 'the row renderer owns no state');
  assert.equal(bodyStateCalls + menuStateCalls + rowStateCalls, 15, 'no rename shortcut state');
});

test('Delete on a focused selected row reuses the existing host ERASE handler', async () => {
  const source = await readModule('domains/ui/outliner-body.tsx');
  const rowSource = await readModule('domains/ui/outliner-row.tsx');
  const headerSource = await readModule('domains/ui/outliner-body-header.tsx');
  const listSource = await readModule('domains/ui/outliner-list.tsx');
  // The row keeps its single key handler; F2 and Delete share it.
  assert.match(source, /onRowKeyDown=\{rowRenameKeyDown\}/);
  assert.match(rowSource, /onKeyDown=\{event => onRowKeyDown\(row, event\)\}/);
  const deleteBody = source.slice(
    source.indexOf('const rowDeleteKeyDown ='),
    source.indexOf('const rowRenameKeyDown ='),
  );
  assert.ok(deleteBody.includes("event.key !== 'Delete'"));
  assert.ok(deleteBody.includes('event.nativeEvent.isComposing'));
  assert.ok(deleteBody.includes('event.keyCode === 229'));
  for (const modifier of ['event.ctrlKey', 'event.metaKey', 'event.altKey', 'event.shiftKey']) {
    assert.ok(deleteBody.includes(modifier), modifier);
  }
  // Only the row itself/its name, the current selected row, and an admitted
  // host erase command can consume the key.
  assert.ok(deleteBody.includes('renameKeyTargetAllowed(event.target)'));
  assert.ok(deleteBody.includes('outlinerRowDeletable(row, selected, renaming !== null, rowMenu !== null)'));
  assert.ok(deleteBody.includes('eraseCommand === null'));
  // Every refusal runs before preventDefault/stopPropagation, and the handler
  // calls the existing eraseSelection once.
  const prevent = deleteBody.indexOf('event.preventDefault();');
  const stop = deleteBody.indexOf('event.stopPropagation();');
  const erase = deleteBody.indexOf('eraseSelection();');
  assert.ok(prevent > deleteBody.indexOf('renameKeyTargetAllowed(event.target)'));
  assert.ok(prevent > deleteBody.indexOf('outlinerRowDeletable(row, selected, renaming !== null, rowMenu !== null)'));
  assert.ok(prevent > deleteBody.indexOf('eraseCommand === null'));
  assert.ok(prevent < stop && stop < erase);
  assert.equal(deleteBody.split('eraseSelection();').length - 1, 1);
  assert.ok(!deleteBody.includes('Backspace'));
  // No new command, IPC, confirmation, optimistic state or local error path.
  for (const forbidden of [
    'invoke(', 'runCommand', 'submitCommand', 'cad_command', "'ERASE'",
    'window.confirm', 'globalThis.confirm', 'shell.', 'setNonce(', 'setSelected(',
    'setState(', 'setEraseError(',
  ]) {
    assert.ok(!deleteBody.includes(forbidden), forbidden);
  }
  // F2 still has its original guards and behavior through the same handler.
  const renameBody = source.slice(
    source.indexOf('const rowRenameKeyDown ='),
    source.indexOf('const rowRenameDoubleClick ='),
  );
  assert.ok(renameBody.includes("if (event.key === 'Delete')"));
  assert.ok(renameBody.includes('rowDeleteKeyDown(row, event);'));
  assert.ok(renameBody.includes("event.key !== 'F2'"));
  assert.ok(renameBody.includes('event.nativeEvent.isComposing'));
  assert.ok(renameBody.includes('event.keyCode === 229'));
  assert.ok(renameBody.includes('if (!canRenameRow(row) || !renameKeyTargetAllowed(event.target)) return;'));
  assert.ok(renameBody.includes('beginRename(row);'));
  // The reusable target guard still excludes text fields and nested controls.
  const guardBody = source.slice(
    source.indexOf('const renameKeyTargetAllowed ='),
    source.indexOf('const rowDeleteKeyDown ='),
  );
  assert.ok(guardBody.includes("if (target.closest('input, textarea, select') !== null) return false;"));
  assert.ok(guardBody.includes("const button = target.closest('button');"));
  assert.ok(guardBody.includes("button === null || button.classList.contains('concept-outlinerpanel__name')"));
  // The row is marked Delete only while selected and erasable, and the panel
  // explains the key next to the existing F2 hint.
  assert.ok(listSource.includes('const rowDeletable = outlinerRowDeletable('));
  assert.ok(listSource.includes('renaming !== null,'));
  assert.ok(listSource.includes('rowMenuOpen,'));
  assert.ok(listSource.includes(') && eraseAvailable;'));
  assert.ok(source.includes('rowMenuOpen={rowMenu !== null}'));
  assert.ok(source.includes('eraseAvailable={eraseCommand !== null}'));
  assert.ok(listSource.includes("rowDeletable ? 'Delete' : null"));
  assert.ok(headerSource.includes("t('concept.outliner.delete_hint')"));
});

test('the Outliner body keeps its public entry while the row menu overlay is its own module', async () => {
  const source = await readModule('domains/ui/outliner-body.tsx');
  const menuSource = await readModule('domains/ui/outliner-row-menu.tsx');
  const trayPanels = await readModule('domains/ui/tray-panels.tsx');
  const trayBody = await readModule('domains/ui/tray-body.tsx');
  // The host entry keeps its named export and the existing import chain still
  // reaches it from the tray dispatcher.
  assert.match(source, /export function OutlinerBody\(\)/);
  assert.match(source, /import \{ OutlinerRowMenu \} from '\.\/outliner-row-menu\.tsx';/);
  assert.match(source, /<OutlinerRowMenu\b/);
  assert.doesNotMatch(source, /function OutlinerRowMenu\b/);
  assert.match(menuSource, /export function OutlinerRowMenu\(/);
  assert.doesNotMatch(menuSource, /from ['"]\.\/outliner-body\.tsx['"]/);
  assert.match(trayPanels, /export \{ OutlinerBody \} from '\.\/outliner-body\.tsx';/);
  assert.match(trayBody, /import \{[^}]*OutlinerBody[^}]*\} from '\.\/tray-panels\.tsx';/);
  assert.match(trayBody, /case 'outliner': return <OutlinerBody \/>;/);
});

test('the Outliner row renderer is its own presentational module with state owned by the body', async () => {
  const source = await readModule('domains/ui/outliner-body.tsx');
  const rowSource = await readModule('domains/ui/outliner-row.tsx');
  const listSource = await readModule('domains/ui/outliner-list.tsx');
  // The row renderer is a named export and the list imports and renders it.
  assert.match(rowSource, /export interface OutlinerRowProps \{/);
  assert.match(rowSource, /export function OutlinerRow\(/);
  assert.match(listSource, /import \{ OutlinerRow as OutlinerRowView \} from '\.\/outliner-row\.tsx';/);
  assert.match(listSource, /<OutlinerRowView\b/);
  assert.doesNotMatch(source, /function OutlinerRow\b/);
  assert.doesNotMatch(source, /import \{ OutlinerRow as OutlinerRowView \}/);
  // No import cycle: the child never imports the body, the menu overlay or the
  // shared menu/system modules, and the body only pulls the row renderer in.
  assert.doesNotMatch(rowSource, /from ['"]\.\/outliner-body\.tsx['"]/);
  assert.doesNotMatch(rowSource, /outliner-row-menu|concept-outliner-panel\.css|commands\/context-menu/);
  assert.doesNotMatch(rowSource, /^import ['"]/m, 'no side-effect imports in the row renderer');
  const specifiers = [...rowSource.matchAll(/from '([^']+)';/g)].map(match => match[1]);
  assert.deepEqual([...new Set(specifiers)].sort(), [
    '../../context.ts',
    '../../icons.tsx',
    '../concept/outliner.ts',
    'react',
  ].sort());
  // State ownership stays in the body: no hook state, effects or refs in the
  // row renderer, while the body keeps all thirteen useState and two refs
  // (the rename input and the document identity guard).
  assert.doesNotMatch(rowSource, /\buse(State|Ref|Effect|LayoutEffect|Memo|Reducer|Callback)\b/);
  assert.equal((source.match(/\buseState[(<]/g) ?? []).length, 13);
  assert.equal((source.match(/\buseRef[(<]/g) ?? []).length, 2);
  // The child only wires props to callbacks: no command, IPC, storage, global
  // event wiring or local confirmation path.
  for (const forbidden of [
    'invoke(', 'runCommand', 'submitCommand', 'shell.', 'cad_command',
    'localStorage', 'sessionStorage', 'window.', 'document.', 'addEventListener',
    'window.confirm', 'globalThis.confirm',
  ]) {
    assert.ok(!rowSource.includes(forbidden), forbidden);
  }
  // Both modules stay under the code-file ceiling; the body stays in the
  // target band after handing the row JSX to the child.
  const bodyLines = source.split('\n').length;
  const rowLines = rowSource.split('\n').length;
  const listLines = listSource.split('\n').length;
  assert.ok(bodyLines >= 500 && bodyLines <= 680, `outliner-body.tsx is ${bodyLines} lines`);
  assert.ok(rowLines <= 1000, `outliner-row.tsx is ${rowLines} lines`);
  assert.ok(listLines <= 1000, `outliner-list.tsx is ${listLines} lines`);
});

test('collapse all derives real collapsible keys including nested groups but never leaves', () => {
  const keys = outlinerCollapsibleKeys(ROWS);
  assert.deepEqual([...keys], ['group:1', 'group:2', 'insert:4']);
  // A leaf group and every entity/member stay out of the collapse set.
  const withLeafGroup = parseOutlinerAnswer({ rows: [
    ...ROWS,
    {
      kind: 'group', id: 3, label: 'Empty Group', depth: 0, hasChildren: false,
      selectable: true, selectIds: [20],
    },
  ] }).rows;
  assert.deepEqual([...outlinerCollapsibleKeys(withLeafGroup)], ['group:1', 'group:2', 'insert:4']);
  assert.equal(outlinerCollapsibleKeys([]).size, 0);

  // Stale or unrelated keys from an earlier view are dropped, never written.
  const collapsed = collapseAllOutlinerRows(ROWS, new Set(['entity:10', 'group:999']));
  assert.deepEqual([...collapsed], ['group:1', 'group:2', 'insert:4']);
  // Repeating the same action keeps the state reference (no redundant update).
  assert.equal(collapseAllOutlinerRows(ROWS, collapsed), collapsed);
  // Expand all clears the local set and returns the same empty set when already
  // expanded.
  const expanded = expandAllOutlinerRows(collapsed);
  assert.equal(expanded.size, 0);
  const empty = new Set();
  assert.equal(expandAllOutlinerRows(empty), empty);
  // No real collapsible rows leaves only a stale key nowhere to live.
  const leaves = parseOutlinerAnswer({ rows: [
    { kind: 'entity', id: 30, label: 'Leaf', depth: 0, hasChildren: false, selectable: true, selectIds: [30] },
  ] }).rows;
  const previous = new Set(['group:999']);
  const leavesCollapsed = collapseAllOutlinerRows(leaves, previous);
  assert.equal(leavesCollapsed.size, 0);
  const noCollapse = new Set();
  assert.equal(collapseAllOutlinerRows(leaves, noCollapse), noCollapse);
});

test('collapsed all hides real subtrees and survives search filtering', () => {
  const collapsed = collapseAllOutlinerRows(ROWS, new Set());
  assert.deepEqual(
    outlinerPanelRows(ROWS, collapsed, '').rows.map(row => row.label),
    ['Walls', 'Widget #4'],
  );
  // A query shows its real matches and ancestors regardless of local collapse.
  const filtered = outlinerPanelRows(ROWS, collapsed, 'panel');
  assert.equal(filtered.filter.active, true);
  assert.deepEqual(filtered.rows.map(row => row.label), [
    'Walls',
    'Roof Group',
    'Roof Panel',
  ]);
  // The query never changes the caller's collapse set; clearing it restores the
  // collapsed view, and expand all restores every real row.
  assert.deepEqual([...collapsed], ['group:1', 'group:2', 'insert:4']);
  assert.deepEqual(
    outlinerPanelRows(ROWS, collapsed, '').rows.map(row => row.label),
    ['Walls', 'Widget #4'],
  );
  const expanded = expandAllOutlinerRows(collapsed);
  assert.deepEqual(
    outlinerPanelRows(ROWS, expanded, '').rows.map(row => row.label),
    ROWS.map(row => row.label),
  );
});

test('the Outliner toolbar exposes real local expand-all and collapse-all controls', async () => {
  const source = await readModule('domains/ui/outliner-body.tsx');
  const rowSource = await readModule('domains/ui/outliner-row.tsx');
  const toolbarSource = await readModule('domains/ui/outliner-toolbar.tsx');
  const headerSource = await readModule('domains/ui/outliner-body-header.tsx');
  // Keys come from the host's real rows, never a fixed list or invented rows.
  assert.match(source, /const collapsibleKeys = outlinerCollapsibleKeys\(rows\);/);
  assert.match(source, /const canExpandOrCollapse = collapsibleKeys\.size > 0;/);
  assert.match(source, /const expandAllTitle = canExpandOrCollapse/);
  assert.match(source, /const collapseAllTitle = canExpandOrCollapse/);
  assert.match(source, /concept\.outliner\.expand_all_unavailable/);
  assert.match(source, /concept\.outliner\.collapse_all_unavailable/);

  // Both buttons sit in the search toolbar row and carry a bilingual accessible
  // name plus a neutral disabled title.
  const toolbarOrder = `${toolbarSource}\n${headerSource}`;
  assert.match(
    toolbarOrder,
    /className="concept-outlinerpanel__toolbar"[\s\S]*?className="concept-outlinerpanel__search"[\s\S]*?concept\.outliner\.expand_all[\s\S]*?concept\.outliner\.collapse_all[\s\S]*?className="concept-outlinerpanel__actions"/,
  );
  assert.match(toolbarSource, /className="concept-outlinerpanel__viewbtn"[\s\S]*?aria-label=\{t\('concept\.outliner\.expand_all'\)\}[\s\S]*?title=\{expandAllTitle\}[\s\S]*?disabled=\{!canExpandOrCollapse\}[\s\S]*?onClick=\{expandAll\}[\s\S]*?<Icon name="plus" size=\{12\} \/>/);
  assert.match(toolbarSource, /className="concept-outlinerpanel__viewbtn"[\s\S]*?aria-label=\{t\('concept\.outliner\.collapse_all'\)\}[\s\S]*?title=\{collapseAllTitle\}[\s\S]*?disabled=\{!canExpandOrCollapse\}[\s\S]*?onClick=\{collapseAll\}[\s\S]*?<Icon name="minus" size=\{12\} \/>/);
  assert.equal((toolbarSource.match(/disabled=\{!canExpandOrCollapse\}/g) ?? []).length, 2);

  // The handlers change only the local `collapsed` set through the pure helpers
  // and functional updates; no selection, host write, storage or IPC path.
  const bulkBody = source.slice(
    source.indexOf('const expandAll ='),
    source.indexOf('const select ='),
  );
  assert.ok(bulkBody.includes('setCollapsed(previous => expandAllOutlinerRows(previous))'));
  assert.ok(bulkBody.includes('setCollapsed(previous => collapseAllOutlinerRows(rows, previous))'));
  assert.ok(bulkBody.includes('if (!canExpandOrCollapse) return;'));
  for (const forbidden of [
    'setSelected(', 'setNonce(', 'setState(', 'setDragKeys(', 'shell.', 'invoke(',
    'localStorage', 'sessionStorage', 'runCommand', 'submitCommand',
  ]) {
    assert.ok(!bulkBody.includes(forbidden), forbidden);
  }
  assert.doesNotMatch(source, /invoke\(\s*['"]/);
  assert.equal(source.includes("invoke('cad_command'"), false);
  // Existing row affordances remain: per-row caret, rename F2/double-click,
  // context menu and drag regroup keep their own paths.
  assert.ok(rowSource.includes('onClick={() => onToggle(row)}'));
  assert.ok(rowSource.includes('onClick={() => onBeginRename(row)}'));
  assert.ok(rowSource.includes('onClick={() => onRemoveFromGroup(row)}'));
  assert.ok(rowSource.includes('onContextMenu={event => onOpenMenu(row, event)}'));
  assert.ok(rowSource.includes("draggable={!filtering && row.kind !== 'group' && row.selectable}"));
  assert.equal(
    rowSource.split('onDoubleClick={event => onNameDoubleClick(row, event)}').length - 1,
    2,
  );
});

test('the expand/collapse toolbar CSS reuses the scoped Outliner panel styling', async () => {
  const css = await readModule('domains/concept/concept-outliner-panel.css');
  assert.match(css, /\.concept-tray--default \.concept-outlinerpanel__toolbar \{[^}]*display: flex;[^}]*align-items: center;/);
  assert.match(css, /\.concept-tray--default \.concept-outlinerpanel__toolbar \.concept-outlinerpanel__search \{[^}]*flex: 1 1 auto;/);
  assert.match(css, /\.concept-tray--default \.concept-outlinerpanel \.concept-outlinerpanel__viewbtn \{[^}]*width: 24px;[^}]*height: 24px;/);
  assert.match(css, /concept-outlinerpanel__viewbtn:hover:not\(:disabled\)/);
  assert.match(css, /concept-outlinerpanel__viewbtn:disabled/);
  assert.match(css, /concept-outlinerpanel__viewbtn:focus-visible/);
  assert.doesNotMatch(css, /url\(|data:image|SketchUp|Trimble|2026|2027/i);
});
