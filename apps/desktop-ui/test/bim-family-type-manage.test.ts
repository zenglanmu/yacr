// Family type management: pure `FAMILYTYPE RENAME` / `FAMILYTYPE DELETE`
// command construction (quoting, field validation, 64-code-point bound and
// same-name handling), the panel's source contract (current family/type fields,
// new-name input, two disabled-gated buttons, shell dispatch) and the
// BIM-scoped manage CSS. The host owns row lookup, the definition-table write,
// undo and the next `cad_status.bimFamilies` projection; catalog copy for the
// three new keys lives outside this file's contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  FAMILY_TYPE_MANAGE_MAX_NAME,
  familyTypeDeleteCommand,
  familyTypeRenameCommand,
  isFamilyTypeManageField,
} from '../src/domains/bim/family-edit-model.ts';
import { readModule } from './helpers.ts';

// A small mirror of the host's quoted-field parser so the tests prove the
// emitted tail reads back to the exact typed fields.
function parseTail(tail) {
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

test('FAMILYTYPE DELETE emits family and type with edit-style quoting', () => {
  assert.equal(FAMILY_TYPE_MANAGE_MAX_NAME, 64);
  assert.equal(
    familyTypeDeleteCommand({ family: 'Family A', typeName: 'Type A' }),
    'FAMILYTYPE DELETE "Family A" "Type A"',
  );
  assert.equal(
    familyTypeDeleteCommand({ family: 'FamilyA', typeName: 'TypeA' }),
    'FAMILYTYPE DELETE FamilyA TypeA',
  );
  assert.equal(
    familyTypeDeleteCommand({ family: 'Fam "A"', typeName: 'Type\\1' }),
    'FAMILYTYPE DELETE "Fam \\"A\\"" "Type\\\\1"',
  );
});

test('FAMILYTYPE DELETE round-trips quoted, backslashed and spaced names', () => {
  const inputs = [
    { family: 'Family A', typeName: 'Type A' },
    { family: 'Fam "A"', typeName: 'Type\\1' },
    { family: ' Doors ', typeName: '900' },
    { family: 'Fam\\', typeName: '"Type"' },
  ];
  for (const input of inputs) {
    const command = familyTypeDeleteCommand(input);
    assert.ok(command !== null, JSON.stringify(input));
    assert.ok(command.startsWith('FAMILYTYPE DELETE '), command);
    const tail = command.slice('FAMILYTYPE DELETE '.length);
    assert.deepEqual(parseTail(tail), [input.family, input.typeName], command);
  }
});

test('FAMILYTYPE DELETE refuses blank, oversized, control-bearing and nameless input', () => {
  assert.equal(isFamilyTypeManageField('a'.repeat(64)), true);
  assert.equal(isFamilyTypeManageField('a'.repeat(65)), false);
  assert.equal(isFamilyTypeManageField('  ' + 'a'.repeat(64) + '  '), true);
  assert.equal(isFamilyTypeManageField('\u{1F600}'.repeat(64)), true);
  assert.equal(isFamilyTypeManageField('\u{1F600}'.repeat(65)), false);
  assert.equal(
    familyTypeDeleteCommand({ family: 'F'.repeat(64), typeName: 'T'.repeat(64) }),
    `FAMILYTYPE DELETE ${'F'.repeat(64)} ${'T'.repeat(64)}`,
  );
  const good = { family: 'F', typeName: 'T' };
  assert.ok(familyTypeDeleteCommand(good) !== null);
  const bad = [
    { ...good, family: '' },
    { ...good, family: '   ' },
    { ...good, family: 'F'.repeat(65) },
    { ...good, family: 'F\u0000' },
    { ...good, family: 'F\n' },
    { ...good, typeName: '' },
    { ...good, typeName: '   ' },
    { ...good, typeName: 'T'.repeat(65) },
    { ...good, typeName: 'T\u007f' },
    { ...good, typeName: 'T\u0080' },
    { ...good, typeName: 'a\nb' },
  ];
  for (const input of bad) {
    assert.equal(familyTypeDeleteCommand(input), null, JSON.stringify(input));
  }
});

test('FAMILYTYPE RENAME emits family, type and new type with edit-style quoting', () => {
  assert.equal(
    familyTypeRenameCommand({ family: 'F', typeName: 'T', newName: 'NewT' }),
    'FAMILYTYPE RENAME F T NewT',
  );
  assert.equal(
    familyTypeRenameCommand({ family: 'Family A', typeName: 'Type A', newName: 'New Type' }),
    'FAMILYTYPE RENAME "Family A" "Type A" "New Type"',
  );
  // The same name is syntactically valid at the model layer; the panel disables
  // the no-op button instead.
  assert.equal(
    familyTypeRenameCommand({ family: 'F', typeName: 'T', newName: 'T' }),
    'FAMILYTYPE RENAME F T T',
  );
});

test('FAMILYTYPE RENAME round-trips quoted, backslashed and spaced new names', () => {
  const inputs = [
    { family: 'Family A', typeName: 'Type A', newName: 'New Type' },
    { family: 'Fam "A"', typeName: 'Type\\1', newName: 'New "Type"\\' },
    { family: ' Doors ', typeName: '900', newName: ' 900 mm ' },
    { family: 'Fam\\', typeName: '"Type"', newName: 'a"b' },
  ];
  for (const input of inputs) {
    const command = familyTypeRenameCommand(input);
    assert.ok(command !== null, JSON.stringify(input));
    assert.ok(command.startsWith('FAMILYTYPE RENAME '), command);
    const tail = command.slice('FAMILYTYPE RENAME '.length);
    assert.deepEqual(parseTail(tail), [input.family, input.typeName, input.newName], command);
  }
});

test('FAMILYTYPE RENAME bounds all three names to 1..=64 and rejects control chars', () => {
  const good = { family: 'F', typeName: 'T', newName: 'N' };
  assert.ok(familyTypeRenameCommand(good) !== null);
  assert.ok(
    familyTypeRenameCommand({
      family: 'F'.repeat(64),
      typeName: 'T'.repeat(64),
      newName: 'N'.repeat(64),
    }) !== null,
  );
  const bad = [
    { ...good, family: '' },
    { ...good, family: 'F'.repeat(65) },
    { ...good, typeName: '   ' },
    { ...good, typeName: 'T'.repeat(65) },
    { ...good, newName: '' },
    { ...good, newName: '  ' },
    { ...good, newName: 'N'.repeat(65) },
    { ...good, newName: 'N\u0001' },
    { ...good, newName: 'a\nb' },
    { ...good, newName: 'a\u007fb' },
    { ...good, newName: 'a\u009fb' },
  ];
  for (const input of bad) {
    assert.equal(familyTypeRenameCommand(input), null, JSON.stringify(input));
  }
});

test('the Families panel adds manage controls using the current family/type fields', async () => {
  const source = await readModule('domains/bim/BimFamilies.tsx');
  const model = await readModule('domains/bim/family-edit-model.ts');
  assert.match(source, /export function BimFamiliesBody\(\)/);
  assert.match(source, /useShell\(\)/);
  assert.match(source, /const \[newTypeName, setNewTypeName\] = useState\(''\)/);
  assert.match(source, /familyTypeDeleteCommand\(\{ family, typeName \}\)/);
  assert.match(
    source,
    /familyTypeRenameCommand\(\{ family, typeName, newName: newTypeName \}\)/,
  );
  assert.match(source, /setNewTypeName\(event\.currentTarget\.value\)/);
  assert.match(source, /value=\{newTypeName\}/);
  assert.match(source, /className="bim-families__edit-input bim-families__manage-input"/);
  assert.match(source, /aria-label=\{t\('bim\.families\.new_type_name'\)\}/);
  // Two new dispatches on the shell's one command funnel; the parameter edit
  // dispatch stays in place.
  assert.match(source, /shell\.runCommand\(renameCommand\)/);
  assert.match(source, /shell\.runCommand\(deleteCommand\)/);
  assert.match(source, /shell\.runCommand\(editCommand\)/);
  assert.match(source, /if \(renameCommand === null \|\| renameSameName\) return;/);
  assert.match(source, /if \(deleteCommand === null\) return;/);
  // Buttons gate on the model command; rename additionally disables the
  // trimmed same-name no-op.
  assert.match(source, /disabled=\{renameCommand === null \|\| renameSameName\}/);
  assert.match(source, /disabled=\{deleteCommand === null\}/);
  assert.match(source, /newTypeName\.trim\(\) === typeName\.trim\(\)/);
  // The three new keys are referenced in source; catalog presence is separate.
  for (const key of [
    'bim.families.new_type_name',
    'bim.families.rename_type',
    'bim.families.delete_type',
  ]) {
    assert.ok(source.includes(`'${key}'`), `component missing i18n key ${key}`);
  }
  // No local status writes, optimistic lists, storage or I/O in the panel.
  assert.doesNotMatch(source, /shell\.status\s*=/);
  assert.doesNotMatch(source, /localStorage/);
  assert.doesNotMatch(source, /invoke\(|fetch\(|readFile|pickFile/);
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /AutoCAD|2024|SolidWorks|SketchUp|Revit/i);
  // Model stays pure: no UI/DOM/I/O and no CJK copy.
  assert.doesNotMatch(model, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(model, /invoke\(|fetch\(|readFile|XMLHttpRequest/);
  assert.doesNotMatch(model, /from 'react'|document\.|window\./);
  assert.match(model, /export function familyTypeDeleteCommand\(/);
  assert.match(model, /export function familyTypeRenameCommand\(/);
});

test('the manage section stays on the compact BIM-scoped style', async () => {
  const css = await readModule('domains/bim/families.css');
  assert.match(css, /\.bim-families__manage\s*\{/);
  assert.match(css, /\.bim-families__manage\s*\{[^}]*gap:\s*4px/);
  assert.match(css, /\.bim-families__manage-title\s*\{[^}]*font-size:\s*11px/);
  assert.match(css, /\.bim-families__manage-field\s*\{[^}]*font-size:\s*10\.5px/);
  assert.match(css, /\.bim-families__manage-actions\s*\{[^}]*display:\s*flex/);
  const manageSelectors = css.match(/\.bim-families__manage[-\w]*/g) ?? [];
  assert.ok(manageSelectors.length >= 4);
  assert.doesNotMatch(css, /(^|[\s,}])\.manage\b/m);
});
