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

const ROWS = parseOutlinerAnswer({ rows: [
  {
    kind: 'group', id: 1, label: 'Walls', depth: 0, hasChildren: true,
    selectable: true, selectIds: [10, 11],
  },
  {
    kind: 'entity', id: 10, label: 'AcDbLine #10', depth: 1, parentGroup: 'Walls',
    selectable: true, selectIds: [10],
  },
  {
    kind: 'group', id: 2, label: 'Roof Group', depth: 1, parentGroup: 'Walls',
    hasChildren: true, selectable: true, selectIds: [11],
  },
  {
    kind: 'entity', id: 11, label: 'Roof Panel', depth: 2, parentGroup: 'Roof Group',
    selectable: true, selectIds: [11],
  },
  {
    kind: 'insert', id: 4, label: 'Widget #4', depth: 0, hasChildren: true,
    selectable: true, selectIds: [4],
  },
  {
    kind: 'member', id: 5, label: 'AcDbCircle #5', depth: 1, parentGroup: 'Widget',
    selectable: false, selectIds: [],
  },
] }).rows;

test('an empty or blank query leaves the whole tree untouched', () => {
  for (const query of ['', '   ', '\t', undefined, null, 3]) {
    const filter = filterOutlinerRows(ROWS, query);
    assert.equal(filter.active, false);
    assert.equal(filter.query, '');
    assert.equal(filter.rows, ROWS, 'the host row array is returned as-is');
    assert.equal(filter.matchedKeys.size, 0);
    assert.equal(filter.ancestorKeys.size, 0);
  }
});

test('matching is case-insensitive and keeps the matched rows in wire order', () => {
  const filter = filterOutlinerRows(ROWS, '  ROOF ');
  assert.equal(filter.active, true);
  assert.equal(filter.query, 'ROOF');
  assert.deepEqual(filter.rows.map(row => row.label), [
    'Walls',
    'Roof Group',
    'Roof Panel',
  ]);
  const matched = [...filter.matchedKeys];
  assert.deepEqual(matched, [
    outlinerRowKey(ROWS[2]),
    outlinerRowKey(ROWS[3]),
  ]);
  assert.deepEqual([...filter.ancestorKeys], [outlinerRowKey(ROWS[0])]);
});

test('a matching leaf keeps every ancestor for context and nothing else', () => {
  const filter = filterOutlinerRows(ROWS, 'line #10');
  assert.deepEqual(filter.rows.map(row => row.label), ['Walls', 'AcDbLine #10']);
  assert.deepEqual([...filter.matchedKeys], [outlinerRowKey(ROWS[1])]);
  assert.deepEqual([...filter.ancestorKeys], [outlinerRowKey(ROWS[0])]);
  assert.deepEqual(filter.rows.map(row => row.depth), [0, 1]);
});

test('a matching parent does not pull in non-matching children', () => {
  const filter = filterOutlinerRows(ROWS, 'widget');
  assert.deepEqual(filter.rows.map(row => row.label), ['Widget #4']);
  assert.deepEqual([...filter.matchedKeys], [outlinerRowKey(ROWS[4])]);
  assert.equal(filter.ancestorKeys.size, 0);
});

test('no match returns no rows and never invents a placeholder row', () => {
  const filter = filterOutlinerRows(ROWS, 'no-such-object');
  assert.equal(filter.active, true);
  assert.deepEqual(filter.rows, []);
  assert.equal(filter.matchedKeys.size, 0);
  assert.equal(filter.ancestorKeys.size, 0);
});

test('the panel view ignores collapse while filtering and restores it after', () => {
  const walls = outlinerRowKey(ROWS[0]);
  const collapsed = new Set([walls]);
  const plain = outlinerPanelRows(ROWS, collapsed, '');
  assert.equal(plain.filter.active, false);
  assert.deepEqual(plain.rows.map(row => row.id), [1, 4, 5]);

  const filtered = outlinerPanelRows(ROWS, collapsed, 'panel');
  assert.equal(filtered.filter.active, true);
  assert.deepEqual(filtered.rows.map(row => row.label), [
    'Walls',
    'Roof Group',
    'Roof Panel',
  ]);
  // The caller's collapse state is never mutated by the filter.
  assert.deepEqual([...collapsed], [walls]);
  const restored = outlinerPanelRows(ROWS, collapsed, '');
  assert.deepEqual(restored.rows.map(row => row.id), [1, 4, 5]);
});

test('each row kind maps to an existing tree glyph', () => {
  assert.equal(outlinerRowIcon('group'), 'group');
  assert.equal(outlinerRowIcon('insert'), 'app');
  assert.equal(outlinerRowIcon('member'), 'app');
  assert.equal(outlinerRowIcon('entity'), 'drawing');
  assert.equal(outlinerRowIcon('something-else'), 'drawing');
});

test('the panel renders a search field, tree icons and eye visibility buttons', async () => {
  const source = await readModule('domains/ui/outliner-body.tsx');
  const rowSource = await readModule('domains/ui/outliner-row.tsx');
  const toolbarSource = await readModule('domains/ui/outliner-toolbar.tsx');
  const headerSource = await readModule('domains/ui/outliner-body-header.tsx');
  const listSource = await readModule('domains/ui/outliner-list.tsx');
  assert.match(source, /import '\.\.\/concept\/concept-outliner-panel\.css';/);
  assert.match(toolbarSource, /type="search"/);
  assert.match(toolbarSource, /aria-label=\{t\('concept\.outliner\.search_label'\)\}/);
  assert.match(toolbarSource, /placeholder=\{t\('concept\.outliner\.search_placeholder'\)\}/);
  assert.match(toolbarSource, /value=\{query\}/);
  assert.match(toolbarSource, /onChange=\{event => onQueryChange\(event\.currentTarget\.value\)\}/);
  assert.match(source, /onQueryChange=\{setQuery\}/);
  assert.match(toolbarSource, /event\.key === 'Escape'/);
  assert.match(listSource, /t\('concept\.outliner\.no_match', \{ query: filterQuery \}\)/);
  assert.match(source, /filterQuery=\{view\.filter\.query\}/);
  assert.match(headerSource, /t\('concept\.outliner\.filter_summary', \{ count: filterCount \}\)/);
  assert.match(source, /filterCount=\{view\.filter\.matchedKeys\.size\}/);
  assert.match(headerSource, /t\('concept\.outliner\.filter_paused'\)/);
  // Kind icons come from the shared icon set, never copied artwork.
  assert.match(rowSource, /name=\{outlinerRowIcon\(row\.kind\)\}/);
  assert.match(rowSource, /className="concept-outliner__toggle concept-outlinerpanel__toggle"/);
  assert.match(rowSource, /name=\{collapsed && !filtering \? 'chevronRight' : 'chevronDown'\}/);
  // The right-hand visibility control is an eye button with an accessible name.
  assert.match(rowSource, /className="concept-outlinerpanel__eye"/);
  assert.match(rowSource, /name=\{row\.hidden \? 'eyeOff' : 'eye'\}/);
  assert.match(rowSource, /concept\.outliner\.show_named/);
  assert.match(rowSource, /concept\.outliner\.hide_named/);
  assert.match(rowSource, /aria-pressed=\{row\.hidden\}/);
  // Selection highlight and match highlight are rendered from real state.
  assert.match(listSource, /concept-outlinerpanel__row--selected/);
  assert.match(listSource, /concept-outlinerpanel__row--match/);
  assert.match(rowSource, /style=\{\{ paddingInlineStart: `\$\{row\.depth \* 14\}px` \}\}/);
});

test('order-sensitive gestures pause while filtering, safe commands stay wired', async () => {
  const source = await readModule('domains/ui/outliner-body.tsx');
  const rowSource = await readModule('domains/ui/outliner-row.tsx');
  const listSource = await readModule('domains/ui/outliner-list.tsx');
  // Drag regroup and reorder are refused while a query is active.
  assert.match(rowSource, /draggable=\{!filtering && row\.kind !== 'group' && row\.selectable\}/);
  assert.match(rowSource, /onDragOver=\{!filtering && row\.kind === 'group'/);
  assert.match(rowSource, /onDrop=\{!filtering && row\.kind === 'group'/);
  assert.match(source, /if \(filtering\) return;/);
  // The list folds the query and capability gates into one disable flag per
  // move control; the body binds the DRAWORDER gate through the shell, and the
  // row only renders the resulting disabled state.
  assert.match(
    listSource,
    /canMoveUp=\{!filtering\s*&& reorderPlan\(rows, key, 'up'\) !== null\s*&& gates\.canReorder\}/,
  );
  assert.match(
    listSource,
    /canMoveDown=\{!filtering\s*&& reorderPlan\(rows, key, 'down'\) !== null\s*&& gates\.canReorder\}/,
  );
  assert.match(source, /canReorder: shell\.canCommand\('DRAWORDER'\),/);
  assert.match(rowSource, /disabled=\{!canMoveUp\}/);
  assert.match(rowSource, /disabled=\{!canMoveDown\}/);
  assert.match(rowSource, /disabled=\{filtering\}/);
  assert.match(listSource, /aria-disabled=\{filtering \? 'true' : undefined\}/);
  // Safe operations still use the existing host command paths.
  assert.match(source, /shell\.runCommand\('HIDEOBJECTS'\)/);
  assert.match(source, /shell\.runCommand\('SHOWOBJECTS'\)/);
  assert.match(source, /shell\.runCommand\('UNISOLATEOBJECTS'\)/);
  assert.match(source, /shell\.runCommand\(plan\.command\)/);
  assert.match(source, /shell\.runCommand\(command\)/);
  assert.match(source, /groupCreateCommand\(groupName\)/);
  assert.match(source, /groupEditCommand\(/);
  assert.match(source, /groupRenameCommand\(row\.label, renameValue\)/);
  assert.match(listSource, /groupRenameCommand\(row\.label, renameValue\)/);
  assert.match(source, /ungroupCommands\(rows, dragKeys\)/);
  assert.match(source, /selectedOutlinerIds\(rows, selected\)/);
  assert.match(source, /selectBimEntities\(invoke, ids\)/);
  assert.match(source, /selectBimEntities\(invoke, row\.selectIds\)/);
  // All capability gates survive.
  for (const gate of ['GROUP', 'GROUPEDIT', 'HIDEOBJECTS', 'SHOWOBJECTS', 'UNISOLATEOBJECTS', 'DRAWORDER']) {
    assert.ok(source.includes(`shell.canCommand('${gate}')`), gate);
  }
  // The read is still the one frozen command and no new IPC name is invented.
  assert.match(source, /readOutliner\(invoke\)/);
  assert.doesNotMatch(source, /invoke\(\s*['"]/);
});

test('zoom to selection uses the host selection and the shared ZOOM OBJECT funnel', async () => {
  // The pure gate: only a positive host selection with an admitted command.
  assert.equal(outlinerZoomSelectionCommand(2, true), 'ZOOM OBJECT');
  assert.equal(outlinerZoomSelectionCommand(0, true), null);
  assert.equal(outlinerZoomSelectionCommand(2, false), null);

  const source = await readModule('domains/ui/outliner-body.tsx');
  const headerSource = await readModule('domains/ui/outliner-body-header.tsx');
  // Availability is read from the host's real selection count, never from the
  // panel's highlighted row set.
  assert.match(source, /const hostSelection = selectionCount\(shell\.status\?\.selection\);/);
  assert.match(
    source,
    /const zoomCommand = outlinerZoomSelectionCommand\(\s*hostSelection,\s*shell\.canCommand\('ZOOM OBJECT'\),\s*\);/,
  );
  assert.match(source, /const zoomTitle = hostSelection === 0/);
  // The exact line is dispatched through the one shell command funnel.
  assert.match(source, /void shell\.submitCommand\(zoomCommand\)\.catch/);
  assert.match(source, /zoomDisabled=\{zoomCommand === null\}/);
  assert.match(source, /zoomTitle=\{zoomTitle\}/);
  assert.match(source, /zoomToSelection=\{zoomToSelection\}/);
  assert.match(headerSource, /disabled=\{zoomDisabled\}/);
  assert.match(headerSource, /title=\{zoomTitle\}/);
  assert.match(headerSource, /onClick=\{zoomToSelection\}/);
  // Neutral disabled copy plus the host's own failure sentence, never fake success.
  assert.match(source, /concept\.outliner\.zoom_no_selection/);
  assert.match(source, /concept\.outliner\.zoom_unavailable/);
  assert.match(source, /concept\.outliner\.zoom_selection/);
  assert.match(headerSource, /t\('concept\.outliner\.zoom_failed', \{ reason: zoomError \}\)/);
  assert.match(headerSource, /role="alert"/);
  // No direct invoke bypass is added by the zoom action.
  assert.doesNotMatch(source, /invoke\(\s*['"]/);
  assert.equal(source.includes("invoke('cad_command'"), false);
});

test('erase uses the host selection and the shared ERASE funnel', async () => {
  // The pure gate: only a positive host selection with an admitted command.
  assert.equal(outlinerEraseSelectionCommand(2, true), 'ERASE');
  assert.equal(outlinerEraseSelectionCommand(0, true), null);
  assert.equal(outlinerEraseSelectionCommand(2, false), null);
  assert.equal(outlinerEraseSelectionCommand(1.5, true), null);
  assert.equal(outlinerEraseSelectionCommand('2', true), null);

  const source = await readModule('domains/ui/outliner-body.tsx');
  const headerSource = await readModule('domains/ui/outliner-body-header.tsx');
  // Availability is read from the host's real selection count, never from the
  // panel's highlighted row set.
  assert.match(source, /const hostSelection = selectionCount\(shell\.status\?\.selection\);/);
  assert.match(
    source,
    /const eraseCommand = outlinerEraseSelectionCommand\(\s*hostSelection,\s*shell\.canCommand\('ERASE'\),\s*\);/,
  );
  assert.doesNotMatch(source, /outlinerEraseSelectionCommand\(\s*selected/);
  // Disabled copy is neutral for no selection, unavailable and no document
  // (the no-document branch returns before the actions render).
  assert.match(source, /const eraseTitle = hostSelection === 0/);
  assert.match(source, /concept\.outliner\.erase_no_selection/);
  assert.match(source, /concept\.outliner\.erase_unavailable/);
  assert.match(source, /concept\.outliner\.erase_selection/);
  // The exact line is dispatched through the one shell command funnel, with no
  // local confirmation dialog and no optimistic/fake success.
  assert.match(source, /void shell\.submitCommand\(eraseCommand\)\.catch/);
  assert.match(source, /setEraseError\(reason instanceof Error \? reason\.message : String\(reason\)\)/);
  assert.match(source, /eraseDisabled=\{eraseCommand === null\}/);
  assert.match(source, /eraseTitle=\{eraseTitle\}/);
  assert.match(source, /eraseSelection=\{eraseSelection\}/);
  assert.match(headerSource, /disabled=\{eraseDisabled\}/);
  assert.match(headerSource, /title=\{eraseTitle\}/);
  assert.match(headerSource, /onClick=\{eraseSelection\}/);
  assert.match(headerSource, /t\('concept\.outliner\.erase_failed', \{ reason: eraseError \}\)/);
  assert.match(headerSource, /role="alert"/);
  assert.doesNotMatch(source, /window\.confirm|globalThis\.confirm|confirmErase/);
  assert.doesNotMatch(source, /erase_success|erased_success/);
  // The Erase button sits in the same action row as Zoom Selection, and the
  // host refresh still keys on the document, entity count, command log and
  // explicit nonce (no erase-local refresh path).
  assert.match(
    headerSource,
    /className="concept-outlinerpanel__actions"[\s\S]*?concept\.outliner\.zoom_selection[\s\S]*?concept\.outliner\.erase_selection/,
  );
  assert.match(source, /\}, \[documentLabel, entityCount, commandCount, nonce\]\);/);
  // No direct invoke bypass is added by the erase action.
  assert.doesNotMatch(source, /invoke\(\s*['"]/);
  assert.equal(source.includes("invoke('cad_command'"), false);
});

test('read, error, loading and truncated semantics survive the visual rework', async () => {
  const source = await readModule('domains/ui/outliner-body.tsx');
  const headerSource = await readModule('domains/ui/outliner-body-header.tsx');
  const listSource = await readModule('domains/ui/outliner-list.tsx');
  assert.match(source, /phase: 'ready' \| 'loading' \| 'error'/);
  assert.match(headerSource, /role="alert"/);
  assert.match(source, /reason=\{state\.reason\}/);
  assert.match(headerSource, /t\('concept\.outliner\.error', \{ reason \}\)/);
  assert.match(source, /selectionError=\{selectionError\}/);
  assert.match(headerSource, /t\('concept\.outliner\.selection_failed', \{ reason: selectionError \}\)/);
  assert.match(source, /loading=\{state\.phase === 'loading'\}/);
  assert.match(listSource, /loading \? t\('concept\.outliner\.loading'\) : t\('concept\.outliner\.empty'\)/);
  assert.match(source, /state\.answer\.truncated/);
  assert.match(listSource, /t\('concept\.outliner\.truncated'/);
  assert.match(source, /t\('concept\.outliner\.no_document'\)/);
  // Failure paths return early instead of reporting a fake success.
  assert.match(source, /if \(result\.kind === 'error'\) \{[\s\S]*?setSelectionError\(result\.reason\);[\s\S]*?return;/);
});

test('the panel stylesheet is scoped and carries the fixture metrics', async () => {
  const fixture = JSON.parse(await readFile(
    new URL('./fixtures/sketchup-2026-outliner-panel.json', import.meta.url),
    'utf8',
  ));
  const css = await readModule('domains/concept/concept-outliner-panel.css');
  assert.ok(css.includes('.concept-tray--default .concept-tray__body .concept-outlinerpanel'));
  // Panel
  assert.ok(css.includes(`gap: ${fixture.panel.gap}px;`));
  assert.ok(css.includes(`font-size: ${fixture.panel.fontSize}px;`));
  assert.ok(css.includes(`color: ${fixture.panel.textColor};`));
  // Search
  assert.ok(css.includes(`height: ${fixture.search.height}px;`));
  assert.ok(css.includes(`padding: 0 6px 0 ${fixture.search.paddingInlineStart}px;`));
  assert.ok(css.includes(`background: ${fixture.search.background};`));
  assert.ok(css.includes(`border: 1px solid ${fixture.search.border};`));
  assert.ok(css.includes(`border-radius: ${fixture.search.radius}px;`));
  assert.ok(css.includes(`color: ${fixture.search.iconColor};`));
  assert.ok(css.includes(`color: ${fixture.search.placeholder};`));
  assert.ok(css.includes(`outline: 2px solid ${fixture.search.focusOutline};`));
  // Tree
  assert.ok(css.includes(`border: 1px solid ${fixture.tree.border};`));
  assert.ok(css.includes(`min-height: ${fixture.tree.rowHeight}px;`));
  assert.ok(css.includes(`border-bottom: 1px solid ${fixture.tree.rowLine};`));
  assert.ok(css.includes(`color: ${fixture.tree.iconColor};`));
  assert.ok(css.includes(`background: ${fixture.tree.hover};`));
  assert.ok(css.includes(`background: ${fixture.tree.selected};`));
  assert.ok(css.includes(`background: ${fixture.tree.match};`));
  assert.ok(css.includes(`color: ${fixture.tree.hiddenText};`));
  assert.ok(css.includes(`flex: 0 0 ${fixture.tree.toggleSize}px;`));
  assert.ok(css.includes(`width: ${fixture.tree.eyeSize}px;`));
  assert.ok(css.includes(`height: ${fixture.tree.eyeSize}px;`));
  assert.ok(css.includes(`color: ${fixture.tree.glyphColor};`));
  assert.ok(css.includes(`opacity: ${fixture.tree.disabledOpacity};`));
  assert.ok(css.includes(`max-height: ${fixture.tree.maxHeight}px;`));
  // Row actions and drop zone
  assert.ok(css.includes(`min-height: ${fixture.action.rowActionHeight}px;`));
  assert.ok(css.includes(`font-size: ${fixture.action.rowActionFontSize}px;`));
  assert.ok(css.includes(`border: 1px dashed ${fixture.action.ungroupBorder};`));
  assert.ok(css.includes('.concept-outlinerpanel__actions'));
  assert.ok(css.includes('flex: 1 1 auto;'));
  assert.match(css, /concept-outlinerpanel__actions \{[^}]*flex-wrap: wrap;/);
  assert.doesNotMatch(css, /url\(|data:image|SketchUp|Trimble|2026|2027/i, 'no copied reference artwork');
});

test('the new Outliner copy is bilingual, neutral and free of development wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const added = [
    'concept.outliner.search_label',
    'concept.outliner.search_placeholder',
    'concept.outliner.filter_summary',
    'concept.outliner.no_match',
    'concept.outliner.filter_paused',
    'concept.outliner.zoom_selection',
    'concept.outliner.zoom_hint',
    'concept.outliner.zoom_no_selection',
    'concept.outliner.zoom_unavailable',
    'concept.outliner.zoom_failed',
    'concept.outliner.erase_selection',
    'concept.outliner.erase_hint',
    'concept.outliner.erase_no_selection',
    'concept.outliner.erase_unavailable',
    'concept.outliner.erase_failed',
    'concept.outliner.menu_label',
    'concept.outliner.menu_unavailable',
    'concept.outliner.rename_unavailable',
    'concept.outliner.rename_f2_hint',
    'concept.outliner.delete_hint',
    'concept.outliner.expand_all',
    'concept.outliner.collapse_all',
    'concept.outliner.expand_all_unavailable',
    'concept.outliner.collapse_all_unavailable',
  ];
  const devCopy = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bpending\b|宿主|\bhost\b/i;
  for (const key of added) {
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].length > 0, `zh empty ${key}`);
    assert.ok(en[key].length > 0, `en empty ${key}`);
    assert.doesNotMatch(zh[key], devCopy, `zh ${key}`);
    assert.doesNotMatch(en[key], devCopy, `en ${key}`);
  }
  assert.match(zh['concept.outliner.filter_summary'], /\{count\}/);
  assert.match(en['concept.outliner.filter_summary'], /\{count\}/);
  assert.match(zh['concept.outliner.no_match'], /\{query\}/);
  assert.match(en['concept.outliner.no_match'], /\{query\}/);
  assert.match(zh['concept.outliner.zoom_failed'], /\{reason\}/);
  assert.match(en['concept.outliner.zoom_failed'], /\{reason\}/);
  assert.match(zh['concept.outliner.erase_failed'], /\{reason\}/);
  assert.match(en['concept.outliner.erase_failed'], /\{reason\}/);
  // Every existing Outliner key stays bilingual and user-facing too.
  for (const key of Object.keys(zh).filter(name => name.startsWith('concept.outliner.'))) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.doesNotMatch(zh[key], devCopy, `zh ${key}`);
    assert.doesNotMatch(en[key], devCopy, `en ${key}`);
  }
});

test('each real row opens the row context menu and inline buttons keep their gestures', async () => {
  const source = await readModule('domains/ui/outliner-body.tsx');
  const rowSource = await readModule('domains/ui/outliner-row.tsx');
  const menuSource = await readModule('domains/ui/outliner-row-menu.tsx');
  // The row owns the press and suppresses the browser menu.
  assert.match(rowSource, /onContextMenu=\{event => onOpenMenu\(row, event\)\}/);
  assert.match(source, /onOpenMenu=\{openRowMenu\}/);
  assert.match(source, /event\.preventDefault\(\);/);
  assert.match(source, /event\.stopPropagation\(\);/);
  // Right-click on an inline button (except the row's own name button) or a
  // text field must not open the row menu.
  assert.match(source, /const button = target\.closest\('button'\);/);
  assert.match(source, /button\.classList\.contains\('concept-outlinerpanel__name'\)/);
  assert.match(source, /target\.closest\('input, textarea, select'\)/);
  // A right-click on an unselected selectable row selects it first through the
  // same selection wire; an already selected row keeps its multi-selection.
  assert.match(source, /if \(row\.selectable && !selected\.has\(outlinerRowKey\(row\)\)\) select\(row, false\);/);
  assert.match(source, /if \(row\.selectable && !selected\.has\(outlinerRowKey\(row\)\)\)/);
  assert.match(source, /select\(row, false\);/);
  // The menu resolves the current row by key and does not render for a row that
  // disappeared from the latest answer.
  assert.match(source, /const menuRow = rowMenu === null/);
  assert.match(source, /rows\.find\(row => outlinerRowKey\(row\) === rowMenu\.key\)/);
  assert.match(source, /rowMenu !== null && menuRow !== null && menuModel !== null/);
  // The overlay reuses the concept tray popup surface and the shared placement
  // helper instead of adding a second menu system.
  assert.match(menuSource, /className=\{\[\s*'concept-tray__menu',/);
  assert.match(menuSource, /'concept-outlinerpanel__menu',/);
  assert.match(menuSource, /className=\{\[\s*'concept-tray__menu-item',/);
  assert.match(menuSource, /placeContextMenu\(/);
  assert.match(menuSource, /data-yacr-outliner-menu="row"/);
});

test('the row menu keeps the shared keyboard, dismissal and focus contract', async () => {
  const source = await readModule('domains/ui/outliner-body.tsx');
  const rowSource = await readModule('domains/ui/outliner-row.tsx');
  const menuSource = await readModule('domains/ui/outliner-row-menu.tsx');
  // Focus stays on the menu root; the active item is exposed through
  // aria-activedescendant and every item has role="menuitem".
  assert.match(menuSource, /rootRef\.current\?\.focus\?\.\(\{ preventScroll: true \}\)/);
  assert.match(menuSource, /role="menu"/);
  assert.match(menuSource, /role="menuitem"/);
  assert.match(menuSource, /aria-label=\{label\}/);
  assert.match(menuSource, /aria-activedescendant=\{activeId\}/);
  assert.match(menuSource, /aria-disabled=\{disabled \? 'true' : undefined\}/);
  assert.match(menuSource, /title=\{t\(item\.titleKey\)\}/);
  // Arrow/Home/End/Enter/Escape/Tab reuse the shared enabled-item navigation.
  assert.match(menuSource, /nextEnabledIndex\(items, index, key === 'ArrowDown' \? 1 : -1\)/);
  assert.match(menuSource, /edgeEnabledIndex\(items, key === 'Home' \? 'first' : 'last'\)/);
  assert.match(menuSource, /if \(key === 'Escape' \|\| key === 'Tab'\)/);
  assert.match(menuSource, /if \(item\?\.enabled === true\) onRun\(item\)/);
  // Outside press, scroll, blur and resize close the menu; keyboard dismissal
  // returns focus to the row, and rename focuses the inline field.
  assert.match(menuSource, /document\.addEventListener\('pointerdown', onPointerDown, true\)/);
  assert.match(menuSource, /window\.addEventListener\('blur', dismiss\)/);
  assert.match(menuSource, /window\.addEventListener\('resize', dismiss\)/);
  assert.match(menuSource, /window\.addEventListener\('scroll', onScroll, true\)/);
  assert.match(source, /trigger\?\.focus\?\.\(\{ preventScroll: true \}\)/);
  assert.match(source, /if \(renaming !== null\) renameInputRef\.current\?\.focus\(\);/);
  assert.match(source, /renameInputRef=\{renameInputRef\}/);
  assert.match(rowSource, /ref=\{renameInputRef\}/);
  // No modal backdrop intercepts the press outside.
  assert.doesNotMatch(
    `${source}\n${rowSource}\n${menuSource}`,
    /concept-outlinerpanel__menu-backdrop|role="presentation"/,
  );
});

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
