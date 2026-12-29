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
import { BANNED, BODY, HEADER, LIST, MENU, ROW, TOOLBAR, importSet, physicalLines } from "./body-keeps.ts";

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
