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

test('the panel keeps its public entry and mounts the extracted views once', async () => {
  const panel = await readModule(PANEL);
  const list = await readModule(LIST);
  const row = await readModule(ROW);
  const editor = await readModule(EDITOR);
  const toolbar = await readModule(TOOLBAR);
  const notice = await readModule(NOTICE);
  const header = await readModule(HEADER);
  const dispatcher = await readModule('domains/ui/tray-body.tsx');

  // The host entry and the tray chain still reach the same named export.
  assert.match(panel, /export function ConceptTagsPanel\(\)/);
  assert.match(panel, /export function conceptTagsStore\(\): LayersStore/);
  assert.ok(panel.includes("import './concept-tags.css';"), 'the body keeps the stylesheet');
  assert.ok(dispatcher.includes("import { ConceptTagsPanel } from '../concept/ConceptTagsPanel.tsx';"));
  assert.ok(dispatcher.includes("case 'conceptTags': return <ConceptTagsPanel />;"));

  // Every extracted view is a named export, imported and rendered exactly once.
  assert.match(list, /export function TagsPanelList\(/);
  assert.ok(list.includes('interface TagsPanelListProps {'));
  assert.match(row, /export function TagsPanelRow\(/);
  assert.ok(row.includes('interface TagsPanelRowProps {'));
  assert.match(editor, /export function TagsColorEditor\(/);
  assert.ok(editor.includes('interface TagsColorEditorProps {'));
  assert.match(toolbar, /export function TagsPanelToolbar\(/);
  assert.ok(toolbar.includes('interface TagsPanelToolbarProps {'));
  assert.match(notice, /export function TagsPanelNotice\(/);
  assert.ok(notice.includes('interface TagsPanelNoticeProps {'));
  assert.match(notice, /export function TagsPanelEmptyStates\(/);
  assert.ok(notice.includes('interface TagsPanelEmptyStatesProps {'));
  assert.match(notice, /export function TagsPanelCurrentLine\(/);
  assert.ok(notice.includes('interface TagsPanelCurrentLineProps {'));
  assert.match(header, /export function TagsPanelTableHead\(/);
  assert.ok(list.includes("import { TagsPanelRow } from './TagsPanelRow.tsx';"));
  assert.ok(list.includes("import { TagsColorEditor } from './TagsColorEditor.tsx';"));
  assert.ok(panel.includes("import { TagsPanelToolbar } from './TagsPanelToolbar.tsx';"));
  assert.ok(list.includes("import { TagsPanelTableHead } from './TagsPanelHeader.tsx';"));
  assert.ok(panel.includes("import { TagsPanelList } from './TagsPanelList.tsx';"));
  assert.ok(panel.includes(
    "import { TagsPanelCurrentLine, TagsPanelNotice } from './TagsPanelNotice.tsx';",
  ));
  assert.ok(list.includes("import { TagsPanelEmptyStates } from './TagsPanelNotice.tsx';"));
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
  for (const name of [
    'TagsPanelRow',
    'TagsColorEditor',
    'TagsPanelEmptyStates',
    'TagsPanelTableHead',
  ]) {
    assert.equal(list.split(`<${name}`).length - 1, 1, `${name}: one render site in the list`);
    assert.doesNotMatch(list, new RegExp(`export function ${name}\\(`), `${name}: not redefined`);
    assert.ok(!list.includes(`interface ${name}Props`), `${name}: props type lives in its module`);
    assert.ok(!panel.includes(`<${name}`), `${name}: moved out of the body`);
    assert.ok(!panel.includes(`interface ${name}Props`), `${name}: body keeps no props type`);
  }
  assert.ok(!row.includes('export function TagsColorEditor('));
  assert.ok(!editor.includes('export function TagsPanelRow('));
  assert.ok(!toolbar.includes('export function TagsPanelRow('));
  assert.ok(!notice.includes('export function TagsPanelToolbar('));
  assert.ok(!header.includes('export function TagsPanelNotice('));
  assert.ok(!list.includes('export function TagsPanelToolbar('));
  assert.ok(!list.includes('export function TagsPanelCurrentLine('));

  // DOM order: toolbar, message, list, current line; inside the list:
  // container, header, rows, empty states, colour editor, delete confirmation.
  const toolbarAt = panel.indexOf('<TagsPanelToolbar');
  const messageAt = panel.indexOf('<TagsPanelNotice');
  const listAt = panel.indexOf('<TagsPanelList');
  const currentAt = panel.indexOf('<TagsPanelCurrentLine');
  const containerAt = list.indexOf('className="concept-tags__list"');
  const headerAt = list.indexOf('<TagsPanelTableHead');
  const rowAt = list.indexOf('<TagsPanelRow');
  const emptyAt = list.indexOf('<TagsPanelEmptyStates');
  const editorAt = list.indexOf('<TagsColorEditor');
  const confirmAt = list.indexOf('concept-tags__confirm');
  assert.ok(toolbarAt > 0 && toolbarAt < messageAt && messageAt < listAt, 'toolbar then message then list');
  assert.ok(listAt < currentAt, 'the list comes before the current line');
  assert.ok(containerAt > 0 && containerAt < headerAt && headerAt < rowAt
    && rowAt < emptyAt && emptyAt < editorAt,
  'container, header, rows, empty states and the colour editor are inside the list in order');
  assert.ok(editorAt < confirmAt, 'colour editor then confirmation');
  assert.ok(list.includes('role="table"'));
  assert.ok(header.includes('className="concept-tags__head"'));
  assert.ok(toolbar.includes('className="concept-tags__toolbar"'));
  assert.ok(notice.includes('className="concept-tags__message"'));
  assert.ok(notice.includes('className="concept-tags__current-line"'));

  // The list binds every row prop explicitly; the body owns the callbacks.
  for (const needle of [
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
  for (const needle of [
    'busy={state.busy}',
    'onSwatchRef={(name, node) => { swatchRefs.current[name] = node; }}',
    'void store.setVisible(layer.name, toggledVisibility(layer));',
    'onRenameText={text => setForm(previous => conceptTagsRenameText(previous, text))}',
    'onRenameKeyDown={renameFieldKeyDown}',
    'onNameKeyDown={rowNameKeyDown}',
    'onOpenColor={openColorEditor}',
    'onLinetypeChange={(layer, linetype, value) => { void submitLinetype(layer, linetype, value); }}',
    'onMakeCurrent={makeCurrent}',
    'onNameDoubleClick={layer => {',
    'onRename={layer => {',
    'onDelete={layer => {',
    'conceptTagsBeginRename(previous, layer.name)',
    'conceptTagsRequestRemove(previous, layer.name)',
    'onPickHex={value => setColorDraft(previous => previous === null ? null : conceptTagsColorPickHex(previous, value))}',
    "onHexText={value => setColorDraft(previous => previous === null ? null : conceptTagsColorText(previous, 'hex', value))}",
    "onAciText={value => setColorDraft(previous => previous === null ? null : conceptTagsColorText(previous, 'aci', value))}",
    'onFieldKeyDown={colorFieldKeyDown}',
    'onApply={() => { void submitColor(); }}',
    'onCancel={() => setColorDraft(null)}',
    'onGroupKeyDown={colorEditorKeyDown}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  for (const needle of [
    'draft={colorDraft}',
    'pickerValue={colorPicker}',
    'plan={colorPlan}',
    'fieldRef={colorField}',
    'onPickHex={value => {',
    'onHexText={value => {',
    'onAciText={value => {',
  ]) {
    assert.ok(list.includes(needle), needle);
  }
  for (const needle of [
    'createText={form.createText}',
    'query={query}',
    'onCreateText={value => setForm(previous => conceptTagsCreateText(previous, value))}',
    'onCreate={() => { void submitCreate(); }}',
    'onClearCreate={() => setForm(previous => conceptTagsClearCreate(previous))}',
    'onSearch={changeSearch}',
    '<TagsPanelNotice message={message} reason={state.error?.reason ?? null} />',
    '<TagsPanelCurrentLine current={current} />',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  for (const needle of [
    '<TagsPanelEmptyStates empty={empty} noMatches={noMatches} trimmedQuery={trimmedQuery} />',
    '<TagsPanelTableHead />',
    "t('concept.tags.delete_confirm', { name: removing })",
    "t('concept.tags.delete_yes')",
    "t('concept.tags.delete_no')",
    'disabled={busy}',
  ]) {
    assert.ok(list.includes(needle), needle);
  }
});

test('the extracted row keeps the exact row DOM, aria, disabled, title and callbacks', async () => {
  const row = await readModule(ROW);

  const eyeAt = row.indexOf('concept-tags__cell--eye');
  const nameAt = row.indexOf('concept-tags__cell--name');
  const dashesAt = row.indexOf('concept-tags__cell--dashes');
  const actionsAt = row.indexOf('concept-tags__cell--actions');
  assert.ok(eyeAt > 0 && eyeAt < nameAt && nameAt < dashesAt && dashesAt < actionsAt,
    'eye, name, dashes, actions cells in order');
  const currentAt = row.indexOf('concept-tags__current');
  const nameButtonAt = row.indexOf('className="concept-tags__name"');
  const swatchAt = row.indexOf('className="concept-tags__swatch"');
  assert.ok(currentAt > nameAt && currentAt < nameButtonAt && nameButtonAt < swatchAt,
    'current mark, name button, swatch in order');

  for (const needle of [
    'className="concept-tags__row"',
    'role="row"',
    "aria-current={layer.name === current ? 'true' : undefined}",
    "data-editing={renameText !== null ? 'true' : undefined}",
    'className="concept-tags__eye"',
    'aria-pressed={layer.visible}',
    "aria-label={t('concept.tags.toggle', { name: layer.name })}",
    'title={layer.visible ? t(\'concept.tags.visible\') : t(\'concept.tags.hidden\')}',
    'disabled={busy}',
    'onClick={onToggleVisible}',
    'Icon name={layer.visible ? \'eye\' : \'eyeOff\'} size={14}',
    'className="concept-tags__rename"',
    'value={renameText}',
    'readOnly={busy}',
    'onChange={event => { onRenameText(event.currentTarget.value); }}',
    'onKeyDown={onRenameKeyDown}',
    'className="concept-tags__name"',
    'data-tag-name={layer.name}',
    'aria-keyshortcuts="F2 Delete"',
    'onDoubleClick={onNameDoubleClick}',
    'onKeyDown={onNameKeyDown}',
    'className="concept-tags__swatch"',
    "data-empty={layer.color.rgb === '' ? 'true' : undefined}",
    "style={layer.color.rgb !== '' ? { background: layer.color.rgb } : undefined}",
    "aria-label={t('concept.tags.color_edit', { name: layer.name })}",
    'aria-expanded={colorEditing}',
    "aria-controls={colorEditing ? 'concept-tags-color-editor' : undefined}",
    'onClick={onOpenColor}',
    'className="concept-tags__linetype"',
    "aria-label={t('concept.tags.linetype_label', { name: layer.name })}",
    'title={linetype.editable',
    "data-unavailable={linetype.editable ? undefined : 'true'}",
    'value={linetype.selected}',
    'disabled={busy || !linetype.editable}',
    'onChange={event => { onLinetypeChange(event.currentTarget.value); }}',
    'option value={linetype.current} disabled>{linetype.current}</option>',
    'linetype.options.map(option => (',
    'className="concept-tags__action"',
    "aria-label={t('concept.tags.make_current', { name: layer.name })}",
    'disabled={busy || layer.name === current}',
    'onClick={onMakeCurrent}',
    "aria-label={t('concept.tags.rename', { name: layer.name })}",
    'onClick={onRename}',
    "aria-label={t('concept.tags.delete', { name: layer.name })}",
    'onClick={onDelete}',
    'Icon name="dot" size={12}',
    'Icon name="pencil" size={12}',
    'Icon name="trash" size={12}',
  ]) {
    assert.ok(row.includes(needle), needle);
  }
  assert.ok(row.includes('{renameText !== null ? ('), 'the rename input replaces the name button');
  assert.ok(row.indexOf('aria-keyshortcuts="F2 Delete"') < row.indexOf('</button>', nameButtonAt));
});

test('the extracted colour editor keeps the exact field, hint, error and button DOM', async () => {
  const editor = await readModule(EDITOR);

  assert.ok(editor.includes('id="concept-tags-color-editor"'));
  assert.ok(editor.includes('className="concept-tags__color"'));
  assert.ok(editor.includes('role="group"'));
  assert.ok(editor.includes("aria-label={t('concept.tags.color_edit', { name: draft.layer })}"));
  assert.ok(editor.includes('onKeyDown={onGroupKeyDown}'));
  for (const needle of [
    'className="concept-tags__color-title"',
    "t('concept.tags.color_title', { name: draft.layer })",
    'className="concept-tags__color-row"',
    'className="concept-tags__color-label"',
    "t('concept.tags.color_hex')",
    'type="color"',
    'className="concept-tags__color-native"',
    'value={pickerValue}',
    'disabled={busy}',
    "aria-label={t('concept.tags.color_pick', { name: draft.layer })}",
    'aria-describedby="concept-tags-color-hint"',
    'onChange={event => { onPickHex(event.currentTarget.value); }}',
    'ref={fieldRef}',
    'className="concept-tags__color-hex"',
    'value={draft.hexText}',
    'readOnly={busy}',
    'onChange={event => { onHexText(event.currentTarget.value); }}',
    "t('concept.tags.color_aci')",
    'className="concept-tags__color-aci"',
    'value={draft.aciText}',
    'onChange={event => { onAciText(event.currentTarget.value); }}',
    'onKeyDown={onFieldKeyDown}',
    'id="concept-tags-color-hint"',
    'className="concept-tags__color-hint"',
    "t('concept.tags.color_hint')",
    'draft.errorKey !== null',
    'className="concept-tags__color-error"',
    'role="alert"',
    'className="concept-tags__color-buttons"',
    'className="concept-tags__confirm-yes concept-tags__color-apply"',
    "disabled={busy || (plan !== null && plan.kind === 'noop')}",
    "title={plan !== null && plan.kind === 'noop'",
    "t('concept.tags.color_no_change')",
    'onClick={onApply}',
    "t('concept.tags.color_apply')",
    'className="concept-tags__confirm-no concept-tags__color-cancel"',
    'onClick={onCancel}',
    "t('concept.tags.color_cancel')",
  ]) {
    assert.ok(editor.includes(needle), needle);
  }
  const nativeAt = editor.indexOf('type="color"');
  const hexAt = editor.indexOf('concept-tags__color-hex');
  const aciAt = editor.indexOf('concept-tags__color-aci');
  const hintAt = editor.indexOf('id="concept-tags-color-hint"');
  const errorAt = editor.indexOf('concept-tags__color-error');
  const buttonsAt = editor.indexOf('concept-tags__color-buttons');
  assert.ok(nativeAt > 0 && nativeAt < hexAt && hexAt < aciAt && aciAt < hintAt
    && hintAt < errorAt && errorAt < buttonsAt, 'fields, hint, error, buttons in order');
});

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
