// The BIM placement-tables panel: pure command construction + component source
// contract. The host owns the table geometry, the placement semantics and every
// refusal; these tests pin only the line the panel emits, the input gates and
// the source-level facts a UI edit could otherwise break.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  LEGEND_REFRESH_NAME_MAX_CHARS,
  PLACEMENT_TABLES_INVALID_KEY,
  PLACEMENT_TABLES_LEGEND_REFRESH_INVALID_KEY,
  PLACEMENT_TABLES_REFRESH_INVALID_KEY,
  PLACEMENT_TABLES_TITLE_INVALID_KEY,
  SCHEDULE_REFRESH_NAME_MAX_CHARS,
  isSignedDecimalText,
  legendPlacementCommand,
  legendRefreshCommand,
  legendRefreshInputError,
  normalizedPlacementTitle,
  normalizedLegendName,
  normalizedScheduleName,
  placementTablesInputError,
  scheduleRefreshCommand,
  scheduleRefreshInputError,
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
  assert.match(css, /\.bim-placement-tables__refresh\b/);
  assert.match(css, /\.bim-placement-tables__legend-refresh\b/);
  assert.match(css, /\.bim-placement-tables__name\b/);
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

test('the refresh button emits SCHEDULEREFRESH <trimmed name> for a 1..=64 code-point schedule name', () => {
  assert.equal(scheduleRefreshCommand('Level 1'), 'SCHEDULEREFRESH Level 1');
  assert.equal(scheduleRefreshCommand('  Level 1  '), 'SCHEDULEREFRESH Level 1');
  assert.equal(
    scheduleRefreshCommand('Wall   Schedule'),
    'SCHEDULEREFRESH Wall   Schedule',
    'inner spaces belong to the name and no quotes are added',
  );
  assert.equal(
    scheduleRefreshCommand('  Wall Schedule  '),
    'SCHEDULEREFRESH Wall Schedule',
    'only the edges are trimmed',
  );
  assert.equal(scheduleRefreshCommand('mySchedule'), 'SCHEDULEREFRESH mySchedule');
  assert.equal(scheduleRefreshCommand('MYSCHEDULE'), 'SCHEDULEREFRESH MYSCHEDULE');
  const max = 'a'.repeat(SCHEDULE_REFRESH_NAME_MAX_CHARS);
  assert.equal(SCHEDULE_REFRESH_NAME_MAX_CHARS, 64);
  assert.equal(scheduleRefreshCommand(max), `SCHEDULEREFRESH ${max}`);
  assert.equal(
    scheduleRefreshCommand(`  ${max}  `),
    `SCHEDULEREFRESH ${max}`,
    'padding around a full-length name still trims to 64 code points',
  );
  assert.equal(normalizedScheduleName('  Level 2  '), 'Level 2');
  assert.equal(normalizedScheduleName('Plan   Level 2'), 'Plan   Level 2');
  assert.equal(
    normalizedScheduleName('\u56fe'.repeat(SCHEDULE_REFRESH_NAME_MAX_CHARS)),
    '\u56fe'.repeat(SCHEDULE_REFRESH_NAME_MAX_CHARS),
  );
  assert.equal(
    normalizedScheduleName('\u{1F600}'.repeat(SCHEDULE_REFRESH_NAME_MAX_CHARS)),
    '\u{1F600}'.repeat(SCHEDULE_REFRESH_NAME_MAX_CHARS),
  );
});

test('the refresh command refuses blank, over-long and control-character names', () => {
  const bad = [
    '',
    '   ',
    '\t\n',
    'a'.repeat(SCHEDULE_REFRESH_NAME_MAX_CHARS + 1),
    '\u56fe'.repeat(SCHEDULE_REFRESH_NAME_MAX_CHARS + 1),
    '\u{1F600}'.repeat(SCHEDULE_REFRESH_NAME_MAX_CHARS + 1),
    '\u0000',
    'Bad\nName',
    'Bad\tName',
    'Bad\rName',
    '\u007f',
    '\u0080',
    '\u009f',
    'A\u001fB',
    'A\u0000B',
  ];
  for (const name of bad) {
    assert.equal(scheduleRefreshCommand(name), null, JSON.stringify(name));
    assert.equal(normalizedScheduleName(name), null, JSON.stringify(name));
  }
});

test('the refresh name error gate reports the refresh invalid key for every unusable name', () => {
  assert.equal(scheduleRefreshInputError('Level 1'), null);
  assert.equal(scheduleRefreshInputError('  Level 1  '), null);
  assert.equal(scheduleRefreshInputError(''), PLACEMENT_TABLES_REFRESH_INVALID_KEY);
  assert.equal(scheduleRefreshInputError('   '), PLACEMENT_TABLES_REFRESH_INVALID_KEY);
  assert.equal(scheduleRefreshInputError('Bad\nName'), PLACEMENT_TABLES_REFRESH_INVALID_KEY);
  assert.equal(
    scheduleRefreshInputError('a'.repeat(SCHEDULE_REFRESH_NAME_MAX_CHARS + 1)),
    PLACEMENT_TABLES_REFRESH_INVALID_KEY,
  );
  assert.equal(PLACEMENT_TABLES_REFRESH_INVALID_KEY, 'bim.placement.tables.refresh_invalid');
});

test('the panel adds the refresh schedule group with a gated dispatch and the refresh keys', async () => {
  const source = await readModule('domains/bim/BimPlacementTables.tsx');
  const model = await readModule('domains/bim/placement-tables-model.ts');
  // The refresh input owns its text state and builds its command from it.
  assert.match(source, /const \[refreshName, setRefreshName\] = useState\(''\)/);
  assert.match(source, /value=\{refreshName\}/);
  assert.match(source, /setRefreshName\(event\.currentTarget\.value\)/);
  assert.match(source, /scheduleRefreshCommand\(refreshName\)/);
  assert.match(source, /scheduleRefreshInputError\(refreshName\)/);
  // It is enabled only for a usable name and dispatches on the one funnel.
  assert.match(source, /disabled=\{refreshCommand === null\}/);
  assert.match(source, /shell\.runCommand\(refreshCommand\)/);
  assert.equal((source.match(/shell\.runCommand\(/g) ?? []).length, 4);
  // The two placement buttons keep their own gates and commands.
  assert.match(source, /schedulePlacementCommand\(input\)/);
  assert.match(source, /legendPlacementCommand\(input\)/);
  assert.match(source, /shell\.runCommand\(scheduleCommand\)/);
  assert.match(source, /shell\.runCommand\(legendCommand\)/);
  assert.match(source, /disabled=\{scheduleCommand === null\}/);
  assert.match(source, /disabled=\{legendCommand === null\}/);
  // The refresh labels and error key are contracted.
  for (const key of ['bim.placement.tables.refresh_name', 'bim.placement.tables.refresh']) {
    assert.ok(source.includes(`'${key}'`), `component missing i18n key ${key}`);
  }
  assert.ok(model.includes("'bim.placement.tables.refresh_invalid'"));
  assert.match(source, /role="alert"/);
  assert.match(source, /\{t\(refreshError\)\}/);
  // The new group rides the panel's own styling classes.
  assert.match(source, /className="bim-placement-tables__refresh"/);
  assert.match(source, /bim-placement-tables__name/);
  // No hard-coded copy, product name, status write, optimistic state or I/O.
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /AutoCAD|2024|SolidWorks|SketchUp|Revit/i);
  assert.doesNotMatch(source, /shell\.status/);
  assert.doesNotMatch(source, /invoke\(|fetch\(|readFile|pickFile|XMLHttpRequest/);
  // The model stays pure and never carries localized copy.
  assert.doesNotMatch(model, /from ['"]/);
  assert.doesNotMatch(model, /[\u4e00-\u9fff]/);
});

test('the legend refresh button emits LEGENDREFRESH <trimmed name> for a 1..=64 code-point legend name', () => {
  assert.equal(legendRefreshCommand('Room Types'), 'LEGENDREFRESH Room Types');
  assert.equal(legendRefreshCommand('  Room Types  '), 'LEGENDREFRESH Room Types');
  assert.equal(
    legendRefreshCommand('Wall   Legend'),
    'LEGENDREFRESH Wall   Legend',
    'inner spaces belong to the name and no quotes are added',
  );
  assert.equal(
    legendRefreshCommand('  Wall Legend  '),
    'LEGENDREFRESH Wall Legend',
    'only the edges are trimmed',
  );
  assert.equal(legendRefreshCommand('myLegend'), 'LEGENDREFRESH myLegend');
  assert.equal(legendRefreshCommand('MYLEGEND'), 'LEGENDREFRESH MYLEGEND');
  const max = 'a'.repeat(LEGEND_REFRESH_NAME_MAX_CHARS);
  assert.equal(LEGEND_REFRESH_NAME_MAX_CHARS, 64);
  assert.equal(legendRefreshCommand(max), `LEGENDREFRESH ${max}`);
  assert.equal(
    legendRefreshCommand(`  ${max}  `),
    `LEGENDREFRESH ${max}`,
    'padding around a full-length name still trims to 64 code points',
  );
  assert.equal(normalizedLegendName('  Room 2  '), 'Room 2');
  assert.equal(normalizedLegendName('Room   Types'), 'Room   Types');
  assert.equal(
    normalizedLegendName('\u56fe'.repeat(LEGEND_REFRESH_NAME_MAX_CHARS)),
    '\u56fe'.repeat(LEGEND_REFRESH_NAME_MAX_CHARS),
  );
  assert.equal(
    normalizedLegendName('\u{1F600}'.repeat(LEGEND_REFRESH_NAME_MAX_CHARS)),
    '\u{1F600}'.repeat(LEGEND_REFRESH_NAME_MAX_CHARS),
  );
  assert.equal(LEGEND_REFRESH_NAME_MAX_CHARS, SCHEDULE_REFRESH_NAME_MAX_CHARS);
});

test('the legend refresh command refuses blank, over-long and control-character names', () => {
  const bad = [
    '',
    '   ',
    '\t\n',
    'a'.repeat(LEGEND_REFRESH_NAME_MAX_CHARS + 1),
    '\u56fe'.repeat(LEGEND_REFRESH_NAME_MAX_CHARS + 1),
    '\u{1F600}'.repeat(LEGEND_REFRESH_NAME_MAX_CHARS + 1),
    '\u0000',
    'Bad\nName',
    'Bad\tName',
    'Bad\rName',
    '\u007f',
    '\u0080',
    '\u009f',
    'A\u001fB',
    'A\u0000B',
  ];
  for (const name of bad) {
    assert.equal(legendRefreshCommand(name), null, JSON.stringify(name));
    assert.equal(normalizedLegendName(name), null, JSON.stringify(name));
  }
});

test('the legend refresh error gate reports the legend refresh invalid key for every unusable name', () => {
  assert.equal(legendRefreshInputError('Room Types'), null);
  assert.equal(legendRefreshInputError('  Room Types  '), null);
  assert.equal(legendRefreshInputError(''), PLACEMENT_TABLES_LEGEND_REFRESH_INVALID_KEY);
  assert.equal(legendRefreshInputError('   '), PLACEMENT_TABLES_LEGEND_REFRESH_INVALID_KEY);
  assert.equal(legendRefreshInputError('Bad\nName'), PLACEMENT_TABLES_LEGEND_REFRESH_INVALID_KEY);
  assert.equal(
    legendRefreshInputError('a'.repeat(LEGEND_REFRESH_NAME_MAX_CHARS + 1)),
    PLACEMENT_TABLES_LEGEND_REFRESH_INVALID_KEY,
  );
  assert.equal(PLACEMENT_TABLES_LEGEND_REFRESH_INVALID_KEY, 'bim.placement.tables.legend_refresh_invalid');
});

test('the panel adds the refresh legend group with a gated dispatch and the legend refresh keys', async () => {
  const source = await readModule('domains/bim/BimPlacementTables.tsx');
  const model = await readModule('domains/bim/placement-tables-model.ts');
  // The legend refresh input owns its own text state and builds its command
  // from that state.
  assert.match(source, /const \[legendRefreshName, setLegendRefreshName\] = useState\(''\)/);
  assert.match(source, /value=\{legendRefreshName\}/);
  assert.match(source, /setLegendRefreshName\(event\.currentTarget\.value\)/);
  assert.match(source, /legendRefreshCommand\(legendRefreshName\)/);
  assert.match(source, /legendRefreshInputError\(legendRefreshName\)/);
  // It is enabled only for a usable name and dispatches on the one funnel.
  assert.match(source, /disabled=\{legendRefresh === null\}/);
  assert.match(source, /shell\.runCommand\(legendRefresh\)/);
  // The other three buttons keep their own gates and commands.
  assert.match(source, /schedulePlacementCommand\(input\)/);
  assert.match(source, /legendPlacementCommand\(input\)/);
  assert.match(source, /scheduleRefreshCommand\(refreshName\)/);
  assert.equal((source.match(/shell\.runCommand\(/g) ?? []).length, 4);
  // The legend refresh labels and error key are contracted.
  for (const key of ['bim.placement.tables.legend_refresh_name', 'bim.placement.tables.legend_refresh']) {
    assert.ok(source.includes(`'${key}'`), `component missing i18n key ${key}`);
  }
  assert.ok(model.includes("'bim.placement.tables.legend_refresh_invalid'"));
  assert.match(source, /role="alert"/);
  assert.match(source, /\{t\(legendRefreshError\)\}/);
  // The new group rides the panel's own styling classes.
  assert.match(source, /className="bim-placement-tables__legend-refresh"/);
  assert.match(source, /bim-placement-tables__name/);
  // No hard-coded copy, product name, status write, optimistic state or I/O.
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /AutoCAD|2024|SolidWorks|SketchUp|Revit/i);
  assert.doesNotMatch(source, /shell\.status/);
  assert.doesNotMatch(source, /invoke\(|fetch\(|readFile|pickFile|XMLHttpRequest/);
  // The model stays pure and never carries localized copy.
  assert.doesNotMatch(model, /from ['"]/);
  assert.doesNotMatch(model, /[\u4e00-\u9fff]/);
  // The legend refresh group is scoped to the panel root like the others.
  const css = await readModule('domains/bim/placement-tables.css');
  assert.match(css, /\.bim-placement-tables__legend-refresh\b/);
  assert.match(css, /\.bim-placement-tables__fields\b/);
  assert.match(css, /\.bim-placement-tables__name\b/);
});
