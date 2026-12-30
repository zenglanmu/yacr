// The BIM Properties palette's Type Properties section: status-driven type
// matching, parameter filtering/order, empty/mixed/unmatched fallbacks, the
// component's source contract and the scoped stylesheet rules. The host owns
// the `cad_status.bimFamilies` projection; this suite pins only the pure model
// and the markup/CSS the panel derives from it.
import test from 'node:test';
import assert from 'node:assert/strict';
import { isFamilyTypeEditArgument } from '../src/commands/argument-extras-grammar.ts';
import { familyTypeEditCommand } from '../src/domains/bim/family-edit-model.ts';
import {
  EMPTY_TYPE_PARAMETER_DRAFTS,
  TYPE_PARAMETER_INVALID_KEY,
  clearTypeParameterDraft,
  setTypeParameterDraft,
  typeParameterDraft,
  typeParameterEdit,
  typeParameterEditCommand,
  typeParametersOf,
  typePropertyInfo,
  typePropertyKey,
} from '../src/domains/bim/properties-type-model.ts';
import { readCatalog, readModule } from './helpers.ts';

function parameter(group, name, value) {
  return { group, name, value };
}

function typeRow(id, name, parameters = []) {
  return {
    id,
    name,
    category: null,
    class: null,
    source: 'rvt',
    instanceCount: 0,
    parameterCount: parameters.length,
    parameters,
  };
}

function family(name, types) {
  return { name, category: null, source: 'rvt', types };
}

const SINGLE = Object.freeze({ empty: false, mixed: false });

function sampleFamilies() {
  return [
    family('Walls', [
      typeRow('type-wall-200', 'Basic Wall 200mm', [
        parameter('Dimensions', 'Width', '200 mm'),
        parameter('Revit Type Parameter Metadata', 'Width.units', 'mm'),
        parameter('Family', 'Name', 'Walls'),
        parameter('Identity', 'Type', 'Basic Wall 200mm'),
      ]),
      typeRow('type-wall-100', 'Basic Wall 100mm', [
        parameter('Dimensions', 'Width', '100 mm'),
      ]),
    ]),
    family('Doors', [
      typeRow('type-door-200', 'Basic Wall 200mm', [
        parameter('Dimensions', 'Width', '900 mm'),
      ]),
      typeRow('type-door-900', '900 mm', [
        parameter('Dimensions', 'Width', '900'),
      ]),
    ]),
  ];
}

test('typePropertyInfo resolves the selected type and its filtered parameters in stored order', () => {
  assert.deepEqual(typePropertyInfo(sampleFamilies(), 'Basic Wall 200mm', SINGLE), {
    family: 'Walls',
    type: 'Basic Wall 200mm',
    parameters: [
      { group: 'Dimensions', name: 'Width', value: '200 mm' },
      { group: 'Identity', name: 'Type', value: 'Basic Wall 200mm' },
    ],
  });
});

test('duplicate type names resolve to the first reported family; colon labels disambiguate', () => {
  const families = sampleFamilies();
  assert.equal(typePropertyInfo(families, 'Basic Wall 200mm', SINGLE)?.family, 'Walls');
  assert.deepEqual(typePropertyInfo(families, 'Doors: Basic Wall 200mm', SINGLE), {
    family: 'Doors',
    type: 'Basic Wall 200mm',
    parameters: [{ group: 'Dimensions', name: 'Width', value: '900 mm' }],
  });
  assert.equal(typePropertyInfo(families, 'Doors:Basic Wall 200mm', SINGLE)?.family, 'Doors');
  assert.equal(typePropertyInfo(families, '900 mm', SINGLE)?.family, 'Doors');

  const colonNames = [
    family('Fam: A', [typeRow('t-a', 'B: C', [parameter('P', 'K', '1')])]),
  ];
  const colon = typePropertyInfo(colonNames, 'Fam: A: B: C', SINGLE);
  assert.equal(colon?.family, 'Fam: A');
  assert.equal(colon?.type, 'B: C');
});

test('metadata, family identity, blank/control and duplicate parameters are dropped, order kept', () => {
  const type = typeRow('type-filtered', 'Filtered', [
    parameter('Dimensions', 'Width', '900'),
    parameter('Dimensions', 'Width', '1000'),
    parameter('Revit Type Parameter Metadata', 'Width', 'meta'),
    parameter('Revit Type Parameter Metadata', 'Width.units', 'mm'),
    parameter('Family', 'Name', 'Fam'),
    parameter('Identity', 'Type', 'Filtered'),
    parameter('Identity', 'Empty', ''),
    parameter('', '   ', 'blank name'),
    parameter('Identity', 'Bad\u0000Name', 'bad'),
    null,
    { group: 'Dimensions', name: 'MissingValue' },
    { group: 'Dimensions', name: 'BadValue', value: 3 },
  ]);
  const info = typePropertyInfo([family('Fam', [type])], 'Filtered', SINGLE);
  assert.deepEqual(info?.parameters, [
    { group: 'Dimensions', name: 'Width', value: '900' },
    { group: 'Identity', name: 'Type', value: 'Filtered' },
    { group: 'Identity', name: 'Empty', value: '' },
  ]);
  assert.deepEqual(typeParametersOf(null), []);
  assert.deepEqual(typeParametersOf(undefined), []);
  assert.deepEqual(typeParametersOf([]), []);
});

test('empty, mixed, missing and unmatched selections return null', () => {
  const families = sampleFamilies();
  assert.equal(typePropertyInfo(families, 'Basic Wall 200mm', { empty: true, mixed: false }), null);
  assert.equal(typePropertyInfo(families, 'Basic Wall 200mm', { empty: false, mixed: true }), null);
  assert.equal(typePropertyInfo(families, 'Basic Wall 200mm', { empty: true, mixed: true }), null);
  assert.equal(typePropertyInfo(families, 'Basic Wall 200mm', null), null);
  assert.equal(typePropertyInfo(families, 'Basic Wall 200mm', undefined), null);
  assert.equal(typePropertyInfo(families, null, SINGLE), null);
  assert.equal(typePropertyInfo(families, undefined, SINGLE), null);
  assert.equal(typePropertyInfo(families, '', SINGLE), null);
  assert.equal(typePropertyInfo(families, '   ', SINGLE), null);
  assert.equal(typePropertyInfo(families, 'Unknown Type', SINGLE), null);
  assert.equal(typePropertyInfo([], 'Basic Wall 200mm', SINGLE), null);
  assert.equal(typePropertyInfo(null, 'Basic Wall 200mm', SINGLE), null);
  assert.equal(typePropertyInfo(undefined, 'Basic Wall 200mm', SINGLE), null);
});

test('a matched type with no visible parameters returns an empty parameter list', () => {
  const families = [
    family('Fam', [
      typeRow('empty', 'Empty Type', []),
      typeRow('meta-only', 'Meta Only', [
        parameter('Revit Type Parameter Metadata', 'Width.units', 'mm'),
        parameter('Family', 'Name', 'Fam'),
      ]),
    ]),
  ];
  assert.deepEqual(typePropertyInfo(families, 'Empty Type', SINGLE), {
    family: 'Fam',
    type: 'Empty Type',
    parameters: [],
  });
  assert.deepEqual(typePropertyInfo(families, 'Meta Only', SINGLE), {
    family: 'Fam',
    type: 'Meta Only',
    parameters: [],
  });
});

test('type parameter edits use FAMILYTYPEEDIT quoting, allow empty values and gate on change', () => {
  const info = typePropertyInfo(sampleFamilies(), 'Basic Wall 200mm', SINGLE);
  const width = info.parameters[0];
  const typeParameter = info.parameters[1];

  assert.equal(typeParameterEditCommand(info, width, '200 mm'), null);
  assert.equal(
    typeParameterEditCommand(info, width, '250 mm'),
    familyTypeEditCommand({
      family: 'Walls',
      typeName: 'Basic Wall 200mm',
      parameter: 'Width',
      value: '250 mm',
    }),
  );
  assert.equal(
    typeParameterEditCommand(info, width, '250 mm'),
    'FAMILYTYPEEDIT Walls "Basic Wall 200mm" Width "250 mm"',
  );
  // A value with quotes/backslashes is escaped by the shared helper and its
  // tail is accepted by the same four-field grammar.
  for (const value of ['say "hi"', 'C:\\temp', 'a "b" \\ c', '   ', '']) {
    const command = typeParameterEditCommand(info, width, value);
    assert.ok(command !== null, `valid value ${JSON.stringify(value)}`);
    assert.ok(
      isFamilyTypeEditArgument(command.slice('FAMILYTYPEEDIT '.length)),
      `grammar accepts ${JSON.stringify(value)}`,
    );
    assert.equal(
      command,
      familyTypeEditCommand({
        family: info.family,
        typeName: info.type,
        parameter: width.name,
        value,
      }),
    );
  }
  assert.equal(
    typeParameterEditCommand(info, width, ''),
    'FAMILYTYPEEDIT Walls "Basic Wall 200mm" Width ""',
  );
  // Control characters are refused; unchanged values never form a command.
  assert.equal(typeParameterEditCommand(info, width, 'bad\u0007value'), null);
  assert.equal(typeParameterEditCommand(info, width, 'bad\nvalue'), null);
  assert.equal(typeParameterEditCommand(info, typeParameter, 'Basic Wall 200mm'), null);
  assert.equal(typeParameterEditCommand(info, typeParameter, 'Other'), 'FAMILYTYPEEDIT Walls "Basic Wall 200mm" Type Other');

  // Names with spaces/quotes/backslashes flow through the same quoting.
  const tricky = {
    family: 'Fam "A"',
    type: 'Type\\1',
    parameters: [{ group: 'P', name: 'Nominal Width', value: '10' }],
  };
  assert.equal(
    typeParameterEditCommand(tricky, tricky.parameters[0], '12 "mm" \\ ok'),
    familyTypeEditCommand({
      family: 'Fam "A"',
      typeName: 'Type\\1',
      parameter: 'Nominal Width',
      value: '12 "mm" \\ ok',
    }),
  );
});

test('typeParameterEdit resolves draft-over-status and marks only invalid changes', () => {
  const info = typePropertyInfo(sampleFamilies(), 'Basic Wall 200mm', SINGLE);
  const width = info.parameters[0];

  assert.deepEqual(typeParameterEdit(info, width, undefined), {
    value: '200 mm',
    command: null,
    invalid: false,
  });
  assert.deepEqual(typeParameterEdit(info, width, '250 mm'), {
    value: '250 mm',
    command: 'FAMILYTYPEEDIT Walls "Basic Wall 200mm" Width "250 mm"',
    invalid: false,
  });
  assert.deepEqual(typeParameterEdit(info, width, ''), {
    value: '',
    command: 'FAMILYTYPEEDIT Walls "Basic Wall 200mm" Width ""',
    invalid: false,
  });
  assert.deepEqual(typeParameterEdit(info, width, 'bad\u0000'), {
    value: 'bad\u0000',
    command: null,
    invalid: true,
  });
});

test('parameter drafts are scoped to the selected type and clear back to the next status value', () => {
  const info = typePropertyInfo(sampleFamilies(), 'Basic Wall 200mm', SINGLE);
  const width = info.parameters[0];
  const key = typePropertyKey(info);
  assert.equal(key, JSON.stringify(['Walls', 'Basic Wall 200mm']));
  assert.notEqual(key, typePropertyKey({ family: 'Walls: Other', type: 'Type', parameters: [] }));

  let state = EMPTY_TYPE_PARAMETER_DRAFTS;
  assert.equal(typeParameterDraft(state, key, 'Width'), undefined);
  assert.equal(typeParameterEdit(info, width, typeParameterDraft(state, key, 'Width')).value, '200 mm');

  state = setTypeParameterDraft(state, key, 'Width', '250 mm');
  assert.equal(typeParameterDraft(state, key, 'Width'), '250 mm');
  assert.equal(typeParameterDraft(state, key, 'Other'), undefined);
  assert.equal(
    typeParameterEdit(info, width, typeParameterDraft(state, key, 'Width')).command,
    'FAMILYTYPEEDIT Walls "Basic Wall 200mm" Width "250 mm"',
  );
  // Another selected type never sees this draft, and typing there resets the
  // draft map to the new type scope.
  const otherKey = typePropertyKey({ family: 'Doors', type: '900 mm', parameters: [] });
  assert.equal(typeParameterDraft(state, otherKey, 'Width'), undefined);
  const otherState = setTypeParameterDraft(state, otherKey, 'Width', '1');
  assert.equal(typeParameterDraft(otherState, otherKey, 'Width'), '1');
  assert.equal(typeParameterDraft(otherState, key, 'Width'), undefined);
  // The previous state object is not mutated.
  assert.equal(state.values.Width, '250 mm');

  // Clearing one draft lets the next status value show; other drafts stay.
  state = setTypeParameterDraft(state, key, 'Type', 'Basic Wall 300mm');
  const cleared = clearTypeParameterDraft(state, key, 'Width');
  assert.equal(typeParameterDraft(cleared, key, 'Width'), undefined);
  assert.equal(typeParameterDraft(cleared, key, 'Type'), 'Basic Wall 300mm');
  assert.equal(
    typeParameterEdit(info, width, typeParameterDraft(cleared, key, 'Width')).value,
    '200 mm',
  );
  assert.equal(clearTypeParameterDraft(cleared, key, 'Width'), cleared);
  assert.equal(clearTypeParameterDraft(state, otherKey, 'Width'), state);

  // A later host status push changes the untouched value; the field follows it
  // because no draft remains.
  const refreshed = typePropertyInfo([
    family('Walls', [
      typeRow('type-wall-200', 'Basic Wall 200mm', [
        parameter('Dimensions', 'Width', '300 mm'),
      ]),
    ]),
  ], 'Basic Wall 200mm', SINGLE);
  assert.equal(
    typeParameterEdit(refreshed, refreshed.parameters[0], undefined).value,
    '300 mm',
  );
  // A still-present draft keeps overriding the refreshed status until dispatch
  // clears it, and its command is gated against the refreshed current value.
  const stale = setTypeParameterDraft(state, key, 'Width', '250 mm');
  const staleDraft = typeParameterDraft(stale, key, 'Width');
  assert.equal(typeParameterEdit(refreshed, refreshed.parameters[0], staleDraft).value, '250 mm');
  assert.equal(
    typeParameterEdit(refreshed, refreshed.parameters[0], staleDraft).command,
    'FAMILYTYPEEDIT Walls "Basic Wall 200mm" Width "250 mm"',
  );
});

test('draft keys use own properties and TYPE_PARAMETER_INVALID_KEY is the documented new key', () => {
  const key = typePropertyKey({ family: 'F', type: 'T', parameters: [] });
  const state = setTypeParameterDraft(EMPTY_TYPE_PARAMETER_DRAFTS, key, '__proto__', 'x');
  assert.equal(typeParameterDraft(state, key, '__proto__'), 'x');
  assert.equal(typeParameterDraft(state, key, 'constructor'), undefined);
  assert.equal(TYPE_PARAMETER_INVALID_KEY, 'bim.dock.properties.type_value_invalid');
});

test('the Type Properties section renders editable parameter rows and keeps the pending fallback', async () => {
  const source = await readModule('domains/bim/properties-body.tsx');
  assert.match(source, /const typeInfo = typePropertyInfo\(/);
  assert.match(source, /bimFamiliesOf\(shell\.status\)/);
  assert.match(source, /mixed: typeRow\?\.mixed === true/);
  assert.match(source, /typeInfo === null/);
  assert.match(source, /typeInfo\.parameters\.length === 0/);
  assert.match(source, /typeInfo\.parameters\.map\(parameter =>/);
  assert.match(source, /<ul className="bim-dock__type-params">/);
  assert.match(source, /className="bim-dock__type-param"/);
  assert.match(source, /className="bim-dock__type-param-label"/);
  assert.match(source, /className="bim-dock__type-param-edit"/);
  assert.match(source, /className="bim-dock__type-param-value"/);
  assert.match(source, /title=\{parameter\.name\}/);
  assert.match(source, /title=\{edit\.value\}/);
  assert.match(source, /title=\{`\$\{typeInfo\.family\}: \$\{typeInfo\.type\}`\}/);
  assert.match(source, /\$\{typeInfo\.family\}: \$\{typeInfo\.type\}/);
  // The fallback still uses the existing pending key.
  assert.ok(source.includes("t('bim.dock.properties.type_pending')"));
  assert.equal(source.includes('type_no_parameters'), false);
  assert.ok(source.includes("t('bim.dock.properties.type')"));
  assert.ok(source.includes('onClick={() => shell.runAction(SHELL_ACTIONS.properties)}'));
  // Each real parameter row has a controlled text input and an update button.
  assert.match(source, /const draft = typeParameterDraft\(draftState, typeKey, parameter\.name\)/);
  assert.match(source, /const edit = typeParameterEdit\(typeInfo, parameter, draft\)/);
  assert.match(source, /<input/);
  assert.ok(source.includes('type="text"'));
  assert.ok(source.includes('value={edit.value}'));
  assert.ok(source.includes("placeholder={t('bim.family.edit.value')}"));
  assert.ok(source.includes('aria-label={parameter.name}'));
  assert.ok(source.includes('aria-invalid={edit.invalid}'));
  assert.match(source, /const value = event\.currentTarget\.value;/);
  assert.match(
    source,
    /setDraftState\(current => typeParameterDraftInput\(\s*current,\s*typeKey,\s*parameter,\s*value,/,
  );
  assert.match(source, /className="bim-dock__type-param-apply"/);
  assert.match(source, /const canApply = edit\.command !== null\s*&& shell\.canCommand\(edit\.command\);/);
  assert.ok(source.includes('disabled={!canApply}'));
  assert.ok(source.includes('if (edit.command === null || !shell.canCommand(edit.command)) return;'));
  assert.ok(source.includes('shell.runCommand(edit.command)'));
  assert.match(
    source,
    /setDraftState\(current => clearTypeParameterDraft\(\s*current,\s*typeKey,\s*parameter\.name,/,
  );
  assert.ok(source.includes("t('bim.family.edit.apply')"));
  assert.ok(source.includes("t('bim.family.edit.value')"));
  assert.ok(source.includes('t(TYPE_PARAMETER_INVALID_KEY)'));
  assert.ok(source.includes('className="bim-dock__type-param-error"'));
  assert.ok(source.includes('role="alert"'));
  // The fallback sentence names the live Type Selector instead of denying
  // type switching.
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    const copy = catalog['bim.dock.properties.type_pending'];
    assert.ok(copy.trim().length > 0, `${locale} keeps the fallback copy`);
    assert.doesNotMatch(copy, /暂不支持|not supported/i, `${locale} denies no capability`);
    assert.match(copy, locale === 'zh-CN' ? /类型选择器/ : /Type Selector/i);
  }
});

test('the Type Properties model and markup do no I/O, write no host state and use no product names', async () => {
  const source = await readModule('domains/bim/properties-body.tsx');
  const model = await readModule('domains/bim/properties-type-model.ts');
  for (const text of [source, model]) {
    assert.doesNotMatch(text, /[\u4e00-\u9fff]/);
    assert.doesNotMatch(text, /Autodesk|Revit|RVT|AutoCAD/i);
    assert.doesNotMatch(text, /localStorage|sessionStorage/);
    assert.doesNotMatch(text, /invoke\(|fetch\(|readFile|writeFile|XMLHttpRequest/);
  }
  // The only local state is the transient parameter draft; there is no effect
  // mirroring host state and no optimistic update of `shell.status`.
  assert.match(source, /const \[draftState, setDraftState\] = useState<TypeParameterDraftState>/);
  assert.doesNotMatch(source, /useEffect|useReducer/);
  assert.doesNotMatch(source, /shell\.status\s*=/);
  assert.doesNotMatch(source, /setDraftState\([^)]*shell/);
  assert.doesNotMatch(source, /document\.|window\./);
  assert.doesNotMatch(model, /document\.|window\.|from ['"]react['"]/);
  assert.doesNotMatch(model, /useState|useEffect/);
  assert.match(model, /FAMILY_EDIT_SKIPPED_GROUPS/);
  assert.match(model, /familyTypeEditCommand/);
  assert.match(model, /EMPTY_TYPE_PARAMETER_DRAFTS/);
});

test('the Type Properties keys reuse existing entries and only the documented error key is new', async () => {
  const source = await readModule('domains/bim/properties-body.tsx');
  const keys = [...new Set(
    [...source.matchAll(/t\('(bim\.dock\.properties\.[a-z_]+)'/g)].map(match => match[1]),
  )].sort();
  assert.ok(keys.includes('bim.dock.properties.type_pending'));
  assert.ok(keys.includes('bim.dock.properties.type'));
  assert.equal(keys.some(key => key.includes('no_parameters')), false);
  assert.equal(keys.includes('bim.dock.properties.type_value_invalid'), false,
    'the new error key is referenced through TYPE_PARAMETER_INVALID_KEY');
  assert.equal(TYPE_PARAMETER_INVALID_KEY, 'bim.dock.properties.type_value_invalid');
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.equal(typeof catalog[key], 'string', `${locale} keeps ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is not empty`);
    }
    // Family edit value/apply copy is reused from the existing catalog.
    assert.equal(typeof catalog['bim.family.edit.value'], 'string', `${locale} value`);
    assert.equal(typeof catalog['bim.family.edit.apply'], 'string', `${locale} apply`);
    assert.ok(catalog['bim.family.edit.value'].trim().length > 0);
    assert.ok(catalog['bim.family.edit.apply'].trim().length > 0);
    // The new invalid-value key is owned by the i18n registry; the component
    // test only requires it to be non-empty when present.
    const invalidCopy = catalog[TYPE_PARAMETER_INVALID_KEY];
    if (invalidCopy !== undefined) {
      assert.ok(invalidCopy.trim().length > 0, `${locale} invalid value copy`);
    }
  }
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['bim.family.edit.value'], '值');
  assert.equal(en['bim.family.edit.value'], 'Value');
  assert.equal(zh['bim.family.edit.apply'], '更新参数');
  assert.equal(en['bim.family.edit.apply'], 'Update Parameter');
});

function escapeRegExp(text) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

function declarations(css, selector) {
  const pattern = new RegExp(`(?:^|\\n)\\s*${escapeRegExp(selector)}\\s*\\{([^}]*)\\}`, 'g');
  const out = {};
  let match;
  while ((match = pattern.exec(css)) !== null) {
    const body = match[1].replace(/\/\*[\s\S]*?\*\//g, '');
    for (const part of body.split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).replace(/\s+/g, ' ').trim();
    }
  }
  return out;
}

function selectors(css) {
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  for (const chunk of stripped.split('}')) {
    const brace = chunk.indexOf('{');
    if (brace < 0) continue;
    const head = chunk.slice(0, brace).trim();
    if (head === '' || head.startsWith('@')) continue;
    for (const part of head.split(',')) out.push(part.trim());
  }
  return out;
}

test('type parameter rows keep compact 22px label/edit columns inside the type-param scope', async () => {
  const css = await readModule('domains/bim/dock.css');
  const start = css.indexOf('/* Type parameter rows');
  const end = css.indexOf('\n.bim-dock__action', start);
  assert.ok(start >= 0 && end > start, 'the type parameter rules are delimited in dock.css');
  const block = css.slice(start, end);
  assert.equal(/(?:Autodesk|Revit|RVT|AutoCAD)/i.test(block), false);

  const params = declarations(block, '.bim-dock__type-params');
  assert.equal(params.display, 'flex');
  assert.equal(params['flex-direction'], 'column');
  assert.equal(params.background, '#ffffff');
  assert.equal(params['list-style'], 'none');

  const row = declarations(block, '.bim-dock__type-param');
  assert.equal(row.display, 'grid');
  assert.equal(row['grid-template-columns'], 'minmax(84px, 52%) minmax(0, 1fr)');
  assert.equal(row['min-height'], '22px');
  assert.equal(row['align-items'], 'stretch');
  assert.equal(row['border-bottom'], '1px solid #ececec');

  const label = declarations(block, '.bim-dock__type-param-label');
  assert.equal(label.display, 'flex');
  assert.equal(label['align-items'], 'center');
  assert.equal(label['border-right'], '1px solid #ececec');
  assert.equal(label['line-height'], '21px');
  assert.equal(label['text-overflow'], 'ellipsis');
  assert.equal(label['white-space'], 'nowrap');

  const edit = declarations(block, '.bim-dock__type-param-edit');
  assert.equal(edit.display, 'flex');
  assert.equal(edit['flex-direction'], 'column');
  assert.equal(edit['align-items'], 'stretch');
  assert.equal(edit.gap, '2px');
  assert.equal(edit['min-width'], '0');

  const value = declarations(block, '.bim-dock__type-param-value');
  assert.equal(value.width, '100%');
  assert.equal(value['min-width'], '0');
  assert.equal(value.height, '21px');
  assert.equal(value.padding, '0 5px');
  assert.equal(value.border, '1px solid var(--bim-dock-field-edge)');
  assert.equal(value['border-radius'], '2px');
  assert.equal(value.background, '#ffffff');
  assert.equal(value.color, 'var(--bim-dock-ink)');
  assert.equal(value['font-size'], '11px');
  assert.equal(value['line-height'], '21px');

  const apply = declarations(block, '.bim-dock__type-param-apply');
  assert.equal(apply['align-self'], 'flex-end');
  assert.equal(apply['min-height'], '21px');
  assert.equal(apply.padding, '0 7px');
  assert.equal(apply.border, '1px solid var(--bim-dock-field-edge)');
  assert.equal(apply['border-radius'], '2px');
  assert.equal(apply.background, '#ffffff');
  assert.equal(apply.color, 'var(--bim-dock-ink)');
  assert.equal(apply['font-size'], '10.5px');
  assert.equal(apply.cursor, 'pointer');

  const applyDisabled = declarations(block, '.bim-dock__type-param-apply:disabled');
  assert.equal(applyDisabled.opacity, '0.5');
  assert.equal(applyDisabled.background, '#ffffff');
  assert.equal(applyDisabled.cursor, 'default');

  const invalid = declarations(block, '.bim-dock__type-param-value[aria-invalid="true"]');
  assert.equal(invalid['border-color'], 'var(--danger)');

  const error = declarations(block, '.bim-dock__type-param-error');
  assert.equal(error.margin, '0');
  assert.equal(error.color, 'var(--danger)');
  assert.equal(error['font-size'], '10.5px');

  const list = selectors(block);
  assert.ok(list.length >= 12, 'the type parameter rules are parsed');
  for (const selector of list) {
    assert.match(
      selector,
      /^\.bim-dock__type-(?:params?|param(?:-[a-z]+)?)(?:\[[\w-]+="[\w-]+"\])?(?::[\w-]+)*$/,
    );
  }
});
