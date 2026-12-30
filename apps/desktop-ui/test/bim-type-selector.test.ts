// The BIM Properties Type Selector: loaded family/type options, stable option
// encoding, current-type matching, `SETTYPE` quoting, the component's source
// contract and the existing bilingual selector copy. The host owns matching,
// the type switch, undo and the next `cad_status.bimFamilies` push; these tests
// only pin the select model and the line the panel emits.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  typeSelectorCommand,
  typeSelectorCurrentValue,
  typeSelectorOptions,
  typeSelectorSelection,
  typeSelectorValue,
} from '../src/domains/bim/type-selector-model.ts';
import { readCatalog, readModule } from './helpers.ts';

function typeRow(id, name) {
  return {
    id,
    name,
    category: null,
    class: null,
    source: 'rvt',
    instanceCount: 0,
    parameterCount: 0,
    parameters: [],
  };
}

function family(name, typeNames) {
  return {
    name,
    category: null,
    source: 'rvt',
    types: typeNames.map((typeName, index) => typeRow(`id-${name}-${typeName}-${index}`, typeName)),
  };
}

// A small mirror of the host's two-field quoted-token grammar so the tests
// prove the emitted tail reads back to the exact family/type names.
function parseSetTypeTail(tail) {
  const chars = Array.from(tail);
  const isWhitespace = ch => /\s/.test(ch);
  const fields = [];
  let index = 0;
  while (true) {
    while (index < chars.length && isWhitespace(chars[index])) index += 1;
    if (index >= chars.length) break;
    let field = '';
    if (chars[index] === '"') {
      index += 1;
      let closed = false;
      while (index < chars.length) {
        const ch = chars[index];
        index += 1;
        if (ch === '\\') {
          const next = chars[index];
          if (next === '"' || next === '\\') {
            field += next;
            index += 1;
          } else {
            field += '\\';
          }
        } else if (ch === '"') {
          closed = true;
          break;
        } else {
          field += ch;
        }
      }
      if (!closed) return null;
      if (index < chars.length && !isWhitespace(chars[index])) return null;
    } else {
      while (index < chars.length && !isWhitespace(chars[index])) {
        field += chars[index];
        index += 1;
      }
    }
    fields.push(field);
  }
  return fields;
}

test('options preserve status order, label as Family: Type and drop duplicates', () => {
  const families = [
    family('Family B', ['Type 2', 'Type 1']),
    family('Family A', ['Type 1']),
    family('Family B', ['Type 2', 'Type 3']),
    { name: 'Family A', category: null, source: 'ifc', types: [typeRow('other', 'Type 1')] },
  ];
  assert.deepEqual(typeSelectorOptions(families), [
    { family: 'Family B', type: 'Type 2', label: 'Family B: Type 2' },
    { family: 'Family B', type: 'Type 1', label: 'Family B: Type 1' },
    { family: 'Family A', type: 'Type 1', label: 'Family A: Type 1' },
    { family: 'Family B', type: 'Type 3', label: 'Family B: Type 3' },
  ]);
  assert.deepEqual(typeSelectorOptions(null), []);
  assert.deepEqual(typeSelectorOptions(undefined), []);
  assert.deepEqual(typeSelectorOptions([]), []);
});

test('empty, malformed and control-character rows are filtered out', () => {
  const families = [
    null,
    {},
    { name: '', types: [typeRow('a', 'T')] },
    { name: '   ', types: [typeRow('b', 'T')] },
    { name: 'Bad\u0000Family', types: [typeRow('c', 'T')] },
    { name: 'NoTypes', types: 'not-an-array' },
    {
      name: 'Good',
      types: [
        null,
        {},
        typeRow('d', ''),
        typeRow('e', '  '),
        typeRow('f', 'Bad\nType'),
        typeRow('g', ' :Type'),
        typeRow('ok', 'Ok Type'),
      ],
    },
  ];
  assert.deepEqual(typeSelectorOptions(families), [
    { family: 'Good', type: ' :Type', label: 'Good:  :Type' },
    { family: 'Good', type: 'Ok Type', label: 'Good: Ok Type' },
  ]);
});

test('the option value encodes with JSON so colons and empty text stay unambiguous', () => {
  const options = typeSelectorOptions([
    family('Fam: A', ['B: C']),
    family('Fam', ['A: B: C']),
    family('Fam: A: B', ['C']),
  ]);
  const first = typeSelectorValue('Fam: A', 'B: C');
  const second = typeSelectorValue('Fam', 'A: B: C');
  const third = typeSelectorValue('Fam: A: B', 'C');
  assert.equal(first, JSON.stringify(['Fam: A', 'B: C']));
  assert.notEqual(first, second);
  assert.notEqual(first, third);
  assert.notEqual(first, 'Fam: A:B: C');
  assert.deepEqual(typeSelectorSelection(first, options), {
    family: 'Fam: A',
    type: 'B: C',
    label: 'Fam: A: B: C',
  });
  assert.deepEqual(typeSelectorSelection(second, options), {
    family: 'Fam',
    type: 'A: B: C',
    label: 'Fam: A: B: C',
  });
  assert.deepEqual(typeSelectorSelection(third, options), {
    family: 'Fam: A: B',
    type: 'C',
    label: 'Fam: A: B: C',
  });
  // Empty text is still encoded unambiguously, but it never decodes to an
  // option because loaded options filter empty names out.
  assert.equal(typeSelectorValue('', ''), JSON.stringify(['', '']));
  assert.equal(typeSelectorSelection('', options), null);
  assert.equal(typeSelectorSelection(typeSelectorValue('', ''), options), null);
  for (const bad of [
    'not json',
    '[]',
    '["Fam"]',
    '["Fam","Type",1]',
    '[1,"Type"]',
    '{"family":"Fam"}',
    'null',
  ]) {
    assert.equal(typeSelectorSelection(bad, options), null, bad);
  }
  assert.equal(typeSelectorSelection(typeSelectorValue('Other', 'Type'), options), null);
  assert.equal(typeSelectorSelection(first, null), null);
  assert.equal(typeSelectorSelection(first, undefined), null);
});

test('SETTYPE quotes family and type with FAMILYTYPEEDIT field rules', () => {
  assert.equal(
    typeSelectorCommand('Family A', 'Type A'),
    'SETTYPE "Family A" "Type A"',
  );
  assert.equal(typeSelectorCommand('FamilyA', 'TypeA'), 'SETTYPE FamilyA TypeA');
  assert.equal(
    typeSelectorCommand('Fam: A', 'Type: 1'),
    'SETTYPE "Fam: A" "Type: 1"',
  );
  assert.equal(typeSelectorCommand('Fam', 'A:B'), 'SETTYPE Fam A:B');
  assert.equal(
    typeSelectorCommand('Fam "A"', 'Ty\\pe'),
    'SETTYPE "Fam \\"A\\"" "Ty\\\\pe"',
  );

  const cases = [
    ['Family A', 'Type A'],
    ['FamilyA', 'TypeA'],
    ['Fam: A', 'Type: 1'],
    ['Fam', 'A:B'],
    ['Fam "A"', 'Ty\\pe'],
    ['Fam\\', '"Type"'],
    [' Back\\slash ', ' a"b '],
  ];
  for (const [familyName, typeName] of cases) {
    const command = typeSelectorCommand(familyName, typeName);
    assert.ok(command !== null, JSON.stringify([familyName, typeName]));
    assert.ok(command.startsWith('SETTYPE '), command);
    const tail = command.slice('SETTYPE '.length);
    assert.deepEqual(parseSetTypeTail(tail), [familyName, typeName], command);
  }

  for (const [familyName, typeName] of [
    ['', 'T'],
    ['   ', 'T'],
    ['F', ''],
    ['F', '  '],
    ['F\u0000', 'T'],
    ['F', 'T\n'],
    ['F\u007f', 'T'],
    ['F', 'T\u0080'],
    ['F', 'T\u009f'],
  ]) {
    assert.equal(typeSelectorCommand(familyName, typeName), null, JSON.stringify([familyName, typeName]));
  }
});

test('the current bim_type text maps to the first matching option or the empty placeholder', () => {
  const options = typeSelectorOptions([
    family('Walls', ['Basic Wall 200mm', 'Basic Wall 100mm']),
    family('Doors', ['900 mm', 'Basic Wall 200mm']),
  ]);
  assert.equal(
    typeSelectorCurrentValue('Basic Wall 100mm', options),
    typeSelectorValue('Walls', 'Basic Wall 100mm'),
  );
  // A duplicate type name resolves to the first option in status order.
  assert.equal(
    typeSelectorCurrentValue('Basic Wall 200mm', options),
    typeSelectorValue('Walls', 'Basic Wall 200mm'),
  );
  // The option label and the bare family:type form also match.
  assert.equal(
    typeSelectorCurrentValue('Doors: 900 mm', options),
    typeSelectorValue('Doors', '900 mm'),
  );
  assert.equal(
    typeSelectorCurrentValue('Doors:900 mm', options),
    typeSelectorValue('Doors', '900 mm'),
  );
  // No match, empty/mixed text or no options keeps the empty placeholder.
  assert.equal(typeSelectorCurrentValue('Unknown', options), '');
  assert.equal(typeSelectorCurrentValue(null, options), '');
  assert.equal(typeSelectorCurrentValue('', options), '');
  assert.equal(typeSelectorCurrentValue('  ', options), '');
  assert.equal(typeSelectorCurrentValue('Basic Wall 100mm', []), '');
  assert.equal(typeSelectorCurrentValue('Basic Wall 100mm', null), '');
});

test('the properties Type Selector is a live select dispatching SETTYPE through the shell', async () => {
  const source = await readModule('domains/bim/properties-body.tsx');
  const model = await readModule('domains/bim/type-selector-model.ts');

  // Options come from the host projection; the host admission gates the select.
  assert.match(source, /typeSelectorOptions\(bimFamiliesOf\(shell\.status\)\)/);
  assert.match(source, /const command = typeSelectorCommand\(option\.family, option\.type\)/);
  assert.match(source, /command !== null && shell\.canCommand\(command\)/);
  assert.equal(source.includes("canCommand('SETTYPE')"), false, 'bare SETTYPE is not an admitted command line');
  assert.match(source, /options\.length === 0/);
  assert.match(source, /<select/);
  assert.match(source, /id="bim-dock-type-selector"/);
  assert.match(source, /className="bim-dock__type-field"/);
  assert.match(source, /aria-label=\{t\('bim\.dock\.properties\.type_selector'\)\}/);
  assert.match(source, /aria-describedby="bim-dock-type-pending"/);
  assert.match(source, /disabled=\{disabled\}/);
  assert.match(source, /value=\{value\}/);
  assert.match(
    source,
    /<option value="" disabled>\{t\('bim\.dock\.properties\.type_selector_value'\)\}<\/option>/,
  );
  assert.match(source, /typeSelectorCurrentValue\(currentTypeLabel, options\)/);
  assert.match(source, /typeSelectorSelection\(event\.currentTarget\.value, options\)/);
  assert.match(source, /typeSelectorCommand\(selection\.family, selection\.type\)/);
  assert.match(source, /shell\.runCommand\(command\)/);

  // The select stays the only type switcher: no read-only input remains, and
  // the only text input is the editable type-parameter value with its own
  // transient draft state (no local status write).
  assert.equal(/readOnly/.test(source), false);
  assert.match(source, /<input/);
  assert.match(source, /type="text"/);
  assert.match(source, /useState<TypeParameterDraftState>/);
  assert.doesNotMatch(source, /useEffect/);
  assert.doesNotMatch(source, /shell\.status\s*=/);
  assert.doesNotMatch(source, /localStorage/);
  assert.doesNotMatch(source, /invoke\(|fetch\(|readFile|pickFile|XMLHttpRequest/);

  // The model shares the FAMILYTYPEEDIT quoting/validation helper and does no I/O.
  assert.match(model, /quoteFamilyTypeEditField/);
  assert.match(model, /isRequiredFamilyEditField/);
  assert.doesNotMatch(model, /invoke\(|fetch\(|readFile|XMLHttpRequest/);
  assert.doesNotMatch(model, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /Autodesk|Revit|RVT|AutoCAD/i);
  assert.doesNotMatch(model, /Autodesk|Revit|RVT|AutoCAD/i);
});

test('the existing Type Selector keys stay present and the pending copy names loaded types', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'bim.dock.properties.type_selector',
    'bim.dock.properties.type_selector_pending',
    'bim.dock.properties.type_selector_value',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, key);
    assert.ok(en[key].trim().length > 0, key);
  }
  assert.equal(
    zh['bim.dock.properties.type_selector_pending'],
    '选择已载入的族类型以更改所选图元；没有可用族类型时仅显示所选图元的类型。',
  );
  assert.equal(
    en['bim.dock.properties.type_selector_pending'],
    "Choose a loaded family type to change the selected element; when no family type is available, only the selected element's type is shown.",
  );
  assert.doesNotMatch(zh['bim.dock.properties.type_selector_pending'], /暂不支持/);
  assert.doesNotMatch(en['bim.dock.properties.type_selector_pending'], /not supported/i);
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    for (const key of keys) {
      assert.doesNotMatch(catalog[key], /[{}]/, `${locale} ${key} has no placeholder`);
    }
  }
});
