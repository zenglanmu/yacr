// Entity Info panel split structure (round 181, data hook round 194).
//
// The panel keeps the module-level layers store factory, the `useId` base id,
// the empty-state branches, the JSX and the Properties action. The six state
// slots, four refs, six effects, layer-store subscription, tag/attribute write
// queues, settlement, identity reset and tab roving keyboard live in
// `useEntityInfoData.ts`. The Tag editor, read-only official fields, disabled
// toggle group and other-attributes rows live in display-only modules driven
// purely by props and callbacks; this suite pins that boundary, the named
// exports, the exact import sets and the no-cycle rule so no module grows back
// into another or writes state.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const PANEL = 'domains/concept/EntityInfoPanel.tsx';
const HOOK = 'domains/concept/useEntityInfoData.ts';
const FIELDS = 'domains/concept/EntityInfoFields.tsx';
const CONTROLS = 'domains/concept/EntityInfoControls.tsx';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

test('the panel keeps its public entry and mounts the extracted field and attribute views', async () => {
  const panel = await readModule(PANEL);
  const fields = await readModule(FIELDS);
  const controls = await readModule(CONTROLS);

  // The host keeps both named exports and the tray body still reaches the
  // panel through the same module path.
  assert.match(panel, /export function EntityInfoPanel\(\)/);
  assert.match(panel, /export function entityInfoLayersStore\(\): LayersStore/);
  const tray = await readModule('domains/ui/tray-bodies.tsx');
  assert.match(tray, /import \{ EntityInfoPanel \} from '\.\.\/concept\/EntityInfoPanel\.tsx';/);
  assert.match(tray, /<EntityInfoPanel \/>/);

  // All display views are imported by name and rendered exactly once; their
  // definitions no longer live in the panel module.
  assert.ok(panel.includes("import { EntityInfoAttributes } from './EntityInfoControls.tsx';"));
  assert.match(panel, /import \{\s*EntityInfoFieldValue,\s*EntityInfoTagField,\s*EntityInfoToggles,\s*\} from '\.\/EntityInfoFields\.tsx';/);
  for (const [view, needle] of [
    ['<EntityInfoTagField', 'EntityInfoTagField'],
    ['<EntityInfoFieldValue', 'EntityInfoFieldValue'],
    ['<EntityInfoToggles', 'EntityInfoToggles'],
    ['<EntityInfoAttributes', 'EntityInfoAttributes'],
  ] as const) {
    assert.equal(panel.split(view).length - 1, 1, `${needle}: one render site`);
    assert.doesNotMatch(panel, new RegExp(`export function ${needle}\\(`), `${needle}: not defined in the panel`);
  }
  assert.match(fields, /export function EntityInfoTagField\(/);
  assert.match(fields, /export function EntityInfoFieldValue\(/);
  assert.match(fields, /export function EntityInfoToggles\(/);
  assert.match(controls, /export function EntityInfoAttributes\(/);

  // The panel keeps the stylesheet; the display modules stay one-way.
  assert.ok(panel.includes("import './concept-entity-info.css';"), 'the panel keeps the stylesheet');
  assert.ok(!fields.includes('concept-entity-info.css'), 'the fields rely on the panel stylesheet');
  assert.ok(!controls.includes('concept-entity-info.css'), 'the controls rely on the panel stylesheet');
  assert.doesNotMatch(fields, /from ['"][^'"]*EntityInfoPanel[^'"]*['"]/);
  assert.doesNotMatch(controls, /from ['"][^'"]*EntityInfoPanel[^'"]*['"]/);
  assert.doesNotMatch(fields, /EntityInfoControls/);
  assert.doesNotMatch(controls, /EntityInfoFields/);
});

test('the Tag editor keeps the real swatch, select, status line, retry and failure alert', async () => {
  const panel = await readModule(PANEL);
  const fields = await readModule(FIELDS);

  for (const needle of [
    'export interface EntityInfoTagFieldProps',
    'const tagDisabled = !tag.editable || tagBusy;',
    "const tagReason = tag.readError ?? '';",
    'const localizeTag = (key: string | null): string | null => {',
    "? t('concept.entity_info.tag_busy')",
    'localizeTag(tag.titleKey) ?? tag.display ?? undefined',
    "t('concept.entity_info.tag_read_failed', { reason: tag.readError })",
    'localizeTag(entityInfoTagMessageKey(tag.status))',
    'const tagFailureMessage = entityInfoTagFailureText(t, tagFailure);',
    'const tagSwatch = tag.choices.find(option => option.name === tag.current)?.color ?? null;',
    'className="concept-entityinfo__tag-field"',
    'className="concept-entityinfo__row"',
    '{t(field.labelKey)}',
    'className="concept-entityinfo__tag-control"',
    'className="concept-entityinfo__tag-swatch"',
    'title={tagSwatch}',
    'aria-hidden="true"',
    'id={`${baseId}-tag`}',
    'className={`concept-entityinfo__field concept-entityinfo__tag${tag.current === null ? \' is-empty\' : \'\'}`}',
    'value={tag.current ?? \'\'}',
    'disabled={tagDisabled}',
    "aria-disabled={tagDisabled ? 'true' : undefined}",
    "aria-busy={tagBusy ? 'true' : undefined}",
    'aria-label={t(field.labelKey)}',
    'title={tagTitle}',
    'onChange={event => { onTagChange(event.currentTarget.value); }}',
    '{tag.current === null ? <option value="">{EMPTY_VALUE}</option> : null}',
    '{tag.choices.map(option => (',
    'className="concept-entityinfo__tag-message"',
    "tag.readError !== null || tag.status === 'read_failed' || tag.status === 'waiting'",
    'className="concept-entityinfo__tag-retry"',
    'onClick={onRetry}',
    "t('concept.entity_info.tag_retry')",
    'className="concept-entityinfo__tag-message is-error"',
    'role="alert"',
    'title={tagFailure?.reason ?? undefined}',
  ]) {
    assert.ok(fields.includes(needle), needle);
  }

  // The panel binds the shared tag state and the real callbacks explicitly.
  for (const needle of [
    'tagBusy={tagWrite !== null}',
    'tagFailure={tagFailure}',
    'tag={tag}',
    'field={field}',
    'key={field.id}',
    'baseId={baseId}',
    'onTagChange={name => { void scheduleTagWrite(name); }}',
    'onRetry={() => { void store.load(); }}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  assert.doesNotMatch(panel, /const tagDisabled =/);
  assert.doesNotMatch(panel, /const tagSwatch =/);
  assert.doesNotMatch(panel, /const tagTitle =/);
  assert.doesNotMatch(panel, /const tagMessage =/);
  assert.doesNotMatch(panel, /const tagFailureMessage =/);
});

test('the official field and toggle views keep the read-only and disabled DOM', async () => {
  const panel = await readModule(PANEL);
  const fields = await readModule(FIELDS);

  for (const needle of [
    'export interface EntityInfoFieldValueProps',
    'const empty = field.state !== \'value\';',
    'field.state === \'value\'',
    'field.state === \'value\' ? field.value ?? \'\' : EMPTY_VALUE',
    't(entityInfoFieldTitleKey(field.state) ?? \'concept.entity_info.unavailable\')',
    'type="text"',
    'className={`concept-entityinfo__field${empty ? \' is-empty\' : \'\'}`}',
    'readOnly',
    'disabled',
    'aria-disabled="true"',
    'title={title}',
    'export function EntityInfoToggles()',
    'TOGGLE_ICONS.map(name => (',
    'const TOGGLE_ICONS: readonly IconName[] = [\'eye\', \'lock\', \'sun\', \'view\'];',
    'className="concept-entityinfo__toggles"',
    "t('concept.entity_info.field_toggles')",
    "t('concept.entity_info.control_unavailable')",
    'className="concept-entityinfo__toggle"',
    'aria-label={t(\'concept.entity_info.control_unavailable\')}',
    '<Icon name={name} size={14} />',
  ]) {
    assert.ok(fields.includes(needle), needle);
  }
  // The panel's fields map routes the tag separately and renders the neutral
  // toggles once at the end of the field grid.
  assert.ok(panel.includes("field.id === 'tag'"));
  assert.ok(panel.includes('<EntityInfoFieldValue key={field.id} field={field} />'));
  assert.ok(panel.includes('<EntityInfoToggles />'));
  assert.equal(panel.split('<EntityInfoToggles').length - 1, 1);
  assert.doesNotMatch(panel, /TOGGLE_ICONS/);
  assert.doesNotMatch(panel, /entityInfoFieldTitleKey/);
});

test('the attribute view keeps the real editable and read-only rows with their callbacks', async () => {
  const panel = await readModule(PANEL);
  const hook = await readModule(HOOK);
  const controls = await readModule(CONTROLS);

  for (const needle of [
    'export interface EntityInfoAttributesProps',
    'export function EntityInfoAttributes(',
    "const { t } = useI18n();",
    "t('concept.entity_info.more_attributes')",
    'className="concept-entityinfo__section"',
    'className="concept-entityinfo__list"',
    'const field = entityInfoAttributeField(attribute);',
    'if (field.editable && field.value !== null) {',
    'const busy = attrWrite !== null;',
    'const rowBusy = attrWrite?.key === attribute.key;',
    'const draft = drafts[attribute.key] ?? field.value;',
    'const failure = attrFailure !== null && attrFailure.key === attribute.key',
    'const failureText = entityInfoAttributeFailureText(t, failure);',
    "t('concept.entity_info.attr_busy')",
    'const inputId = `${baseId}-attr-${attribute.key}`;',
    'className="concept-entityinfo__attr-field"',
    'className="concept-entityinfo__label"',
    'htmlFor={inputId}',
    'title={attribute.label}',
    "field.control === 'select' ?",
    'className="concept-entityinfo__field concept-entityinfo__attr-input"',
    'id={inputId}',
    'value={field.value}',
    'disabled={busy}',
    "aria-disabled={busy ? 'true' : undefined}",
    "aria-busy={rowBusy ? 'true' : undefined}",
    'aria-label={attribute.label}',
    'title={title}',
    'onSubmit(attribute.key, event.currentTarget.value);',
    '{field.choices.map(choice => (',
    'value={draft}',
    'spellCheck={false}',
    'autoComplete="off"',
    'onChange(attribute.key, event.currentTarget.value);',
    'onBlur(attribute, event.currentTarget.value);',
    "event.key === 'Enter'",
    "event.key === 'Escape'",
    'onSubmit(attribute.key, event.currentTarget.value);',
    'onReset(attribute.key);',
    'className="concept-entityinfo__attr-message is-error"',
    'role="alert"',
    'title={failure?.reason ?? undefined}',
    "failure?.kind === 'unconfirmed'",
    'className="concept-entityinfo__attr-retry"',
    'onSubmit(attribute.key, failure.target ?? draft);',
    "t('concept.entity_info.attr_retry')",
    'const empty = attribute.value === null;',
    'const title = field.titleKey !== null',
    "t(attribute.mixed ? 'concept.entity_info.mixed' : 'concept.entity_info.unavailable')",
    'className={`concept-entityinfo__value${empty ? \' is-empty\' : \'\'}`}',
    '{attribute.value ?? EMPTY_VALUE}',
  ]) {
    assert.ok(controls.includes(needle), needle);
  }

  // The panel keeps the projection and binds every shared draft/write value
  // and handler explicitly; the empty-list branch stays in the panel.
  assert.ok(hook.includes('const attributes = entityInfoAttributes(t, rows);'));
  assert.ok(hook.includes('const rows = selection?.rows ?? [];'));
  for (const needle of [
    'attributes.length > 0 ? (',
    'attributes={attributes}',
    'attrWrite={attrWrite}',
    'attrFailure={attrFailure}',
    'drafts={drafts}',
    'onSubmit={submitAttribute}',
    'onChange={changeDraft}',
    'onBlur={commitAttributeOnBlur}',
    'onReset={resetDraft}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  assert.ok(!panel.includes('concept-entityinfo__list'));
  assert.doesNotMatch(panel, /entityInfoAttributeFailureText/);
});

test('the split views import only their display boundary and have no cycle back', async () => {
  const panel = await readModule(PANEL);
  const hook = await readModule(HOOK);
  const fields = await readModule(FIELDS);
  const controls = await readModule(CONTROLS);

  assert.deepEqual(importSet(fields), [
    '../../context.ts',
    '../../icons.tsx',
    './entity-info.ts',
  ]);
  assert.deepEqual(importSet(controls), [
    '../../context.ts',
    './entity-info-attributes.ts',
    './entity-info.ts',
  ]);
  assert.deepEqual(importSet(panel), [
    '../../context.ts',
    '../../host/invoke.ts',
    '../../icons.tsx',
    '../../layers/layers.ts',
    './EntityInfoControls.tsx',
    './EntityInfoFields.tsx',
    './entity-info.ts',
    './useEntityInfoData.ts',
    'react',
  ]);
  assert.deepEqual(importSet(hook), [
    '../../cad/selection-wire.ts',
    '../../context.ts',
    '../../i18n.ts',
    '../../layers/layers.ts',
    './entity-info-attributes.ts',
    './entity-info.ts',
    'react',
  ]);

  for (const [name, source] of [['fields', fields], ['controls', controls]] as const) {
    for (const match of source.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
      assert.match(match[1], /\.(ts|tsx)$/, `${name}: explicit ${match[1]}`);
    }
    assert.doesNotMatch(source, /^import ['"]/m, `${name}: no side-effect import`);
    assert.doesNotMatch(source, /useI18n\(\).*store/);
  }
  assert.ok(fields.includes("import { useI18n } from '../../context.ts';"));
  assert.ok(fields.includes("import { Icon } from '../../icons.tsx';"));
  assert.ok(fields.includes("import type { IconName } from '../../icons.tsx';"));
  assert.ok(fields.includes("import type { EntityInfoField, EntityInfoTagFailure, EntityInfoTagField as EntityInfoTagFieldModel } from './entity-info.ts';")
    || (fields.includes('EntityInfoField,') && fields.includes('EntityInfoTagFailure,') && fields.includes('EntityInfoTagField as EntityInfoTagFieldModel,')));
  assert.ok(controls.includes("import { useI18n } from '../../context.ts';"));
  assert.ok(controls.includes('entityInfoAttributeFailureText,'));
  assert.ok(controls.includes('entityInfoAttributeField,'));
  assert.ok(controls.includes("import type { EntityInfoAttribute } from './entity-info.ts';"));
  assert.doesNotMatch(fields, /import \{ useShell \}/);
  assert.doesNotMatch(controls, /import \{ useShell \}/);

  // No helper, store or sibling imports either view back.
  for (const file of [
    'domains/concept/entity-info.ts',
    'domains/concept/entity-info-attributes.ts',
    'domains/concept/useEntityInfoData.ts',
    'context.ts',
    'icons.tsx',
  ]) {
    const source = await readModule(file);
    assert.ok(!source.includes('EntityInfoFields'), `${file}: no cycle to the fields`);
    assert.ok(!source.includes('EntityInfoControls'), `${file}: no cycle to the controls`);
  }
  assert.match(panel, /import \{ EntityInfoAttributes \} from '\.\/EntityInfoControls\.tsx';/);
  assert.match(panel, /import \{\s*EntityInfoFieldValue,\s*EntityInfoTagField,\s*EntityInfoToggles,\s*\} from '\.\/EntityInfoFields\.tsx';/);
});

test('the views are display-only and the panel keeps every state owner and handler', async () => {
  const panel = await readModule(PANEL);
  const hook = await readModule(HOOK);
  const fields = await readModule(FIELDS);
  const controls = await readModule(CONTROLS);

  // No hooks, state, refs, stores, shell, commands, IPC, storage, listeners or
  // global DOM access in either display view.
  for (const [name, source] of [['fields', fields], ['controls', controls]] as const) {
    assert.equal((source.match(/\buseState(?:<|\()/g) ?? []).length, 0, `${name}: no state`);
    assert.equal((source.match(/\buseEffect\(/g) ?? []).length, 0, `${name}: no effects`);
    assert.equal((source.match(/\buseRef(?:<|\()/g) ?? []).length, 0, `${name}: no refs`);
    assert.doesNotMatch(source, /\buse(SyncExternalStore|Memo|Reducer|Callback|LayoutEffect)\b/);
    for (const forbidden of [
      'useShell', 'shell.', 'invoke(', 'cad_command', 'cad_set_', 'localStorage',
      'sessionStorage', 'createPortal', 'addEventListener', 'window.', 'document.',
      'setTagWrite', 'setTagFailure', 'setAttrWrite', 'setAttrFailure', 'setDrafts',
      'setTab(', 'setTab,', 'scheduleTagWrite', 'submitAttribute', 'commitAttributeOnBlur',
      'changeDraft', 'resetDraft', 'clearDraft', 'entityInfoLayersStore', 'store.load',
      'applySelectedProperty', 'runAction', 'createLayersStore', 'useSyncExternalStore',
    ]) {
      assert.ok(!source.includes(forbidden), `${name} must not contain ${forbidden}`);
    }
  }

  // Every shared state owner, effect, ref and store read stays in the hook.
  for (const needle of [
    "const [tab, setTab] = useState<EntityInfoTab>('info');",
    'const tabRefs = useRef<Record<EntityInfoTab, HTMLButtonElement | null>>({ info: null, controls: null });',
    'const layersState = useSyncExternalStore(store.subscribe, store.getState);',
    'const [tagWrite, setTagWrite] = useState<EntityInfoTagWrite | null>(null);',
    'const [tagFailure, setTagFailure] = useState<EntityInfoTagFailure | null>(null);',
    'const [attrWrite, setAttrWrite] = useState<EntityInfoAttributeWrite | null>(null);',
    'const [attrFailure, setAttrFailure] = useState<EntityInfoAttributeFailure | null>(null);',
    'const [drafts, setDrafts] = useState<Record<string, string>>({});',
    'const identityRef = useRef({ documentLabel, selectionKey });',
    'const tagWriteRef = useRef<EntityInfoTagWrite | null>(null);',
    'const attrWriteRef = useRef<EntityInfoAttributeWrite | null>(null);',
    'const identityKey = `${documentLabel ?? \'\'}\\u0000${selectionKey ?? \'\'}`;',
    'const activeTagWriteKey = tagWriteKey(tagWrite);',
    'const activeAttrWriteKey = attrWriteKey(attrWrite);',
    'if (documentLabel !== null) void store.load();',
    'entityInfoTagSettlement(',
    'if (settlement.kind === \'waiting\') {',
    "else if (settlement.kind === 'refused') setTagFailure({ kind: 'host', reason: settlement.reason });",
    "else if (settlement.kind === 'unconfirmed') setTagFailure({ kind: 'unconfirmed', reason: null });",
    'setAttrWrite(null);',
    'setAttrFailure(null);',
    'setDrafts({});',
    '}, [identityKey]);',
    'entityInfoAttributeSettlement(',
    "if (settlement.kind === 'confirmed') {",
    "} else if (settlement.kind === 'refused') {",
    "} else if (settlement.kind === 'unconfirmed') {",
    'ENTITY_INFO_TAG_CONFIRM_MS',
    'ENTITY_INFO_TAG_CONFIRM_POLLS',
    'ENTITY_INFO_ATTR_CONFIRM_MS',
    'ENTITY_INFO_ATTR_CONFIRM_POLLS',
    'const scheduleTagWrite = async (name: string) => {',
    'if (documentLabel === null || tagWrite !== null || !tag.editable) return;',
    'if (name === \'\' || name === tag.current) return;',
    "shell.applySelectedProperty('layer', name)",
    'const reason = result?.kind === \'refused\' && typeof result.code === \'string\' && result.code.trim() !== \'\'',
    'const clearDraft = (key: string) => {',
    'const changeDraft = (key: string, value: string) => {',
    'const resetDraft = (key: string) => {',
    'const submitAttribute = async (key: string, draft: string) => {',
    'if (documentLabel === null || attrWriteRef.current !== null) return;',
    'const attribute = attributes.find(entry => entry.key === key);',
    'const field = entityInfoAttributeField(attribute);',
    'const commit = entityInfoAttributeCommit(field, draft);',
    'shell.applySelectedProperty(key, commit.value)',
    'const commitAttributeOnBlur = (attribute: EntityInfoAttribute, draft: string) => {',
    'if (attrWriteRef.current !== null) return;',
    'if (attrFailure !== null && attrFailure.key === attribute.key && attrFailure.target === draft) return;',
    'if (!field.editable || field.value === null) return;',
    'const onTabKeyDown = (event: ReactKeyboardEvent<HTMLButtonElement>) => {',
    'const next = entityInfoTabForKey(tab, event.key);',
    'tabRefs.current[next]?.focus();',
  ]) {
    assert.ok(hook.includes(needle), `hook: ${needle}`);
  }

  // The panel keeps the module-owned store, the base id, the empty branches and
  // the Properties action.
  for (const needle of [
    'const baseId = useId();',
    'const store = entityInfoLayersStore();',
    'if (documentLabel === null) {',
    "if (!selection || selection.empty) {",
    "shell.runAction('properties')",
    'onKeyDown={onTabKeyDown}',
  ]) {
    assert.ok(panel.includes(needle), `panel: ${needle}`);
  }

  assert.equal((panel.match(/\buseState(?:<|\()/g) ?? []).length, 0, 'panel renders hook state');
  assert.equal((panel.match(/\buseRef(?:<|\()/g) ?? []).length, 0, 'no panel refs');
  assert.equal((panel.match(/\buseEffect\(/g) ?? []).length, 0, 'no panel effects');
  assert.equal((panel.match(/\buseSyncExternalStore\(/g) ?? []).length, 0, 'panel reads hook state');
  assert.equal((panel.match(/\buseId\(/g) ?? []).length, 1, 'one base id');
  assert.equal((hook.match(/\buseState(?:<|\()/g) ?? []).length, 6, 'six hook state owners');
  assert.equal((hook.match(/\buseRef(?:<|\()/g) ?? []).length, 4, 'four hook refs');
  assert.equal((hook.match(/\buseEffect\(/g) ?? []).length, 6, 'six hook effects');
  assert.equal((hook.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'one layer store read');
  assert.equal((hook.match(/\buseId\(/g) ?? []).length, 0, 'the base id stays in the panel');
  assert.equal(
    (panel.match(/\buseState(?:<|\()/g) ?? []).length
      + (hook.match(/\buseState(?:<|\()/g) ?? []).length
      + (fields.match(/\buseState(?:<|\()/g) ?? []).length
      + (controls.match(/\buseState(?:<|\()/g) ?? []).length,
    6,
    'the split keeps exactly the six existing state components',
  );
});

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const panel = await readModule(PANEL);
  const hook = await readModule(HOOK);
  const fields = await readModule(FIELDS);
  const controls = await readModule(CONTROLS);

  const panelLines = physicalLines(panel);
  const hookLines = physicalLines(hook);
  const fieldsLines = physicalLines(fields);
  const controlsLines = physicalLines(controls);
  assert.ok(panelLines >= 160 && panelLines <= 340, `EntityInfoPanel.tsx is ${panelLines} lines`);
  assert.ok(hookLines >= 300 && hookLines <= 500, `useEntityInfoData.ts is ${hookLines} lines`);
  assert.ok(fieldsLines > 0 && fieldsLines <= 1000, `EntityInfoFields.tsx is ${fieldsLines} lines`);
  assert.ok(controlsLines > 0 && controlsLines <= 1000, `EntityInfoControls.tsx is ${controlsLines} lines`);
  assert.ok(panelLines < 1000, 'panel body under the code-file ceiling');
  assert.ok(hookLines < 1000, 'hook body under the code-file ceiling');

  for (const [name, source] of [
    ['EntityInfoPanel.tsx', panel],
    ['useEntityInfoData.ts', hook],
    ['EntityInfoFields.tsx', fields],
    ['EntityInfoControls.tsx', controls],
  ]) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }

  // Every literal copy key the three modules render exists in both catalogs.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set<string>();
  for (const source of [panel, hook, fields, controls]) {
    for (const match of source.matchAll(/t\('([^']+)'/g)) keys.add(match[1]);
  }
  assert.ok(keys.size > 0, 'the panel renders catalog copy');
  for (const key of keys) {
    assert.ok(key.startsWith('concept.entity_info.'), key);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
});
