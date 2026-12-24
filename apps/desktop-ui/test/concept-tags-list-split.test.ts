// Concept Tags panel list split (round 186).
//
// The Tags body keeps every shared state owner, the store read/write paths,
// the row keyboard, focus return, search, create/rename/delete and the colour
// commit; the table, filtered rows, colour editor and delete confirmation live
// in the display-only `TagsPanelList.tsx`, which only receives props and
// callbacks. This suite pins the named export, the old entry's import/render
// chain, the DOM/order/callback wiring, the exact import set, the no-cycle
// boundary, the state ownership and the line headroom so the markup cannot
// drift back into the body.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const PANEL = 'domains/concept/ConceptTagsPanel.tsx';
const LIST = 'domains/concept/TagsPanelList.tsx';
const ROW = 'domains/concept/TagsPanelRow.tsx';
const EDITOR = 'domains/concept/TagsColorEditor.tsx';
const TOOLBAR = 'domains/concept/TagsPanelToolbar.tsx';
const NOTICE = 'domains/concept/TagsPanelNotice.tsx';
const HEADER = 'domains/concept/TagsPanelHeader.tsx';
const HELPER = 'domains/concept/tags.ts';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bstub\b|\bADR\b|\bcontract\b/;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

test('the list is a named export wired once through the old panel entry', async () => {
  const panel = await readModule(PANEL);
  const list = await readModule(LIST);
  const row = await readModule(ROW);
  const editor = await readModule(EDITOR);
  const header = await readModule(HEADER);
  const dispatcher = await readModule('domains/ui/tray-body.tsx');

  // The host entry and the tray chain still reach the same named export.
  assert.match(panel, /export function ConceptTagsPanel\(\)/);
  assert.match(panel, /export function conceptTagsStore\(\): LayersStore/);
  assert.ok(panel.includes("import './concept-tags.css';"));
  assert.ok(dispatcher.includes("import { ConceptTagsPanel } from '../concept/ConceptTagsPanel.tsx';"));
  assert.ok(dispatcher.includes("case 'conceptTags': return <ConceptTagsPanel />;"));

  // The new view is a named export with its own props type.
  assert.match(list, /export function TagsPanelList\(/);
  assert.ok(list.includes('interface TagsPanelListProps {'));
  for (const field of [
    'readonly rows: readonly LayerRow[];',
    'readonly current: string | null;',
    'readonly busy: boolean;',
    'readonly rename: ConceptTagRenameDraft | null;',
    'readonly linetypeOptions: readonly string[] | undefined;',
    'readonly colorLayer: string | null;',
    'readonly colorDraft: ConceptTagColorDraft | null;',
    'readonly colorPicker: string;',
    'readonly colorPlan: ConceptTagColorPlan | null;',
    'readonly colorField: RefObject<HTMLInputElement | null>;',
    'readonly renameField: RefObject<HTMLInputElement | null>;',
    'readonly empty: ConceptTagsEmpty;',
    'readonly noMatches: boolean;',
    'readonly trimmedQuery: string;',
    'readonly removing: string | null;',
    'readonly onSwatchRef: (layer: string, node: HTMLButtonElement | null) => void;',
    'readonly onToggleVisible: (layer: LayerRow) => void;',
    'readonly onRenameText: (text: string) => void;',
    'readonly onRenameKeyDown: (event: KeyboardEvent<HTMLInputElement>) => void;',
    'readonly onNameDoubleClick: (layer: LayerRow) => void;',
    'readonly onNameKeyDown: (layer: LayerRow, event: KeyboardEvent<HTMLButtonElement>) => void;',
    'readonly onOpenColor: (layer: LayerRow) => void;',
    'readonly onLinetypeChange: (layer: LayerRow, linetype: ConceptTagLinetypeField, value: string) => void;',
    'readonly onMakeCurrent: (layer: LayerRow) => void;',
    'readonly onRename: (layer: LayerRow) => void;',
    'readonly onDelete: (layer: LayerRow) => void;',
    'readonly onPickHex: (value: string) => void;',
    'readonly onHexText: (value: string) => void;',
    'readonly onAciText: (value: string) => void;',
    'readonly onFieldKeyDown: (event: KeyboardEvent<HTMLInputElement>) => void;',
    'readonly onApply: () => void;',
    'readonly onCancel: () => void;',
    'readonly onGroupKeyDown: (event: KeyboardEvent<HTMLDivElement>) => void;',
    'readonly onConfirmRemove: () => void;',
    'readonly onCancelRemove: () => void;',
  ]) {
    assert.ok(list.includes(field), field);
  }

  // The old body imports and renders the list exactly once.
  assert.ok(panel.includes("import { TagsPanelList } from './TagsPanelList.tsx';"));
  assert.equal(panel.split("from './TagsPanelList.tsx'").length - 1, 1, 'one list import');
  assert.equal(panel.split('<TagsPanelList').length - 1, 1, 'one render site');
  assert.doesNotMatch(panel, /export function TagsPanelList\(/);
  assert.ok(!panel.includes('interface TagsPanelListProps'));
  assert.ok(!list.includes('export function ConceptTagsPanel('));
  assert.ok(!list.includes('export function conceptTagsStore('));

  // The moved markup no longer lives in the body.
  for (const gone of [
    'className="concept-tags__list"',
    'className="concept-tags__table"',
    'role="table"',
    'rows.map(layer =>',
    '<TagsPanelRow',
    '<TagsColorEditor',
    '<TagsPanelEmptyStates',
    '<TagsPanelTableHead',
    'className="concept-tags__confirm"',
    "t('concept.tags.delete_confirm'",
    "t('concept.tags.delete_yes'",
    "t('concept.tags.delete_no'",
  ]) {
    assert.ok(!panel.includes(gone), `panel no longer carries ${gone}`);
  }

  // Toolbar, message, list and current line keep their body order.
  const toolbarAt = panel.indexOf('<TagsPanelToolbar');
  const messageAt = panel.indexOf('<TagsPanelNotice');
  const listAt = panel.indexOf('<TagsPanelList');
  const currentAt = panel.indexOf('<TagsPanelCurrentLine');
  assert.ok(toolbarAt > 0 && toolbarAt < messageAt && messageAt < listAt && listAt < currentAt,
    'toolbar, message, list and current line in order');

  // Inside the list: container, table, header, rows, empty states, colour
  // editor, delete confirmation.
  const containerAt = list.indexOf('className="concept-tags__list"');
  const tableAt = list.indexOf('className="concept-tags__table"');
  const headerAt = list.indexOf('<TagsPanelTableHead');
  const rowAt = list.indexOf('<TagsPanelRow');
  const emptyAt = list.indexOf('<TagsPanelEmptyStates');
  const editorAt = list.indexOf('<TagsColorEditor');
  const confirmAt = list.indexOf('className="concept-tags__confirm"');
  assert.ok(containerAt > 0 && containerAt < tableAt && tableAt < headerAt && headerAt < rowAt
    && rowAt < emptyAt && emptyAt < editorAt && editorAt < confirmAt,
  'container, table, header, rows, empty states, editor and confirmation in order');

  assert.ok(list.includes('role="table"'));
  assert.ok(list.includes("aria-label={t('concept.tags.list')}"));
  assert.ok(header.includes('className="concept-tags__head"'));
  assert.ok(row.includes('className="concept-tags__row"'));
  assert.ok(editor.includes('className="concept-tags__color"'));
});

test('the list keeps the exact row, colour-editor and confirmation wiring', async () => {
  const list = await readModule(LIST);

  // Every row prop and callback is forwarded with its explicit prop.
  for (const needle of [
    'key={layer.name}',
    'layer={layer}',
    'current={current}',
    'busy={busy}',
    'renameText={renameDraft === null ? null : renameDraft.text}',
    'linetype={linetype}',
    'colorEditing={colorLayer === layer.name}',
    'renameRef={renameField}',
    'swatchRef={node => { onSwatchRef(layer.name, node); }}',
    'onToggleVisible={() => { onToggleVisible(layer); }}',
    'onRenameText={onRenameText}',
    'onRenameKeyDown={onRenameKeyDown}',
    'onNameDoubleClick={() => {',
    'onNameKeyDown={event => onNameKeyDown(layer, event)}',
    'onOpenColor={() => onOpenColor(layer)}',
    'onLinetypeChange={value => { onLinetypeChange(layer, linetype, value); }}',
    'onMakeCurrent={() => onMakeCurrent(layer)}',
    'onRename={() => {',
    'onDelete={() => {',
  ]) {
    assert.ok(list.includes(needle), needle);
  }
  assert.ok(list.includes('const renameDraft = rename !== null && rename.layer === layer.name'));
  assert.ok(list.includes('const linetype = conceptTagLinetypeField(linetypeOptions, layer.linetype);'));
  assert.ok(list.includes('{rows.map(layer => {'));
  assert.ok(list.includes('onNameDoubleClick(layer);'));
  assert.ok(list.includes('onRename(layer);'));
  assert.ok(list.includes('onDelete(layer);'));

  // The colour editor gets the same draft, plan, refs and callbacks.
  for (const needle of [
    '{colorDraft !== null ? (',
    'draft={colorDraft}',
    'pickerValue={colorPicker}',
    'plan={colorPlan}',
    'busy={busy}',
    'fieldRef={colorField}',
    'onPickHex={value => { onPickHex(value); }}',
    'onHexText={value => { onHexText(value); }}',
    'onAciText={value => { onAciText(value); }}',
    'onFieldKeyDown={onFieldKeyDown}',
    'onApply={onApply}',
    'onCancel={onCancel}',
    'onGroupKeyDown={onGroupKeyDown}',
  ]) {
    assert.ok(list.includes(needle), needle);
  }
  assert.ok(list.includes('onPickHex(value);'));
  assert.ok(list.includes('onHexText(value);'));
  assert.ok(list.includes('onAciText(value);'));

  // The confirmation bar keeps its text, aria, buttons, disabled state and
  // callbacks; it only renders while a name is pending.
  assert.ok(list.includes('{removing !== null ? ('));
  assert.ok(list.includes('className="concept-tags__confirm"'));
  assert.ok(list.includes('role="group"'));
  assert.ok(list.includes("aria-label={t('concept.tags.delete_confirm', { name: removing })}"));
  assert.ok(list.includes('className="concept-tags__confirm-text"'));
  assert.ok(list.includes('className="concept-tags__confirm-yes"'));
  assert.ok(list.includes('disabled={busy}'));
  assert.ok(list.includes('onClick={onConfirmRemove}'));
  assert.ok(list.includes('className="concept-tags__confirm-no"'));
  assert.ok(list.includes('onClick={onCancelRemove}'));
  assert.ok(list.includes("t('concept.tags.delete_yes')"));
  assert.ok(list.includes("t('concept.tags.delete_no')"));
  const confirmTextAt = list.indexOf('concept-tags__confirm-text');
  const yesAt = list.indexOf('concept-tags__confirm-yes');
  const noAt = list.indexOf('concept-tags__confirm-no');
  assert.ok(confirmTextAt > 0 && confirmTextAt < yesAt && yesAt < noAt,
    'confirmation text, yes and no in order');

  // Empty and loading states stay with the shared notice component.
  assert.ok(list.includes(
    '<TagsPanelEmptyStates empty={empty} noMatches={noMatches} trimmedQuery={trimmedQuery} />',
  ));
});

test('the list stays presentational, one-way and outside the shared state', async () => {
  const panel = await readModule(PANEL);
  const list = await readModule(LIST);
  const row = await readModule(ROW);
  const editor = await readModule(EDITOR);
  const toolbar = await readModule(TOOLBAR);
  const notice = await readModule(NOTICE);
  const header = await readModule(HEADER);
  const helper = await readModule(HELPER);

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
  for (const match of list.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, `explicit ${match[1]}`);
  }
  assert.doesNotMatch(list, /^import ['"]/m, 'no side-effect import');
  assert.ok(list.includes("import type { KeyboardEvent, RefObject } from 'react';"));
  assert.ok(list.includes("import type { LayerRow } from '../../layers/layers.ts';"));
  assert.match(list, /import type \{[\s\S]*?\} from '\.\/tags\.ts';/);
  assert.ok(list.includes("import { conceptTagLinetypeField } from './tags.ts';"));
  assert.ok(list.includes("import { useI18n } from '../../context.ts';"));

  // No cycle: the list does not import the panel; the leaf views do not import
  // the list; the helper never reaches back to the list.
  assert.doesNotMatch(list, /from ['"][^'"]*ConceptTagsPanel[^'"]*['"]/, 'list: no panel import');
  for (const [name, source] of [
    ['row', row],
    ['editor', editor],
    ['toolbar', toolbar],
    ['notice', notice],
    ['header', header],
  ]) {
    assert.doesNotMatch(source, /from ['"][^'"]*TagsPanelList[^'"]*['"]/, `${name}: no list import`);
    assert.doesNotMatch(source, /<TagsPanelList/, `${name}: no list render`);
  }
  assert.ok(!helper.includes('TagsPanelList'), 'the helper never reaches back to the list');

  // Display only: no local hooks, store, shell, IPC, commands or storage.
  assert.doesNotMatch(list,
    /\buse(State|Effect|LayoutEffect|Ref|Memo|Reducer|Callback|SyncExternalStore)\b/,
    'list: no local state, ref or effect');
  for (const forbidden of [
    'useShell', 'shell.', 'invoke(', 'store.', 'runCommand', 'submitCommand',
    'cad_', 'localStorage', 'sessionStorage', 'addEventListener', 'window.', 'document.',
    'setForm', 'setColorDraft', 'setQuery', 'conceptTagsStore',
  ]) {
    assert.ok(!list.includes(forbidden), `list must not contain ${forbidden}`);
  }

  // Every shared owner and write stays in the panel.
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
    'const submitRename = async () => {',
    'const confirmRemove = async (name: string) => {',
    'const submitColor = async () => {',
    'const closeColorEditor = () => {',
    'const renameFieldKeyDown = (event: React.KeyboardEvent<HTMLInputElement>) => {',
    'const colorEditorKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {',
    'const colorFieldKeyDown = (event: React.KeyboardEvent<HTMLInputElement>) => {',
    'const navigateRowName = (event: React.KeyboardEvent<HTMLButtonElement>): boolean => {',
    'const rowNameKeyDown = (layer: LayerRow, event: React.KeyboardEvent<HTMLButtonElement>) => {',
    'const colorPlan = colorDraft === null ? null : conceptTagsColorPlan(colorDraft);',
    'const colorPicker = colorDraft === null ? \'#000000\' : conceptTagsColorPickerValue(colorDraft);',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  for (const needle of [
    'rows={rows} current={current} busy={state.busy} rename={form.rename}',
    'linetypeOptions={linetypeOptions} colorLayer={colorLayer}',
    'colorDraft={colorDraft} colorPicker={colorPicker} colorPlan={colorPlan}',
    'colorField={colorField} renameField={renameField}',
    'empty={empty} noMatches={noMatches} trimmedQuery={trimmedQuery} removing={removing}',
    'onSwatchRef={(name, node) => { swatchRefs.current[name] = node; }}',
    'onToggleVisible={layer => { void store.setVisible(layer.name, toggledVisibility(layer)); }}',
    'onRenameText={text => setForm(previous => conceptTagsRenameText(previous, text))}',
    'onRenameKeyDown={renameFieldKeyDown}',
    'onNameKeyDown={rowNameKeyDown} onOpenColor={openColorEditor} onMakeCurrent={makeCurrent}',
    'onLinetypeChange={(layer, linetype, value) => { void submitLinetype(layer, linetype, value); }}',
    'onPickHex={value => setColorDraft(previous => previous === null ? null : conceptTagsColorPickHex(previous, value))}',
    'onFieldKeyDown={colorFieldKeyDown} onApply={() => { void submitColor(); }}',
    'onCancel={() => setColorDraft(null)} onGroupKeyDown={colorEditorKeyDown}',
    'onConfirmRemove={() => { if (removing !== null) void confirmRemove(removing); }}',
    'onCancelRemove={() => setForm(previous => conceptTagsCancelRemove(previous))}',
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

  const panelLines = physicalLines(panel);
  const listLines = physicalLines(list);
  assert.ok(panelLines >= 330 && panelLines <= 440, `ConceptTagsPanel.tsx is ${panelLines} lines`);
  assert.ok(listLines > 0 && listLines <= 1000, `TagsPanelList.tsx is ${listLines} lines`);

  for (const [name, source] of [
    ['ConceptTagsPanel.tsx', panel],
    ['TagsPanelList.tsx', list],
  ]) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }

  // Every literal copy key the list renders exists in both catalogs.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set<string>();
  for (const match of list.matchAll(/t\('([^']+)'/g)) keys.add(match[1]);
  assert.deepEqual([...keys].sort(), [
    'concept.tags.delete_confirm',
    'concept.tags.delete_no',
    'concept.tags.delete_yes',
    'concept.tags.list',
  ]);
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
});
