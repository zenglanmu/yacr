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

test('the panel keeps its public entry and mounts the extracted row and colour editor once', async () => {
  const panel = await readModule(PANEL);
  const row = await readModule(ROW);
  const editor = await readModule(EDITOR);
  const dispatcher = await readModule('domains/ui/tray-body.tsx');

  // The host entry and the tray chain still reach the same named export.
  assert.match(panel, /export function ConceptTagsPanel\(\)/);
  assert.match(panel, /export function conceptTagsStore\(\): LayersStore/);
  assert.ok(panel.includes("import './concept-tags.css';"), 'the body keeps the stylesheet');
  assert.ok(dispatcher.includes("import { ConceptTagsPanel } from '../concept/ConceptTagsPanel.tsx';"));
  assert.ok(dispatcher.includes("case 'conceptTags': return <ConceptTagsPanel />;"));

  // Both extracted views are named exports, imported and rendered exactly once.
  assert.match(row, /export function TagsPanelRow\(/);
  assert.ok(row.includes('interface TagsPanelRowProps {'));
  assert.match(editor, /export function TagsColorEditor\(/);
  assert.ok(editor.includes('interface TagsColorEditorProps {'));
  assert.ok(panel.includes("import { TagsPanelRow } from './TagsPanelRow.tsx';"));
  assert.ok(panel.includes("import { TagsColorEditor } from './TagsColorEditor.tsx';"));
  for (const name of ['TagsPanelRow', 'TagsColorEditor']) {
    assert.equal(panel.split(`<${name}`).length - 1, 1, `${name}: one render site`);
    assert.doesNotMatch(panel, new RegExp(`export function ${name}\\(`), `${name}: not redefined`);
    assert.ok(!panel.includes(`interface ${name}Props`), `${name}: props type lives in its module`);
  }
  assert.ok(!row.includes('export function TagsColorEditor('));
  assert.ok(!editor.includes('export function TagsPanelRow('));

  // DOM order in the body: toolbar, message, table/list, rows, colour editor,
  // delete confirmation, current line.
  const toolbarAt = panel.indexOf('concept-tags__toolbar');
  const messageAt = panel.indexOf('concept-tags__message');
  const listAt = panel.indexOf('className="concept-tags__list"');
  const rowAt = panel.indexOf('<TagsPanelRow');
  const editorAt = panel.indexOf('<TagsColorEditor');
  const confirmAt = panel.indexOf('concept-tags__confirm');
  const currentAt = panel.indexOf('concept-tags__current-line');
  assert.ok(toolbarAt > 0 && toolbarAt < messageAt && messageAt < listAt, 'toolbar then message then list');
  assert.ok(listAt < rowAt && rowAt < editorAt, 'rows are inside the list before the colour editor');
  assert.ok(editorAt < confirmAt && confirmAt < currentAt, 'colour editor then confirmation then current line');
  assert.ok(panel.includes('role="table"'));
  assert.ok(panel.includes('className="concept-tags__head"'));

  // The body binds every shared value as an explicit prop.
  for (const needle of [
    'layer={layer}',
    'current={current}',
    'busy={state.busy}',
    'renameText={renameDraft === null ? null : renameDraft.text}',
    'linetype={linetype}',
    'colorEditing={colorLayer === layer.name}',
    'renameRef={renameField}',
    'swatchRef={node => { swatchRefs.current[layer.name] = node; }}',
    'onToggleVisible={() => {',
    'void store.setVisible(layer.name, toggledVisibility(layer));',
    'onRenameText={text => setForm(previous => conceptTagsRenameText(previous, text))}',
    'onRenameKeyDown={renameFieldKeyDown}',
    'onNameDoubleClick={() => {',
    'onNameKeyDown={event => rowNameKeyDown(layer, event)}',
    'onOpenColor={() => openColorEditor(layer)}',
    'onLinetypeChange={value => { void submitLinetype(layer, linetype, value); }}',
    'onMakeCurrent={() => makeCurrent(layer)}',
    'onRename={() => {',
    'onDelete={() => {',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  for (const needle of [
    'draft={colorDraft}',
    'pickerValue={colorPicker}',
    'plan={colorPlan}',
    'fieldRef={colorField}',
    'onPickHex={value => {',
    'conceptTagsColorPickHex(previous, value)',
    'onHexText={value => {',
    "conceptTagsColorText(previous, 'hex', value)",
    'onAciText={value => {',
    "conceptTagsColorText(previous, 'aci', value)",
    'onFieldKeyDown={colorFieldKeyDown}',
    'onApply={() => { void submitColor(); }}',
    'onCancel={() => setColorDraft(null)}',
    'onGroupKeyDown={colorEditorKeyDown}',
  ]) {
    assert.ok(panel.includes(needle), needle);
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
  const row = await readModule(ROW);
  const editor = await readModule(EDITOR);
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
  for (const source of [row, editor]) {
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

  // No cycle: neither view imports the panel or each other, and the helper
  // never reaches back to either view.
  assert.doesNotMatch(row, /from ['"][^'"]*ConceptTagsPanel[^'"]*['"]/);
  assert.doesNotMatch(row, /from ['"][^'"]*TagsColorEditor[^'"]*['"]/);
  assert.doesNotMatch(editor, /from ['"][^'"]*ConceptTagsPanel[^'"]*['"]/);
  assert.doesNotMatch(editor, /from ['"][^'"]*TagsPanelRow[^'"]*['"]/);
  assert.doesNotMatch(row, /<ConceptTagsPanel|<TagsColorEditor/);
  assert.doesNotMatch(editor, /<ConceptTagsPanel|<TagsPanelRow/);
  assert.ok(!helper.includes('TagsPanelRow'));
  assert.ok(!helper.includes('TagsColorEditor'));
  assert.ok(!helper.includes('ConceptTagsPanel'));
  for (const [name, source] of [['row', row], ['editor', editor]]) {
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
  assert.equal((panel.match(/\buseRef(?:<|\()/g) ?? []).length, 6, 'six shared refs');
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
  const row = await readModule(ROW);
  const editor = await readModule(EDITOR);

  const panelLines = physicalLines(panel);
  const rowLines = physicalLines(row);
  const editorLines = physicalLines(editor);
  assert.ok(panelLines >= 450 && panelLines <= 580, `ConceptTagsPanel.tsx is ${panelLines} lines`);
  assert.ok(rowLines > 0 && rowLines <= 1000, `TagsPanelRow.tsx is ${rowLines} lines`);
  assert.ok(editorLines > 0 && editorLines <= 1000, `TagsColorEditor.tsx is ${editorLines} lines`);

  for (const [name, source] of [
    ['ConceptTagsPanel.tsx', panel],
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
  for (const source of [row, editor]) {
    for (const match of source.matchAll(/t\('([^']+)'/g)) keys.add(match[1]);
  }
  assert.ok(keys.size > 0, 'the split views render catalog copy');
  for (const key of keys) {
    assert.ok(key.startsWith('concept.tags.'), key);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
});
