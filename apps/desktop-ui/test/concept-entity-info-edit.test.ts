// Entity Info Tag editing contract: the pure field/choice/settlement helpers,
// the real host layer-table read through the panel's own store, the existing
// selection-property write with the bare layer name, the error/busy states, the
// stylesheet metrics and the bilingual copy. Node tests have no DOM; component
// assertions are structural scans of the source text.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

import {
  ENTITY_INFO_TAG_CONFIRM_MS,
  ENTITY_INFO_TAG_CONFIRM_POLLS,
  entityInfoLayerName,
  entityInfoTagChoices,
  entityInfoTagErrorReason,
  entityInfoTagFailureText,
  entityInfoTagField,
  entityInfoTagMessageKey,
  entityInfoTagOptions,
  entityInfoTagSettlement,
  entityInfoTagStatusError,
  entityInfoTagTitleKey,
} from '../src/domains/concept/entity-info.ts';
import { createTranslator } from '../src/i18n.ts';
import { PROPERTY_WRITE_COMMAND } from '../src/properties/properties.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const t = createTranslator({ 'zh-CN': zh, en }, 'en');

const row = (key, value, extra = {}) => ({
  key,
  value,
  group: 'entity',
  mixed: value === null,
  editable: false,
  kind: 'text',
  options: [],
  ...extra,
});

const layer = (name, extra = {}) => ({
  name,
  visible: true,
  databaseVisible: true,
  overridden: false,
  current: false,
  used: true,
  color: { aci: 7, rgb: '#ffffff' },
  linetype: 'Continuous',
  lineweight: 'ByLayer',
  transparency: '0',
  locked: false,
  frozen: false,
  off: false,
  plottable: true,
  ...extra,
});

const table = (extra = {}) => ({
  phase: 'ready',
  layers: [
    layer('0'),
    layer('WALLS', { current: true, color: { aci: 1, rgb: '#FF0000' } }),
  ],
  error: null,
  ...extra,
});

test('the host layer display text maps to the bare tag name and write value', () => {
  assert.equal(entityInfoLayerName('WALLS (1)'), 'WALLS');
  assert.equal(entityInfoLayerName('WALLS'), 'WALLS');
  assert.equal(entityInfoLayerName('Outer Wall (12)'), 'Outer Wall');
  assert.equal(entityInfoLayerName('Layer (2) (7)'), 'Layer (2)');
  assert.equal(entityInfoLayerName('  WALLS (3)  '), 'WALLS');
  assert.equal(entityInfoLayerName(''), null);
  assert.equal(entityInfoLayerName('   '), null);
  assert.equal(entityInfoLayerName(null), null);
  assert.equal(entityInfoLayerName(undefined), null);
});

test('tag options come from the real layer rows with real colours and the active mark', () => {
  const options = entityInfoTagOptions([
    layer('0'),
    layer('WALLS', { current: true, color: { aci: 1, rgb: '#FF0000' } }),
    layer('WALLS', { color: { aci: 3, rgb: '#00ff00' } }),
    layer('  '),
    layer('DOORS', { color: { aci: null, rgb: 'not-a-colour' } }),
  ]);
  assert.deepEqual(options, [
    { name: '0', color: '#ffffff', active: false },
    { name: 'WALLS', color: '#ff0000', active: true },
    { name: 'DOORS', color: null, active: false },
  ]);
});

test('the choices keep the real current tag even when the table snapshot lacks it', () => {
  const options = entityInfoTagOptions([layer('0'), layer('WALLS')]);
  assert.deepEqual(
    entityInfoTagChoices(options, 'WALLS').map(option => option.name),
    ['0', 'WALLS'],
  );
  assert.deepEqual(
    entityInfoTagChoices(options, 'NEW').map(option => [option.name, option.color]),
    [['NEW', null], ['0', '#ffffff'], ['WALLS', '#ffffff']],
  );
  assert.deepEqual(
    entityInfoTagChoices(options, null).map(option => option.name),
    ['0', 'WALLS'],
  );
});

test('an editable, unmixed layer row with a ready layer table is the real editor', () => {
  const field = entityInfoTagField(
    [row('layer', 'WALLS (1)', { editable: true, kind: 'enum' })],
    table(),
  );
  assert.equal(field.status, 'ready');
  assert.equal(field.editable, true);
  assert.equal(field.current, 'WALLS');
  assert.equal(field.display, 'WALLS (1)');
  assert.deepEqual(field.choices.map(option => option.name), ['0', 'WALLS']);
  assert.equal(field.titleKey, null);
  assert.equal(field.readError, null);
  assert.equal(entityInfoTagTitleKey('ready'), null);
  assert.equal(entityInfoTagMessageKey('ready'), null);
});

test('absent, mixed, read-only and blank layer rows stay disabled without inventing a value', () => {
  const absent = entityInfoTagField([row('type', 'LINE')], table());
  assert.equal(absent.status, 'unavailable');
  assert.equal(absent.editable, false);
  assert.equal(absent.current, null);
  assert.equal(absent.display, null);
  assert.deepEqual(absent.choices, []);
  assert.equal(absent.titleKey, 'concept.entity_info.unavailable');

  const mixed = entityInfoTagField(
    [row('layer', null, { mixed: true, editable: true })],
    table(),
  );
  assert.equal(mixed.status, 'mixed');
  assert.equal(mixed.editable, false);
  assert.equal(mixed.current, null);
  assert.equal(mixed.display, null);
  assert.deepEqual(mixed.choices, []);
  assert.equal(mixed.titleKey, 'concept.entity_info.mixed');

  const readOnly = entityInfoTagField([row('layer', 'WALLS (1)')], table());
  assert.equal(readOnly.status, 'read_only');
  assert.equal(readOnly.editable, false);
  assert.equal(readOnly.current, 'WALLS');
  assert.equal(readOnly.display, 'WALLS (1)');
  assert.deepEqual(readOnly.choices.map(option => option.name), ['WALLS']);
  assert.equal(readOnly.titleKey, 'concept.entity_info.tag_read_only');

  const blank = entityInfoTagField(
    [row('layer', '   ', { editable: true })],
    table(),
  );
  assert.equal(blank.status, 'unavailable');
  assert.equal(blank.editable, false);
  assert.equal(blank.current, null);
  assert.equal(blank.display, null);

  assert.equal(entityInfoTagTitleKey('mixed'), 'concept.entity_info.mixed');
  assert.equal(entityInfoTagTitleKey('unavailable'), 'concept.entity_info.unavailable');
  assert.equal(entityInfoTagTitleKey('read_only'), 'concept.entity_info.tag_read_only');
  assert.equal(entityInfoTagMessageKey('mixed'), null);
  assert.equal(entityInfoTagMessageKey('read_only'), null);
  assert.equal(entityInfoTagMessageKey('unavailable'), null);
});

test('layer-table loading, waiting, empty and failed reads disable the editor honestly', () => {
  const rows = [row('layer', 'WALLS (1)', { editable: true })];

  const loading = entityInfoTagField(rows, { phase: 'loading', layers: [], error: null });
  assert.equal(loading.status, 'loading');
  assert.equal(loading.editable, false);
  assert.equal(loading.current, 'WALLS');
  assert.deepEqual(loading.choices.map(option => option.name), ['WALLS']);
  assert.equal(loading.titleKey, 'concept.entity_info.tag_loading');
  assert.equal(entityInfoTagMessageKey('loading'), 'concept.entity_info.tag_loading');

  const waiting = entityInfoTagField(rows, { phase: 'waiting', layers: [], error: null });
  assert.equal(waiting.status, 'waiting');
  assert.equal(waiting.editable, false);
  assert.equal(waiting.titleKey, 'concept.entity_info.tag_waiting');
  assert.equal(entityInfoTagMessageKey('waiting'), 'concept.entity_info.tag_waiting');

  const empty = entityInfoTagField(rows, { phase: 'empty', layers: [], error: null });
  assert.equal(empty.status, 'empty');
  assert.equal(empty.editable, false);
  assert.equal(empty.titleKey, 'concept.entity_info.tag_empty');
  assert.equal(entityInfoTagMessageKey('empty'), 'concept.entity_info.tag_empty');

  const failed = entityInfoTagField(rows, {
    phase: 'error',
    layers: [],
    error: { kind: 'read', reason: 'layers.read_failed: connection lost' },
  });
  assert.equal(failed.status, 'read_failed');
  assert.equal(failed.editable, false);
  assert.equal(failed.current, 'WALLS');
  assert.equal(failed.readError, 'layers.read_failed: connection lost');
  assert.equal(failed.titleKey, 'concept.entity_info.tag_read_failed');
  assert.equal(entityInfoTagMessageKey('read_failed'), 'concept.entity_info.tag_read_failed');
  assert.deepEqual(failed.choices.map(option => option.name), ['WALLS']);

  // A failed re-read keeps the last real list and reports the reason inline.
  const stale = entityInfoTagField(rows, {
    phase: 'ready',
    layers: [layer('0'), layer('WALLS')],
    error: { kind: 'read', reason: 'layers.read_failed: retry later' },
  });
  assert.equal(stale.status, 'ready');
  assert.equal(stale.editable, true);
  assert.equal(stale.readError, 'layers.read_failed: retry later');
});

test('host refusals keep the host text and tag failures stay user-facing', () => {
  const host = entityInfoTagFailureText(t, {
    kind: 'host',
    reason: 'property.unknown_layer: this drawing has no layer named "X"',
  });
  assert.ok(host.includes('property.unknown_layer: this drawing has no layer named "X"'));
  assert.equal(entityInfoTagFailureText(t, null), null);
  assert.equal(
    entityInfoTagFailureText(t, { kind: 'unconfirmed', reason: null }),
    en['concept.entity_info.tag_unconfirmed'],
  );

  assert.equal(entityInfoTagStatusError(null), null);
  assert.equal(entityInfoTagStatusError(''), null);
  assert.equal(entityInfoTagStatusError('property.unknown_layer: X'), 'property.unknown_layer: X');
  assert.equal(entityInfoTagStatusError('popup.modal_open'), 'popup.modal_open');
  assert.equal(entityInfoTagStatusError('some unrelated failure'), null);

  assert.equal(entityInfoTagErrorReason('property.unknown_layer: X'), 'property.unknown_layer: X');
  assert.equal(entityInfoTagErrorReason(new Error('write refused')), 'Error: write refused');
  assert.equal(entityInfoTagErrorReason(null), 'property.write_failed');
});

test('a queued tag write settles only against the host layer row, refusal or selection change', async () => {
  const write = {
    target: 'DOORS',
    documentLabel: 'plan.dwg',
    selectionKey: '1:1',
    errorAtStart: null,
    polls: 0,
  };
  const status = (rows, extra = {}) => ({
    documentLabel: 'plan.dwg',
    selectionKey: '1:1',
    rows,
    error: null,
    ...extra,
  });

  assert.deepEqual(
    entityInfoTagSettlement(write, status([row('layer', 'WALLS (1)')]), ENTITY_INFO_TAG_CONFIRM_POLLS),
    { kind: 'waiting' },
  );
  assert.deepEqual(
    entityInfoTagSettlement(write, status([row('layer', 'DOORS (2)')]), ENTITY_INFO_TAG_CONFIRM_POLLS),
    { kind: 'confirmed' },
  );
  assert.deepEqual(
    entityInfoTagSettlement(
      write,
      status([row('layer', 'WALLS (1)')], { error: 'property.unknown_layer: no such layer' }),
      ENTITY_INFO_TAG_CONFIRM_POLLS,
    ),
    { kind: 'refused', reason: 'property.unknown_layer: no such layer' },
  );
  assert.deepEqual(
    entityInfoTagSettlement(
      { ...write, errorAtStart: 'property.unknown_layer: old' },
      status([row('layer', 'WALLS (1)')], { error: 'property.unknown_layer: old' }),
      ENTITY_INFO_TAG_CONFIRM_POLLS,
    ),
    { kind: 'waiting' },
  );
  assert.deepEqual(
    entityInfoTagSettlement(write, status([row('layer', 'WALLS (1)')], { error: 'unrelated' }), ENTITY_INFO_TAG_CONFIRM_POLLS),
    { kind: 'waiting' },
  );
  assert.deepEqual(
    entityInfoTagSettlement(write, status([row('layer', null, { mixed: true })]), ENTITY_INFO_TAG_CONFIRM_POLLS),
    { kind: 'waiting' },
  );
  assert.deepEqual(
    entityInfoTagSettlement(
      { ...write, polls: ENTITY_INFO_TAG_CONFIRM_POLLS },
      status([row('layer', 'WALLS (1)')]),
      ENTITY_INFO_TAG_CONFIRM_POLLS,
    ),
    { kind: 'unconfirmed' },
  );
  assert.deepEqual(
    entityInfoTagSettlement(write, { ...status([]), documentLabel: 'other.dwg' }, ENTITY_INFO_TAG_CONFIRM_POLLS),
    { kind: 'selection_changed' },
  );
  assert.deepEqual(
    entityInfoTagSettlement(write, { ...status([]), selectionKey: '1:2' }, ENTITY_INFO_TAG_CONFIRM_POLLS),
    { kind: 'selection_changed' },
  );
  assert.ok(ENTITY_INFO_TAG_CONFIRM_MS > 0);
});

test('the panel reads the layer table through its own store and writes through the existing property API', async () => {
  const source = await readModule('domains/concept/EntityInfoPanel.tsx');
  const hook = await readModule('domains/concept/useEntityInfoData.ts');
  const fields = await readModule('domains/concept/EntityInfoFields.tsx');
  assert.ok(source.includes("import { createLayersStore } from '../../layers/layers.ts';"));
  assert.ok(source.includes('createLayersStore(invoke)'));
  assert.ok(source.includes('const store = entityInfoLayersStore();'));
  assert.ok(hook.includes('useSyncExternalStore(store.subscribe, store.getState)'));
  assert.ok(source.includes('void store.load();'), 'the panel retry reads the real layer table');
  assert.ok(hook.includes('void store.load();'), 'the hook reads the real layer table');
  assert.ok(!source.includes('sharedLayersStore'), 'the panel must not share the Layers palette store');
  assert.ok(!source.includes('conceptTagsStore'), 'the panel must not reuse the Tags panel store');
  assert.ok(hook.includes('entityInfoTagField(rows, layersState)'));
  // The write is the one existing selection-property channel with the real key and bare name.
  assert.ok(hook.includes("shell.applySelectedProperty('layer', name)"));
  assert.ok(!source.includes('invoke('), 'no direct IPC bypass in the component');
  assert.ok(!hook.includes('invoke('), 'no direct IPC bypass in the hook');
  assert.ok(!source.includes('cad_set_selected_property'), 'the command stays in properties.ts');
  assert.ok(!hook.includes('cad_set_selected_property'), 'the command stays in properties.ts');
  // Busy disables the control; failures use the host reason and the local unconfirmed copy.
  assert.ok(fields.includes('const tagDisabled = !tag.editable || tagBusy;'));
  assert.ok(fields.includes('disabled={tagDisabled}'));
  assert.ok(fields.includes("aria-busy={tagBusy ? 'true' : undefined}"));
  assert.ok(hook.includes('entityInfoTagSettlement('));
  assert.ok(fields.includes('entityInfoTagFailureText(t, tagFailure)'));
  assert.ok(fields.includes('role="alert"'));
  assert.ok(source.includes('void store.load();'));
  assert.ok(fields.includes('entityInfoTagMessageKey(tag.status)'));
  assert.ok(fields.includes("tag.status === 'read_failed' || tag.status === 'waiting'"));
  assert.ok(!fields.includes('invoke('), 'the display row adds no IPC');
  // No hardcoded copy or reference-brand/development wording in the component.
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027|not implemented|pending|ADR|stub/i);
  assert.doesNotMatch(hook, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(hook, /SketchUp|Trimble|2026|2027|not implemented|pending|ADR|stub/i);
  assert.doesNotMatch(fields, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(fields, /SketchUp|Trimble|2026|2027|not implemented|pending|ADR|stub/i);
});

test('the property write channel, shell value and host layer semantics stay the real ones', async () => {
  assert.equal(PROPERTY_WRITE_COMMAND, 'cad_set_selected_property');
  const properties = await readModule('properties/properties.ts');
  assert.ok(properties.includes("export const PROPERTY_WRITE_COMMAND = 'cad_set_selected_property';"));
  const shellValue = await readModule('shell/shell-value.ts');
  assert.ok(shellValue.includes('applySelectedProperty: (key, value) => setSelectedProperty(invoke, key, value)'));
  const rustProperty = await readFile(
    new URL('../../../crates/cad-app/src/property_value/mod.rs', import.meta.url),
    'utf8',
  );
  assert.match(
    rustProperty,
    /SUPPORTED_KEYS: \[&str; 5\] = \["layer", "color", "linetype", "lineweight", "transparency"\];/,
  );
  assert.ok(rustProperty.includes('"layer" => Ok(PropertyValue::Layer(layer_by_name(database, value)?))'));
  const rustSelection = await readFile(
    new URL('../../../crates/cad-app/src/selection/extract.rs', import.meta.url),
    'utf8',
  );
  assert.ok(rustSelection.includes('format!("{} ({})", l.name, layer.0)'));
  assert.ok(rustSelection.includes('"layer" => database.layers().map(|layer| layer.name.clone()).collect()'));
  assert.ok(rustSelection.includes('row.options = enum_options(database, "layer");'));
});

test('the tag editor copy is bilingual, brand-free, user-facing and placeholder-matched', () => {
  const suffix = [
    'tag_loading', 'tag_waiting', 'tag_empty', 'tag_read_failed', 'tag_read_only',
    'tag_write_failed', 'tag_unconfirmed', 'tag_busy', 'tag_retry',
  ];
  const banned = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bstub\b|\bpending\b|宿主|\bhost\b/i;
  const placeholder = /\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  for (const name of suffix) {
    const key = `concept.entity_info.${name}`;
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} is empty`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is empty`);
    assert.doesNotMatch(zh[key], banned, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], banned, `en ${key}`);
    const enNames = [...en[key].matchAll(placeholder)].map(match => match[1]).sort();
    const zhNames = [...zh[key].matchAll(placeholder)].map(match => match[1]).sort();
    assert.deepEqual(enNames, zhNames, `placeholders differ for ${key}`);
  }
  assert.deepEqual(
    [...en['concept.entity_info.tag_write_failed'].matchAll(placeholder)].map(match => match[1]),
    ['reason'],
  );
  assert.deepEqual(
    [...en['concept.entity_info.tag_read_failed'].matchAll(placeholder)].map(match => match[1]),
    ['reason'],
  );
  assert.equal(zh['concept.entity_info.tag_read_only'], '当前选择不能修改此标记。');
  assert.equal(en['concept.entity_info.tag_retry'], 'Try again');
});

test('the tag editor stylesheet keeps the field metrics, focus, disabled and error states', async () => {
  const fixture = JSON.parse(await readFile(
    new URL('./fixtures/sketchup-2026-entity-info.json', import.meta.url),
    'utf8',
  ));
  const css = await readModule('domains/concept/concept-entity-info.css');
  const rule = selector => {
    const start = css.indexOf(`${selector} {`);
    assert.notEqual(start, -1, `missing rule ${selector}`);
    return css.slice(start, css.indexOf('}', start));
  };
  const scope = '.concept-tray--default .concept-tray__body ';
  const control = rule('.concept-entityinfo__tag-control');
  assert.ok(control.includes('display: flex;'));
  assert.ok(control.includes('gap: 4px;'));
  const baseTag = rule('.concept-entityinfo__tag');
  assert.ok(baseTag.includes('flex: 1 1 auto;'));
  const focus = rule('.concept-entityinfo__tag:focus-visible');
  assert.ok(focus.includes('outline: 2px solid var(--focus);'));
  const swatch = rule('.concept-entityinfo__tag-swatch');
  assert.ok(swatch.includes('width: 12px;'));
  assert.ok(swatch.includes('height: 12px;'));
  const message = rule('.concept-entityinfo__tag-message');
  assert.ok(message.includes(`margin: -2px 0 0 ${fixture.field.labelWidth + fixture.field.gap}px;`));
  const error = rule('.concept-entityinfo__tag-message.is-error');
  assert.ok(error.includes('color: var(--danger);'));
  const tag = rule(`${scope}.concept-entityinfo__tag`);
  assert.ok(tag.includes(`height: ${fixture.field.minHeight}px;`));
  assert.ok(tag.includes(`min-height: ${fixture.field.minHeight}px;`));
  assert.ok(tag.includes(`border-color: ${fixture.field.border};`));
  assert.ok(tag.includes(`background: ${fixture.field.background};`));
  assert.ok(tag.includes(`color: ${fixture.field.color};`));
  assert.ok(tag.includes(`border-radius: ${fixture.field.radius}px;`));
  const disabled = rule(`${scope}.concept-entityinfo__tag:disabled`);
  assert.ok(disabled.includes('opacity: 1;'));
  const empty = rule(`${scope}.concept-entityinfo__tag.is-empty:disabled`);
  assert.ok(empty.includes(`background: ${fixture.field.emptyBackground};`));
  assert.ok(empty.includes(`color: ${fixture.field.emptyColor};`));
  assert.ok(rule(`${scope}.concept-entityinfo__tag-message.is-error`).includes('color: #b42318;'));
  assert.ok(rule(`${scope}.concept-entityinfo__tag-retry`).includes('color: #085a95;'));
  assert.doesNotMatch(css, /url\(|data:image|SketchUp|Trimble|2026|2027/i);
  assert.doesNotMatch(css, /[\u4e00-\u9fff]/);
});
