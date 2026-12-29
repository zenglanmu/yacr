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
import { readCatalog, readModule, readSplitSource } from './helpers.ts';
import { attributeOf, en, fieldOf, row, t, zh } from "./editable-attribute.ts";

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
  const rustPalette = await readSplitSource(new URL('../../../crates/cad-app/src/property_value/aci.rs', import.meta.url));
  const table = /pub\(crate\) const ACI_COLORS: \[\(u8, u8, u8\); 256\] = \[([\s\S]*?)\];/.exec(rustPalette);
  assert.ok(table, 'host palette table found');
  const tuples = [...table[1].replace(/\/\/.*$/gm, '').matchAll(/\((\d+),\s*(\d+),\s*(\d+)\)/g)];
  assert.equal(tuples.length, 256);
  assert.deepEqual(
    ENTITY_INFO_ACI_COLORS,
    tuples.map(match => `#${[match[1], match[2], match[3]]
      .map(part => Number(part).toString(16).padStart(2, '0')).join('')}`),
  );

  const rustProperties = await readSplitSource(new URL('../../../crates/cad-app/src/property_value/mod.rs', import.meta.url));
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

  const extract = await readSplitSource(new URL('../../../crates/cad-app/src/selection/extract.rs', import.meta.url));
  assert.ok(extract.includes('row.options = enum_options(database, key);'));
  assert.ok(extract.includes('let editable = property_row_editable(database, reference, entity, key)'));
  assert.ok(extract.includes('&& crate::property_value::accepts(database, key, &value);'));
  assert.ok(extract.includes('"layer" => database.layers().map(|layer| layer.name.clone()).collect()'));
  assert.ok(extract.includes('"linetype" => database'));
  assert.ok(extract.includes('"lineweight" => crate::property_value::lineweight_options()'));
  assert.ok(extract.includes('_ => return Vec::new(),'));
  assert.equal(PROPERTY_WRITE_COMMAND, 'cad_set_selected_property');
});
