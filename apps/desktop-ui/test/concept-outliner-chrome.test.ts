// Concept Outliner body chrome split structure (round 177).
//
// The Outliner body keeps every piece of shared state, every handler, the menu
// model and its dispatch, drag/regroup/reorder and the one command funnel. The
// search/bulk toolbar, the actions/hints/alerts/group-name header and the row
// list with its states/drop zone/truncation/show-all live in display-only
// modules that only receive props and callbacks. This suite pins the exports,
// the import/render chain, the exact import sets, the state ownership, the DOM
// contract and the line headroom so the markup cannot drift back into the body.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const BODY = 'domains/ui/outliner-body.tsx';
const TOOLBAR = 'domains/ui/outliner-toolbar.tsx';
const HEADER = 'domains/ui/outliner-body-header.tsx';
const LIST = 'domains/ui/outliner-list.tsx';
const ROW = 'domains/ui/outliner-row.tsx';
const MENU = 'domains/ui/outliner-row-menu.tsx';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bhost\b|宿主|stub/i;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

test('the Outliner body keeps its public entry and mounts the three extracted views in order', async () => {
  const body = await readModule(BODY);
  const toolbar = await readModule(TOOLBAR);
  const header = await readModule(HEADER);
  const list = await readModule(LIST);
  const trayPanels = await readModule('domains/ui/tray-panels.tsx');
  const trayBody = await readModule('domains/ui/tray-body.tsx');

  // The host entry keeps its named export, props-free call and the tray chain.
  assert.match(body, /export function OutlinerBody\(\)/);
  assert.match(trayPanels, /export \{ OutlinerBody \} from '\.\/outliner-body\.tsx';/);
  assert.match(trayBody, /import \{[^}]*OutlinerBody[^}]*\} from '\.\/tray-panels\.tsx';/);
  assert.match(trayBody, /case 'outliner': return <OutlinerBody \/>;/);
  assert.ok(body.includes("import '../concept/concept-outliner-panel.css';"), 'body keeps the stylesheet');

  // Every extracted view is a named export, imported and rendered exactly once.
  assert.match(toolbar, /export function OutlinerToolbar\(/);
  assert.match(header, /export function OutlinerBodyHeader\(/);
  assert.match(list, /export function OutlinerList\(/);
  assert.ok(body.includes("import { OutlinerToolbar } from './outliner-toolbar.tsx';"));
  assert.ok(body.includes("import { OutlinerBodyHeader } from './outliner-body-header.tsx';"));
  assert.ok(body.includes("import { OutlinerList } from './outliner-list.tsx';"));
  for (const name of ['OutlinerToolbar', 'OutlinerBodyHeader', 'OutlinerList']) {
    assert.equal(body.split(`<${name}`).length - 1, 1, `${name}: one render site`);
    assert.doesNotMatch(body, new RegExp(`export function ${name}\\(`), `${name}: not redefined`);
    assert.ok(!body.includes(`interface ${name}Props`), `${name}: props type lives in its module`);
  }
  assert.ok(!toolbar.includes('export function OutlinerBodyHeader('));
  assert.ok(!toolbar.includes('export function OutlinerList('));
  assert.ok(!header.includes('export function OutlinerToolbar('));
  assert.ok(!header.includes('export function OutlinerList('));
  assert.ok(!list.includes('export function OutlinerToolbar('));
  assert.ok(!list.includes('export function OutlinerBodyHeader('));

  // DOM order is unchanged and the controlled row menu stays in the body.
  const toolbarAt = body.indexOf('<OutlinerToolbar');
  const headerAt = body.indexOf('<OutlinerBodyHeader');
  const listAt = body.indexOf('<OutlinerList');
  const menuAt = body.indexOf('<OutlinerRowMenu');
  assert.ok(toolbarAt > 0 && toolbarAt < headerAt && headerAt < listAt && listAt < menuAt,
    'toolbar, header, list, then the row menu');
  assert.ok(body.includes('className="concept-outlinerpanel"'));
  assert.ok(body.includes("import { OutlinerRowMenu } from './outliner-row-menu.tsx';"));
  assert.match(body, /<OutlinerRowMenu\b/);
  assert.ok(body.includes('menu={menuModel}'));
  assert.ok(body.includes('onRun={runRowMenu}'));
  assert.ok(body.includes('onDismiss={dismissRowMenu}'));

  // The body binds its existing values and callbacks as explicit props.
  for (const needle of [
    'query={query}',
    'onQueryChange={setQuery}',
    'canExpandOrCollapse={canExpandOrCollapse}',
    'expandAllTitle={expandAllTitle}',
    'collapseAllTitle={collapseAllTitle}',
    'expandAll={expandAll}',
    'collapseAll={collapseAll}',
  ]) {
    assert.ok(body.includes(needle), `toolbar prop ${needle}`);
  }
  for (const needle of [
    'zoomTitle={zoomTitle}',
    'zoomDisabled={zoomCommand === null}',
    'zoomToSelection={zoomToSelection}',
    'eraseTitle={eraseTitle}',
    'eraseDisabled={eraseCommand === null}',
    'eraseSelection={eraseSelection}',
    'zoomError={zoomError}',
    'eraseError={eraseError}',
    'filtering={filtering}',
    'showFilterSummary={filtering && rows.length > 0}',
    'filterCount={view.filter.matchedKeys.size}',
    'groupName={groupName}',
    'onGroupNameChange={setGroupName}',
    'groupSelected={groupSelected}',
    'phase={state.phase}',
    'reason={state.reason}',
    'selectionError={selectionError}',
  ]) {
    assert.ok(body.includes(needle), `header prop ${needle}`);
  }
  for (const needle of [
    'rows={rows}',
    'visible={visible}',
    'loading={state.phase === \'loading\'}',
    'filterQuery={view.filter.query}',
    'matchedKeys={view.filter.matchedKeys}',
    'filtering={filtering}',
    'collapsed={collapsed}',
    'selected={selected}',
    'renaming={renaming}',
    'renameValue={renameValue}',
    'renameInputRef={renameInputRef}',
    'rowMenuOpen={rowMenu !== null}',
    'eraseAvailable={eraseCommand !== null}',
    "canGroupEdit: shell.canCommand('GROUPEDIT'),",
    "canReorder: shell.canCommand('DRAWORDER'),",
    "canShow: shell.canCommand('SHOWOBJECTS'),",
    "canHide: shell.canCommand('HIDEOBJECTS'),",
    'canRenameRow={canRenameRow}',
    'onToggle={toggle}',
    'onSelect={select}',
    'onDragStart={beginDrag}',
    'onDragOver={rowDragOver}',
    'onDrop={rowDrop}',
    'onReorder={reorder}',
    'onHide={hide}',
    'onShow={show}',
    'onRemoveFromGroup={removeFromGroup}',
    'onBeginRename={beginRename}',
    'onCommitRename={commitRename}',
    'onCancelRename={() => setRenaming(null)}',
    'onChangeRenameValue={setRenameValue}',
    'onOpenMenu={openRowMenu}',
    'onRowKeyDown={rowRenameKeyDown}',
    'onNameKeyDown={outlinerRowNameKeyDown}',
    'onNameDoubleClick={rowRenameDoubleClick}',
    'onUngroupDragOver={ungroupDragOver}',
    'onUngroupDrop={ungroupDrop}',
    'truncated={state.answer !== null && state.answer.truncated}',
    'total={state.answer?.total ?? 0}',
    'hasHidden={rows.some(row => row.hidden)}',
    "showAllDisabled={!shell.canCommand('UNISOLATEOBJECTS')}",
    'onShowAll={showAllHidden}',
  ]) {
    assert.ok(body.includes(needle), `list prop ${needle}`);
  }
  assert.ok(body.includes('groupDisabled={selectedOutlinerIds(rows, selected).length === 0'));
  assert.ok(body.includes('|| groupCreateCommand(groupName) === null'));
  assert.ok(body.includes("|| !shell.canCommand('GROUP')}"));
});

test('the extracted views keep the exact DOM, aria and control contract', async () => {
  const toolbar = await readModule(TOOLBAR);
  const header = await readModule(HEADER);
  const list = await readModule(LIST);

  // Toolbar: search field first, then the two bulk buttons.
  for (const needle of [
    'className="concept-outlinerpanel__toolbar"',
    'className="concept-outlinerpanel__search"',
    'Icon name="search" size={14} className="concept-outlinerpanel__search-icon"',
    'type="search"',
    'className="concept-outlinerpanel__search-input"',
    'value={query}',
    "placeholder={t('concept.outliner.search_placeholder')}",
    "aria-label={t('concept.outliner.search_label')}",
    'onChange={event => onQueryChange(event.currentTarget.value)}',
    "if (event.key === 'Escape' && query !== '')",
    "onQueryChange('');",
    'onClick={expandAll}',
    'onClick={collapseAll}',
    '<Icon name="plus" size={12} />',
    '<Icon name="minus" size={12} />',
  ]) {
    assert.ok(toolbar.includes(needle), needle);
  }
  assert.equal((toolbar.match(/className="concept-outlinerpanel__viewbtn"/g) ?? []).length, 2);
  assert.equal((toolbar.match(/aria-label=\{t\('concept\.outliner\.expand_all'\)\}/g) ?? []).length, 1);
  assert.equal((toolbar.match(/aria-label=\{t\('concept\.outliner\.collapse_all'\)\}/g) ?? []).length, 1);
  assert.equal((toolbar.match(/disabled=\{!canExpandOrCollapse\}/g) ?? []).length, 2);
  assert.ok(toolbar.includes('title={expandAllTitle}'));
  assert.ok(toolbar.includes('title={collapseAllTitle}'));
  assert.ok(toolbar.indexOf('concept-outlinerpanel__search') < toolbar.indexOf('concept.outliner.expand_all'));
  assert.ok(toolbar.indexOf('concept.outliner.expand_all') < toolbar.indexOf('concept.outliner.collapse_all'));
  assert.equal((toolbar.match(/t\('concept\.outliner\.(expand_all|collapse_all)'\)/g) ?? []).length, 2,
    'button aria labels stay the real expand/collapse copy');

  // Header: actions row, neutral hints, failure alerts, filter summary, group row
  // and the read/selection errors in their original order.
  for (const needle of [
    'className="concept-outlinerpanel__actions"',
    "title={zoomTitle}",
    'disabled={zoomDisabled}',
    'onClick={zoomToSelection}',
    "t('concept.outliner.zoom_selection')",
    "title={eraseTitle}",
    'disabled={eraseDisabled}',
    'onClick={eraseSelection}',
    "t('concept.outliner.erase_selection')",
    "t('concept.outliner.zoom_hint')",
    "t('concept.outliner.erase_hint')",
    "t('concept.outliner.zoom_failed', { reason: zoomError })",
    "t('concept.outliner.erase_failed', { reason: eraseError })",
    "t('concept.outliner.hint')",
    "t('concept.outliner.rename_f2_hint')",
    "t('concept.outliner.delete_hint')",
    "{filtering ? (",
    "t('concept.outliner.filter_paused')",
    "t('concept.outliner.regroup_hint')",
    "{showFilterSummary ? (",
    'className="concept-outlinerpanel__summary"',
    'role="status"',
    "t('concept.outliner.filter_summary', { count: filterCount })",
    'className="concept-scenes__save"',
    'className="concept-scenes__name"',
    'value={groupName}',
    "placeholder={t('concept.outliner.group_name')}",
    "aria-label={t('concept.outliner.group_name')}",
    'onChange={event => onGroupNameChange(event.currentTarget.value)}',
    'disabled={groupDisabled}',
    'onClick={groupSelected}',
    "t('concept.outliner.group_selected')",
    "{phase === 'error' ? (",
    "t('concept.outliner.error', { reason })",
    "{selectionError !== '' ? (",
    "t('concept.outliner.selection_failed', { reason: selectionError })",
  ]) {
    assert.ok(header.includes(needle), needle);
  }
  assert.equal((header.match(/role="alert"/g) ?? []).length, 4, 'four host failure alerts');
  assert.equal((header.match(/role="status"/g) ?? []).length, 1, 'filter summary status');
  assert.ok(header.indexOf('concept-outlinerpanel__actions') < header.indexOf('concept.outliner.zoom_hint'));
  assert.ok(header.indexOf('concept.outliner.zoom_hint') < header.indexOf('concept.outliner.erase_hint'));
  assert.ok(header.indexOf('concept.outliner.zoom_failed') < header.indexOf('concept.outliner.erase_failed'));
  assert.ok(header.indexOf('concept.outliner.erase_failed') < header.indexOf('concept.outliner.rename_f2_hint'));
  assert.ok(header.indexOf('concept.outliner.rename_f2_hint') < header.indexOf('concept.outliner.delete_hint'));
  assert.ok(header.indexOf('concept.outliner.filter_paused') < header.indexOf('concept.outliner.filter_summary'));
  assert.ok(header.indexOf('concept.outliner.filter_summary') < header.indexOf('concept-scenes__save'));
  assert.ok(header.indexOf('concept-scenes__save') < header.indexOf('concept.outliner.error'));
  assert.ok(header.indexOf('concept.outliner.error') < header.indexOf('concept.outliner.selection_failed'));

  // List: empty/loading, no-match, the row list, then drop zone, truncation and
  // show-all. The match class reads the body's matched key set, never a query
  // heuristic, and every row prop is derived from the body's values/gates.
  for (const needle of [
    'rows.length === 0',
    "loading ? t('concept.outliner.loading') : t('concept.outliner.empty')",
    'visible.length === 0',
    "t('concept.outliner.no_match', { query: filterQuery })",
    'className="concept-outliner"',
    'const key = outlinerRowKey(row);',
    'const rowDeletable = outlinerRowDeletable(',
    "canRenameRow(row) ? 'F2' : null",
    "rowDeletable ? 'Delete' : null",
    'const isMatch = matchedKeys.has(key);',
    'concept-outlinerpanel__row--match',
    'concept-outlinerpanel__row--hidden',
    'concept-outlinerpanel__row--selected',
    'className="concept-outliner__ungroup concept-outlinerpanel__ungroup"',
    "aria-disabled={filtering ? 'true' : undefined}",
    "title={filtering ? t('concept.outliner.filter_paused') : undefined}",
    'onDragOver={onUngroupDragOver}',
    'onDrop={onUngroupDrop}',
    "t('concept.outliner.drop_to_ungroup')",
    'truncated ? (',
    "t('concept.outliner.truncated', {",
    'shown: rows.length,',
    'total,',
    'hasHidden ? (',
    'disabled={showAllDisabled}',
    'onClick={onShowAll}',
    "t('concept.outliner.show_all')",
    'row={row}',
    'rowKey={key}',
    'filtering={filtering}',
    'collapsed={collapsed.has(key)}',
    'selected={isSelected}',
    'renaming={renaming === key}',
    'rowClass={rowClass}',
    'rowShortcuts={rowShortcuts}',
    'canRename={canRenameRow(row)}',
    'canSaveRename={groupRenameCommand(row.label, renameValue) !== null',
    '&& gates.canGroupEdit}',
    'canGroupEdit={gates.canGroupEdit}',
    'showRenameButton={renaming !== key && row.kind === \'group\'',
    'canRemoveFromGroup={groupEditCommand(',
    "canMoveUp={!filtering",
    "&& reorderPlan(rows, key, 'up') !== null",
    '&& gates.canReorder}',
    "&& reorderPlan(rows, key, 'down') !== null",
    'canShow={gates.canShow}',
    'canHide={gates.canHide}',
    'renameValue={renameValue}',
    'renameInputRef={renameInputRef}',
    'onToggle={onToggle}',
    'onSelect={onSelect}',
    'onDragStart={onDragStart}',
    'onDragOver={onDragOver}',
    'onDrop={onDrop}',
    'onReorder={onReorder}',
    'onHide={onHide}',
    'onShow={onShow}',
    'onRemoveFromGroup={onRemoveFromGroup}',
    'onBeginRename={onBeginRename}',
    'onCommitRename={onCommitRename}',
    'onCancelRename={onCancelRename}',
    'onChangeRenameValue={onChangeRenameValue}',
    'onOpenMenu={onOpenMenu}',
    'onRowKeyDown={onRowKeyDown}',
    'onNameKeyDown={onNameKeyDown}',
    'onNameDoubleClick={onNameDoubleClick}',
    'import { OutlinerRow as OutlinerRowView } from \'./outliner-row.tsx\';',
    '<OutlinerRowView',
  ]) {
    assert.ok(list.includes(needle), needle);
  }
  assert.ok(list.indexOf('concept-outliner') < list.indexOf('concept-outlinerpanel__ungroup'));
  assert.ok(list.indexOf('concept-outlinerpanel__ungroup') < list.indexOf('concept.outliner.truncated'));
  assert.ok(list.indexOf('concept.outliner.truncated') < list.indexOf('concept.outliner.show_all'));
});

test('the extracted views are display-only, import only their display boundary and form no cycles', async () => {
  const body = await readModule(BODY);
  const toolbar = await readModule(TOOLBAR);
  const header = await readModule(HEADER);
  const list = await readModule(LIST);

  // Exact import sets: React, the i18n hook, icons, the pure row helpers and the
  // one row renderer. Nothing else is pulled into the display modules.
  assert.deepEqual(importSet(toolbar), ['../../context.ts', '../../icons.tsx']);
  assert.deepEqual(importSet(header), ['../../context.ts']);
  assert.deepEqual(importSet(list), [
    '../../context.ts',
    '../concept/outliner.ts',
    './outliner-row.tsx',
    'react',
  ]);
  for (const [name, source] of [['toolbar', toolbar], ['header', header], ['list', list]]) {
    for (const match of source.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
      assert.match(match[1], /\.(ts|tsx)$/, `${name}: explicit ${match[1]}`);
    }
    assert.doesNotMatch(source, /from ['"][^'"]*outliner-body\.tsx/, `${name}: no body import`);
    assert.ok(source.includes("import { useI18n } from '../../context.ts';"), `${name}: i18n hook only`);
    assert.doesNotMatch(source, /^import ['"]/m, `${name}: no side-effect imports`);
    for (const sibling of ['outliner-toolbar.tsx', 'outliner-body-header.tsx', 'outliner-list.tsx']) {
      if (sibling !== `${name}.tsx`) {
        assert.doesNotMatch(source, new RegExp(`from ['"][^'"]*${sibling.replace('.', '\\.')}['"]`),
          `${name}: no sibling cycle to ${sibling}`);
      }
    }
    assert.ok(!source.includes('OutlinerRowMenu'), `${name}: menu overlay stays in the body`);
  }
  // The list is the only new view that renders the row, and only the body
  // imports the three views or the row menu overlay.
  assert.ok(list.includes('./outliner-row.tsx'));
  assert.ok(!toolbar.includes('OutlinerRow'));
  assert.ok(!header.includes('OutlinerRow'));
  assert.ok(!list.includes('./outliner-row-menu.tsx'));
  assert.ok(body.includes('./outliner-row-menu.tsx'));

  // The row renderer, menu overlay, pure model and the views never import the
  // body or each other back.
  for (const name of [
    ROW,
    MENU,
    'domains/concept/outliner.ts',
    TOOLBAR,
    HEADER,
    LIST,
  ]) {
    const source = await readModule(name);
    assert.doesNotMatch(source, /from ['"][^'"]*outliner-body\.tsx['"]/, `${name}: no cycle to the body`);
    assert.ok(!source.includes('outliner-toolbar.tsx') || name === TOOLBAR, `${name}: no toolbar cycle`);
    assert.ok(!source.includes('outliner-body-header.tsx') || name === HEADER, `${name}: no header cycle`);
    assert.ok(!source.includes('outliner-list.tsx') || name === LIST, `${name}: no list cycle`);
  }
  const rowSource = await readModule(ROW);
  const menuSource = await readModule(MENU);
  assert.doesNotMatch(rowSource, /outliner-row-menu|concept-outliner-panel\.css|commands\/context-menu/);
  assert.ok(!rowSource.includes('outliner-body-header'));
  assert.ok(!rowSource.includes('outliner-list'));
  assert.ok(!menuSource.includes('outliner-toolbar'));

  // Display-only: no state, effect, shell, command funnel, IPC, active-store
  // write, persistence or global event wiring in any extracted view.
  for (const [name, source] of [['toolbar', toolbar], ['header', header], ['list', list]]) {
    for (const forbidden of [
      'useState',
      'useRef',
      'useEffect',
      'useLayoutEffect',
      'useMemo',
      'useSyncExternalStore',
      'useReducer',
      'useCallback',
      'useShell',
      'shell.',
      'submitCommand',
      'runCommand',
      'readOutliner',
      'invoke(',
      'cad_command',
      "shell.canCommand('",
      "runCommand('HIDEOBJECTS'",
      "runCommand('SHOWOBJECTS'",
      "runCommand('UNISOLATEOBJECTS'",
      'localStorage',
      'sessionStorage',
      'document.',
      'window.',
      'addEventListener',
      'window.confirm',
      'globalThis.confirm',
    ]) {
      assert.ok(!source.includes(forbidden), `${name} must not ${forbidden}`);
    }
  }
});

test('the body keeps every shared state owner, handler and the one funnel; new modules own none', async () => {
  const body = await readModule(BODY);
  const toolbar = await readModule(TOOLBAR);
  const header = await readModule(HEADER);
  const list = await readModule(LIST);
  const row = await readModule(ROW);
  const menu = await readModule(MENU);

  for (const needle of [
    "const [nonce, setNonce] = useState(0);",
    'const [collapsed, setCollapsed] = useState<ReadonlySet<string>>(() => new Set<string>());',
    "const [selectionError, setSelectionError] = useState('');",
    "const [zoomError, setZoomError] = useState('');",
    "const [eraseError, setEraseError] = useState('');",
    'const [renaming, setRenaming] = useState<string | null>(null);',
    "const [renameValue, setRenameValue] = useState('');",
    'const [selected, setSelected] = useState<ReadonlySet<string>>(() => new Set<string>());',
    "const [groupName, setGroupName] = useState('');",
    'const [dragKeys, setDragKeys] = useState<ReadonlySet<string>>(() => new Set<string>());',
    "const [query, setQuery] = useState('');",
    'const [rowMenu, setRowMenu] = useState<{',
    'const renameInputRef = useRef<HTMLInputElement | null>(null);',
    'const documentRef = useRef<string | null>(documentLabel);',
    'documentRef.current = documentLabel;',
    'const [state, setState] = useState<{',
    'const toggle = (row: OutlinerRow) => {',
    'const expandAll = () => {',
    'const collapseAll = () => {',
    'const select = (row: OutlinerRow, additive: boolean) => {',
    'const reorder = (row: OutlinerRow, direction: \'up\' | \'down\') => {',
    'const dropToUngroup = () => {',
    'const dropOnGroup = (row: OutlinerRow) => {',
    'const beginDrag = (row: OutlinerRow) => {',
    'const rowDragOver = (row: OutlinerRow, event: React.DragEvent<HTMLLIElement>) => {',
    'const rowDrop = (row: OutlinerRow, event: React.DragEvent<HTMLLIElement>) => {',
    'const groupSelected = () => {',
    'const hide = (row: OutlinerRow) => {',
    'const show = (row: OutlinerRow) => {',
    'const beginRename = (row: OutlinerRow) => {',
    'const commitRename = (row: OutlinerRow) => {',
    'const removeFromGroup = (row: OutlinerRow) => {',
    'const openRowMenuForKey = (',
    'const outlinerRowNameKeyDown = (key: string, event: React.KeyboardEvent<HTMLButtonElement>) => {',
    'const rowDeleteKeyDown = (row: OutlinerRow, event: React.KeyboardEvent<HTMLLIElement>) => {',
    'const rowRenameKeyDown = (row: OutlinerRow, event: React.KeyboardEvent<HTMLLIElement>) => {',
    'const rowRenameDoubleClick = (row: OutlinerRow, event: React.MouseEvent<HTMLElement>) => {',
    'const menuRow = rowMenu === null',
    'const menuModel = rowMenu !== null && menuRow !== null',
    'const openRowMenu = (row: OutlinerRow, event: React.MouseEvent<HTMLLIElement>) => {',
    'const dismissRowMenu = (restoreFocus: boolean) => {',
    'const runRowMenu = (item: OutlinerMenuItem) => {',
    'const ungroupDragOver = (event: React.DragEvent<HTMLDivElement>) => {',
    'const ungroupDrop = (event: React.DragEvent<HTMLDivElement>) => {',
    'const showAllHidden = () => {',
  ]) {
    assert.ok(body.includes(needle), needle);
  }
  assert.equal((body.match(/\buseState[<(]/g) ?? []).length, 13, 'body keeps all panel state');
  assert.equal((body.match(/\buseRef[<(]/g) ?? []).length, 2,
    'body keeps the rename input ref and the document identity guard');
  assert.equal(body.split('readOutliner(invoke)').length - 1, 1, 'one read site');
  assert.equal(body.split('void shell.submitCommand(zoomCommand)').length - 1, 1, 'one zoom funnel site');
  assert.equal(body.split('void shell.submitCommand(eraseCommand)').length - 1, 1, 'one erase funnel site');
  assert.equal(body.split('buildOutlinerRowMenu(menuRow, {').length - 1, 1, 'one menu model site');
  assert.ok(!body.includes("invoke('"));
  assert.ok(!body.includes('cad_command'));
  assert.ok(!body.includes('localStorage'));
  assert.ok(!body.includes('sessionStorage'));

  for (const [name, source] of [['toolbar', toolbar], ['header', header], ['list', list]]) {
    assert.ok(!source.includes('useState'), `${name}: no state hook`);
    assert.ok(!source.includes('useRef'), `${name}: no ref`);
    assert.ok(!source.includes('useEffect'), `${name}: no effect`);
    assert.ok(!source.includes('useReducer'), `${name}: no reducer`);
  }
  assert.equal((row.match(/\buseState[<(]/g) ?? []).length, 0);
  assert.equal((row.match(/\buseRef[<(]/g) ?? []).length, 0);
  assert.equal((menu.match(/\buseState[<(]/g) ?? []).length, 2, 'only the row menu overlay state');
});

test('the split files stay within the line budget, keep explicit types and carry no brand or development wording', async () => {
  const body = await readModule(BODY);
  const toolbar = await readModule(TOOLBAR);
  const header = await readModule(HEADER);
  const list = await readModule(LIST);

  const bodyLines = physicalLines(body);
  assert.ok(bodyLines >= 500 && bodyLines <= 680, `outliner-body.tsx ${bodyLines} lines within 500-680`);
  assert.ok(bodyLines < 1000, 'body under the code-file ceiling');
  for (const [name, source, low, high] of [
    ['outliner-toolbar.tsx', toolbar, 40, 120],
    ['outliner-body-header.tsx', header, 100, 180],
    ['outliner-list.tsx', list, 180, 320],
  ]) {
    const lines = physicalLines(source);
    assert.ok(lines >= low && lines <= high, `${name}: ${lines} lines within ${low}-${high}`);
    assert.ok(lines < 1000, `${name}: under the code-file ceiling`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }

  // The split names stay descriptive (no numeric part suffix), and every new
  // component is a named function export with a props interface.
  for (const name of ['outliner-toolbar.tsx', 'outliner-body-header.tsx', 'outliner-list.tsx']) {
    assert.doesNotMatch(name, /part\d+/i, `${name}: no numeric part name`);
  }
  assert.match(toolbar, /export interface OutlinerToolbarProps \{/);
  assert.match(header, /export interface OutlinerBodyHeaderProps \{/);
  assert.match(list, /export interface OutlinerListProps \{/);
  assert.match(list, /export interface OutlinerListGates \{/);
  assert.match(toolbar, /export function OutlinerToolbar\(\{/);
  assert.match(header, /export function OutlinerBodyHeader\(\{/);
  assert.match(list, /export function OutlinerList\(\{/);

  // Every import in the new views is explicit and the type-only imports stay
  // type-only (strippable TS syntax).
  for (const source of [body, toolbar, header, list]) {
    assert.doesNotMatch(source, /\benum\s+[A-Za-z_$]/, 'no enum syntax');
    assert.doesNotMatch(source, /\bnamespace\s+[A-Za-z_$]/, 'no namespace syntax');
  }
  assert.ok(list.includes("import type { OutlinerRow } from '../concept/outliner.ts';"));
  assert.ok(!/import \{[^}]*\bOutlinerRow\b[^}]*\} from '\.\.\/concept\/outliner\.ts'/.test(list),
    'row model stays a type-only import');
  assert.ok(!body.includes("import { OutlinerRow as OutlinerRowView }"));
  assert.ok(body.includes("import type {\n  OutlinerAnswer,\n  OutlinerMenuItem,\n  OutlinerRow,\n  OutlinerRowMenuKeyModifiers,\n} from '../concept/outliner.ts';"));

  // Every copy key the views render exists in both catalogs and stays neutral.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set<string>();
  for (const source of [toolbar, header, list]) {
    for (const match of source.matchAll(/t\('([^']+)'/g)) keys.add(match[1]);
  }
  assert.ok(keys.size > 0, 'the views render catalog copy');
  for (const key of keys) {
    assert.ok(key.startsWith('concept.outliner.'), key);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
});
