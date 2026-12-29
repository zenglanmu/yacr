// Split out of `concept-entity-info-props.test.ts` (piece 2) to keep both files within the 500-line gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import {
  ENTITY_INFO_ACI_COLORS,
  ENTITY_INFO_ATTR_CONFIRM_MS,
  ENTITY_INFO_ATTR_CONFIRM_POLLS,
  ENTITY_INFO_EDITABLE_ATTRIBUTE_KEYS,
  ENTITY_INFO_LINEWEIGHTS_MM,
  entityInfoAttributeChoices,
  entityInfoAttributeCommit,
  entityInfoAttributeConfirms,
  entityInfoAttributeEquivalent,
  entityInfoAttributeFailureText,
  entityInfoAttributeField,
  entityInfoAttributeInvalidCode,
  entityInfoAttributeSettlement,
  entityInfoAttributeUnchanged,
  entityInfoAttributeValueEditable,
  entityInfoColorCanonical,
  entityInfoLinetypeCanonical,
  entityInfoLineweightCanonical,
  entityInfoTransparencyCanonical,
  isEntityInfoEditableAttributeKey,
} from '../src/domains/concept/entity-info-attributes.ts';
import { entityInfoAttributes } from '../src/domains/concept/entity-info.ts';
import { createTranslator } from '../src/i18n.ts';
import { PROPERTY_WRITE_COMMAND } from '../src/properties/properties.ts';
import { readCatalog, readModule } from './helpers.ts';


const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const t = createTranslator({ 'zh-CN': zh, en }, 'en');

const row = (key, value, extra = {}) => ({
  key,
  value,
  group: 'display',
  mixed: value === null,
  editable: true,
  kind: 'text',
  options: [],
  ...extra,
});

const attributeOf = (key, value, extra = {}) => {
  const [attribute] = entityInfoAttributes(t, [row(key, value, extra)]);
  assert.ok(attribute, `attribute ${key} mapped`);
  return attribute;
};

const fieldOf = (key, value, extra = {}) => entityInfoAttributeField(attributeOf(key, value, extra));

test('the editable attribute set is the four host display writes, not layer', () => {
  assert.deepEqual(
    [...ENTITY_INFO_EDITABLE_ATTRIBUTE_KEYS],
    ['color', 'linetype', 'lineweight', 'transparency'],
  );
  for (const key of ENTITY_INFO_EDITABLE_ATTRIBUTE_KEYS) {
    assert.equal(isEntityInfoEditableAttributeKey(key), true);
  }
  for (const key of ['layer', 'id', 'type', 'text', 'param.x', '']) {
    assert.equal(isEntityInfoEditableAttributeKey(key), false);
  }
  const attributes = entityInfoAttributes(t, [
    row('layer', 'WALLS (1)'),
    row('color', 'aci:1', { options: [] }),
    row('linetype', 'ByLayer', { kind: 'enum', options: ['ByBlock', 'ByLayer', 'DASHED'] }),
  ]);
  assert.deepEqual(attributes.map(attribute => attribute.key), ['color', 'linetype']);
  assert.deepEqual([...attributes[1].options], ['ByBlock', 'ByLayer', 'DASHED']);
});

test('a writable row becomes a text field or a real option picker; others stay display-only', () => {
  const color = fieldOf('color', 'aci:1');
  assert.equal(color.control, 'text');
  assert.equal(color.editable, true);
  assert.deepEqual([...color.choices], []);
  assert.equal(color.value, 'aci:1');
  assert.equal(color.titleKey, null);

  const transparency = fieldOf('transparency', '25', { kind: 'number' });
  assert.equal(transparency.control, 'text');
  assert.equal(transparency.editable, true);
  assert.deepEqual([...transparency.choices], []);

  const linetype = fieldOf('linetype', 'DASHED', {
    kind: 'enum',
    options: ['ByBlock', 'ByLayer', 'CONTINUOUS', 'DASHED'],
  });
  assert.equal(linetype.control, 'select');
  assert.equal(linetype.editable, true);
  assert.deepEqual([...linetype.choices], ['ByBlock', 'ByLayer', 'CONTINUOUS', 'DASHED']);

  const lineweight = fieldOf('lineweight', '0.35', {
    kind: 'enum',
    options: ['0.00', '0.35', 'ByBlock', 'ByLayer', 'Default'],
  });
  assert.equal(lineweight.control, 'select');
  assert.deepEqual([...lineweight.choices], ['0.00', '0.35', 'ByBlock', 'ByLayer', 'Default']);

  // Without a delivered list the picker is not invented: the row stays text.
  const noOptions = fieldOf('linetype', 'DASHED', { kind: 'enum', options: [] });
  assert.equal(noOptions.control, 'text');
  assert.deepEqual([...noOptions.choices], []);

  // A capped option list still keeps the real current value selectable.
  const capped = fieldOf('linetype', 'ZIGZAG', {
    kind: 'enum',
    options: ['ByBlock', 'ByLayer', 'DASHED'],
  });
  assert.equal(capped.control, 'select');
  assert.deepEqual([...capped.choices], ['ByBlock', 'ByLayer', 'DASHED', 'ZIGZAG']);

  // color and transparency never become pickers even when a row carries options.
  assert.equal(fieldOf('color', 'aci:1', { options: ['aci:1'] }).control, 'text');
  assert.equal(fieldOf('transparency', '25', { options: ['25'] }).control, 'text');

  const mixed = fieldOf('color', null, { mixed: true });
  assert.equal(mixed.control, 'readonly');
  assert.equal(mixed.editable, false);
  assert.equal(mixed.titleKey, 'concept.entity_info.mixed');

  const readOnly = fieldOf('color', 'aci:1', { editable: false });
  assert.equal(readOnly.control, 'readonly');
  assert.equal(readOnly.editable, false);
  assert.equal(readOnly.titleKey, 'concept.entity_info.attr_read_only');

  const absent = fieldOf('color', '   ');
  assert.equal(absent.control, 'readonly');
  assert.equal(absent.titleKey, 'concept.entity_info.unavailable');

  const badValue = fieldOf('color', 'aci:999');
  assert.equal(badValue.control, 'readonly');
  assert.equal(badValue.editable, false);
  assert.equal(badValue.titleKey, 'concept.entity_info.attr_read_only');

  const foreign = fieldOf('id', '7', { editable: true });
  assert.equal(foreign.control, 'readonly');
  assert.equal(foreign.editable, false);
  assert.equal(foreign.titleKey, null);

  const foreignMixed = fieldOf('id', null, { mixed: true });
  assert.equal(foreignMixed.titleKey, 'concept.entity_info.mixed');
});

test('choices come only from the host row options plus the real current value', () => {
  assert.deepEqual(
    entityInfoAttributeChoices({ value: 'DASHED', options: ['ByLayer', 'DASHED', 'ByLayer', '', ''] }),
    ['ByLayer', 'DASHED'],
  );
  assert.deepEqual(
    entityInfoAttributeChoices({ value: 'ZIGZAG', options: ['ByLayer'] }),
    ['ByLayer', 'ZIGZAG'],
  );
  assert.deepEqual(entityInfoAttributeChoices({ value: null, options: [] }), []);
});

test('the local grammar mirrors the host for colors, lineweights, linetypes and transparency', () => {
  assert.equal(entityInfoColorCanonical('ByLayer'), 'ByLayer');
  assert.equal(entityInfoColorCanonical('bylayer'), 'ByLayer');
  assert.equal(entityInfoColorCanonical('ByBlock'), 'ByBlock');
  assert.equal(entityInfoColorCanonical('aci:0'), 'ByBlock');
  assert.equal(entityInfoColorCanonical('aci:256'), 'ByLayer');
  assert.equal(entityInfoColorCanonical('aci:1'), '#ff0000');
  assert.equal(entityInfoColorCanonical('aci:10'), '#ff0000');
  assert.equal(entityInfoColorCanonical('#FF0000'), '#ff0000');
  assert.equal(entityInfoColorCanonical('#ff7f7f'), ENTITY_INFO_ACI_COLORS[11]);
  assert.equal(entityInfoColorCanonical('aci:999'), null);
  assert.equal(entityInfoColorCanonical('aci:'), null);
  assert.equal(entityInfoColorCanonical('#fff'), null);
  assert.equal(entityInfoColorCanonical(' #ff0000'), null);
  assert.equal(entityInfoColorCanonical('red'), null);
  assert.equal(entityInfoColorCanonical(''), null);

  assert.equal(entityInfoLinetypeCanonical('DASHED'), 'dashed');
  assert.equal(entityInfoLinetypeCanonical('ByLayer'), 'bylayer');
  assert.equal(entityInfoLinetypeCanonical(''), null);

  assert.equal(entityInfoLineweightCanonical('1'), '1.00');
  assert.equal(entityInfoLineweightCanonical('1.00'), '1.00');
  assert.equal(entityInfoLineweightCanonical('0.350'), '0.35');
  assert.equal(entityInfoLineweightCanonical('bylayer'), 'ByLayer');
  assert.equal(entityInfoLineweightCanonical('Default'), 'Default');
  assert.equal(entityInfoLineweightCanonical('1e0'), '1.00');
  assert.equal(entityInfoLineweightCanonical('0.36'), null);
  assert.equal(entityInfoLineweightCanonical('0x1'), null);
  assert.equal(entityInfoLineweightCanonical(' 1'), null);
  assert.equal(entityInfoLineweightCanonical('abc'), null);
  assert.equal(entityInfoLineweightCanonical(''), null);

  assert.equal(entityInfoTransparencyCanonical('0'), '0');
  assert.equal(entityInfoTransparencyCanonical('05'), '5');
  assert.equal(entityInfoTransparencyCanonical('90'), '90');
  assert.equal(entityInfoTransparencyCanonical('91'), null);
  assert.equal(entityInfoTransparencyCanonical('ByLayer'), 'ByLayer');
  assert.equal(entityInfoTransparencyCanonical('ByBlock'), 'ByBlock');
  assert.equal(entityInfoTransparencyCanonical('bylayer'), null);
  assert.equal(entityInfoTransparencyCanonical('-1'), null);
  assert.equal(entityInfoTransparencyCanonical('10.0'), null);

  assert.equal(entityInfoAttributeEquivalent('color', '#ff0000', 'aci:1'), true);
  assert.equal(entityInfoAttributeEquivalent('color', 'bylayer', 'ByLayer'), true);
  assert.equal(entityInfoAttributeEquivalent('color', 'aci:0', 'ByBlock'), true);
  assert.equal(entityInfoAttributeEquivalent('color', '#00ff00', '#0000ff'), false);
  assert.equal(entityInfoAttributeEquivalent('linetype', 'dashed', 'DASHED'), true);
  assert.equal(entityInfoAttributeEquivalent('lineweight', '1', '1.00'), true);
  assert.equal(entityInfoAttributeEquivalent('lineweight', 'bylayer', 'ByLayer'), true);
  assert.equal(entityInfoAttributeEquivalent('lineweight', '0.35', '0.36'), false);
  assert.equal(entityInfoAttributeEquivalent('transparency', '05', '5'), true);
  assert.equal(entityInfoAttributeEquivalent('transparency', 'bylayer', 'ByLayer'), false);
  assert.equal(entityInfoAttributeConfirms('color', '#ff0000', 'aci:1'), true);
  assert.equal(entityInfoAttributeConfirms('color', '#ff0000', 'aci:2'), false);

  assert.equal(entityInfoAttributeValueEditable('color', 'aci:1'), true);
  assert.equal(entityInfoAttributeValueEditable('linetype', 'DASHED'), true);
  assert.equal(entityInfoAttributeValueEditable('lineweight', '0.35'), true);
  assert.equal(entityInfoAttributeValueEditable('transparency', '25'), true);
  assert.equal(entityInfoAttributeValueEditable('color', 'aci:999'), false);
  assert.equal(entityInfoAttributeValueEditable('linetype', ''), false);
  assert.equal(entityInfoAttributeValueEditable('lineweight', '0.36'), false);
  assert.equal(entityInfoAttributeValueEditable('transparency', '91'), false);
  assert.equal(entityInfoAttributeValueEditable('layer', '0'), false);
});

test('draft validation and commit send the draft verbatim or refuse before queueing', () => {
  assert.equal(entityInfoAttributeInvalidCode('color', 'aci:1'), null);
  assert.equal(entityInfoAttributeInvalidCode('color', 'aci:999'), 'property.invalid_value');
  assert.equal(entityInfoAttributeInvalidCode('color', ''), 'property.invalid_value');

  assert.equal(entityInfoAttributeInvalidCode('linetype', 'ByLayer', []), null);
  assert.equal(
    entityInfoAttributeInvalidCode('linetype', 'dashed', ['ByBlock', 'ByLayer', 'DASHED']),
    null,
  );
  assert.equal(
    entityInfoAttributeInvalidCode('linetype', 'DASHED', ['ByBlock', 'ByLayer', 'DASHED']),
    null,
  );
  assert.equal(
    entityInfoAttributeInvalidCode('linetype', 'DASHED', ['ByBlock', 'ByLayer', 'DASHED', 'dashed']),
    null,
  );
  assert.equal(
    entityInfoAttributeInvalidCode('linetype', 'MISSING', ['ByBlock', 'ByLayer', 'DASHED']),
    'property.unknown_linetype',
  );
  assert.equal(
    entityInfoAttributeInvalidCode('linetype', 'Dashed', ['ByBlock', 'ByLayer', 'DASHED', 'dashed']),
    'property.ambiguous_name',
  );
  assert.equal(entityInfoAttributeInvalidCode('linetype', 'AnyName', []), null);

  assert.equal(entityInfoAttributeInvalidCode('lineweight', '0.35'), null);
  assert.equal(entityInfoAttributeInvalidCode('lineweight', '1'), null);
  assert.equal(entityInfoAttributeInvalidCode('lineweight', '0.36'), 'property.invalid_value');

  assert.equal(entityInfoAttributeInvalidCode('transparency', '25'), null);
  assert.equal(entityInfoAttributeInvalidCode('transparency', 'ByLayer'), null);
  assert.equal(entityInfoAttributeInvalidCode('transparency', 'bylayer'), 'property.invalid_value');
  assert.equal(entityInfoAttributeInvalidCode('transparency', '91'), 'property.invalid_value');

  const color = fieldOf('color', 'aci:1');
  assert.deepEqual(
    entityInfoAttributeCommit(fieldOf('color', 'aci:1', { editable: false }), 'aci:2'),
    { kind: 'skip', reason: 'read_only' },
  );
  assert.deepEqual(entityInfoAttributeCommit(color, null), { kind: 'skip', reason: 'untouched' });
  assert.deepEqual(entityInfoAttributeCommit(color, 7), { kind: 'invalid', code: 'property.invalid_value' });
  assert.deepEqual(entityInfoAttributeCommit(color, 'aci:1'), { kind: 'skip', reason: 'unchanged' });
  assert.deepEqual(entityInfoAttributeCommit(color, '#ff0000'), { kind: 'skip', reason: 'unchanged' });
  assert.deepEqual(
    entityInfoAttributeCommit(color, '#00ff00'),
    { kind: 'send', key: 'color', value: '#00ff00' },
  );
  assert.deepEqual(
    entityInfoAttributeCommit(color, 'aci:999'),
    { kind: 'invalid', code: 'property.invalid_value' },
  );

  const linetype = fieldOf('linetype', 'DASHED', {
    kind: 'enum',
    options: ['ByBlock', 'ByLayer', 'DASHED', 'HIDDEN'],
  });
  assert.deepEqual(entityInfoAttributeCommit(linetype, 'dashed'), { kind: 'skip', reason: 'unchanged' });
  assert.deepEqual(
    entityInfoAttributeCommit(linetype, 'HIDDEN'),
    { kind: 'send', key: 'linetype', value: 'HIDDEN' },
  );
  assert.deepEqual(
    entityInfoAttributeCommit(linetype, 'MISSING'),
    { kind: 'invalid', code: 'property.unknown_linetype' },
  );

  const transparency = fieldOf('transparency', '25', { kind: 'number' });
  assert.deepEqual(entityInfoAttributeCommit(transparency, '025'), { kind: 'skip', reason: 'unchanged' });
  assert.deepEqual(
    entityInfoAttributeCommit(transparency, '50'),
    { kind: 'send', key: 'transparency', value: '50' },
  );
  assert.deepEqual(
    entityInfoAttributeCommit(transparency, '91'),
    { kind: 'invalid', code: 'property.invalid_value' },
  );

  // Two table entries that differ only by case are distinct linetypes.
  const casePair = fieldOf('linetype', 'DASHED', {
    kind: 'enum',
    options: ['ByBlock', 'ByLayer', 'DASHED', 'dashed'],
  });
  assert.equal(entityInfoAttributeUnchanged(casePair, 'dashed'), false);
  assert.deepEqual(
    entityInfoAttributeCommit(casePair, 'dashed'),
    { kind: 'send', key: 'linetype', value: 'dashed' },
  );
  assert.deepEqual(
    entityInfoAttributeCommit(casePair, 'Dashed'),
    { kind: 'invalid', code: 'property.ambiguous_name' },
  );
  assert.equal(entityInfoAttributeUnchanged(fieldOf('linetype', 'ByLayer', { kind: 'enum' }), 'bylayer'), true);
});

test('a queued attribute write settles against the host row for its key, a new refusal or identity change', () => {
  const write = {
    key: 'color',
    target: '#ff0000',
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
  assert.equal(ENTITY_INFO_ATTR_CONFIRM_POLLS, 8);
  assert.ok(ENTITY_INFO_ATTR_CONFIRM_MS > 0);

  assert.deepEqual(
    entityInfoAttributeSettlement(write, status([row('linetype', '#ff0000')])),
    { kind: 'waiting' },
  );
  assert.deepEqual(
    entityInfoAttributeSettlement(write, status([row('color', 'aci:1')])),
    { kind: 'confirmed' },
  );
  assert.deepEqual(
    entityInfoAttributeSettlement(write, status([row('color', '#ff0000')])),
    { kind: 'confirmed' },
  );
  assert.deepEqual(
    entityInfoAttributeSettlement(write, status([row('color', null, { mixed: true })])),
    { kind: 'waiting' },
  );
  assert.deepEqual(
    entityInfoAttributeSettlement(write, status([row('color', 'aci:2')])),
    { kind: 'waiting' },
  );
  assert.deepEqual(
    entityInfoAttributeSettlement(
      write,
      status([row('color', 'aci:2')], { error: 'property.invalid_value: bad' }),
    ),
    { kind: 'refused', reason: 'property.invalid_value: bad' },
  );
  assert.deepEqual(
    entityInfoAttributeSettlement(
      { ...write, errorAtStart: 'property.invalid_value: old' },
      status([row('color', 'aci:2')], { error: 'property.invalid_value: old' }),
    ),
    { kind: 'waiting' },
  );
  assert.deepEqual(
    entityInfoAttributeSettlement(write, status([row('color', 'aci:2')], { error: 'unrelated' })),
    { kind: 'waiting' },
  );
  assert.deepEqual(
    entityInfoAttributeSettlement(write, status([row('color', 'aci:2')], { error: 'popup.modal_open' })),
    { kind: 'refused', reason: 'popup.modal_open' },
  );
  assert.deepEqual(
    entityInfoAttributeSettlement(
      { ...write, polls: ENTITY_INFO_ATTR_CONFIRM_POLLS },
      status([row('color', 'aci:2')]),
    ),
    { kind: 'unconfirmed' },
  );
  assert.deepEqual(
    entityInfoAttributeSettlement(write, { ...status([]), documentLabel: 'other.dwg' }),
    { kind: 'selection_changed' },
  );
  assert.deepEqual(
    entityInfoAttributeSettlement(write, { ...status([]), selectionKey: '1:2' }),
    { kind: 'selection_changed' },
  );

  const transparency = { ...write, key: 'transparency', target: '25' };
  assert.deepEqual(
    entityInfoAttributeSettlement(transparency, status([row('transparency', '25')])),
    { kind: 'confirmed' },
  );
  assert.deepEqual(
    entityInfoAttributeSettlement(transparency, status([row('transparency', '025')])),
    { kind: 'confirmed' },
  );
  const lineweight = { ...write, key: 'lineweight', target: '1' };
  assert.deepEqual(
    entityInfoAttributeSettlement(lineweight, status([row('lineweight', '1.00')])),
    { kind: 'confirmed' },
  );
});

test('attribute failures keep the host wording and use user-facing local copy', () => {
  const host = entityInfoAttributeFailureText(t, {
    kind: 'host',
    key: 'linetype',
    reason: 'property.unknown_linetype: this drawing has no linetype named "X"',
    target: 'X',
  });
  assert.ok(host.includes('property.unknown_linetype: this drawing has no linetype named "X"'));
  assert.equal(
    entityInfoAttributeFailureText(t, { kind: 'unconfirmed', key: 'linetype', reason: null, target: 'X' }),
    en['concept.entity_info.attr_unconfirmed'],
  );
  assert.equal(
    entityInfoAttributeFailureText(t, {
      kind: 'invalid',
      key: 'color',
      reason: 'property.invalid_value',
      target: 'red',
    }),
    en['concept.entity_info.attr_invalid'],
  );
  assert.equal(entityInfoAttributeFailureText(t, null), null);
});
export { attributeOf, en, fieldOf, row, t, zh };
