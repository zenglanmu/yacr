// Concept Tags panel toolbar/notice/header split (round 185).
//
// The Tags body keeps every shared state owner, the store read/write paths,
// the search filter, the create action and the row/colour handlers; the
// toolbar, the refusal/list states/current line and the column header live in
// display-only modules that only receive props and callbacks. This suite pins
// the named exports, the old entry's import/render chain, the exact DOM and
// aria contract, the explicit import sets, the no-cycle boundary, the state
// ownership and the line headroom so the markup cannot drift back into the
// body.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const PANEL = 'domains/concept/ConceptTagsPanel.tsx';
const LIST = 'domains/concept/TagsPanelList.tsx';
const TOOLBAR = 'domains/concept/TagsPanelToolbar.tsx';
const NOTICE = 'domains/concept/TagsPanelNotice.tsx';
const HEADER = 'domains/concept/TagsPanelHeader.tsx';
const ROW = 'domains/concept/TagsPanelRow.tsx';
const EDITOR = 'domains/concept/TagsColorEditor.tsx';
const HELPER = 'domains/concept/tags.ts';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bstub\b|\bADR\b|\bcontract\b/;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

test('the toolbar, notice and header are named exports wired through the old panel entry', async () => {
  const panel = await readModule(PANEL);
  const list = await readModule(LIST);
  const toolbar = await readModule(TOOLBAR);
  const notice = await readModule(NOTICE);
  const header = await readModule(HEADER);
  const dispatcher = await readModule('domains/ui/tray-body.tsx');

  // The host entry and the tray chain still reach the same named export.
  assert.match(panel, /export function ConceptTagsPanel\(\)/);
  assert.match(panel, /export function conceptTagsStore\(\): LayersStore/);
  assert.ok(panel.includes("import './concept-tags.css';"));
  assert.ok(dispatcher.includes("import { ConceptTagsPanel } from '../concept/ConceptTagsPanel.tsx';"));
  assert.ok(dispatcher.includes("case 'conceptTags': return <ConceptTagsPanel />;"));

  // New views are named exports with their own props contract.
  assert.match(toolbar, /export function TagsPanelToolbar\(/);
  assert.ok(toolbar.includes('interface TagsPanelToolbarProps {'));
  for (const field of [
    'readonly busy: boolean;',
    'readonly createText: string;',
    'readonly query: string;',
    'readonly onCreateText: (text: string) => void;',
    'readonly onCreate: () => void;',
    'readonly onClearCreate: () => void;',
    'readonly onSearch: (text: string) => void;',
  ]) {
    assert.ok(toolbar.includes(field), field);
  }
  assert.match(notice, /export function TagsPanelNotice\(/);
  assert.ok(notice.includes('interface TagsPanelNoticeProps {'));
  assert.ok(notice.includes('readonly message: string | null;'));
  assert.ok(notice.includes('readonly reason: string | null;'));
  assert.match(notice, /export function TagsPanelEmptyStates\(/);
  assert.ok(notice.includes('interface TagsPanelEmptyStatesProps {'));
  assert.ok(notice.includes('readonly empty: ConceptTagsEmpty;'));
  assert.ok(notice.includes('readonly noMatches: boolean;'));
  assert.ok(notice.includes('readonly trimmedQuery: string;'));
  assert.match(notice, /export function TagsPanelCurrentLine\(/);
  assert.ok(notice.includes('interface TagsPanelCurrentLineProps {'));
  assert.ok(notice.includes('readonly current: string | null;'));
  assert.match(header, /export function TagsPanelTableHead\(/);

  // The panel and the list import each module and render every view once.
  assert.ok(panel.includes("import { TagsPanelToolbar } from './TagsPanelToolbar.tsx';"));
  assert.ok(panel.includes(
    "import { TagsPanelCurrentLine, TagsPanelNotice } from './TagsPanelNotice.tsx';",
  ));
  assert.ok(panel.includes("import { TagsPanelList } from './TagsPanelList.tsx';"));
  assert.ok(list.includes("import { TagsPanelEmptyStates } from './TagsPanelNotice.tsx';"));
  assert.ok(list.includes("import { TagsPanelTableHead } from './TagsPanelHeader.tsx';"));
  for (const name of [
    'TagsPanelToolbar',
    'TagsPanelNotice',
    'TagsPanelCurrentLine',
    'TagsPanelList',
  ]) {
    assert.equal(panel.split(`<${name}`).length - 1, 1, `${name}: one render site`);
    assert.doesNotMatch(panel, new RegExp(`export function ${name}\\(`), `${name}: not redefined`);
    assert.ok(!panel.includes(`interface ${name}Props`), `${name}: props type lives in its module`);
  }
  for (const name of ['TagsPanelEmptyStates', 'TagsPanelTableHead']) {
    assert.equal(list.split(`<${name}`).length - 1, 1, `${name}: one render site in the list`);
    assert.doesNotMatch(list, new RegExp(`export function ${name}\\(`), `${name}: not redefined`);
    assert.ok(!list.includes(`interface ${name}Props`), `${name}: props type lives in its module`);
    assert.ok(!panel.includes(`<${name}`), `${name}: moved out of the body`);
  }

  // The moved markup is gone from the body and no class name is duplicated.
  for (const gone of [
    'className="concept-tags__toolbar"',
    'className="concept-tags__message"',
    'className="concept-tags__head"',
    'className="concept-tags__state"',
    'className="concept-tags__current-line"',
    'className="concept-tags__add"',
    'className="concept-tags__new"',
    'type="search"',
    "t('concept.tags.search_empty'",
  ]) {
    assert.ok(!panel.includes(gone), `panel no longer carries ${gone}`);
  }
});

test('the toolbar keeps the exact add, new-name and search DOM with props-only callbacks', async () => {
  const toolbar = await readModule(TOOLBAR);

  // Root and controls in the original paint order.
  assert.ok(toolbar.includes(
    '<div className="concept-tags__toolbar" role="toolbar" aria-label={t(\'concept.tags.toolbar\')}>',
  ));
  const addAt = toolbar.indexOf('concept-tags__add');
  const newAt = toolbar.indexOf('concept-tags__new');
  const searchAt = toolbar.indexOf('concept-tags__search"');
  assert.ok(addAt > 0 && addAt < newAt && newAt < searchAt, 'add, new-name, search in order');

  for (const needle of [
    'type="button"',
    'className="concept-tags__add"',
    "aria-label={t('concept.tags.add')}",
    "title={t('concept.tags.add')}",
    'disabled={busy}',
    'onClick={onCreate}',
    '<Icon name="plus" size={14} />',
    'className="concept-tags__new"',
    'type="text"',
    'value={createText}',
    "placeholder={t('concept.tags.new_name')}",
    "aria-label={t('concept.tags.new_name')}",
    'readOnly={busy}',
    'onChange={event => { onCreateText(event.currentTarget.value); }}',
    '<span className="concept-tags__search">',
    '<Icon name="search" size={13} />',
    'type="search"',
    'className="concept-tags__search-input"',
    'value={query}',
    "placeholder={t('concept.tags.search')}",
    "aria-label={t('concept.tags.search')}",
    'autoComplete="off"',
    'spellCheck={false}',
    'onChange={event => onSearch(event.currentTarget.value)}',
    'className="concept-tags__search-clear"',
    "title={t('concept.tags.search_clear')}",
    "aria-label={t('concept.tags.search_clear')}",
    'onClick={() => onSearch(\'\')}',
    '<Icon name="close" size={11} />',
    '{query !== \'\' ? (',
  ]) {
    assert.ok(toolbar.includes(needle), needle);
  }

  // Both fields keep the IME guard and the same Enter/Escape behavior.
  assert.ok(toolbar.includes('function composing(event: KeyboardEvent<Element>): boolean {'));
  assert.ok(toolbar.includes('event.nativeEvent.isComposing || event.keyCode === 229'));
  assert.ok(toolbar.includes('if (composing(event)) return;'));
  assert.ok(toolbar.includes("if (event.key === 'Enter') {"));
  assert.ok(toolbar.includes('event.preventDefault();'));
  assert.ok(toolbar.includes('onCreate();'));
  assert.ok(toolbar.includes("event.key === 'Escape'"));
  assert.ok(toolbar.includes('event.stopPropagation();'));
  assert.ok(toolbar.includes('onClearCreate();'));
  assert.ok(toolbar.includes("if (event.key === 'Escape' && query !== '') {"));
  assert.ok(toolbar.includes("onClick={() => onSearch('')}"));

  // The search icon sits inside the input before the clear button.
  const searchIconAt = toolbar.indexOf('<Icon name="search" size={13} />');
  const searchInputAt = toolbar.indexOf('concept-tags__search-input');
  const clearAt = toolbar.indexOf('concept-tags__search-clear');
  assert.ok(searchIconAt > 0 && searchIconAt < searchInputAt && searchInputAt < clearAt,
    'search icon, input, clear in order');
  assert.ok(toolbar.indexOf('{query !== \'\' ? (') < clearAt, 'the clear button stays conditional on the query');
});

test('the notice, list states, current line and header keep their exact DOM and order', async () => {
  const notice = await readModule(NOTICE);
  const header = await readModule(HEADER);

  // The refusal line keeps role=alert and only renders when there is a message.
  assert.ok(notice.includes('if (message === null) return null;'));
  assert.ok(notice.includes(
    '<p className="concept-tags__message" role="alert" title={reason ?? undefined}>',
  ));
  assert.ok(notice.includes('{message}'));

  // The honest list states keep their exact copy and the no-match role=status.
  const loadingAt = notice.indexOf("empty === 'loading'");
  const waitingAt = notice.indexOf("empty === 'waiting'");
  const emptyAt = notice.indexOf("empty === 'empty'");
  const noMatchesAt = notice.indexOf('noMatches ? (');
  assert.ok(loadingAt > 0 && loadingAt < waitingAt && waitingAt < emptyAt && emptyAt < noMatchesAt,
    'loading, waiting, empty, no-matches in order');
  for (const needle of [
    'className="concept-tags__state"',
    "t('concept.tags.loading')",
    "t('host.poll_not_ready')",
    "t('concept.tags.empty')",
    'role="status"',
    "t('concept.tags.search_empty', { query: trimmedQuery })",
    "t('concept.tags.current_line', { name: current ?? t('concept.tags.no_current') })",
    '<p className="concept-tags__current-line">',
  ]) {
    assert.ok(notice.includes(needle), needle);
  }
  assert.ok(notice.indexOf('export function TagsPanelNotice(')
    < notice.indexOf('export function TagsPanelEmptyStates('));
  assert.ok(notice.indexOf('export function TagsPanelEmptyStates(')
    < notice.indexOf('export function TagsPanelCurrentLine('));

  // The column header keeps its four cells in order with the same labels.
  assert.ok(header.includes('<div className="concept-tags__head" role="row">'));
  const eyeAt = header.indexOf('concept-tags__head-eye');
  const nameAt = header.indexOf('concept-tags__head-name');
  const dashesAt = header.indexOf('concept-tags__head-dashes');
  const actionsAt = header.indexOf('concept-tags__head-actions');
  assert.ok(eyeAt > 0 && eyeAt < nameAt && nameAt < dashesAt && dashesAt < actionsAt,
    'eye, name, dashes, actions headers in order');
  for (const needle of [
    'role="columnheader"',
    "aria-label={t('concept.tags.col_visible')}",
    "t('concept.tags.col_name')",
    "t('concept.tags.col_dashes')",
    "aria-label={t('concept.tags.col_actions')}",
  ]) {
    assert.ok(header.includes(needle), needle);
  }
});

test('the new views stay presentational, one-way and outside the shared state', async () => {
  const panel = await readModule(PANEL);
  const list = await readModule(LIST);
  const toolbar = await readModule(TOOLBAR);
  const notice = await readModule(NOTICE);
  const header = await readModule(HEADER);
  const row = await readModule(ROW);
  const editor = await readModule(EDITOR);
  const helper = await readModule(HELPER);

  assert.deepEqual(importSet(toolbar), [
    '../../context.ts',
    '../../icons.tsx',
    'react',
  ]);
  assert.deepEqual(importSet(notice), [
    '../../context.ts',
    './tags.ts',
  ]);
  assert.deepEqual(importSet(header), [
    '../../context.ts',
  ]);
  for (const source of [toolbar, notice, header]) {
    for (const match of source.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
      assert.match(match[1], /\.(ts|tsx)$/, `explicit ${match[1]}`);
    }
    assert.doesNotMatch(source, /^import ['"]/m, 'no side-effect import');
  }
  assert.ok(toolbar.includes("import type { KeyboardEvent } from 'react';"));
  assert.ok(toolbar.includes("import { useI18n } from '../../context.ts';"));
  assert.ok(toolbar.includes("import { Icon } from '../../icons.tsx';"));
  assert.ok(notice.includes("import { useI18n } from '../../context.ts';"));
  assert.ok(notice.includes("import type { ConceptTagsEmpty } from './tags.ts';"));
  assert.doesNotMatch(notice, /^import \{[^}]*\} from ['"]\.\/tags\.ts['"]/m);
  assert.ok(header.includes("import { useI18n } from '../../context.ts';"));

  // No cycle: no new view imports the panel or a sibling view, and the helper
  // never reaches back to them.
  assert.doesNotMatch(list, /from ['"][^'"]*ConceptTagsPanel[^'"]*['"]/, 'list: no panel import');
  for (const [name, source] of [
    ['toolbar', toolbar],
    ['notice', notice],
    ['header', header],
  ]) {
    assert.doesNotMatch(source, /from ['"][^'"]*ConceptTagsPanel[^'"]*['"]/, `${name}: no panel import`);
    assert.doesNotMatch(
      source,
      /from ['"][^'"]*Tags(?:PanelRow|ColorEditor|PanelToolbar|PanelNotice|PanelHeader|PanelList)[^'"]*['"]/,
      `${name}: no sibling view import`,
    );
    assert.doesNotMatch(
      source,
      /<ConceptTagsPanel|<TagsPanelRow|<TagsColorEditor|<TagsPanelToolbar|<TagsPanelNotice|<TagsPanelEmptyStates|<TagsPanelCurrentLine|<TagsPanelTableHead|<TagsPanelList/,
      `${name}: no view render`,
    );
  }
  for (const viewName of [
    'ConceptTagsPanel',
    'TagsPanelRow',
    'TagsColorEditor',
    'TagsPanelToolbar',
    'TagsPanelNotice',
    'TagsPanelHeader',
    'TagsPanelTableHead',
    'TagsPanelList',
  ]) {
    assert.ok(!helper.includes(viewName), `the helper never reaches back to ${viewName}`);
  }

  // Display only: no local hooks, store, shell, IPC, commands or storage.
  for (const [name, source] of [
    ['toolbar', toolbar],
    ['notice', notice],
    ['header', header],
    ['list', list],
  ]) {
    assert.doesNotMatch(source, /\buse(State|Effect|LayoutEffect|Ref|Memo|Reducer|Callback|SyncExternalStore)\b/,
      `${name}: no local state, ref or effect`);
    for (const forbidden of [
      'useShell', 'shell.', 'invoke(', 'store.', 'runCommand', 'submitCommand',
      'cad_', 'localStorage', 'sessionStorage', 'addEventListener', 'window.', 'document.',
      'setForm', 'setColorDraft', 'setQuery', 'conceptTagsStore',
    ]) {
      assert.ok(!source.includes(forbidden), `${name} must not contain ${forbidden}`);
    }
  }

  // The body keeps every shared owner and real write path.
  for (const needle of [
    'const store = conceptTagsStore();',
    'const state = useSyncExternalStore(store.subscribe, store.getState);',
    'const [form, setForm] = useState<ConceptTagsFormState>(EMPTY_CONCEPT_TAGS_FORM);',
    "const [query, setQuery] = useState('');",
    'const [colorDraft, setColorDraft] = useState<ConceptTagColorDraft | null>(null);',
    'const renameField = useRef<HTMLInputElement | null>(null);',
    'const colorField = useRef<HTMLInputElement | null>(null);',
    'const swatchRefs = useRef<Record<string, HTMLButtonElement | null>>({});',
    'const applyingColor = useRef(false);',
    'const applyingLinetype = useRef(false);',
    'const lastColorLayer = useRef<string | null>(null);',
    'const changeSearch = (text: string) => {',
    'const submitLinetype = async (layer: LayerRow, field: ConceptTagLinetypeField, value: string) => {',
    'const submitCreate = async () => {',
    'const submitRename = async () => {',
    'const confirmRemove = async (name: string) => {',
    'const makeCurrent = (layer: LayerRow) => {',
    'const openColorEditor = (layer: LayerRow) => {',
    'const submitColor = async () => {',
    'const closeColorEditor = () => {',
    'const renameFieldKeyDown = (event: React.KeyboardEvent<HTMLInputElement>) => {',
    'const colorEditorKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {',
    'const colorFieldKeyDown = (event: React.KeyboardEvent<HTMLInputElement>) => {',
    'const navigateRowName = (event: React.KeyboardEvent<HTMLButtonElement>): boolean => {',
    'const rowNameKeyDown = (layer: LayerRow, event: React.KeyboardEvent<HTMLButtonElement>) => {',
    'const current = currentConceptTag(state);',
    'const empty = conceptTagsEmptyState(state);',
    'const message = conceptTagsMessage(t, state.error, form.draftError);',
    'const rows = conceptTagsFilterRows(state.layers, query);',
    'const trimmedQuery = query.trim();',
    'const noMatches = state.layers.length > 0 && rows.length === 0 && trimmedQuery !== \'\';',
    'conceptTagsFilterRows(state.layers, query)',
    'conceptTagsHiddenEditors(state.layers, text,',
    'conceptTagsColorPlan(colorDraft)',
    'conceptTagsColorPickerValue(colorDraft)',
    'conceptTagLinetypePlan(layer.name, field, value)',
    'conceptTagsCreateText(previous, value)',
    'conceptTagsClearCreate(previous)',
    'onCreate={() => { void submitCreate(); }}',
    'onSearch={changeSearch}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  assert.equal((panel.match(/\buseState(?:<|\()/g) ?? []).length, 3, 'three shared state owners');
  assert.equal((panel.match(/\buseEffect\(/g) ?? []).length, 4, 'four shared effects');
  assert.equal((panel.match(/\buseRef(?:<|\()/g) ?? []).length, 7,
    'six shared refs plus the document identity guard');
  assert.equal((panel.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'the shared layers store stays');
  assert.equal(panel.split('store.setProperty').length - 1, 2, 'colour and linetype writes only');
  assert.equal(panel.split('store.deleteLayer').length - 1, 1, 'the confirmed delete only');
  assert.equal(panel.split('store.renameLayer').length - 1, 1, 'the rename write only');
  assert.equal(panel.split('store.createLayer').length - 1, 1, 'the create write only');
  assert.equal(panel.split('store.setActive').length - 1, 1, 'the current-tag write only');
  assert.equal(panel.split('store.setVisible').length - 1, 1, 'the visibility write only');
  assert.ok(!/\binvoke\s*\(/.test(panel), 'the panel still only passes invoke to createLayersStore');
  assert.ok(!panel.includes('icons.tsx'), 'the toolbar owns the only icon import');
  assert.ok(row.includes("aria-pressed={layer.visible}"));
  assert.ok(editor.includes('id="concept-tags-color-editor"'));
});

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const panel = await readModule(PANEL);
  const list = await readModule(LIST);
  const toolbar = await readModule(TOOLBAR);
  const notice = await readModule(NOTICE);
  const header = await readModule(HEADER);
  const row = await readModule(ROW);
  const editor = await readModule(EDITOR);

  const panelLines = physicalLines(panel);
  const listLines = physicalLines(list);
  const toolbarLines = physicalLines(toolbar);
  const noticeLines = physicalLines(notice);
  const headerLines = physicalLines(header);
  const rowLines = physicalLines(row);
  const editorLines = physicalLines(editor);
  assert.ok(panelLines >= 330 && panelLines <= 440, `ConceptTagsPanel.tsx is ${panelLines} lines`);
  assert.ok(listLines > 0 && listLines <= 1000, `TagsPanelList.tsx is ${listLines} lines`);
  assert.ok(toolbarLines > 0 && toolbarLines <= 1000, `TagsPanelToolbar.tsx is ${toolbarLines} lines`);
  assert.ok(noticeLines > 0 && noticeLines <= 1000, `TagsPanelNotice.tsx is ${noticeLines} lines`);
  assert.ok(headerLines > 0 && headerLines <= 1000, `TagsPanelHeader.tsx is ${headerLines} lines`);
  assert.ok(rowLines > 0 && rowLines <= 1000, `TagsPanelRow.tsx is ${rowLines} lines`);
  assert.ok(editorLines > 0 && editorLines <= 1000, `TagsColorEditor.tsx is ${editorLines} lines`);

  for (const [name, source] of [
    ['ConceptTagsPanel.tsx', panel],
    ['TagsPanelList.tsx', list],
    ['TagsPanelToolbar.tsx', toolbar],
    ['TagsPanelNotice.tsx', notice],
    ['TagsPanelHeader.tsx', header],
    ['TagsPanelRow.tsx', row],
    ['TagsColorEditor.tsx', editor],
  ]) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }

  // Every literal copy key the split views render exists in both catalogs.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set<string>();
  for (const source of [list, toolbar, notice, header, row, editor]) {
    for (const match of source.matchAll(/t\('([^']+)'/g)) keys.add(match[1]);
  }
  assert.ok(keys.size > 0, 'the split views render catalog copy');
  const sharedHostKeys = new Set(['host.poll_not_ready']);
  for (const key of keys) {
    if (!sharedHostKeys.has(key)) assert.ok(key.startsWith('concept.tags.'), key);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
});
