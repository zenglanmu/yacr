// Concept Tags panel display split structure (round 178).
//
// The Tags body keeps every shared state owner, the store read/write paths,
// the row keyboard, search, create/rename/delete and the colour commit; the
// row and the inline colour editor markup live in display-only modules that
// only receive props and callbacks. This suite pins the named exports, the
// import/render chain, the DOM/aria contract, the exact import sets, the
// no-cycle boundary, the state ownership and the line headroom so the markup
// cannot drift back into the body.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { BANNED, EDITOR, HEADER, HELPER, LIST, NOTICE, PANEL, ROW, TOOLBAR, importSet, physicalLines } from "./panel-keeps.ts";

test('the split imports stay one-way; the body owns state, writes and keys', async () => {
  const panel = await readModule(PANEL);
  const list = await readModule(LIST);
  const row = await readModule(ROW);
  const editor = await readModule(EDITOR);
  const toolbar = await readModule(TOOLBAR);
  const notice = await readModule(NOTICE);
  const header = await readModule(HEADER);
  const helper = await readModule(HELPER);

  assert.deepEqual(importSet(row), [
    '../../context.ts',
    '../../icons.tsx',
    '../../layers/layers.ts',
    './tags.ts',
    'react',
  ]);
  assert.deepEqual(importSet(editor), [
    '../../context.ts',
    './tags.ts',
    'react',
  ]);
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
  assert.deepEqual(importSet(list), [
    '../../context.ts',
    '../../layers/layers.ts',
    './TagsColorEditor.tsx',
    './TagsPanelHeader.tsx',
    './TagsPanelNotice.tsx',
    './TagsPanelRow.tsx',
    './tags.ts',
    'react',
  ]);
  for (const source of [row, editor, toolbar, notice, header, list]) {
    for (const match of source.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
      assert.match(match[1], /\.(ts|tsx)$/, `explicit ${match[1]}`);
    }
    assert.doesNotMatch(source, /^import ['"]/m, 'no side-effect import');
  }
  // Only types come from the shared helper and the layer table module.
  assert.ok(row.includes("import type { KeyboardEvent, RefObject } from 'react';"));
  assert.ok(row.includes("import type { LayerRow } from '../../layers/layers.ts';"));
  assert.ok(row.includes("import type { ConceptTagLinetypeField } from './tags.ts';"));
  assert.doesNotMatch(row, /^import \{[^}]*\} from ['"]\.\/tags\.ts['"]/m);
  assert.ok(editor.includes("import type { KeyboardEvent, RefObject } from 'react';"));
  assert.ok(editor.includes("import type { ConceptTagColorDraft, ConceptTagColorPlan } from './tags.ts';"));
  assert.doesNotMatch(editor, /^import \{[^}]*\} from ['"]\.\/tags\.ts['"]/m);
  assert.ok(row.includes("import { useI18n } from '../../context.ts';"));
  assert.ok(editor.includes("import { useI18n } from '../../context.ts';"));
  assert.ok(toolbar.includes("import type { KeyboardEvent } from 'react';"));
  assert.ok(toolbar.includes("import { useI18n } from '../../context.ts';"));
  assert.ok(toolbar.includes("import { Icon } from '../../icons.tsx';"));
  assert.ok(notice.includes("import { useI18n } from '../../context.ts';"));
  assert.ok(notice.includes("import type { ConceptTagsEmpty } from './tags.ts';"));
  assert.doesNotMatch(notice, /^import \{[^}]*\} from ['"]\.\/tags\.ts['"]/m);
  assert.ok(header.includes("import { useI18n } from '../../context.ts';"));
  assert.ok(list.includes("import type { KeyboardEvent, RefObject } from 'react';"));
  assert.ok(list.includes("import type { LayerRow } from '../../layers/layers.ts';"));
  assert.match(list, /import type \{[\s\S]*?\} from '\.\/tags\.ts';/);
  assert.ok(list.includes("import { conceptTagLinetypeField } from './tags.ts';"));
  assert.ok(list.includes("import { useI18n } from '../../context.ts';"));

  // No cycle: the views never import the panel or each other, and the helper
  // never reaches back to any view.
  const splitViews = [
    ['row', row],
    ['editor', editor],
    ['toolbar', toolbar],
    ['notice', notice],
    ['header', header],
  ];
  assert.doesNotMatch(list, /from ['"][^'"]*ConceptTagsPanel[^'"]*['"]/, 'list: no panel import');
  for (const [name, source] of splitViews) {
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
  for (const name of [
    'ConceptTagsPanel',
    'TagsPanelRow',
    'TagsColorEditor',
    'TagsPanelToolbar',
    'TagsPanelNotice',
    'TagsPanelHeader',
    'TagsPanelTableHead',
    'TagsPanelList',
  ]) {
    assert.ok(!helper.includes(name), `the helper never reaches back to ${name}`);
  }
  const presentational = [...splitViews, ['list', list]];
  for (const [name, source] of presentational) {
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

  // Every shared owner and handler stays in the panel.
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
    'conceptTagsFilterRows(state.layers, query)',
    'conceptTagsHiddenEditors(state.layers, text,',
    'conceptTagsColorPlan(colorDraft)',
    'conceptTagsColorPickerValue(colorDraft)',
    'conceptTagLinetypePlan(layer.name, field, value)',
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
});

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const panel = await readModule(PANEL);
  const list = await readModule(LIST);
  const row = await readModule(ROW);
  const editor = await readModule(EDITOR);
  const toolbar = await readModule(TOOLBAR);
  const notice = await readModule(NOTICE);
  const header = await readModule(HEADER);

  const panelLines = physicalLines(panel);
  const listLines = physicalLines(list);
  const rowLines = physicalLines(row);
  const editorLines = physicalLines(editor);
  const toolbarLines = physicalLines(toolbar);
  const noticeLines = physicalLines(notice);
  const headerLines = physicalLines(header);
  assert.ok(panelLines >= 330 && panelLines <= 440, `ConceptTagsPanel.tsx is ${panelLines} lines`);
  assert.ok(listLines > 0 && listLines <= 1000, `TagsPanelList.tsx is ${listLines} lines`);
  assert.ok(rowLines > 0 && rowLines <= 1000, `TagsPanelRow.tsx is ${rowLines} lines`);
  assert.ok(editorLines > 0 && editorLines <= 1000, `TagsColorEditor.tsx is ${editorLines} lines`);
  assert.ok(toolbarLines > 0 && toolbarLines <= 1000, `TagsPanelToolbar.tsx is ${toolbarLines} lines`);
  assert.ok(noticeLines > 0 && noticeLines <= 1000, `TagsPanelNotice.tsx is ${noticeLines} lines`);
  assert.ok(headerLines > 0 && headerLines <= 1000, `TagsPanelHeader.tsx is ${headerLines} lines`);

  for (const [name, source] of [
    ['ConceptTagsPanel.tsx', panel],
    ['TagsPanelList.tsx', list],
    ['TagsPanelRow.tsx', row],
    ['TagsColorEditor.tsx', editor],
    ['TagsPanelToolbar.tsx', toolbar],
    ['TagsPanelNotice.tsx', notice],
    ['TagsPanelHeader.tsx', header],
  ]) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }

  // Every literal copy key the split views render exists in both catalogs.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set<string>();
  for (const source of [list, row, editor, toolbar, notice, header]) {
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
