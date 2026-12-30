// BIM Families / Load Family panel audit.
//
// Both panels are thin views over host-owned state: the Families list is the
// `cad_status.bimFamilies` projection and every edit/rename/delete dispatches a
// typed line on the shell funnel; the Load Family panel only shapes
// `LOADFAMILY`/`LOADFAMILYTYPE` for the host's user-named file channel. These
// contracts pin host-aligned field validation and quoting, the missing/empty/
// no-document states, accessible names/tooltips/validation flags, honest
// disabled gates, stable host-row keys, no status writes or I/O, the catalog
// key closure (no new keys) and the scoped narrow-tray CSS. The suite reads
// source and runs the pure models only (no DOM mount, no build/test command).
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  isFamilyTypeArgument,
  isFamilyTypeEditArgument,
  isLoadFamilyPathArgument,
  isLoadFamilyTypeArgument,
} from '../src/commands/argument-extras-grammar.ts';
import { bimFamiliesOf } from '../src/cad/cad-status-shape.ts';
import {
  FAMILY_TYPE_MANAGE_MAX_NAME,
  editableFamilyParameterNames,
  familyParameterCurrentValue,
  familyTypeDeleteCommand,
  familyTypeEditCommand,
  familyTypeEditError,
  familyTypeEditSelection,
  familyTypeRenameCommand,
  isFamilyTypeManageField,
  quoteFamilyTypeEditField,
} from '../src/domains/bim/family-edit-model.ts';
import {
  FAMILY_PARAMETER_LIMIT,
  familySelectErrorText,
  familyViews,
} from '../src/domains/bim/family-model.ts';
import {
  LOAD_FAMILY_INVALID_KEY,
  loadFamilyCommand,
  loadFamilyPathError,
  loadFamilyTypeCommand,
  normalizedLoadFamilyPath,
  normalizedLoadFamilyTypeName,
} from '../src/domains/bim/load-family-model.ts';
import { readCatalog, readModule } from './helpers.ts';

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /AutoCAD|2024|SolidWorks|SketchUp|ArchiCAD|\bYACR\b|Revit/i;
const IO = /\bfetch\s*\(|\bXMLHttpRequest\b|localStorage|sessionStorage|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b|\bpickFile\b|invoke\s*\(/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)|Object\.assign\(shell\.status/;
const DEV_NOTE = /\bTODO\b|\bFIXME\b|\bHACK\b|\bXXX\b/;

function stripCodeComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function stripCssComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

/** Literal `t('key')` calls, for key closure checks. */
function keyClosure(text) {
  return [...new Set([...text.matchAll(/\bt\(\s*'([^']+)'/g)].map(match => match[1]))].sort();
}

function modelKeyLiterals(text) {
  return [...new Set(
    [...text.matchAll(/'((?:bim|domain|tool|plot|host)\.[A-Za-z0-9_.]+)'/g)]
      .map(match => match[1]),
  )].sort();
}

function cssRules(css) {
  const out = [];
  for (const chunk of stripCssComments(css).split('}')) {
    const open = chunk.indexOf('{');
    if (open < 0) continue;
    const selector = chunk.slice(0, open).replace(/\s+/g, ' ').trim();
    if (selector === '' || selector.startsWith('@')) continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

/** Merged declarations of every rule whose selector list contains `target`. */
function declarations(css, target) {
  const out = {};
  for (const entry of cssRules(css)) {
    const parts = entry.selector.split(',').map(part => part.trim());
    if (!parts.includes(target)) continue;
    for (const part of entry.body.split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).replace(/\s+/g, ' ').trim();
    }
  }
  return out;
}

function px(value, selector, property) {
  const number = Number.parseFloat(value ?? '');
  assert.ok(Number.isFinite(number), `${selector} has no numeric ${property} (got ${value})`);
  return number;
}

// A mirror of the host's `parse_family_type_edit_argument` quoted-field
// grammar so the tests prove the emitted tail reads back to the typed fields.
function parseQuotedTail(tail) {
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

// A mirror of the host's `parse_load_family_type_argument` split: the path is
// the shortest whitespace boundary whose prefix ends in `.rfa`/`.rft`.
function parseLoadFamilyTypeTail(text) {
  const trimmed = text.trim();
  if (trimmed === '') return null;
  for (let index = 0; index < trimmed.length; index += 1) {
    if (!/\s/.test(trimmed[index])) continue;
    const path = trimmed.slice(0, index).trimEnd();
    const lower = path.toLowerCase();
    if (!lower.endsWith('.rfa') && !lower.endsWith('.rft')) continue;
    const typeName = trimmed.slice(index).trim();
    return typeName === '' ? null : { path, typeName };
  }
  return null;
}

const EDIT_SOURCE = 'domains/bim/BimFamilies.tsx';
const EDIT_MODEL = 'domains/bim/family-edit-model.ts';
const FAMILY_MODEL = 'domains/bim/family-model.ts';
const LOAD_SOURCE = 'domains/bim/BimLoadFamily.tsx';
const LOAD_MODEL = 'domains/bim/load-family-model.ts';
const FAMILIES_CSS = 'domains/bim/families.css';
const LOAD_CSS = 'domains/bim/load-family.css';

test('the edit/manage models keep host-aligned validation and quoting', () => {
  // FAMILYTYPEEDIT: required names are non-blank and control-free; the value
  // may be empty; the host matches the stored text exactly (no trimming) and
  // has no 64-character bound on the edit fields, so the model must neither
  // trim nor shorten them.
  assert.equal(
    familyTypeEditCommand({
      family: ' Family A ',
      typeName: 'Type A',
      parameter: 'P',
      value: '',
    }),
    'FAMILYTYPEEDIT " Family A " "Type A" P ""',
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
  assert.equal(
    familyTypeEditCommand({ family: 'F', typeName: 'T', parameter: 'P', value: '  ' }),
    'FAMILYTYPEEDIT F T P "  "',
  );
  const longName = 'F'.repeat(FAMILY_TYPE_MANAGE_MAX_NAME + 1);
  assert.equal(
    familyTypeEditCommand({ family: longName, typeName: 'T', parameter: 'P', value: 'V' }),
    `FAMILYTYPEEDIT ${longName} T P V`,
    'FAMILYTYPEEDIT has no 64-character bound on the host side',
  );
  assert.equal(familyTypeEditError({ family: 'F', typeName: 'T', parameter: 'P', value: '' }), null);
  assert.equal(
    familyTypeEditError({ family: 'F', typeName: 'T', parameter: 'P', value: 'a\u0080b' }),
    'bim.family.edit.invalid',
  );
  // C0/C1 control characters, quotes, backslashes and whitespace round-trip.
  const editCases = [
    { family: 'Fam "A"', typeName: 'Type\\1', parameter: 'Nominal Width', value: '12 "mm" \\ ok' },
    { family: 'F', typeName: 'T', parameter: 'P', value: '' },
    { family: ' Doors ', typeName: '900', parameter: 'X', value: '  ' },
    { family: 'Fam\\', typeName: '"Type"', parameter: 'Back\\slash', value: 'a"b' },
  ];
  for (const input of editCases) {
    const command = familyTypeEditCommand(input);
    assert.ok(command !== null, JSON.stringify(input));
    const tail = command.slice('FAMILYTYPEEDIT '.length);
    assert.equal(isFamilyTypeEditArgument(tail), true, command);
    assert.deepEqual(parseQuotedTail(tail), [
      input.family,
      input.typeName,
      input.parameter,
      input.value,
    ], command);
  }
  const base = { family: 'F', typeName: 'T', parameter: 'P', value: 'V' };
  for (const control of ['\u0000', '\u001f', '\u007f', '\u0080', '\u009f']) {
    for (const field of ['family', 'typeName', 'parameter', 'value']) {
      const input = { ...base, [field]: `a${control}b` };
      assert.equal(familyTypeEditCommand(input), null, `${field} ${JSON.stringify(control)}`);
      assert.equal(
        familyTypeEditError(input),
        'bim.family.edit.invalid',
        `${field} ${JSON.stringify(control)}`,
      );
    }
  }
  for (const field of ['family', 'typeName', 'parameter']) {
    assert.equal(familyTypeEditCommand({ ...base, [field]: '' }), null, `${field} empty`);
    assert.equal(familyTypeEditCommand({ ...base, [field]: '   ' }), null, `${field} blank`);
  }

  // FAMILYTYPE DELETE / RENAME: trimmed 1..=64 code points, control-free,
  // edit-style quoting, and the tail passes the host's action grammar.
  assert.equal(FAMILY_TYPE_MANAGE_MAX_NAME, 64);
  assert.equal(
    familyTypeDeleteCommand({ family: ' Family A ', typeName: 'Type A' }),
    'FAMILYTYPE DELETE " Family A " "Type A"',
  );
  assert.equal(
    familyTypeRenameCommand({ family: 'Family A', typeName: 'Type A', newName: 'New Type' }),
    'FAMILYTYPE RENAME "Family A" "Type A" "New Type"',
  );
  assert.equal(
    familyTypeRenameCommand({ family: 'F', typeName: 'T', newName: 'T' }),
    'FAMILYTYPE RENAME F T T',
    'a same-name rename stays syntactically valid; the panel disables the no-op',
  );
  const deleteTail = familyTypeDeleteCommand({ family: 'Fam "A"', typeName: 'Type\\1' })
    .slice('FAMILYTYPE DELETE '.length);
  assert.equal(isFamilyTypeArgument(`DELETE ${deleteTail}`), true);
  assert.deepEqual(parseQuotedTail(deleteTail), ['Fam "A"', 'Type\\1']);
  const renameTail = familyTypeRenameCommand({
    family: 'Family A', typeName: 'Type A', newName: 'New "Type"\\',
  }).slice('FAMILYTYPE RENAME '.length);
  assert.equal(isFamilyTypeArgument(`RENAME ${renameTail}`), true);
  assert.deepEqual(parseQuotedTail(renameTail), ['Family A', 'Type A', 'New "Type"\\']);
  assert.equal(isFamilyTypeManageField(`  ${'a'.repeat(64)}  `), true);
  assert.equal(isFamilyTypeManageField('a'.repeat(65)), false);
  assert.equal(isFamilyTypeManageField('\u{1F600}'.repeat(64)), true);
  assert.equal(isFamilyTypeManageField('\u{1F600}'.repeat(65)), false);
  assert.equal(isFamilyTypeManageField('   '), false);
  for (const control of ['\u0000', '\u007f', '\u0080', '\u009f']) {
    assert.equal(
      familyTypeDeleteCommand({ family: `F${control}`, typeName: 'T' }),
      null,
      `delete ${JSON.stringify(control)}`,
    );
    assert.equal(
      familyTypeRenameCommand({ family: 'F', typeName: 'T', newName: `N${control}` }),
      null,
      `rename ${JSON.stringify(control)}`,
    );
  }
  assert.equal(quoteFamilyTypeEditField(''), '""');
});

test('the load-family model keeps host-aligned path/type validation and splitting', () => {
  assert.equal(
    loadFamilyCommand({ path: ' /tmp/My Family.RFT ' }),
    'LOADFAMILY /tmp/My Family.RFT',
  );
  assert.equal(
    loadFamilyCommand({ path: 'family.rfa', typeName: 'Type A' }),
    'LOADFAMILY family.rfa',
    'the whole-family action ignores the optional type field',
  );
  assert.equal(
    loadFamilyTypeCommand({ path: ' /tmp/My Family.rfa ', typeName: ' 600 x 2100mm ' }),
    'LOADFAMILYTYPE /tmp/My Family.rfa 600 x 2100mm',
  );
  assert.equal(loadFamilyTypeCommand({ path: 'Door.rft' }), null);
  assert.equal(loadFamilyTypeCommand({ path: 'Door.rft', typeName: '   ' }), null);
  assert.equal(
    loadFamilyTypeCommand({ path: '/tmp/a.rfa b.rfa', typeName: 'Type A' }),
    null,
    'a path that would split at an earlier .rfa boundary is refused locally',
  );
  for (const control of ['\u0000', '\u001f', '\u007f', '\u0080', '\u009f']) {
    assert.equal(loadFamilyCommand({ path: `a${control}b.rfa` }), null);
    assert.equal(loadFamilyPathError(`a${control}b.rfa`), LOAD_FAMILY_INVALID_KEY);
    assert.equal(loadFamilyTypeCommand({ path: 'a.rfa', typeName: `T${control}X` }), null);
    assert.equal(normalizedLoadFamilyTypeName(`T${control}X`), null);
  }
  for (const bad of [
    '', '   ', 'family.rvt', 'family', 'family.rfa.bak',
    // The host's `Path::extension` gives a bare `.rfa`/`.rft` file name no
    // extension, so these are refused locally like the host parser does.
    '.rfa', '.rft', '/tmp/.rfa', 'dir\\.rft',
  ]) {
    assert.equal(loadFamilyCommand({ path: bad }), null, JSON.stringify(bad));
    assert.equal(normalizedLoadFamilyPath(bad), null, JSON.stringify(bad));
    assert.equal(loadFamilyTypeCommand({ path: bad, typeName: 'Type A' }), null, JSON.stringify(bad));
  }
  assert.equal(loadFamilyPathError(''), LOAD_FAMILY_INVALID_KEY);
  assert.equal(loadFamilyPathError('family.rvt'), LOAD_FAMILY_INVALID_KEY);
  assert.equal(loadFamilyPathError('family.rfa'), null);
  assert.equal(normalizedLoadFamilyPath('  /tmp/My Family.RFA  '), '/tmp/My Family.RFA');
  assert.equal(normalizedLoadFamilyTypeName('  Type A  '), 'Type A');

  // Every emitted line is admitted by the chrome grammar and reads back to the
  // typed fields through the host's own split.
  const typed = [
    { path: '/tmp/My Family.rfa', typeName: '600 x 2100mm' },
    { path: 'C:\\Work\\Door.RFT', typeName: 'Type A' },
    { path: ' Door.rfa ', typeName: ' Type B ' },
  ];
  for (const input of typed) {
    const command = loadFamilyTypeCommand(input);
    assert.ok(command !== null, JSON.stringify(input));
    const tail = command.slice('LOADFAMILYTYPE '.length);
    assert.equal(isLoadFamilyTypeArgument(tail), true, command);
    assert.deepEqual(parseLoadFamilyTypeTail(tail), {
      path: input.path.trim(),
      typeName: input.typeName.trim(),
    }, command);
    const all = loadFamilyCommand(input);
    assert.equal(isLoadFamilyPathArgument(all.slice('LOADFAMILY '.length)), true, all);
  }
});

test('the status projection is missing-safe, capped and keyed by host identity', () => {
  assert.deepEqual(bimFamiliesOf(null), []);
  assert.deepEqual(bimFamiliesOf({}), []);
  assert.deepEqual(familyViews(null), []);
  assert.deepEqual(familyViews(undefined), []);
  assert.deepEqual(familyViews([]), []);

  const params = Array.from({ length: 45 }, (_, index) => ({
    group: 'Dimensions', name: `P${index}`, value: String(index),
  }));
  const families = [
    {
      name: 'Zeta', category: null, source: 'ifc', types: [],
    },
    {
      name: 'Alpha', category: 'Doors', source: 'rvt',
      types: [
        {
          id: 't2', name: 'B type', category: null, class: null, source: 'rvt',
          instanceCount: 0, parameterCount: 45, parameters: params,
        },
        {
          id: 't1', name: 'A type', category: null, class: null, source: 'rvt',
          instanceCount: 2, parameterCount: 200, parameters: params.slice(0, 128),
        },
      ],
    },
  ];
  const views = familyViews(families);
  assert.deepEqual(views.map(view => view.name), ['Alpha', 'Zeta']);
  assert.deepEqual(views[0].types.map(type => type.id), ['t1', 't2']);
  assert.equal(views[0].types[0].shownParameters.length, FAMILY_PARAMETER_LIMIT);
  assert.equal(views[0].types[0].moreParameters, 160);
  assert.equal(views[0].types[1].shownParameters.length, FAMILY_PARAMETER_LIMIT);
  assert.equal(views[0].types[1].moreParameters, 5);
  // Host family identity is `(source, name)`, type identity is the host id;
  // duplicate family names from different sources therefore stay distinct.
  const duplicateNames = familyViews([
    { name: 'Door', category: null, source: 'rvt', types: [] },
    { name: 'Door', category: null, source: 'ifc', types: [] },
  ]);
  assert.deepEqual(
    duplicateNames.map(view => `${view.source}:${view.name}`),
    ['ifc:Door', 'rvt:Door'],
  );

  const t = (key, values) => (key === 'bim.families.select_failed'
    ? `failed: ${values.reason}`
    : key);
  assert.equal(familySelectErrorText(t, 'bim.family.no_instances'), 'bim.families.no_instances');
  assert.equal(
    familySelectErrorText(t, 'unsupported-runtime: bimQuery'),
    'failed: unsupported-runtime: bimQuery',
  );
});

test('parameter names and the prefilled value come from the host-editable rows only', () => {
  const parameters = [
    { group: 'Family', name: 'Name', value: 'Door' },
    { group: 'Revit Type Parameter Metadata', name: 'Width', value: 'metadata width' },
    { group: 'Dimensions', name: 'Width', value: '900' },
    { group: 'Dimensions', name: 'Width', value: '1000' },
    { group: 'Dimensions', name: '   ', value: 'blank' },
    { group: 'Dimensions', name: 'Bad\u0080', value: 'control' },
    { group: 'Identity', name: 'Type', value: '900 mm' },
  ];
  assert.deepEqual(editableFamilyParameterNames(parameters), ['Width', 'Type']);
  assert.deepEqual(editableFamilyParameterNames([]), []);
  assert.deepEqual(editableFamilyParameterNames(null), []);
  // The metadata row shares the name `Width` but is not the row the host
  // edits, so the shown current value must be the editable row's value.
  assert.equal(familyParameterCurrentValue(parameters, 'Width'), '900');
  assert.equal(familyParameterCurrentValue(parameters, 'Type'), '900 mm');
  assert.equal(familyParameterCurrentValue(parameters, 'Name'), null);
  assert.equal(familyParameterCurrentValue(parameters, '   '), null);
  assert.equal(familyParameterCurrentValue(parameters, 'Missing'), null);
  assert.equal(familyParameterCurrentValue(null, 'Width'), null);

  const sampleType = {
    id: 'type-1', name: '900 mm', category: null, typeClass: null, source: 'rvt',
    instanceCount: 3, parameterCount: parameters.length, parameters,
    shownParameters: parameters, moreParameters: 0,
  };
  assert.deepEqual(familyTypeEditSelection('Door Family', sampleType), {
    family: 'Door Family',
    typeName: '900 mm',
    parameter: 'Width',
    value: '900',
  });
  const metadataOnly = {
    ...sampleType,
    parameters: [{ group: 'Revit Type Parameter Metadata', name: 'Width', value: 'meta' }],
  };
  assert.deepEqual(familyTypeEditSelection('Door Family', metadataOnly), {
    family: 'Door Family',
    typeName: '900 mm',
    parameter: '',
    value: '',
  });
});

test('the Families panel renders host states with accessible, honestly gated controls', async () => {
  const source = await readModule(EDIT_SOURCE);
  assert.match(source, /export function BimFamiliesBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  assert.match(source, /bimFamiliesOf\(shell\.status\)/);
  assert.match(source, /selectBimFamilyType\(invoke, typeId\)/);
  // No document and no imported families are distinct states; the
  // no-document sentence reuses the existing generic key.
  assert.ok(source.includes("const hasDocument = typeof shell.status?.documentLabel === 'string';"));
  assert.ok(source.includes('!hasDocument && families.length === 0'));
  assert.ok(source.includes("t('bim.dock.browser.no_document')"));
  assert.ok(source.includes("t('bim.families.empty')"));
  assert.equal((source.match(/role="status"/g) ?? []).length, 2);
  // Every typed dispatch is gated by the same command variable the button is
  // disabled on; the async selection button is gated on instances and busy.
  assert.match(source, /disabled=\{editCommand === null\}/);
  assert.match(source, /if \(editCommand === null\) return;/);
  assert.match(source, /shell\.runCommand\(editCommand\)/);
  assert.match(source, /disabled=\{renameCommand === null \|\| renameSameName\}/);
  assert.match(source, /if \(renameCommand === null \|\| renameSameName\) return;/);
  assert.match(source, /shell\.runCommand\(renameCommand\)/);
  assert.match(source, /disabled=\{deleteCommand === null\}/);
  assert.match(source, /if \(deleteCommand === null\) return;/);
  assert.match(source, /shell\.runCommand\(deleteCommand\)/);
  assert.match(source, /disabled=\{type\.instanceCount === 0 \|\| busyType !== null\}/);
  assert.match(source, /if \(busyType !== null\) return;/);
  // Inputs carry a tooltip, accessible name and validation flag.
  for (const [cls, key] of [
    ['family', 'bim.family.edit.family'],
    ['type', 'bim.family.edit.type'],
    ['parameter', 'bim.family.edit.parameter'],
    ['value', 'bim.family.edit.value'],
  ]) {
    assert.ok(source.includes(`bim-families__edit-${cls}`), cls);
    assert.ok(source.includes(`title={t('${key}')}`), `${cls} title`);
    assert.ok(source.includes(`aria-label={t('${key}')}`), `${cls} aria-label`);
  }
  assert.ok(source.includes('aria-invalid={familyInvalid ? true : undefined}'));
  assert.ok(source.includes('aria-invalid={typeInvalid ? true : undefined}'));
  assert.ok(source.includes('aria-invalid={parameterInvalid ? true : undefined}'));
  assert.ok(source.includes('aria-invalid={valueInvalid ? true : undefined}'));
  assert.ok(source.includes('aria-invalid={newTypeInvalid ? true : undefined}'));
  // Action button tooltips explain the disabled state with existing copy;
  // repeated per-row Select buttons name their type for assistive technology.
  assert.ok(source.includes(
    "title={editCommand === null ? t('bim.family.edit.invalid') : t('bim.family.edit.apply')}",
  ));
  assert.ok(source.includes("title={t('bim.families.rename_type')}"));
  assert.ok(source.includes("title={t('bim.families.delete_type')}"));
  assert.ok(source.includes("title={t('bim.families.select_hint')}"));
  assert.ok(source.includes("aria-label={`${t('bim.families.select')} ${type.name}`}"));
  assert.ok(source.includes('aria-pressed={family === familyView.name && typeName === type.name}'));
  // Validation and selection failures render as alerts through the model text.
  assert.equal((source.match(/role="alert"/g) ?? []).length, 2);
  assert.match(source, /familySelectErrorText\(t, result\.reason\)/);
  assert.match(source, /t\('bim\.family\.edit\.invalid'\)/);
  // Stable host-row keys (no array-index identity for families/types; the
  // parameter rows keep the host order index alongside group/name because the
  // projection may carry duplicate parameter rows).
  assert.ok(source.includes('key={`${familyView.source}:${familyView.name}`}'));
  assert.ok(source.includes('key={type.id}'));
  assert.ok(source.includes('key={`${param.group}:${param.name}:${index}`}'));
  assert.doesNotMatch(source, /key=\{index\}|key=\{i\}/);
  // No local store, status write, optimistic success or I/O.
  assert.doesNotMatch(source, STATUS_WRITE);
  assert.doesNotMatch(source, /localStorage|sessionStorage/);
  assert.doesNotMatch(source, IO);
  assert.doesNotMatch(source, CJK);
  assert.doesNotMatch(stripCodeComments(source), PRODUCT);
  assert.doesNotMatch(stripCodeComments(source), DEV_NOTE);
  assert.deepEqual(keyClosure(source), [
    'bim.dock.browser.no_document',
    'bim.families.category',
    'bim.families.delete_type',
    'bim.families.empty',
    'bim.families.hint',
    'bim.families.instances',
    'bim.families.more_parameters',
    'bim.families.new_type_name',
    'bim.families.no_instances',
    'bim.families.parameters',
    'bim.families.rename_type',
    'bim.families.select',
    'bim.families.select_hint',
    'bim.families.source',
    'bim.families.types',
    'bim.family.edit.apply',
    'bim.family.edit.family',
    'bim.family.edit.invalid',
    'bim.family.edit.parameter',
    'bim.family.edit.title',
    'bim.family.edit.type',
    'bim.family.edit.value',
  ]);
});

test('the Load Family panel gates both loads and exposes validation state', async () => {
  const source = await readModule(LOAD_SOURCE);
  assert.match(source, /export function BimLoadFamilyBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  assert.match(source, /loadFamilyCommand\(input\)/);
  assert.match(source, /loadFamilyTypeCommand\(input\)/);
  assert.match(source, /loadFamilyPathError\(path\)/);
  assert.match(source, /normalizedLoadFamilyTypeName\(typeName\)/);
  assert.match(source, /disabled=\{loadCommand === null\}/);
  assert.match(source, /if \(loadCommand !== null\) shell\.runCommand\(loadCommand\);/);
  assert.match(source, /disabled=\{typeOnlyCommand === null\}/);
  assert.match(source, /if \(typeOnlyCommand !== null\) shell\.runCommand\(typeOnlyCommand\);/);
  // Both fields carry tooltips/accessible names; the path and a non-empty
  // invalid type name expose aria-invalid, and the path error is an alert.
  assert.ok(source.includes("title={t('bim.loadfamily.path')}"));
  assert.ok(source.includes("aria-label={t('bim.loadfamily.path')}"));
  assert.ok(source.includes('aria-invalid={error === null ? undefined : true}'));
  assert.ok(source.includes("title={t('bim.loadfamily.type')}"));
  assert.ok(source.includes("aria-label={t('bim.loadfamily.type')}"));
  assert.ok(source.includes('aria-invalid={typeInvalid ? true : undefined}'));
  assert.match(source, /role="alert"/);
  assert.match(source, /t\(error\)/);
  assert.ok(source.includes(
    "title={loadCommand === null ? t('bim.loadfamily.invalid') : t('bim.loadfamily.load')}",
  ));
  assert.ok(source.includes(
    "title={typeOnlyCommand === null ? t('bim.loadfamily.invalid') : t('bim.loadfamily.load_type')}",
  ));
  assert.equal((source.match(/type="button"/g) ?? []).length, 2);
  assert.doesNotMatch(source, /<form\b|onSubmit=|onKeyDown=/);
  // The host owns the read/outcome: no status writes, no local I/O/success.
  assert.doesNotMatch(source, /shell\.status/);
  assert.doesNotMatch(source, STATUS_WRITE);
  assert.doesNotMatch(source, IO);
  assert.doesNotMatch(source, CJK);
  assert.doesNotMatch(stripCodeComments(source), PRODUCT);
  assert.doesNotMatch(stripCodeComments(source), DEV_NOTE);
  assert.deepEqual(keyClosure(source), [
    'bim.loadfamily.hint',
    'bim.loadfamily.invalid',
    'bim.loadfamily.load',
    'bim.loadfamily.load_type',
    'bim.loadfamily.path',
    'bim.loadfamily.type',
  ]);

  // The model stays pure and data-free and uses only the existing key.
  const model = await readModule(LOAD_MODEL);
  assert.doesNotMatch(model, /from ['"]|require\s*\(/);
  assert.doesNotMatch(model, /document\.|window\.|useState|useEffect/);
  assert.doesNotMatch(model, IO);
  assert.doesNotMatch(model, CJK);
  assert.doesNotMatch(stripCodeComments(model), PRODUCT);
  assert.doesNotMatch(stripCodeComments(model), DEV_NOTE);
  assert.deepEqual(modelKeyLiterals(model), ['bim.loadfamily.invalid']);
});

test('the family models stay pure and only reuse documented catalog keys', async () => {
  const editModel = await readModule(EDIT_MODEL);
  const familyModel = await readModule(FAMILY_MODEL);
  for (const [name, model] of [['family-edit-model', editModel], ['family-model', familyModel]]) {
    assert.doesNotMatch(model, /from ['"]react['"]|document\.|window\.|useState|useEffect/, name);
    assert.doesNotMatch(model, IO, name);
    assert.doesNotMatch(model, CJK, name);
    assert.doesNotMatch(stripCodeComments(model), DEV_NOTE, name);
  }
  // The only `Revit` token in the edit model is the file-format property-set
  // name the host's editable-parameter lookup skips, not product copy.
  assert.doesNotMatch(
    stripCodeComments(editModel).replace(/'Revit Type Parameter Metadata'/g, "''"),
    PRODUCT,
  );
  assert.doesNotMatch(stripCodeComments(familyModel), PRODUCT);
  assert.deepEqual(modelKeyLiterals(editModel), ['bim.family.edit.invalid']);
  assert.deepEqual(keyClosure(familyModel), [
    'bim.families.no_instances',
    'bim.families.select_failed',
  ]);

  // Catalog closure: every referenced key exists in both locales, and no key
  // outside the pre-existing Families / Load Family set is referenced. No
  // total i18n count is asserted here.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const familiesSource = await readModule(EDIT_SOURCE);
  const loadSource = await readModule(LOAD_SOURCE);
  const referenced = new Set([
    ...keyClosure(familiesSource),
    ...keyClosure(familyModel),
    ...modelKeyLiterals(editModel),
    ...keyClosure(loadSource),
    ...modelKeyLiterals(await readModule(LOAD_MODEL)),
  ]);
  for (const key of referenced) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} empty ${key}`);
    }
  }
});

test('the panel stylesheets stay scoped, wrap in a narrow tray and keep 22px targets', async () => {
  for (const [file, root] of [
    [FAMILIES_CSS, '.bim-families'],
    [LOAD_CSS, '.bim-load-family'],
  ]) {
    const css = await readModule(file);
    assert.doesNotMatch(css, CJK, `${file}: CJK`);
    assert.doesNotMatch(css, PRODUCT, `${file}: product name`);
    assert.doesNotMatch(css, /url\(\s*["']?https?:/, `${file}: hotlinked asset`);
    const rules = cssRules(css);
    assert.ok(rules.length > 0, `${file}: has rules`);
    for (const entry of rules) {
      for (const part of entry.selector.split(',')) {
        assert.ok(
          part.trim().startsWith(root),
          `${file}: selector escaped ${root}: ${part.trim()}`,
        );
      }
    }
    // Any fixed width wider than the ~274px inner tray column must also cap
    // itself at 100% so the panel cannot overflow the narrow dock.
    for (const entry of rules) {
      const width = /(?:^|;)\s*width:\s*([\d.]+)rem/.exec(entry.body);
      if (width === null) continue;
      if (Number(width[1]) * 16 <= 274) continue;
      assert.match(entry.body, /max-width:\s*100%/, `${file}: ${width[1]}rem needs max-width:100%`);
    }
  }

  const familiesCss = await readModule(FAMILIES_CSS);
  // The compact 21px field is the existing dock contract (pinned elsewhere);
  // the clickable type pick button meets the 22px touch target and the shared
  // dock action buttons keep their 24px minimum.
  const dockCss = await readModule('domains/bim/dock.css');
  const action = declarations(dockCss, '.bim-dock .concept-panel__action');
  assert.ok(px(action['min-height'], 'action', 'min-height') >= 22, 'action height');
  const pick = declarations(familiesCss, '.bim-families__pick');
  assert.ok(px(pick['min-height'], 'pick', 'min-height') >= 22, 'pick height');
  assert.equal(pick['min-width'], '0');
  assert.equal(pick['overflow-wrap'], 'anywhere');
  assert.match(familiesCss, /\.bim-families__pick:focus-visible/);
  const summary = declarations(familiesCss, '.bim-families__params summary');
  assert.ok(px(summary['min-height'], 'params summary', 'min-height') >= 22);
  assert.equal(declarations(familiesCss, '.bim-families__family')['min-width'], '0');
  assert.equal(declarations(familiesCss, '.bim-families__name')['overflow-wrap'], 'anywhere');
  assert.equal(declarations(familiesCss, '.bim-families__meta')['overflow-wrap'], 'anywhere');
  assert.equal(declarations(familiesCss, '.bim-families__error')['overflow-wrap'], 'anywhere');
  assert.equal(declarations(familiesCss, '.bim-families__empty')['overflow-wrap'], 'anywhere');
  assert.equal(declarations(familiesCss, '.bim-families__param-name')['overflow-wrap'], 'anywhere');
  assert.equal(declarations(familiesCss, '.bim-families__param-value')['overflow-wrap'], 'anywhere');
  const fields = declarations(familiesCss, '.bim-families__edit-fields');
  assert.equal(fields['grid-template-columns'], 'minmax(0, 1fr) minmax(0, 1fr)');
  assert.equal(fields['min-width'], '0');
  assert.equal(declarations(familiesCss, '.bim-families__edit-field')['min-width'], '0');
  assert.equal(declarations(familiesCss, '.bim-families__edit-field')['max-width'], '100%');
  assert.equal(declarations(familiesCss, '.bim-families__edit-input')['max-width'], '100%');
  assert.equal(declarations(familiesCss, '.bim-families__edit-actions')['flex-wrap'], 'wrap');
  assert.equal(declarations(familiesCss, '.bim-families__manage')['min-width'], '0');
  assert.equal(declarations(familiesCss, '.bim-families__manage-field')['min-width'], '0');
  assert.equal(declarations(familiesCss, '.bim-families__manage-field')['max-width'], '100%');
  assert.equal(declarations(familiesCss, '.bim-families__manage-actions')['flex-wrap'], 'wrap');
  // The existing compact input height is preserved (no restyle of the dock).
  assert.equal(declarations(familiesCss, '.bim-families__edit-input')['height'], '21px');

  const loadCss = await readModule(LOAD_CSS);
  assert.equal(declarations(loadCss, '.bim-load-family')['min-width'], '0');
  assert.equal(declarations(loadCss, '.bim-load-family__fields')['flex-wrap'], 'wrap');
  assert.equal(declarations(loadCss, '.bim-load-family__fields')['min-width'], '0');
  const loadField = declarations(loadCss, '.bim-load-family__field');
  assert.equal(loadField['min-width'], '0');
  assert.equal(loadField['max-width'], '100%');
  const loadPath = declarations(loadCss, '.bim-load-family__path');
  assert.equal(loadPath.width, '14rem');
  assert.equal(loadPath['min-width'], '0');
  assert.equal(loadPath['max-width'], '100%');
  const loadType = declarations(loadCss, '.bim-load-family__type');
  assert.equal(loadType.width, '10rem');
  assert.equal(loadType['min-width'], '0');
  assert.equal(loadType['max-width'], '100%');
  assert.equal(declarations(loadCss, '.bim-load-family__actions')['flex-wrap'], 'wrap');
  assert.equal(declarations(loadCss, '.bim-load-family__error')['overflow-wrap'], 'anywhere');
});
