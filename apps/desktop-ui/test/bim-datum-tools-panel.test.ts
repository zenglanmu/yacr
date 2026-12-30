// The BIM datum-and-scope panel: pure command construction + component source
// contract. The host owns the reference geometry, the document semantics and
// every semantic refusal; these tests pin only the line the panel emits per
// group, the input gates, the scope-box name contract and the source-level
// facts a UI edit could otherwise break.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  DATUM_NAME_MAX_CHARS,
  DATUM_TOOLS_INVALID_KEY,
  datumName,
  isSignedDecimal,
  projectBasePointCommand,
  projectBasePointInputError,
  scopeBoxCommand,
  scopeBoxInputError,
  scopeCropCommand,
  scopeCropInputError,
  sectionBoxCommand,
  sectionBoxInputError,
  surveyPointCommand,
  surveyPointInputError,
} from '../src/domains/bim/datum-tools-model.ts';
import { readModule } from './helpers.ts';

const BAD_DECIMALS = [
  '', '   ', 'NaN', 'Infinity', '-Infinity', '1e3', '1E3', '1e-3', '.5', '1.',
  '--1', '1 2', '0x10', '1,5', '1_000', '\u0000', '\n', '\t', '9'.repeat(400),
];

const PANEL_KEYS = [
  'bim.datumtools.title',
  'bim.datumtools.hint',
  'bim.datumtools.name',
  'bim.datumtools.crop_name',
  'bim.datumtools.z1',
  'bim.datumtools.z2',
  'bim.datumtools.invalid',
];

const REUSED_KEYS = [
  'bim.openingtools.x',
  'bim.openingtools.y',
  'bim.openingtools.z',
  'bim.annotationtools.apply',
  'bim.annotationtools.x1',
  'bim.annotationtools.y1',
  'bim.annotationtools.x2',
  'bim.annotationtools.y2',
  'bim.item.project_base_point',
  'bim.item.survey_point',
  'bim.item.scope_box',
  'bim.item.section_box',
  'bim.item.scope_crop',
];

test('signed decimal validation matches the grammar and rejects non-finite text', () => {
  for (const good of ['0', '1', '+1', '-1', '-1.25', '+0.5', '0001.50', '-0', '999999.999']) {
    assert.equal(isSignedDecimal(good), true, JSON.stringify(good));
  }
  for (const bad of BAD_DECIMALS) {
    assert.equal(isSignedDecimal(bad), false, JSON.stringify(bad));
  }
  for (const bad of ['+', '-', '.', '1.2.3', '--0.5', '+ 1', '1\r']) {
    assert.equal(isSignedDecimal(bad), false, JSON.stringify(bad));
  }
});

test('project base point emits PROJECTBASEPOINT <x> <y> <z>', () => {
  assert.equal(
    projectBasePointCommand({ x: '0', y: '1', z: '-2.5' }),
    'PROJECTBASEPOINT 0 1 -2.5',
  );
  assert.equal(
    projectBasePointCommand({ x: ' 10 ', y: ' -20.5 ', z: ' +30.25 ' }),
    'PROJECTBASEPOINT 10 -20.5 +30.25',
  );
  assert.equal(
    projectBasePointCommand({ x: '-100.25', y: '-0.5', z: '+0' }),
    'PROJECTBASEPOINT -100.25 -0.5 +0',
  );
  const base = { x: '1', y: '2', z: '3' };
  for (const field of ['x', 'y', 'z']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(
        projectBasePointCommand({ ...base, [field]: bad }),
        null,
        `${field}=${JSON.stringify(bad)}`,
      );
    }
  }
});

test('survey point emits SURVEYPOINT <x> <y> <z>', () => {
  assert.equal(
    surveyPointCommand({ x: '1.5', y: '-2', z: '+4.25' }),
    'SURVEYPOINT 1.5 -2 +4.25',
  );
  assert.equal(
    surveyPointCommand({ x: ' -0 ', y: ' 0.5 ', z: ' -10.25 ' }),
    'SURVEYPOINT -0 0.5 -10.25',
  );
  const base = { x: '1', y: '2', z: '3' };
  for (const field of ['x', 'y', 'z']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(
        surveyPointCommand({ ...base, [field]: bad }),
        null,
        `${field}=${JSON.stringify(bad)}`,
      );
    }
  }
});

test('scope box emits SCOPEBOX <x1> <y1> <x2> <y2> [name] with positive plan extents', () => {
  assert.equal(
    scopeBoxCommand({ x1: '0', y1: '0', x2: '10', y2: '5', name: '' }),
    'SCOPEBOX 0 0 10 5',
  );
  assert.equal(
    scopeBoxCommand({ x1: ' 10 ', y1: ' -20.5 ', x2: ' -30 ', y2: ' 40.25 ', name: '   ' }),
    'SCOPEBOX 10 -20.5 -30 40.25',
    'blank-only name omits the trailing name and corner order is preserved',
  );
  assert.equal(
    scopeBoxCommand({ x1: '-100.25', y1: '-0.5', x2: '+0', y2: '0.25', name: ' Zone A ' }),
    'SCOPEBOX -100.25 -0.5 +0 0.25 Zone A',
  );
  // Internal whitespace runs collapse to one space, matching the host
  // SCOPEBOX parser joining the remaining tokens (and the exact-name
  // SCOPECROP lookup); leading/trailing whitespace is trimmed.
  assert.equal(
    scopeBoxCommand({ x1: '0', y1: '0', x2: '1', y2: '1', name: '  Box  One  ' }),
    'SCOPEBOX 0 0 1 1 Box One',
  );
  const base = { x1: '0', y1: '0', x2: '10', y2: '5', name: '' };
  for (const field of ['x1', 'y1', 'x2', 'y2']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(
        scopeBoxCommand({ ...base, [field]: bad }),
        null,
        `${field}=${JSON.stringify(bad)}`,
      );
    }
  }
  // Zero width or zero height is refused, compared numerically (so `0` and
  // `-0`, or `1.0` and `1`, count as equal).
  for (const [x1, x2] of [['1', '1'], ['0', '-0'], ['1.0', '1'], ['-2.5', '-2.50']]) {
    assert.equal(scopeBoxCommand({ ...base, x1, x2 }), null, `x ${x1}/${x2} must be zero width`);
  }
  for (const [y1, y2] of [['1', '1'], ['0', '-0'], ['1.0', '1'], ['-2.5', '-2.50']]) {
    assert.equal(scopeBoxCommand({ ...base, y1, y2 }), null, `y ${y1}/${y2} must be zero height`);
  }
  assert.equal(
    scopeBoxCommand({ ...base, x1: '10', x2: '-10', y1: '5', y2: '-5' }),
    'SCOPEBOX 10 5 -10 -5',
    'reversed corners are valid',
  );
});

test('scope box name contract: 1..=64 characters, spaces allowed, control characters refused', () => {
  assert.equal(DATUM_NAME_MAX_CHARS, 64);
  assert.equal(datumName('Zone A'), 'Zone A');
  assert.equal(datumName('  Zone A  '), 'Zone A');
  assert.equal(datumName('a'.repeat(64)), 'a'.repeat(64));
  assert.equal(datumName('a'.repeat(65)), null);
  assert.equal(datumName('😀'.repeat(64)), '😀'.repeat(64), '64 astral characters fit');
  assert.equal(datumName('😀'.repeat(65)), null, '65 astral characters are too long');
  for (const bad of [
    '', '   ', '\t\n', 'A\u0000B', '\u0000', 'A\u001fB', '\u007f', 'A\u0080B', 'A\u009fB',
    'A\tB', 'A\nB', 'A\rB',
  ]) {
    assert.equal(datumName(bad), null, JSON.stringify(bad));
  }
  // The same contract gates the optional SCOPEBOX name once it is non-blank.
  const base = { x1: '0', y1: '0', x2: '1', y2: '1' };
  assert.equal(scopeBoxCommand({ ...base, name: 'a'.repeat(64) }), `SCOPEBOX 0 0 1 1 ${'a'.repeat(64)}`);
  assert.equal(scopeBoxCommand({ ...base, name: 'a'.repeat(65) }), null);
  assert.equal(scopeBoxCommand({ ...base, name: '😀'.repeat(65) }), null);
  for (const bad of ['A\u0000B', 'A\u001fB', '\u007f', 'A\u0080B', 'A\u009fB', 'A\tB', 'A\nB']) {
    assert.equal(scopeBoxCommand({ ...base, name: bad }), null, JSON.stringify(bad));
  }
  assert.equal(scopeBoxCommand({ ...base, name: '   ' }), 'SCOPEBOX 0 0 1 1', 'blank-only name omits it');
});

test('section box emits SECTIONBOX <x1> <y1> <z1> <x2> <y2> <z2> with positive thickness on every axis', () => {
  assert.equal(
    sectionBoxCommand({ x1: '0', y1: '1', z1: '-2.5', x2: '10', y2: '+4', z2: '30.25' }),
    'SECTIONBOX 0 1 -2.5 10 +4 30.25',
  );
  assert.equal(
    sectionBoxCommand({ x1: ' 1 ', y1: ' -2 ', z1: ' 3 ', x2: ' -4 ', y2: ' 5 ', z2: ' -6 ' }),
    'SECTIONBOX 1 -2 3 -4 5 -6',
  );
  const base = { x1: '0', y1: '0', z1: '0', x2: '1', y2: '1', z2: '1' };
  for (const field of ['x1', 'y1', 'z1', 'x2', 'y2', 'z2']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(
        sectionBoxCommand({ ...base, [field]: bad }),
        null,
        `${field}=${JSON.stringify(bad)}`,
      );
    }
  }
  // Any zero-thickness axis is refused, compared numerically.
  for (const [x1, x2] of [['1', '1'], ['0', '-0'], ['1.0', '1'], ['-2.5', '-2.50']]) {
    assert.equal(sectionBoxCommand({ ...base, x1, x2 }), null, `x ${x1}/${x2} must be zero thickness`);
  }
  for (const [y1, y2] of [['1', '1'], ['0', '-0'], ['1.0', '1'], ['-2.5', '-2.50']]) {
    assert.equal(sectionBoxCommand({ ...base, y1, y2 }), null, `y ${y1}/${y2} must be zero thickness`);
  }
  for (const [z1, z2] of [['1', '1'], ['0', '-0'], ['1.0', '1'], ['-2.5', '-2.50']]) {
    assert.equal(sectionBoxCommand({ ...base, z1, z2 }), null, `z ${z1}/${z2} must be zero thickness`);
  }
  assert.equal(
    sectionBoxCommand({ ...base, x1: '10', x2: '-10', y1: '5', y2: '-5', z1: '3', z2: '-3' }),
    'SECTIONBOX 10 5 3 -10 -5 -3',
    'reversed corners are valid',
  );
});

test('scope crop emits SCOPECROP <name...> with a trimmed 1..=64-character name', () => {
  assert.equal(scopeCropCommand({ name: 'Zone A' }), 'SCOPECROP Zone A');
  assert.equal(scopeCropCommand({ name: '  Zone A  ' }), 'SCOPECROP Zone A');
  assert.equal(scopeCropCommand({ name: 'a'.repeat(64) }), `SCOPECROP ${'a'.repeat(64)}`);
  assert.equal(scopeCropCommand({ name: '😀'.repeat(64) }), `SCOPECROP ${'😀'.repeat(64)}`);
  for (const bad of [
    '', '   ', 'a'.repeat(65), '😀'.repeat(65), 'A\u0000B', 'A\u001fB', '\u007f', 'A\u0080B',
    'A\u009fB', 'A\tB', 'A\nB', 'A\rB',
  ]) {
    assert.equal(scopeCropCommand({ name: bad }), null, JSON.stringify(bad));
  }
});

test('each datum/scope group is quiet when empty and reports the shared invalid key', () => {
  assert.equal(DATUM_TOOLS_INVALID_KEY, 'bim.datumtools.invalid');

  const emptyPoint = { x: '', y: '', z: '' };
  assert.equal(projectBasePointInputError(emptyPoint), null);
  assert.equal(surveyPointInputError(emptyPoint), null);
  assert.equal(projectBasePointInputError({ ...emptyPoint, x: '1' }), DATUM_TOOLS_INVALID_KEY);
  assert.equal(projectBasePointInputError({ x: '1', y: '2', z: '3' }), null);
  assert.equal(projectBasePointInputError({ x: 'NaN', y: '2', z: '3' }), DATUM_TOOLS_INVALID_KEY);
  assert.equal(surveyPointInputError({ ...emptyPoint, z: '-1' }), DATUM_TOOLS_INVALID_KEY);
  assert.equal(surveyPointInputError({ x: '1', y: '2', z: '3' }), null);
  assert.equal(surveyPointInputError({ x: '1', y: 'Infinity', z: '3' }), DATUM_TOOLS_INVALID_KEY);

  const emptyScope = { x1: '', y1: '', x2: '', y2: '', name: '' };
  assert.equal(scopeBoxInputError(emptyScope), null);
  assert.equal(scopeBoxInputError({ ...emptyScope, name: '   ' }), null, 'blank name is still an empty group');
  assert.equal(scopeBoxInputError({ ...emptyScope, x1: '1' }), DATUM_TOOLS_INVALID_KEY);
  assert.equal(scopeBoxInputError({ ...emptyScope, name: 'Zone A' }), DATUM_TOOLS_INVALID_KEY);
  assert.equal(
    scopeBoxInputError({ x1: '0', y1: '0', x2: '1', y2: '1', name: '' }),
    null,
  );
  assert.equal(
    scopeBoxInputError({ x1: '0', y1: '0', x2: '0', y2: '1', name: '' }),
    DATUM_TOOLS_INVALID_KEY,
  );
  assert.equal(
    scopeBoxInputError({ x1: '0', y1: '0', x2: '1', y2: '1', name: 'a'.repeat(65) }),
    DATUM_TOOLS_INVALID_KEY,
  );

  const emptySection = { x1: '', y1: '', z1: '', x2: '', y2: '', z2: '' };
  assert.equal(sectionBoxInputError(emptySection), null);
  assert.equal(sectionBoxInputError({ ...emptySection, y2: '1' }), DATUM_TOOLS_INVALID_KEY);
  assert.equal(
    sectionBoxInputError({ x1: '0', y1: '0', z1: '0', x2: '1', y2: '1', z2: '1' }),
    null,
  );
  assert.equal(
    sectionBoxInputError({ x1: '0', y1: '0', z1: '1', x2: '1', y2: '1', z2: '1' }),
    DATUM_TOOLS_INVALID_KEY,
  );
  assert.equal(
    sectionBoxInputError({ x1: '1e2', y1: '0', z1: '0', x2: '1', y2: '1', z2: '1' }),
    DATUM_TOOLS_INVALID_KEY,
  );

  const emptyCrop = { name: '' };
  assert.equal(scopeCropInputError(emptyCrop), null);
  assert.equal(scopeCropInputError({ name: '   ' }), null, 'blank-only name is still an empty group');
  assert.equal(scopeCropInputError({ name: 'Zone A' }), null);
  assert.equal(scopeCropInputError({ name: 'a'.repeat(65) }), DATUM_TOOLS_INVALID_KEY);
  assert.equal(scopeCropInputError({ name: 'A\u0000B' }), DATUM_TOOLS_INVALID_KEY);
});

test('the panel dispatches each group through useShell and uses the contracted i18n keys', async () => {
  const source = await readModule('domains/bim/BimDatumTools.tsx');
  assert.match(source, /export function BimDatumToolsBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  // Every group builds its own command from the model and dispatches it on the
  // one command funnel; each button is gated by its own group's command.
  assert.match(source, /projectBasePointCommand\(projectInput\)/);
  assert.match(source, /surveyPointCommand\(surveyInput\)/);
  assert.match(source, /scopeBoxCommand\(scopeInput\)/);
  assert.match(source, /sectionBoxCommand\(sectionInput\)/);
  assert.match(source, /scopeCropCommand\(cropInput\)/);
  assert.match(source, /shell\.runCommand\(projectCommand\)/);
  assert.match(source, /shell\.runCommand\(surveyCommand\)/);
  assert.match(source, /shell\.runCommand\(scopeCommand\)/);
  assert.match(source, /shell\.runCommand\(sectionCommand\)/);
  assert.match(source, /shell\.runCommand\(cropCommand\)/);
  assert.match(source, /disabled=\{projectCommand === null\}/);
  assert.match(source, /disabled=\{surveyCommand === null\}/);
  assert.match(source, /disabled=\{scopeCommand === null\}/);
  assert.match(source, /disabled=\{sectionCommand === null\}/);
  assert.match(source, /disabled=\{cropCommand === null\}/);
  assert.match(source, /projectBasePointInputError\(projectInput\)/);
  assert.match(source, /surveyPointInputError\(surveyInput\)/);
  assert.match(source, /scopeBoxInputError\(scopeInput\)/);
  assert.match(source, /sectionBoxInputError\(sectionInput\)/);
  assert.match(source, /scopeCropInputError\(cropInput\)/);
  for (const key of PANEL_KEYS) {
    assert.ok(source.includes(`'${key}'`), `panel uses ${key}`);
  }
  // Only the contracted new keys appear in the component; the invalid key lives
  // in the model and is rendered through `t(error)`.
  const referenced = new Set(
    [...source.matchAll(/bim\.datumtools\.[a-z0-9_]+/g)].map(match => match[0]),
  );
  assert.deepEqual([...referenced].sort(), [...PANEL_KEYS].sort());
  for (const key of REUSED_KEYS) {
    assert.ok(source.includes(`'${key}'`), `panel reuses ${key}`);
  }
  assert.match(source, /t\(projectError\)/);
  assert.match(source, /t\(surveyError\)/);
  assert.match(source, /t\(scopeError\)/);
  assert.match(source, /t\(sectionError\)/);
  assert.match(source, /t\(cropError\)/);
  assert.match(source, /t\('bim\.item\.project_base_point'\)/);
  assert.match(source, /t\('bim\.item\.survey_point'\)/);
  assert.match(source, /t\('bim\.item\.scope_box'\)/);
  assert.match(source, /t\('bim\.item\.section_box'\)/);
  assert.match(source, /t\('bim\.item\.scope_crop'\)/);
  assert.match(source, /t\('bim\.openingtools\.x'\)/);
  assert.match(source, /t\('bim\.openingtools\.y'\)/);
  assert.match(source, /t\('bim\.openingtools\.z'\)/);
  assert.match(source, /t\('bim\.annotationtools\.apply'\)/);
  assert.match(source, /t\('bim\.annotationtools\.x1'\)/);
  assert.match(source, /t\('bim\.annotationtools\.y1'\)/);
  assert.match(source, /t\('bim\.annotationtools\.x2'\)/);
  assert.match(source, /t\('bim\.annotationtools\.y2'\)/);
  assert.match(source, /bim-datumtools__group--scope/);
  assert.match(source, /bim-datumtools__group--section/);
  assert.match(source, /bim-datumtools__group--crop/);
  const model = await readModule('domains/bim/datum-tools-model.ts');
  assert.ok(model.includes("'bim.datumtools.invalid'"));
  assert.ok(model.includes('DATUM_TOOLS_INVALID_KEY'));
  assert.ok(model.includes('DATUM_NAME_MAX_CHARS'));
  // No hard-coded copy, no product name, no shell status write and no local
  // I/O or claimed outcome; the host's command status owns the result.
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /AutoCAD|2024|SolidWorks|SketchUp|Revit/i);
  assert.doesNotMatch(source, /shell\.status/);
  assert.doesNotMatch(source, /invoke\(|fetch\(|readFile|pickFile|XMLHttpRequest|writeFile/);
  // The component imports the model and stylesheet with explicit extensions.
  assert.match(source, /from '\.\/datum-tools-model\.ts'/);
  assert.match(source, /import '\.\/datum-tools\.css'/);
  // The model is pure: no imports, no I/O and no localized copy.
  assert.doesNotMatch(model, /from ['"]/);
  assert.doesNotMatch(model, /invoke\(|fetch\(|readFile|XMLHttpRequest|writeFile/);
  assert.doesNotMatch(model, /[\u4e00-\u9fff]/);
  // The CSS is scoped to the panel root.
  const css = await readModule('domains/bim/datum-tools.css');
  assert.match(css, /\.bim-datumtools\b/);
  assert.match(css, /\.bim-datumtools__group--section\b/);
  assert.match(css, /\.bim-datumtools__field--name\b/);
  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = withoutComments
    .split('}')
    .map(chunk => chunk.split('{')[0].trim())
    .filter(Boolean);
  assert.ok(selectors.length > 0);
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith('.bim-datumtools'), `unscoped selector: ${part.trim()}`);
    }
  }
});
