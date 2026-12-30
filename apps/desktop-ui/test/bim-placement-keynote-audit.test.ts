// Round-29 BIM placement-tables and keynote-library panel audit.
//
// Both panels are thin views over host-owned tables: `SCHEDULE`/`LEGEND` and
// `SCHEDULEREFRESH`/`LEGENDREFRESH` place or rebuild static tables, while the
// keynote library lists `cad_status.keynoteLibrary` and dispatches
// `KEYNOTEKEY ADD|DELETE` on the shell's one command funnel. These contracts
// pin the host-aligned model matrices, the accessible input/button attributes,
// honest disabled gates, empty/missing-status states, stable list keys,
// catalog-key closure, and the CSS scope / 22px hit targets / narrow-tray
// wrapping. Source and pure models only: no DOM mount, no build command.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  LEGEND_REFRESH_NAME_MAX_CHARS,
  PLACEMENT_TABLES_INVALID_KEY,
  PLACEMENT_TABLES_LEGEND_REFRESH_INVALID_KEY,
  PLACEMENT_TABLES_REFRESH_INVALID_KEY,
  PLACEMENT_TABLES_TITLE_INVALID_KEY,
  PLACEMENT_TABLES_TITLE_MAX_CHARS,
  SCHEDULE_REFRESH_NAME_MAX_CHARS,
  isSignedDecimalText,
  legendPlacementCommand,
  legendRefreshCommand,
  legendRefreshInputError,
  normalizedLegendName,
  normalizedPlacementTitle,
  normalizedScheduleName,
  placementTablesInputError,
  schedulePlacementCommand,
  scheduleRefreshCommand,
  scheduleRefreshInputError,
} from '../src/domains/bim/placement-tables-model.ts';
import {
  KEYNOTE_LIBRARY_INVALID_KEY,
  KEYNOTE_LIBRARY_KEY_MAX_CHARS,
  KEYNOTE_LIBRARY_TEXT_MAX_CHARS,
  keynoteEntryText,
  keynoteKeyAddCommand,
  keynoteKeyDeleteCommand,
  keynoteKeyEntry,
  keynoteKeyError,
  normalizedKeynoteKey,
  normalizedKeynoteText,
} from '../src/domains/bim/keynote-library-model.ts';

const PLACEMENT_TSX = 'domains/bim/BimPlacementTables.tsx';
const PLACEMENT_MODEL = 'domains/bim/placement-tables-model.ts';
const PLACEMENT_CSS = 'domains/bim/placement-tables.css';
const KEYNOTE_TSX = 'domains/bim/BimKeynoteLibrary.tsx';
const KEYNOTE_MODEL = 'domains/bim/keynote-library-model.ts';
const KEYNOTE_CSS = 'domains/bim/keynote-library.css';

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:Revit|AutoCAD|YACR|SolidWorks|ArchiCAD|SketchUp)\b/i;
const IO = /\bfetch\s*\(|\bXMLHttpRequest\b|localStorage|sessionStorage|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;
const DEV_NOTE = /\bTODO\b|\bFIXME\b|\bHACK\b|\bXXX\b/;

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
}

function cssRules(css) {
  const out = [];
  const code = css.replace(/\/\*[\s\S]*?\*\//g, '');
  for (const chunk of code.split('}')) {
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

function literalKeys(source) {
  return [...new Set([...source.matchAll(/\bt\(\s*'([^']+)'/g)].map(match => match[1]))].sort();
}

function modelKeys(source) {
  return [...new Set(
    [...source.matchAll(/'((?:bim\.placement\.tables|bim\.keynotelib)\.[a-z0-9_]+)'/g)]
      .map(match => match[1]),
  )].sort();
}

test('placement coordinates and titles mirror the host SCHEDULE/LEGEND typed line', () => {
  // Signed decimals: ASCII digits only, no exponent/bare dot/whitespace/overflow.
  for (const good of ['0', '-0', '+0', '1', '+1', '-1', '-1.25', '+0.5', '0001.50']) {
    assert.equal(isSignedDecimalText(good), true, JSON.stringify(good));
  }
  for (const bad of [
    '', '   ', 'NaN', 'Infinity', '-Infinity', '1e3', '1E3', '.5', '1.', '--1',
    '1 2', '0x10', '1,5', '1_000', '\u0000', '\n', '\t', '\u0661', '\uff11', '9'.repeat(400),
  ]) {
    assert.equal(isSignedDecimalText(bad), false, JSON.stringify(bad));
  }

  // The typed parser joins the title tokens with single spaces, so inner
  // whitespace runs collapse to one space before the host's 1..=64 check.
  assert.equal(PLACEMENT_TABLES_TITLE_MAX_CHARS, 64);
  assert.equal(PLACEMENT_TABLES_TITLE_MAX_CHARS, SCHEDULE_REFRESH_NAME_MAX_CHARS);
  assert.equal(normalizedPlacementTitle('  Wall   Schedule  '), 'Wall Schedule');
  assert.equal(normalizedPlacementTitle('A\u00a0\u00a0B'), 'A B');
  assert.equal(normalizedPlacementTitle('   '), '');
  const maxTitle = 'a'.repeat(PLACEMENT_TABLES_TITLE_MAX_CHARS);
  assert.equal(normalizedPlacementTitle(`  ${maxTitle}  `), maxTitle);
  assert.equal(normalizedPlacementTitle('a'.repeat(PLACEMENT_TABLES_TITLE_MAX_CHARS + 1)), null);
  assert.equal(
    normalizedPlacementTitle('\u56fe'.repeat(PLACEMENT_TABLES_TITLE_MAX_CHARS)),
    '\u56fe'.repeat(PLACEMENT_TABLES_TITLE_MAX_CHARS),
  );
  assert.equal(normalizedPlacementTitle('\u56fe'.repeat(PLACEMENT_TABLES_TITLE_MAX_CHARS + 1)), null);
  assert.equal(
    normalizedPlacementTitle('\u{1F600}'.repeat(PLACEMENT_TABLES_TITLE_MAX_CHARS)),
    '\u{1F600}'.repeat(PLACEMENT_TABLES_TITLE_MAX_CHARS),
  );
  assert.equal(normalizedPlacementTitle('\u{1F600}'.repeat(PLACEMENT_TABLES_TITLE_MAX_CHARS + 1)), null);
  // Length is measured after the host-style join: long runs of spaces do not
  // count, but the collapsed code points do.
  assert.equal(
    normalizedPlacementTitle(`a${' '.repeat(80)}${'b'.repeat(62)}`),
    `a ${'b'.repeat(62)}`,
  );
  assert.equal(normalizedPlacementTitle(`a${' '.repeat(80)}${'b'.repeat(63)}`), null);
  for (const bad of ['\u0000', '\u0001', 'Bad\nTitle', 'Bad\tTitle', 'Bad\rTitle', '\u001f', '\u007f', '\u0080', '\u009f', 'A\u001fB']) {
    assert.equal(normalizedPlacementTitle(bad), null, JSON.stringify(bad));
  }

  assert.equal(schedulePlacementCommand({ x: '10', y: '20', title: '' }), 'SCHEDULE 10 20');
  assert.equal(
    schedulePlacementCommand({ x: ' 1 ', y: ' +2.5 ', title: '  Wall   Schedule  ' }),
    'SCHEDULE 1 +2.5 Wall Schedule',
  );
  assert.equal(legendPlacementCommand({ x: '-3', y: '4', title: '   ' }), 'LEGEND -3 4');
  assert.equal(
    legendPlacementCommand({ x: '0', y: '1', title: 'Level 1 Legend' }),
    'LEGEND 0 1 Level 1 Legend',
  );
  for (const bad of [
    { x: 'NaN', y: '2', title: '' },
    { x: '1', y: 'Infinity', title: 'Table' },
    { x: '1', y: '2', title: 'Bad\nTitle' },
    { x: '1', y: '2', title: 'a'.repeat(PLACEMENT_TABLES_TITLE_MAX_CHARS + 1) },
  ]) {
    assert.equal(schedulePlacementCommand(bad), null, JSON.stringify(bad));
    assert.equal(legendPlacementCommand(bad), null, JSON.stringify(bad));
  }

  // Error gate: quiet only before typing, asks the title rule before the
  // coordinate rule, and never reports a usable input as invalid.
  assert.equal(placementTablesInputError({ x: '', y: '', title: '' }), null);
  assert.equal(placementTablesInputError({ x: '   ', y: '  ', title: '  ' }), null);
  assert.equal(placementTablesInputError({ x: '1', y: '', title: '' }), PLACEMENT_TABLES_INVALID_KEY);
  assert.equal(placementTablesInputError({ x: '', y: '', title: 'Table' }), PLACEMENT_TABLES_INVALID_KEY);
  assert.equal(placementTablesInputError({ x: 'NaN', y: '2', title: '' }), PLACEMENT_TABLES_INVALID_KEY);
  assert.equal(
    placementTablesInputError({ x: '1', y: '2', title: 'Bad\u0000Title' }),
    PLACEMENT_TABLES_TITLE_INVALID_KEY,
  );
  assert.equal(
    placementTablesInputError({ x: '1', y: '2', title: 'a'.repeat(PLACEMENT_TABLES_TITLE_MAX_CHARS + 1) }),
    PLACEMENT_TABLES_TITLE_INVALID_KEY,
  );
  assert.equal(placementTablesInputError({ x: '1', y: '2', title: 'Level 1' }), null);
  assert.equal(placementTablesInputError({ x: '-1.5', y: '+2', title: '   ' }), null);
});

test('refresh schedule and legend names keep inner spaces and enforce 1..=64 code points', () => {
  assert.equal(SCHEDULE_REFRESH_NAME_MAX_CHARS, 64);
  assert.equal(LEGEND_REFRESH_NAME_MAX_CHARS, 64);
  assert.equal(scheduleRefreshCommand('  Level   1  '), 'SCHEDULEREFRESH Level   1');
  assert.equal(legendRefreshCommand('  Room   Types  '), 'LEGENDREFRESH Room   Types');
  const max = 'a'.repeat(SCHEDULE_REFRESH_NAME_MAX_CHARS);
  assert.equal(scheduleRefreshCommand(max), `SCHEDULEREFRESH ${max}`);
  assert.equal(legendRefreshCommand(max), `LEGENDREFRESH ${max}`);
  assert.equal(
    normalizedScheduleName('\u56fe'.repeat(SCHEDULE_REFRESH_NAME_MAX_CHARS)),
    '\u56fe'.repeat(SCHEDULE_REFRESH_NAME_MAX_CHARS),
  );
  assert.equal(
    normalizedLegendName('\u{1F600}'.repeat(LEGEND_REFRESH_NAME_MAX_CHARS)),
    '\u{1F600}'.repeat(LEGEND_REFRESH_NAME_MAX_CHARS),
  );
  for (const bad of [
    '', '   ', '\t\n',
    'a'.repeat(SCHEDULE_REFRESH_NAME_MAX_CHARS + 1),
    '\u56fe'.repeat(SCHEDULE_REFRESH_NAME_MAX_CHARS + 1),
    '\u{1F600}'.repeat(SCHEDULE_REFRESH_NAME_MAX_CHARS + 1),
    '\u0000', 'Bad\nName', 'Bad\tName', 'Bad\rName', '\u001f', '\u007f', '\u0080', '\u009f', 'A\u0000B',
  ]) {
    assert.equal(scheduleRefreshCommand(bad), null, JSON.stringify(bad));
    assert.equal(legendRefreshCommand(bad), null, JSON.stringify(bad));
  }
  assert.equal(scheduleRefreshInputError('Level 1'), null);
  assert.equal(scheduleRefreshInputError(''), PLACEMENT_TABLES_REFRESH_INVALID_KEY);
  assert.equal(scheduleRefreshInputError('Bad\nName'), PLACEMENT_TABLES_REFRESH_INVALID_KEY);
  assert.equal(legendRefreshInputError('Room Types'), null);
  assert.equal(legendRefreshInputError('   '), PLACEMENT_TABLES_LEGEND_REFRESH_INVALID_KEY);
  assert.equal(
    legendRefreshInputError('a'.repeat(LEGEND_REFRESH_NAME_MAX_CHARS + 1)),
    PLACEMENT_TABLES_LEGEND_REFRESH_INVALID_KEY,
  );
});

test('keynote keys and texts mirror the host KEYNOTEKEY ADD typed line', () => {
  assert.equal(KEYNOTE_LIBRARY_KEY_MAX_CHARS, 64);
  assert.equal(KEYNOTE_LIBRARY_TEXT_MAX_CHARS, 128);
  assert.equal(normalizedKeynoteKey('  Wall  '), 'Wall');
  assert.equal(normalizedKeynoteKey('wall'), 'wall');
  assert.equal(normalizedKeynoteKey('A=B'), 'A=B');
  assert.equal(
    normalizedKeynoteKey('\u{1F600}'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS)),
    '\u{1F600}'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS),
  );
  for (const bad of [
    '', '   ', '\t\n', 'a b', ' a\tb', 'a\nb', 'a\rb', 'a\u00a0b', 'a\u3000b',
    'a'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS + 1),
    '\u56fe'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS + 1),
    '\u{1F600}'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS + 1),
    'bad\u0000key', 'bad\u001fkey', 'bad\u007fkey', 'bad\u0080key', 'bad\u009fkey',
  ]) {
    assert.equal(normalizedKeynoteKey(bad), null, JSON.stringify(bad));
  }

  // Text: trim, collapse inner whitespace runs to one space (the host joins
  // the remainder tokens with single spaces), then cap at 128 code points.
  assert.equal(normalizedKeynoteText('  Exterior   wall  '), 'Exterior wall');
  assert.equal(normalizedKeynoteText('A\u00a0\u00a0B'), 'A B');
  assert.equal(
    normalizedKeynoteText(`a${' '.repeat(80)}${'b'.repeat(126)}`),
    `a ${'b'.repeat(126)}`,
  );
  assert.equal(normalizedKeynoteText(`a${' '.repeat(80)}${'b'.repeat(127)}`), null);
  assert.equal(
    normalizedKeynoteText('\u{1F600}'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS)),
    '\u{1F600}'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS),
  );
  assert.equal(normalizedKeynoteText('\u{1F600}'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS + 1)), null);
  for (const bad of [
    '', '   ', '\t\n',
    'x'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS + 1),
    'bad\ntext', 'bad\ttext', 'bad\rtext',
    'bad\u0000text', 'bad\u001ftext', 'bad\u007ftext', 'bad\u0080text', 'bad\u009ftext',
  ]) {
    assert.equal(normalizedKeynoteText(bad), null, JSON.stringify(bad));
  }

  assert.equal(
    keynoteKeyAddCommand('  Wall  ', '  Exterior   wall  '),
    'KEYNOTEKEY ADD Wall Exterior wall',
  );
  assert.equal(keynoteKeyAddCommand('A-1', 'a   b'), 'KEYNOTEKEY ADD A-1 a b');
  assert.equal(
    keynoteKeyAddCommand('K', 'x'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS)),
    `KEYNOTEKEY ADD K ${'x'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS)}`,
  );
  assert.equal(keynoteKeyAddCommand('', 'Exterior wall'), null);
  assert.equal(keynoteKeyAddCommand('bad key', 'Exterior wall'), null);
  assert.equal(keynoteKeyAddCommand('Wall', '   '), null);
  assert.equal(keynoteKeyAddCommand('Wall', 'bad\ntext'), null);
  assert.equal(keynoteKeyAddCommand('Wall', 'x'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS + 1)), null);

  assert.equal(keynoteKeyDeleteCommand('  Wall  '), 'KEYNOTEKEY DELETE Wall');
  assert.equal(keynoteKeyDeleteCommand('A=B'), 'KEYNOTEKEY DELETE A=B');
  for (const bad of ['', '   ', 'bad key', 'bad\nkey', 'a'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS + 1)]) {
    assert.equal(keynoteKeyDeleteCommand(bad), null, JSON.stringify(bad));
  }

  assert.equal(keynoteKeyError('Wall', 'Exterior wall'), null);
  assert.equal(keynoteKeyError('Wall'), null);
  assert.equal(keynoteKeyError('', 'Exterior wall'), KEYNOTE_LIBRARY_INVALID_KEY);
  assert.equal(keynoteKeyError('Wall', ''), KEYNOTE_LIBRARY_INVALID_KEY);
  assert.equal(keynoteKeyError('Wall', 'bad\ntext'), KEYNOTE_LIBRARY_INVALID_KEY);
  assert.equal(keynoteKeyError('bad key'), KEYNOTE_LIBRARY_INVALID_KEY);
});

test('keynote list entries split at the host separator so keys containing = pick correctly', () => {
  // The host formats every row with `format!("{key} = {text}")`; a key is one
  // non-whitespace token and may contain `=`, so `" = "` is the only
  // unambiguous boundary.
  assert.equal(keynoteKeyEntry('A=B = Wall'), 'A=B');
  assert.equal(keynoteEntryText('A=B = Wall'), 'Wall');
  assert.equal(keynoteKeyEntry('A=B = C=D'), 'A=B');
  assert.equal(keynoteEntryText('A=B = C=D'), 'C=D');
  assert.equal(keynoteKeyEntry('Key=With=Equals = Text = More'), 'Key=With=Equals');
  assert.equal(keynoteEntryText('Key=With=Equals = Text = More'), 'Text = More');

  // Legacy / hand-written rows still parse through the first `=`, and a
  // key-only row falls back to the whole trimmed entry.
  assert.equal(keynoteKeyEntry('Wall = Exterior wall'), 'Wall');
  assert.equal(keynoteEntryText('Wall = Exterior wall'), 'Exterior wall');
  assert.equal(keynoteKeyEntry('  Wall  =  Exterior wall  '), 'Wall');
  assert.equal(keynoteEntryText('  Wall  =  Exterior wall  '), 'Exterior wall');
  assert.equal(keynoteKeyEntry('Wall=Exterior wall'), 'Wall');
  assert.equal(keynoteEntryText('Wall=Exterior wall'), 'Exterior wall');
  assert.equal(keynoteKeyEntry('Area = Width = Height'), 'Area');
  assert.equal(keynoteEntryText('Area = Width = Height'), 'Width = Height');
  assert.equal(keynoteKeyEntry('Wall'), 'Wall');
  assert.equal(keynoteEntryText('Wall'), null);

  // The stored text is shown verbatim (inner spaces kept) on pick; the typed
  // ADD line collapses them later.
  assert.equal(keynoteEntryText('Wall =  Exterior   wall  '), 'Exterior   wall');
  assert.equal(
    keynoteEntryText(`Wall = ${'x'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS)}`),
    'x'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS),
  );
  assert.equal(
    keynoteEntryText(`Wall = ${'x'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS + 1)}`),
    null,
  );

  for (const entry of [
    '', '   ', ' = Exterior wall', 'bad key = Exterior wall', 'bad\nkey = Exterior wall',
    `${'a'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS + 1)} = Exterior wall`,
  ]) {
    assert.equal(keynoteKeyEntry(entry), null, JSON.stringify(entry));
  }
  for (const entry of ['', 'Wall', 'Wall = ', 'Wall =   ', 'Wall = bad\ntext']) {
    assert.equal(keynoteEntryText(entry), null, JSON.stringify(entry));
  }
});

test('both panels expose accessible inputs, tooltips and honest disabled gates', async () => {
  const placement = await readModule(PLACEMENT_TSX);
  assert.ok(placement.includes('export function BimPlacementTablesBody()'));
  assert.ok(placement.includes('useI18n()'));
  assert.ok(placement.includes('useShell()'));
  assert.ok(placement.includes('<div className="bim-placement-tables">'));
  assert.equal((placement.match(/<input\b/g) ?? []).length, 5);
  assert.equal((placement.match(/type="text"/g) ?? []).length, 5);
  assert.equal((placement.match(/<button\b/g) ?? []).length, 4);
  assert.equal((placement.match(/type="button"/g) ?? []).length, 4);
  assert.doesNotMatch(placement, /<form\b|onSubmit=|onKeyDown=/);
  assert.equal((placement.match(/\bdisabled=/g) ?? []).length, 4);
  assert.equal((placement.match(/shell\.runCommand\(/g) ?? []).length, 4);
  assert.doesNotMatch(placement, /try\s*\{[^}]*runCommand|runCommand\([^)]*\)\s*\.catch/);
  assert.match(placement, /if \(scheduleCommand !== null\) shell\.runCommand\(scheduleCommand\)/);
  assert.match(placement, /if \(legendCommand !== null\) shell\.runCommand\(legendCommand\)/);
  assert.match(placement, /if \(refreshCommand !== null\) shell\.runCommand\(refreshCommand\)/);
  assert.match(placement, /if \(legendRefresh !== null\) shell\.runCommand\(legendRefresh\)/);
  assert.ok(placement.includes('inputMode="decimal"'));

  for (const key of [
    'bim.placement.tables.x',
    'bim.placement.tables.y',
    'bim.placement.tables.title_field',
    'bim.placement.tables.refresh_name',
    'bim.placement.tables.legend_refresh_name',
  ]) {
    assert.ok(placement.includes(`title={t('${key}')}`), `${key} input tooltip`);
    assert.ok(placement.includes(`aria-label={t('${key}')}`), `${key} input accessible name`);
  }
  assert.ok(placement.includes('aria-invalid={xInvalid ? true : undefined}'));
  assert.ok(placement.includes('aria-invalid={yInvalid ? true : undefined}'));
  assert.ok(placement.includes('aria-invalid={titleInvalid ? true : undefined}'));
  assert.ok(placement.includes('aria-invalid={refreshError === null ? undefined : true}'));
  assert.ok(placement.includes('aria-invalid={legendRefreshError === null ? undefined : true}'));
  assert.ok(placement.includes('const titleInvalid = normalizedPlacementTitle(title) === null;'));
  assert.ok(placement.includes('isSignedDecimalText(x.trim())'));
  assert.ok(placement.includes('isSignedDecimalText(y.trim())'));
  assert.ok(
    placement.includes(
      "title={scheduleCommand === null ? t(error ?? PLACEMENT_TABLES_INVALID_KEY) : t('bim.placement.tables.schedule')}",
    ),
  );
  assert.ok(
    placement.includes(
      "title={legendCommand === null ? t(error ?? PLACEMENT_TABLES_INVALID_KEY) : t('bim.placement.tables.legend')}",
    ),
  );
  assert.ok(
    placement.includes(
      "title={refreshCommand === null ? t('bim.placement.tables.refresh_invalid') : t('bim.placement.tables.refresh')}",
    ),
  );
  assert.ok(
    placement.includes(
      "title={legendRefresh === null ? t('bim.placement.tables.legend_refresh_invalid') : t('bim.placement.tables.legend_refresh')}",
    ),
  );
  assert.equal((placement.match(/role="alert"/g) ?? []).length, 3);
  assert.ok(placement.includes('t(error)'));
  assert.ok(placement.includes('t(refreshError)'));
  assert.ok(placement.includes('t(legendRefreshError)'));
  assert.equal((placement.match(/disabled=\{scheduleCommand === null\}/g) ?? []).length, 1);
  assert.equal((placement.match(/disabled=\{legendCommand === null\}/g) ?? []).length, 1);
  assert.equal((placement.match(/disabled=\{refreshCommand === null\}/g) ?? []).length, 1);
  assert.equal((placement.match(/disabled=\{legendRefresh === null\}/g) ?? []).length, 1);

  const keynote = await readModule(KEYNOTE_TSX);
  assert.ok(keynote.includes('export function BimKeynoteLibraryBody()'));
  assert.ok(keynote.includes('useI18n()'));
  assert.ok(keynote.includes('useShell()'));
  assert.ok(keynote.includes('<section className="bim-keynotelib" aria-label={t(\'bim.keynotelib.title\')}>'));
  assert.equal((keynote.match(/<input\b/g) ?? []).length, 2);
  assert.equal((keynote.match(/type="text"/g) ?? []).length, 2);
  assert.equal((keynote.match(/<button\b/g) ?? []).length, 3);
  assert.equal((keynote.match(/type="button"/g) ?? []).length, 3);
  assert.doesNotMatch(keynote, /<form\b|onSubmit=|onKeyDown=/);
  assert.equal((keynote.match(/\bdisabled=/g) ?? []).length, 2);
  assert.equal((keynote.match(/shell\.runCommand\(/g) ?? []).length, 2);
  assert.doesNotMatch(keynote, /try\s*\{[^}]*runCommand|runCommand\([^)]*\)\s*\.catch/);
  assert.match(keynote, /if \(addCommand !== null\) shell\.runCommand\(addCommand\)/);
  assert.match(keynote, /if \(deleteCommand !== null\) shell\.runCommand\(deleteCommand\)/);
  assert.ok(keynote.includes('disabled={addCommand === null}'));
  assert.ok(keynote.includes('disabled={deleteCommand === null}'));
  assert.ok(keynote.includes('const keyInvalid = normalizedKeynoteKey(key) === null;'));
  assert.ok(keynote.includes('const textInvalid = normalizedKeynoteText(text) === null;'));

  for (const key of ['bim.keynotelib.key', 'bim.keynotelib.text']) {
    assert.ok(keynote.includes(`title={t('${key}')}`), `${key} input tooltip`);
    assert.ok(keynote.includes(`aria-label={t('${key}')}`), `${key} input accessible name`);
  }
  assert.ok(keynote.includes('aria-invalid={keyInvalid ? true : undefined}'));
  assert.ok(keynote.includes('aria-invalid={textInvalid ? true : undefined}'));
  assert.ok(
    keynote.includes(
      "title={addCommand === null ? t('bim.keynotelib.invalid') : t('bim.keynotelib.add')}",
    ),
  );
  assert.ok(
    keynote.includes(
      "title={deleteCommand === null ? t('bim.keynotelib.invalid') : t('bim.keynotelib.delete')}",
    ),
  );
  assert.ok(keynote.includes('role="alert"'));
  assert.ok(keynote.includes('{t(error)}'));
});

test('the keynote list renders host rows verbatim with stable keys and an honest empty state', async () => {
  const source = await readModule(KEYNOTE_TSX);
  // Optional status projection: a missing status or a non-array leaves the
  // list empty; blank and non-string rows never become selectable rows.
  assert.ok(source.includes('const rawEntries = shell.status?.keynoteLibrary;'));
  assert.ok(source.includes('Array.isArray(rawEntries)'));
  assert.ok(source.includes("typeof entry === 'string' && entry.trim() !== ''"));
  assert.ok(source.includes('entries.length === 0'));
  assert.ok(source.includes('bim-keynotelib__empty" role="status"'));
  assert.ok(source.includes("t('bim.keynotelib.empty')"));
  assert.ok(source.includes('entries.map((entry, index) => ('));
  assert.ok(source.includes('key={`${entry}:${index}`}'));
  // The row text and tooltip stay verbatim; there is no local copy of the
  // list and no optimistic status mutation.
  assert.ok(source.includes('title={entry}'));
  assert.ok(source.includes('{entry}'));
  assert.ok(source.includes('keynoteKeyEntry(entry)'));
  assert.ok(source.includes('if (picked !== null)'));
  assert.ok(source.includes('setKey(picked)'));
  assert.ok(source.includes("setText(keynoteEntryText(entry) ?? '')"));
  assert.doesNotMatch(source, /setStatus\s*\(|setEntries\s*\(|setKeynoteLibrary\s*\(|useState<[^>]*\[\]>/);
  assert.doesNotMatch(source, /shell\.status\s*(?:\?\.)?[\w.]*\s*=(?!=)/);
  assert.doesNotMatch(source, /shell\.status\[[^\]]+\]\s*=(?!=)/);
  assert.doesNotMatch(source, /Object\.assign\(shell\.status/);
  // The list comes from status; the panel never dispatches a LIST command.
  assert.doesNotMatch(source, /KEYNOTEKEY LIST/);
  assert.doesNotMatch(source, /keynoteKeyListCommand/);
  // The placement panel has no host-list projection and never reads status.
  const placement = await readModule(PLACEMENT_TSX);
  assert.doesNotMatch(placement, /shell\.status/);
});

test('both panels stay on the existing catalog keys and add none', async () => {
  const catalogs = {
    'zh-CN': await readCatalog('zh-CN'),
    en: await readCatalog('en'),
  };
  const placementSource = await readModule(PLACEMENT_TSX);
  const placementModel = await readModule(PLACEMENT_MODEL);
  const keynoteSource = await readModule(KEYNOTE_TSX);
  const keynoteModel = await readModule(KEYNOTE_MODEL);

  const placementComponentKeys = [
    'bim.placement.tables.hint',
    'bim.placement.tables.legend',
    'bim.placement.tables.legend_refresh',
    'bim.placement.tables.legend_refresh_invalid',
    'bim.placement.tables.legend_refresh_name',
    'bim.placement.tables.refresh',
    'bim.placement.tables.refresh_invalid',
    'bim.placement.tables.refresh_name',
    'bim.placement.tables.schedule',
    'bim.placement.tables.title_field',
    'bim.placement.tables.x',
    'bim.placement.tables.y',
  ];
  const placementModelKeys = [
    'bim.placement.tables.invalid',
    'bim.placement.tables.legend_refresh',
    'bim.placement.tables.legend_refresh_invalid',
    'bim.placement.tables.legend_refresh_name',
    'bim.placement.tables.refresh',
    'bim.placement.tables.refresh_invalid',
    'bim.placement.tables.refresh_name',
    'bim.placement.tables.title_invalid',
  ];
  const keynoteComponentKeys = [
    'bim.keynotelib.add',
    'bim.keynotelib.delete',
    'bim.keynotelib.empty',
    'bim.keynotelib.hint',
    'bim.keynotelib.invalid',
    'bim.keynotelib.key',
    'bim.keynotelib.text',
    'bim.keynotelib.title',
  ];
  const keynoteModelKeys = ['bim.keynotelib.invalid'];

  assert.deepEqual(literalKeys(placementSource), placementComponentKeys);
  assert.deepEqual(modelKeys(placementModel), placementModelKeys);
  assert.deepEqual(literalKeys(keynoteSource), keynoteComponentKeys);
  assert.deepEqual(modelKeys(keynoteModel), keynoteModelKeys);

  const referenced = new Set([
    ...literalKeys(placementSource),
    ...modelKeys(placementModel),
    ...literalKeys(keynoteSource),
    ...modelKeys(keynoteModel),
  ]);
  for (const key of referenced) {
    for (const locale of ['zh-CN', 'en']) {
      const copy = catalogs[locale][key];
      assert.equal(typeof copy, 'string', `${locale} missing key ${key}`);
      assert.ok(copy.trim().length > 0, `${locale} empty key ${key}`);
    }
  }
  // No hard-coded copy, product name, local I/O, status write or developer
  // note in the shipped panel/model text.
  for (const [label, raw] of [
    ['placement component', placementSource],
    ['placement model', placementModel],
    ['keynote component', keynoteSource],
    ['keynote model', keynoteModel],
  ]) {
    const code = stripComments(raw);
    assert.equal(CJK.test(raw), false, `${label}: hard-coded CJK`);
    assert.equal(DEV_NOTE.test(code), false, `${label}: developer note`);
    assert.doesNotMatch(code, PRODUCT, `${label}: product name`);
    assert.doesNotMatch(raw, IO, `${label}: I/O`);
    assert.doesNotMatch(raw, STATUS_WRITE, `${label}: status write`);
  }
  for (const [label, model] of [
    ['placement model', placementModel],
    ['keynote model', keynoteModel],
  ]) {
    assert.doesNotMatch(model, /from ['"]|require\s*\(/, `${label}: imports`);
    assert.doesNotMatch(model, /document\.|window\.|localStorage|sessionStorage/, `${label}: browser/local state`);
  }
  for (const [label, source] of [
    ['placement component', placementSource],
    ['keynote component', keynoteSource],
  ]) {
    assert.doesNotMatch(source, /useEffect|readFile|writeFile|node:fs|@tauri-apps/, `${label}: effect/file access`);
    assert.doesNotMatch(source, /\bsetStatus\s*\(|\bsetError\s*\(|\bsetSuccess\s*\(/, `${label}: fake status`);
  }
});

test('stylesheets stay scoped, wrap in a narrow tray and keep 22px hit targets', async () => {
  const dockCss = await readModule('domains/bim/dock.css');
  // Shared action buttons keep the dock's 24px minimum; both panels rely on it.
  const action = declarations(dockCss, '.bim-dock .concept-panel__action');
  assert.ok(px(action['min-height'], 'dock action', 'min-height') >= 24);

  for (const [root, cssPath] of [
    ['.bim-placement-tables', PLACEMENT_CSS],
    ['.bim-keynotelib', KEYNOTE_CSS],
  ]) {
    const css = await readModule(cssPath);
    const rules = cssRules(css);
    assert.ok(rules.length > 0, `${cssPath} has no rules`);
    for (const entry of rules) {
      for (const part of entry.selector.split(',')) {
        assert.ok(
          part.trim().startsWith(root),
          `${cssPath} selector escaped ${root}: ${part.trim()}`,
        );
      }
    }
  }

  const placementCss = await readModule(PLACEMENT_CSS);
  const placementRoot = declarations(placementCss, '.bim-placement-tables');
  assert.equal(placementRoot['min-width'], '0');
  assert.equal(placementRoot['max-width'], '100%');
  assert.equal(declarations(placementCss, '.bim-placement-tables__fields')['flex-wrap'], 'wrap');
  assert.equal(declarations(placementCss, '.bim-placement-tables__fields')['min-width'], '0');
  const placementField = declarations(placementCss, '.bim-placement-tables__field');
  assert.equal(placementField['min-width'], '0');
  assert.equal(placementField['max-width'], '100%');
  const placementInput = declarations(placementCss, '.bim-placement-tables__field .bim-placement-tables__input');
  assert.ok(px(placementInput.height, 'placement input', 'height') >= 22);
  assert.equal(placementInput['max-width'], '100%');
  assert.equal(placementInput['min-width'], '0');
  for (const selector of [
    '.bim-placement-tables__field .bim-placement-tables__title',
    '.bim-placement-tables__field .bim-placement-tables__name',
  ]) {
    assert.equal(declarations(placementCss, selector)['max-width'], '100%', selector);
  }
  for (const selector of ['.bim-placement-tables__refresh', '.bim-placement-tables__legend-refresh']) {
    assert.equal(declarations(placementCss, selector)['min-width'], '0', selector);
  }
  const placementError = declarations(placementCss, '.bim-placement-tables__error');
  assert.equal(placementError['overflow-wrap'], 'anywhere');
  assert.equal(placementError.color, 'var(--danger)');

  const keynoteCss = await readModule(KEYNOTE_CSS);
  const keynoteRoot = declarations(keynoteCss, '.bim-keynotelib');
  assert.equal(keynoteRoot['min-width'], '0');
  assert.equal(keynoteRoot['max-width'], '100%');
  assert.equal(declarations(keynoteCss, '.bim-keynotelib__fields')['flex-wrap'], 'wrap');
  const keynoteField = declarations(keynoteCss, '.bim-keynotelib__field');
  assert.equal(keynoteField['min-width'], '0');
  assert.equal(keynoteField['max-width'], '100%');
  for (const selector of ['.bim-keynotelib__key', '.bim-keynotelib__text']) {
    const input = declarations(keynoteCss, selector);
    assert.ok(px(input.height, selector, 'height') >= 22, selector);
    assert.equal(input['max-width'], '100%', selector);
    assert.equal(input['min-width'], '0', selector);
  }
  assert.ok(
    px(declarations(keynoteCss, '.bim-keynotelib__item')['min-height'], 'keynote item', 'min-height') >= 22,
  );
  const keynotePick = declarations(keynoteCss, '.bim-keynotelib__pick');
  assert.ok(px(keynotePick['min-height'], 'keynote pick', 'min-height') >= 22);
  assert.equal(keynotePick.width, '100%');
  assert.equal(keynotePick['overflow-wrap'], 'anywhere');
  assert.equal(declarations(keynoteCss, '.bim-keynotelib__list-wrap')['min-width'], '0');
  const keynoteList = declarations(keynoteCss, '.bim-keynotelib__list');
  assert.equal(keynoteList['max-height'], '12rem');
  assert.equal(keynoteList['overflow-y'], 'auto');
  assert.equal(declarations(keynoteCss, '.bim-keynotelib__actions')['flex-wrap'], 'wrap');
  const keynoteError = declarations(keynoteCss, '.bim-keynotelib__error');
  assert.equal(keynoteError.color, 'var(--danger)');
  assert.equal(keynoteError['overflow-wrap'], 'anywhere');
  assert.equal(declarations(keynoteCss, '.bim-keynotelib__empty')['margin'], '0');
  assert.ok(stripComments(keynoteCss).includes('.bim-keynotelib__pick:focus-visible'));
});
