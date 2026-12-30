// The BIM placement-tables panel: pure command construction + component source
// contract. The host owns the table geometry, the placement semantics and every
// refusal; these tests pin only the line the panel emits, the input gates and
// the source-level facts a UI edit could otherwise break.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  PLACEMENT_TABLES_INVALID_KEY,
  PLACEMENT_TABLES_TITLE_INVALID_KEY,
  isSignedDecimalText,
  legendPlacementCommand,
  normalizedPlacementTitle,
  placementTablesInputError,
  schedulePlacementCommand,
} from '../src/domains/bim/placement-tables-model.ts';
import { readModule } from './helpers.ts';

const BAD_DECIMALS = [
  '', '   ', 'NaN', 'Infinity', '-Infinity', '1e3', '1E3', '.5', '1.', '--1',
  '1 2', '0x10', '1,5', '1_000', '\u0000', '\n', '\t', '9'.repeat(400),
];

test('signed decimal validation matches the grammar and rejects non-finite text', () => {
  for (const good of ['0', '1', '+1', '-1', '-1.25', '+0.5', '0001.50', '-0']) {
    assert.equal(isSignedDecimalText(good), true, JSON.stringify(good));
  }
  for (const bad of BAD_DECIMALS) {
    assert.equal(isSignedDecimalText(bad), false, JSON.stringify(bad));
  }
});

test('the schedule button emits SCHEDULE <x> <y> [title] with the title appended only when non-empty', () => {
  assert.equal(
    schedulePlacementCommand({ x: '10', y: '20', title: '' }),
    'SCHEDULE 10 20',
  );
  assert.equal(
    schedulePlacementCommand({ x: '-5.5', y: '+7', title: '   ' }),
    'SCHEDULE -5.5 +7',
    'a whitespace-only title is omitted',
  );
  assert.equal(
    schedulePlacementCommand({ x: ' 1 ', y: ' 2 ', title: '  Wall Schedule  ' }),
    'SCHEDULE 1 2 Wall Schedule',
  );
  assert.equal(
    schedulePlacementCommand({ x: '1', y: '2', title: 'Level 1 Schedule' }),
    'SCHEDULE 1 2 Level 1 Schedule',
    'the title may contain spaces and stays after both numeric tokens',
  );
  assert.equal(
    schedulePlacementCommand({ x: '1', y: '2', title: '100 200' }),
    'SCHEDULE 1 2 100 200',
    'a numeric title does not displace the x/y tokens',
  );
  // The legend button shares the same grammar and title rules.
  assert.equal(legendPlacementCommand({ x: '10', y: '20', title: '' }), 'LEGEND 10 20');
  assert.equal(
    legendPlacementCommand({ x: '-5.5', y: '+7', title: '  Color Legend  ' }),
    'LEGEND -5.5 +7 Color Legend',
  );
  assert.equal(
    legendPlacementCommand({ x: '1', y: '2', title: 'Level 1 Legend' }),
    'LEGEND 1 2 Level 1 Legend',
  );
});

test('both commands refuse unusable coordinates and illegal title characters', () => {
  const base = { x: '10', y: '20', title: 'Table' };
  for (const field of ['x', 'y']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(schedulePlacementCommand({ ...base, [field]: bad }), null, `SCHEDULE ${field}=${JSON.stringify(bad)}`);
      assert.equal(legendPlacementCommand({ ...base, [field]: bad }), null, `LEGEND ${field}=${JSON.stringify(bad)}`);
    }
  }
  for (const bad of ['\u0000', 'Bad\nTitle', 'Bad\tTitle', 'Bad\rTitle', '\u007f', '\u009f', 'A\u001fB']) {
    assert.equal(schedulePlacementCommand({ ...base, title: bad }), null, `SCHEDULE title=${JSON.stringify(bad)}`);
    assert.equal(legendPlacementCommand({ ...base, title: bad }), null, `LEGEND title=${JSON.stringify(bad)}`);
  }
  // A blank optional title is valid (the bracket is optional), never a refusal.
  assert.equal(normalizedPlacementTitle('  Level 1  '), 'Level 1');
  assert.equal(normalizedPlacementTitle('   '), '');
  assert.equal(normalizedPlacementTitle('Bad\nTitle'), null);
});

test('the invalid key gate distinguishes coordinates from an illegal title', () => {
  assert.equal(placementTablesInputError({ x: '', y: '', title: '' }), null, 'quiet before typing');
  assert.equal(placementTablesInputError({ x: '1', y: '', title: '' }), PLACEMENT_TABLES_INVALID_KEY);
  assert.equal(placementTablesInputError({ x: '', y: '', title: 'Schedule' }), PLACEMENT_TABLES_INVALID_KEY);
  assert.equal(placementTablesInputError({ x: 'NaN', y: '2', title: '' }), PLACEMENT_TABLES_INVALID_KEY);
  assert.equal(placementTablesInputError({ x: '1', y: 'Infinity', title: 'Schedule' }), PLACEMENT_TABLES_INVALID_KEY);
  assert.equal(
    placementTablesInputError({ x: '1', y: '2', title: 'Bad\u0000Title' }),
    PLACEMENT_TABLES_TITLE_INVALID_KEY,
  );
  assert.equal(placementTablesInputError({ x: '1', y: '2', title: 'Level 1' }), null);
  assert.equal(placementTablesInputError({ x: '-1.5', y: '+2', title: '   ' }), null);
  assert.equal(PLACEMENT_TABLES_INVALID_KEY, 'bim.placement.tables.invalid');
  assert.equal(PLACEMENT_TABLES_TITLE_INVALID_KEY, 'bim.placement.tables.title_invalid');
});

test('the panel dispatches both placement buttons through useShell and uses the contracted i18n keys', async () => {
  const source = await readModule('domains/bim/BimPlacementTables.tsx');
  assert.match(source, /export function BimPlacementTablesBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  // Each button builds its own command from the model and dispatches it on the
  // one command funnel, gated by its own command.
  assert.match(source, /schedulePlacementCommand\(input\)/);
  assert.match(source, /legendPlacementCommand\(input\)/);
  assert.match(source, /shell\.runCommand\(scheduleCommand\)/);
  assert.match(source, /shell\.runCommand\(legendCommand\)/);
  assert.match(source, /disabled=\{scheduleCommand === null\}/);
  assert.match(source, /disabled=\{legendCommand === null\}/);
  for (const key of [
    'bim.placement.tables.hint',
    'bim.placement.tables.x',
    'bim.placement.tables.y',
    'bim.placement.tables.title_field',
    'bim.placement.tables.schedule',
    'bim.placement.tables.legend',
  ]) {
    assert.match(source, new RegExp(key.replace(/\./g, '\\.')));
  }
  // The invalid copy lives in the model and is rendered through `t(error)`.
  assert.match(source, /t\(error\)/);
  const model = await readModule('domains/bim/placement-tables-model.ts');
  assert.ok(model.includes("'bim.placement.tables.invalid'"));
  assert.ok(model.includes("'bim.placement.tables.title_invalid'"));
  // No hard-coded copy, no product name, no shell status write and no local
  // I/O or claimed outcome; the host's command status owns the result.
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /AutoCAD|2024|SolidWorks|SketchUp|Revit/i);
  assert.doesNotMatch(source, /shell\.status/);
  assert.doesNotMatch(source, /invoke\(|fetch\(|readFile|pickFile|XMLHttpRequest/);
  // The model is pure: no imports, no I/O and no localized copy.
  assert.doesNotMatch(model, /from ['"]/);
  assert.doesNotMatch(model, /invoke\(|fetch\(|readFile|XMLHttpRequest/);
  assert.doesNotMatch(model, /[\u4e00-\u9fff]/);
  // The CSS is scoped to the panel root.
  const css = await readModule('domains/bim/placement-tables.css');
  assert.match(css, /\.bim-placement-tables\b/);
  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = withoutComments
    .split('}')
    .map(chunk => chunk.split('{')[0].trim())
    .filter(Boolean);
  assert.ok(selectors.length > 0);
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith('.bim-placement-tables'), `unscoped selector: ${part.trim()}`);
    }
  }
});
