// Entity Info "Other Attributes" editing contract: editable row resolution
// (color / linetype / lineweight / transparency), real host options, local
// grammar checks, canonical echo matching, settlement and failure states, the
// component's single write channel, stylesheet and bilingual copy. Node tests
// have no DOM; component assertions are structural scans of the source text.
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

test('the panel queues real attribute writes, waits for the host echo and disables while busy', async () => {
  const source = await readModule('domains/concept/EntityInfoPanel.tsx');
  const hook = await readModule('domains/concept/useEntityInfoData.ts');
  const controls = await readModule('domains/concept/EntityInfoControls.tsx');
  const fields = await readModule('domains/concept/EntityInfoFields.tsx');
  const helper = await readModule('domains/concept/entity-info-attributes.ts');
  assert.ok(hook.includes('shell.applySelectedProperty(key, commit.value)'));
  assert.ok(hook.includes('entityInfoAttributeField(attribute)'));
  assert.ok(hook.includes('entityInfoAttributeCommit(field, draft)'));
  assert.ok(hook.includes('entityInfoAttributeSettlement('));
  assert.ok(controls.includes('entityInfoAttributeFailureText(t, failure)'));
  assert.ok(hook.includes('ENTITY_INFO_ATTR_CONFIRM_POLLS'));
  assert.ok(hook.includes('ENTITY_INFO_ATTR_CONFIRM_MS'));
  assert.ok(!source.includes('invoke('), 'no direct IPC bypass in the component');
  assert.ok(!hook.includes('invoke('), 'no direct IPC bypass in the hook');
  assert.ok(!controls.includes('invoke('), 'the display rows add no IPC');
  assert.ok(!fields.includes('invoke('), 'the display rows add no IPC');
  assert.ok(!source.includes('cad_set_selected_property'), 'the existing channel stays in properties.ts');
  assert.ok(!hook.includes('cad_set_selected_property'), 'the existing channel stays in properties.ts');
  assert.ok(!helper.includes('invoke('));
  assert.ok(!helper.includes('cad_set_selected_property'));
  // No optimistic host write: the picker shows the host value and the text field a draft.
  assert.ok(controls.includes('value={field.value}'));
  assert.ok(controls.includes('value={draft}'));
  assert.ok(controls.includes('const draft = drafts[attribute.key] ?? field.value;'));
  // Busy disables the attribute controls and marks the writing row.
  assert.ok(controls.includes('const busy = attrWrite !== null;'));
  assert.ok(controls.includes('disabled={busy}'));
  assert.ok(controls.includes("aria-disabled={busy ? 'true' : undefined}"));
  assert.ok(controls.includes("aria-busy={rowBusy ? 'true' : undefined}"));
  // Failure line and retry for an unconfirmed write.
  assert.ok(controls.includes('role="alert"'));
  assert.ok(controls.includes('concept.entity_info.attr_retry'));
  assert.ok(controls.includes("failure?.kind === 'unconfirmed'"));
  // Selection/document change abandons the queued write and draft.
  assert.match(
    hook,
    /setAttrWrite\(null\);\s*setAttrFailure\(null\);\s*setDrafts\(\{\}\);\s*\}\s*,\s*\[identityKey\]/,
  );
  assert.ok(hook.includes("settlement.kind === 'confirmed'"));
  assert.ok(hook.includes("settlement.kind === 'refused'"));
  assert.ok(hook.includes("settlement.kind === 'unconfirmed'"));
  // Options are only the host row's: the component does not name grammar values.
  assert.ok(controls.includes("field.control === 'select' ?"));
  assert.ok(controls.includes('field.choices.map(choice =>'));
  assert.doesNotMatch(controls, /\bByLayer\b|\bByBlock\b|\bDefault\b|\baci:|\b0\.35\b|#ff0000/);
  assert.doesNotMatch(source, /\bByLayer\b|\bByBlock\b|\bDefault\b|\baci:|\b0\.35\b|#ff0000/);
  assert.doesNotMatch(hook, /\bByLayer\b|\bByBlock\b|\bDefault\b|\baci:|\b0\.35\b|#ff0000/);
  assert.doesNotMatch(fields, /\bByLayer\b|\bByBlock\b|\bDefault\b|\baci:|\b0\.35\b|#ff0000/);
  // The existing Tag editor stays intact.
  assert.ok(fields.includes('const tagDisabled = !tag.editable || tagBusy;'));
  assert.ok(hook.includes("shell.applySelectedProperty('layer', name)"));
  assert.ok(hook.includes('entityInfoTagField(rows, layersState)'));
  assert.ok(hook.includes('entityInfoTagSettlement('));
  assert.ok(fields.includes('entityInfoTagFailureText(t, tagFailure)'));
  // No hardcoded copy or reference-brand/development wording.
  for (const [name, module] of [
    ['panel', source],
    ['hook', hook],
    ['controls', controls],
    ['fields', fields],
    ['helper', helper],
  ] as const) {
    assert.doesNotMatch(module, /[\u4e00-\u9fff]/, `${name}: no hardcoded copy`);
    assert.doesNotMatch(module, /SketchUp|Trimble|2026|2027|not implemented|\bADR\b|\bstub\b|\bpending\b/i, name);
  }
});

test('attribute edit styles stay scoped, accessible and free of internal wording', async () => {
  const css = await readModule('domains/concept/concept-entity-info.css');
  const rule = selector => {
    const start = css.indexOf(`${selector} {`);
    assert.notEqual(start, -1, `missing rule ${selector}`);
    return css.slice(start, css.indexOf('}', start));
  };
  const field = rule('.concept-entityinfo__attr-field');
  assert.ok(field.includes('display: flex;'));
  assert.ok(field.includes('flex-direction: column;'));
  assert.ok(field.includes('gap: 2px;'));
  const input = rule('.concept-entityinfo__attr-input');
  assert.ok(input.includes('flex: 1 1 auto;'));
  assert.ok(input.includes('min-width: 0;'));
  const focus = rule('.concept-entityinfo__attr-input:focus-visible');
  assert.ok(focus.includes('outline: 2px solid var(--focus);'));
  assert.ok(focus.includes('outline-offset: -1px;'));
  const message = rule('.concept-entityinfo__attr-message');
  assert.ok(message.includes('margin: -2px 0 0 74px;'));
  assert.ok(message.includes('font-size: 11px;'));
  assert.ok(message.includes('overflow-wrap: anywhere;'));
  assert.ok(rule('.concept-entityinfo__attr-message.is-error').includes('color: var(--danger);'));
  assert.ok(rule('.concept-entityinfo__attr-retry').includes('text-decoration: underline;'));
  const scope = '.concept-tray--default .concept-tray__body ';
  assert.ok(
    rule(`${scope}.concept-entityinfo__attr-input:focus-visible`).includes('outline-color: #085a95;'),
  );
  assert.ok(
    rule(`${scope}.concept-entityinfo__attr-message.is-error`).includes('color: #b42318;'),
  );
  assert.ok(rule(`${scope}.concept-entityinfo__attr-retry`).includes('color: #085a95;'));
  assert.doesNotMatch(css, /url\(|data:image|SketchUp|Trimble|2026|2027/i);
  assert.doesNotMatch(css, /[\u4e00-\u9fff]/);

  const keys = [
    'attr_read_only', 'attr_write_failed', 'attr_unconfirmed',
    'attr_busy', 'attr_invalid', 'attr_retry',
  ];
  const banned = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bstub\b|\bpending\b|宿主|\bhost\b/i;
  const placeholder = /\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  for (const suffix of keys) {
    const key = `concept.entity_info.${suffix}`;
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
    [...en['concept.entity_info.attr_write_failed'].matchAll(placeholder)].map(match => match[1]),
    ['reason'],
  );
  assert.equal(en['concept.entity_info.attr_retry'], 'Try again');
  assert.equal(zh['concept.entity_info.attr_read_only'], '当前选择不能修改此属性。');
});

test('the mirrored palette, lineweight list and editable keys match the host grammar', async () => {
  const rustPalette = await readFile(
    new URL('../../../crates/cad-app/src/property_value/aci.rs', import.meta.url),
    'utf8',
  );
  const table = /pub\(crate\) const ACI_COLORS: \[\(u8, u8, u8\); 256\] = \[([\s\S]*?)\];/.exec(rustPalette);
  assert.ok(table, 'host palette table found');
  const tuples = [...table[1].replace(/\/\/.*$/gm, '').matchAll(/\((\d+),\s*(\d+),\s*(\d+)\)/g)];
  assert.equal(tuples.length, 256);
  assert.deepEqual(
    ENTITY_INFO_ACI_COLORS,
    tuples.map(match => `#${[match[1], match[2], match[3]]
      .map(part => Number(part).toString(16).padStart(2, '0')).join('')}`),
  );

  const rustProperties = await readFile(
    new URL('../../../crates/cad-app/src/property_value/mod.rs', import.meta.url),
    'utf8',
  );
  const weights = /pub const LINEWEIGHTS_MM: \[f32; 24\] = \[([\s\S]*?)\];/.exec(rustProperties);
  assert.ok(weights, 'host lineweight list found');
  assert.deepEqual(
    ENTITY_INFO_LINEWEIGHTS_MM,
    [...weights[1].matchAll(/\d+(?:\.\d+)?/g)].map(match => Number(match[0])),
  );
  assert.ok(
    /SUPPORTED_KEYS: \[&str; 5\] = \["layer", "color", "linetype", "lineweight", "transparency"\];/.test(
      rustProperties,
    ),
  );
  assert.deepEqual(
    [...ENTITY_INFO_EDITABLE_ATTRIBUTE_KEYS],
    ['color', 'linetype', 'lineweight', 'transparency'],
  );
  assert.ok(rustProperties.includes('pub const LINETYPE_SYMBOLS: [&str; 2] = ["ByLayer", "ByBlock"];'));
  assert.ok(rustProperties.includes('pub const LINEWEIGHT_SYMBOLS: [&str; 3] = ["ByLayer", "ByBlock", "Default"];'));
  assert.ok(rustProperties.includes('pub const TRANSPARENCY_SYMBOLS: [&str; 2] = ["ByLayer", "ByBlock"];'));

  const extract = await readFile(
    new URL('../../../crates/cad-app/src/selection/extract.rs', import.meta.url),
    'utf8',
  );
  assert.ok(extract.includes('row.options = enum_options(database, key);'));
  assert.ok(extract.includes('let editable = property_row_editable(database, reference, entity, key)'));
  assert.ok(extract.includes('&& crate::property_value::accepts(database, key, &value);'));
  assert.ok(extract.includes('"layer" => database.layers().map(|layer| layer.name.clone()).collect()'));
  assert.ok(extract.includes('"linetype" => database'));
  assert.ok(extract.includes('"lineweight" => crate::property_value::lineweight_options()'));
  assert.ok(extract.includes('_ => return Vec::new(),'));
  assert.equal(PROPERTY_WRITE_COMMAND, 'cad_set_selected_property');
});
