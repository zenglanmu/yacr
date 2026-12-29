// Pure view + write contracts for the floating properties palette.
//
// The palette itself is a thin state machine over these two modules, so the
// checks that matter live here: which section a row lands in, which editor it
// may offer, what a commit would send, and how a refusal is worded. Nothing in
// this suite needs a DOM, a window or the host.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createTranslator } from '../src/i18n.ts';
import {
  GENERAL_ROW_ORDER,
  PROPERTY_GROUP_ORDER,
  PROPERTY_NUMBER_RANGES,
  groupPropertyRows,
  propertiesView,
  propertyEditor,
  propertyRowView,
  propertySectionGroup,
} from '../src/properties/properties-view.ts';
import {
  PROPERTY_ERRORS,
  PROPERTY_WRITE_COMMAND,
  isPropertiesCommand,
  propertyCommit,
  propertyEditMessage,
  propertyErrorCode,
  setSelectedProperty,
  validatePropertyValue,
} from '../src/properties/properties.ts';
import { readCatalog } from './helpers.ts';
import { en, row, selection, t, tEn, zh } from "./absent-explicitly.ts";

test('parameter refusals use their own properties.edit.param_* namespace', () => {
  for (const [code, key] of [
    ['param.mixed', 'properties.edit.param_mixed'],
    ['param.unknown_name', 'properties.edit.param_unknown_name'],
    ['param.referenced', 'properties.edit.param_referenced'],
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(propertyEditMessage(code, t).text, zh[key]);
    assert.equal(propertyEditMessage(code, tEn).text, en[key]);
    assert.equal(propertyErrorCode(`write refused: ${code}`), code);
  }
});

test('an unknown or host-only code falls back to the generic refusal with the code kept aside', () => {
  for (const code of ['property.some_future', 'popup.no_text_selection', 'not-a-code', '']) {
    const message = propertyEditMessage(code, t);
    assert.equal(message.code, code);
    assert.equal(message.text, zh['properties.edit.failed']);
  }
  assert.equal(propertyEditMessage(null, t).text, zh['properties.edit.failed']);
});

test('the two catalogs carry the same properties.edit.* and properties.value.* keys', () => {
  const keys = catalog => Object.keys(catalog)
    .filter(key => key.startsWith('properties.edit.') || key.startsWith('properties.value.'))
    .sort();
  assert.deepEqual(keys(zh), keys(en));
  assert.ok(keys(zh).length >= 18);
  for (const key of keys(zh)) {
    assert.ok(zh[key].trim().length > 0, `empty zh-CN copy at ${key}`);
    assert.ok(en[key].trim().length > 0, `empty en copy at ${key}`);
  }
});

// --- IPC ---------------------------------------------------------------

test('setSelectedProperty queues exactly the two-string payload on the one IPC', async () => {
  const calls = [];
  const invoke = async (command, payload) => {
    calls.push([command, payload]);
    return { accepted: true };
  };
  assert.deepEqual(await setSelectedProperty(invoke, 'layer', 'WALLS'), { kind: 'accepted' });
  assert.deepEqual(calls, [[PROPERTY_WRITE_COMMAND, { key: 'layer', value: 'WALLS' }]]);
  assert.equal(PROPERTY_WRITE_COMMAND, 'cad_set_selected_property');
});

test('a non-accepted answer or a thrown IPC is an explicit refusal', async () => {
  assert.deepEqual(
    await setSelectedProperty(async () => ({ accepted: false }), 'layer', '0'),
    { kind: 'refused', code: PROPERTY_ERRORS.invalidValue },
  );
  assert.deepEqual(
    await setSelectedProperty(async () => null, 'layer', '0'),
    { kind: 'refused', code: PROPERTY_ERRORS.invalidValue },
  );
  assert.deepEqual(
    await setSelectedProperty(async () => { throw Error('property.unknown_layer'); }, 'layer', 'x'),
    { kind: 'refused', code: PROPERTY_ERRORS.unknownLayer },
  );
  assert.deepEqual(
    await setSelectedProperty(async () => { throw Error('popup.modal_open'); }, 'layer', '0'),
    { kind: 'refused', code: 'popup.modal_open' },
  );
});

test('isPropertiesCommand recognizes the typed selector in any case and refuses lookalikes', () => {
  for (const text of ['PROPERTIES', 'properties', ' Properties ', 'propERTies']) {
    assert.equal(isPropertiesCommand(text), true, text);
  }
  for (const text of ['PROPERTY', 'PROPERTIES 1', 'PROPS', '', null, undefined, 0]) {
    assert.equal(isPropertiesCommand(text), false, String(text));
  }
});
