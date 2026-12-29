// Split out of `concept-outliner-panel.test.ts` (piece 2) to keep both files within the 500-line gate.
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
export { ROWS };
