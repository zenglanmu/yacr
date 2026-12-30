// The BIM family type parameter edit: pure command construction / quoting,
// field validation, status-driven prefill helpers, the panel's source contract
// and the seven bilingual catalog keys. The host owns matching, the definition
// write and the next `cad_status.bimFamilies` push; these tests pin only the
// line the panel emits and the facts a UI edit could break.
import test from 'node:test';
import assert from 'node:assert/strict';
import { isFamilyTypeEditArgument } from '../src/commands/argument-extras-grammar.ts';
import {
  FAMILY_EDIT_INVALID_KEY,
  editableFamilyParameterNames,
  familyParameterCurrentValue,
  familyTypeEditCommand,
  familyTypeEditError,
  familyTypeEditSelection,
  findFamilyTypeView,
  quoteFamilyTypeEditField,
} from '../src/domains/bim/family-edit-model.ts';
import { readCatalog, readModule } from './helpers.ts';

// A small mirror of the host's `parse_family_type_edit_argument` so the tests
// prove the emitted tail reads back to the exact typed fields.
function parseEditTail(tail) {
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

test('FAMILYTYPEEDIT emits four quoted/unquoted fields in order', () => {
  assert.equal(
    familyTypeEditCommand({
      family: 'Family A',
      typeName: 'Type A',
      parameter: 'Nominal Width',
      value: '12.5 mm',
    }),
    'FAMILYTYPEEDIT "Family A" "Type A" "Nominal Width" "12.5 mm"',
  );
  assert.equal(
    familyTypeEditCommand({
      family: 'FamilyA',
      typeName: 'TypeA',
      parameter: 'Width',
      value: '12.5',
    }),
    'FAMILYTYPEEDIT FamilyA TypeA Width 12.5',
  );
  // An empty value is carried as an explicit empty quoted field.
  assert.equal(
    familyTypeEditCommand({ family: 'F', typeName: 'T', parameter: 'P', value: '' }),
    'FAMILYTYPEEDIT F T P ""',
  );
  assert.equal(
    familyTypeEditCommand({ family: 'F', typeName: 'T', parameter: 'P', value: '12.5 mm' }),
    'FAMILYTYPEEDIT F T P "12.5 mm"',
  );
});

test('quoting escapes double quotes and backslashes and keeps other text literal', () => {
  assert.equal(quoteFamilyTypeEditField('Width'), 'Width');
  assert.equal(quoteFamilyTypeEditField('Family A'), '"Family A"');
  assert.equal(quoteFamilyTypeEditField(''), '""');
  assert.equal(quoteFamilyTypeEditField('a"b'), '"a\\"b"');
  assert.equal(quoteFamilyTypeEditField('a\\b'), '"a\\\\b"');
  assert.equal(quoteFamilyTypeEditField('Fam"ily\\'), '"Fam\\"ily\\\\"');
  // A backslash before an ordinary character is quoted and escaped too; the
  // host grammar only treats `\"` and `\\` as escapes.
  assert.equal(quoteFamilyTypeEditField('a\\nb'), '"a\\\\nb"');
});

test('the emitted tail passes isFamilyTypeEditArgument and round-trips the fields', () => {
  const inputs = [
    { family: 'Family A', typeName: 'Type A', parameter: 'Nominal Width', value: '12.5 mm' },
    { family: 'Fam "A"', typeName: 'Type\\1', parameter: 'Width', value: '12\\" mm' },
    { family: 'F', typeName: 'T', parameter: 'P', value: '' },
    { family: ' Doors ', typeName: '900', parameter: 'X', value: '  ' },
    { family: 'Fam\\', typeName: '"Type"', parameter: 'Back\\slash', value: 'a"b' },
  ];
  for (const input of inputs) {
    const command = familyTypeEditCommand(input);
    assert.ok(command !== null, JSON.stringify(input));
    assert.ok(command.startsWith('FAMILYTYPEEDIT '), command);
    const tail = command.slice('FAMILYTYPEEDIT '.length);
    assert.equal(isFamilyTypeEditArgument(tail), true, command);
    assert.deepEqual(
      parseEditTail(tail),
      [input.family, input.typeName, input.parameter, input.value],
      command,
    );
  }
});

test('blank required fields, control characters and bad shapes yield no command', () => {
  const base = { family: 'F', typeName: 'T', parameter: 'P', value: 'V' };
  assert.equal(familyTypeEditError(base), null);
  assert.equal(familyTypeEditError({ ...base, value: '' }), null);
  assert.equal(familyTypeEditError({ ...base, value: '  ' }), null);
  assert.equal(familyTypeEditCommand({ ...base, value: '' }), 'FAMILYTYPEEDIT F T P ""');
  assert.equal(FAMILY_EDIT_INVALID_KEY, 'bim.family.edit.invalid');

  const bad = [
    { ...base, family: '' },
    { ...base, family: '   ' },
    { ...base, typeName: '' },
    { ...base, typeName: '\t' },
    { ...base, parameter: '' },
    { ...base, parameter: ' ' },
    { ...base, family: 'F\u0000' },
    { ...base, typeName: 'T\n' },
    { ...base, parameter: 'P\t' },
    { ...base, family: 'F\u007f' },
    { ...base, typeName: 'T\u0080' },
    { ...base, parameter: 'P\u009f' },
    { ...base, value: 'V\u0001' },
    { ...base, value: 'a\nb' },
    { ...base, value: 'a\u007fb' },
  ];
  for (const input of bad) {
    assert.equal(familyTypeEditCommand(input), null, JSON.stringify(input));
    assert.equal(familyTypeEditError(input), FAMILY_EDIT_INVALID_KEY, JSON.stringify(input));
  }
});

const sampleType = {
  id: 'type-1',
  name: '900 mm',
  category: null,
  typeClass: null,
  source: 'rvt',
  instanceCount: 3,
  parameterCount: 5,
  parameters: [
    { group: 'Dimensions', name: 'Width', value: '900' },
    { group: 'Dimensions', name: 'Width', value: '1000' },
    { group: 'Revit Type Parameter Metadata', name: 'Width', value: 'meta' },
    { group: 'Revit Type Parameter Metadata', name: 'Meta', value: 'm' },
    { group: 'Identity', name: 'Type', value: '900 mm' },
  ],
  shownParameters: [],
  moreParameters: 0,
};

test('parameter helpers offer editable names, current value and type lookup', () => {
  assert.deepEqual(
    editableFamilyParameterNames(sampleType.parameters),
    ['Width', 'Type'],
    'duplicates collapse and metadata/family groups are skipped',
  );
  assert.deepEqual(editableFamilyParameterNames([]), []);
  assert.equal(familyParameterCurrentValue(sampleType.parameters, 'Width'), '900');
  assert.equal(familyParameterCurrentValue(sampleType.parameters, 'Type'), '900 mm');
  assert.equal(familyParameterCurrentValue(sampleType.parameters, 'Nope'), null);
  assert.equal(familyParameterCurrentValue(null, 'Width'), null);

  const families = [{ name: 'Door Family', category: 'Doors', source: 'rvt', types: [sampleType] }];
  assert.equal(findFamilyTypeView(families, 'Door Family', '900 mm'), sampleType);
  assert.equal(findFamilyTypeView(families, 'Door Family', '1000 mm'), null);
  assert.equal(findFamilyTypeView(families, 'Other', '900 mm'), null);
  assert.equal(findFamilyTypeView(families, 'Door Family', ''), null);
});

test('picking a type prefills family/type plus its first editable parameter and value', () => {
  assert.deepEqual(familyTypeEditSelection('Door Family', sampleType), {
    family: 'Door Family',
    typeName: '900 mm',
    parameter: 'Width',
    value: '900',
  });
  assert.deepEqual(
    familyTypeEditSelection('Door Family', { ...sampleType, parameters: [] }),
    { family: 'Door Family', typeName: '900 mm', parameter: '', value: '' },
  );
});

test('the Families panel edit section dispatches through useShell and follows status', async () => {
  const source = await readModule('domains/bim/BimFamilies.tsx');
  const model = await readModule('domains/bim/family-edit-model.ts');
  assert.match(source, /export function BimFamiliesBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  assert.match(source, /familyTypeEditCommand\(/);
  assert.match(source, /shell\.runCommand\(editCommand\)/);
  assert.match(source, /disabled=\{editCommand === null\}/);
  // Four text fields: family, type, parameter (with a datalist of the selected
  // type's parameters) and value.
  assert.equal((source.match(/type="text"/g) ?? []).length, 4);
  assert.match(source, /list="bim-families-edit-parameter-options"/);
  assert.match(source, /<datalist id="bim-families-edit-parameter-options">/);
  assert.match(source, /parameterNames\.map/);
  // Picking a type fills the fields; the value field reads the host status
  // projection unless the user has typed a draft, and the draft is dropped
  // after dispatch/selection so the next status push shows the stored value.
  assert.match(source, /onClick=\{\(\) => pickType\(familyView\.name, type\)\}/);
  assert.match(source, /aria-pressed=\{family === familyView\.name && typeName === type\.name\}/);
  assert.match(source, /setValueDraft\(event\.currentTarget\.value\)/);
  assert.match(source, /setValueDraft\(null\)/);
  assert.match(source, /valueDraft \?\? currentValue \?\? ''/);
  assert.match(source, /bimFamiliesOf\(shell\.status\)/);
  // No local status writes, no file reads, no claimed success.
  assert.doesNotMatch(source, /shell\.status\s*=/);
  assert.doesNotMatch(source, /localStorage/);
  assert.doesNotMatch(source, /invoke\(|fetch\(|readFile|pickFile/);
  // No hard-coded copy, product names or CJK in the component/model.
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /AutoCAD|2024|SolidWorks|SketchUp|Revit/i);
  assert.doesNotMatch(model, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(model, /invoke\(|fetch\(|readFile|XMLHttpRequest/);
  assert.match(model, /isFamilyTypeEditArgument\(tail\)/);
  assert.ok(model.includes("'bim.family.edit.invalid'"));
  for (const key of [
    'bim.family.edit.title',
    'bim.family.edit.family',
    'bim.family.edit.type',
    'bim.family.edit.parameter',
    'bim.family.edit.value',
    'bim.family.edit.apply',
    'bim.family.edit.invalid',
  ]) {
    assert.ok(source.includes(`'${key}'`), `component missing i18n key ${key}`);
  }
});

test('the edit section keeps the BIM-scoped compact 21px field style', async () => {
  const css = await readModule('domains/bim/families.css');
  assert.match(css, /\.bim-families__edit\s*\{/);
  assert.match(css, /\.bim-families__edit-title\s*\{/);
  assert.match(css, /\.bim-families__edit-input\s*\{[^}]*height:\s*21px/);
  assert.match(css, /\.bim-families__edit-input\s*\{[^}]*font-size:\s*11px/);
  assert.match(css, /\.bim-families__pick/);
});

test('both catalogs carry the seven edit keys with exact copy and no placeholders', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const copies = {
    'bim.family.edit.title': ['编辑类型参数', 'Edit Type Parameters'],
    'bim.family.edit.family': ['族', 'Family'],
    'bim.family.edit.type': ['类型', 'Type'],
    'bim.family.edit.parameter': ['参数', 'Parameter'],
    'bim.family.edit.value': ['值', 'Value'],
    'bim.family.edit.apply': ['更新参数', 'Update Parameter'],
    'bim.family.edit.invalid': ['请输入族、类型和参数名称。', 'Enter a family, type and parameter name.'],
  };
  for (const [key, [zhCopy, enCopy]] of Object.entries(copies)) {
    assert.equal(zh[key], zhCopy, `zh-CN ${key}`);
    assert.equal(en[key], enCopy, `en ${key}`);
    assert.doesNotMatch(zh[key], /[{}]/, `zh-CN ${key} has no placeholder`);
    assert.doesNotMatch(en[key], /[{}]/, `en ${key} has no placeholder`);
    assert.ok(zh[key].trim().length > 0, key);
    assert.ok(en[key].trim().length > 0, key);
  }
});
