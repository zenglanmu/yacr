// Mechanical Help Center search matches the real displayed hint text (round 31).
//
// The catalog search has always covered the row id, label key and dispatch
// token. Round 31 also matches the catalog-backed hint text the dialog renders
// (`mechanicalHelpHintText`), without hard-coding any sentence or adding a key.
// A hint key the real catalog does not carry stays hidden and its raw key never
// becomes a search hit. This suite runs plain Node with no DOM; the dialog's
// visible hint rendering is source-checked to stay on the same helper.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_HELP_ALL,
  MECHANICAL_HELP_ENTRIES,
  filterMechanicalHelpEntries,
  mechanicalHelpEntryFor,
  mechanicalHelpEntryMatches,
  mechanicalHelpHintText,
} from '../src/domains/mechanical/mechanical-help.ts';

function localizer(catalog) {
  return key => catalog[key] ?? key;
}

async function catalogs() {
  return {
    en: await readCatalog('en'),
    zh: await readCatalog('zh-CN'),
  };
}

test('the displayed hint catalog text is searchable when label, id and token do not match', async () => {
  const { en, zh } = await catalogs();
  const tEn = localizer(en);
  const tZh = localizer(zh);

  const measure = mechanicalHelpEntryFor('command', 'MEASUREGEOM');
  assert.ok(measure, 'MEASUREGEOM is a real row');
  assert.equal(measure.hintKey, 'measure.kind.measuregeom.hint');
  const enQuery = 'distance / angle / area / polyline';
  assert.match(
    en['measure.kind.measuregeom.hint'],
    /DISTANCE \/ ANGLE \/ AREA \/ POLYLINE/,
    'the real English catalog carries the hint sentence',
  );
  assert.equal(measure.search.includes(enQuery), false,
    'the static id/label/token search text does not carry the hint');
  assert.equal(en[measure.labelKey].toLowerCase().includes(enQuery), false,
    'the English label does not carry the hint');
  assert.equal(mechanicalHelpHintText(tEn, measure), en['measure.kind.measuregeom.hint']);
  assert.equal(mechanicalHelpEntryMatches(measure, enQuery, tEn), true,
    'the displayed hint text matches case-insensitively');
  assert.equal(mechanicalHelpEntryMatches(measure, enQuery.toUpperCase(), tEn), true);
  const enRows = filterMechanicalHelpEntries(
    MECHANICAL_HELP_ENTRIES, MECHANICAL_HELP_ALL, enQuery, tEn,
  );
  assert.deepEqual(enRows.map(entry => entry.id), [measure.id],
    'only the row that displays this hint matches');

  const xline = mechanicalHelpEntryFor('command', 'XLINE');
  assert.ok(xline, 'XLINE is a real row');
  assert.equal(xline.hintKey, 'draw.kind.xline.hint');
  const zhQuery = '两点定义一段沿构造线的有限线段';
  assert.ok(zh['draw.kind.xline.hint'].includes(zhQuery),
    'the real Chinese catalog carries the hint sentence');
  assert.equal(xline.search.includes(zhQuery), false,
    'the static id/label/token search text does not carry the Chinese hint');
  assert.equal(zh[xline.labelKey].toLowerCase().includes(zhQuery), false,
    'the Chinese label does not carry the hint');
  assert.equal(mechanicalHelpEntryMatches(xline, zhQuery, tZh), true,
    'the Chinese displayed hint text matches');
  const zhRows = filterMechanicalHelpEntries(
    MECHANICAL_HELP_ENTRIES, MECHANICAL_HELP_ALL, zhQuery, tZh,
  );
  assert.deepEqual(zhRows.map(entry => entry.id), [xline.id],
    'only the XLINE row displays this Chinese hint');
});

test('a missing hint key stays hidden and its raw key never matches', async () => {
  const { en, zh } = await catalogs();
  const tEn = localizer(en);
  const tZh = localizer(zh);

  const line = mechanicalHelpEntryFor('command', 'LINE');
  assert.ok(line, 'LINE is a real row');
  assert.equal(line.hintKey, 'draw.kind.line.hint');
  assert.equal(en['draw.kind.line.hint'], undefined, 'the catalog lacks the LINE hint');
  assert.equal(zh['draw.kind.line.hint'], undefined, 'both locales lack the LINE hint');
  assert.equal(mechanicalHelpHintText(tEn, line), null);
  assert.equal(
    mechanicalHelpEntryMatches(line, 'draw.kind.line.hint', tEn),
    false,
    'a missing hint key is not searchable by its raw key text',
  );
  assert.equal(
    mechanicalHelpEntryMatches(line, 'draw.kind.line.hint', key => key),
    false,
    'the identity localizer signals a missing key and never produces a match',
  );
  assert.deepEqual(
    filterMechanicalHelpEntries(
      MECHANICAL_HELP_ENTRIES, MECHANICAL_HELP_ALL, 'draw.kind.line.hint', tEn,
    ),
    [],
    'no row matches the raw missing key',
  );
  assert.equal(mechanicalHelpEntryMatches(line, 'LINE', tEn), true,
    'the real token still matches');
  assert.equal(mechanicalHelpEntryMatches(line, 'draw.kind.line', tEn), true,
    'the label key still matches');

  const xline = mechanicalHelpEntryFor('command', 'XLINE');
  assert.ok(xline);
  const hintless = { ...xline, hintKey: null };
  assert.equal(
    mechanicalHelpEntryMatches(hintless, 'two points define a finite segment', tEn),
    false,
    'a row with no hint key never matches hint catalog text',
  );
});

test('hint search composes with the category filter and keeps label, command and id search', async () => {
  const { en, zh } = await catalogs();
  const tEn = localizer(en);
  const tZh = localizer(zh);

  const enQuery = 'distance / angle / area / polyline';
  const evaluateRows = filterMechanicalHelpEntries(
    MECHANICAL_HELP_ENTRIES, 'mechanical.tab.evaluate', enQuery, tEn,
  );
  assert.ok(
    evaluateRows.some(entry => entry.kind === 'command' && entry.command === 'MEASUREGEOM'),
    'the hint search finds MEASUREGEOM inside its own category',
  );
  assert.ok(evaluateRows.every(entry => tEn(entry.category) === tEn('mechanical.tab.evaluate')));
  assert.deepEqual(
    filterMechanicalHelpEntries(
      MECHANICAL_HELP_ENTRIES, 'mechanical.tab.sketch', enQuery, tEn,
    ),
    [],
    'another category still scopes the hint search out',
  );

  const zhQuery = '两点定义一段沿构造线的有限线段';
  const sketchRows = filterMechanicalHelpEntries(
    MECHANICAL_HELP_ENTRIES, 'mechanical.tab.sketch', zhQuery, tZh,
  );
  assert.ok(
    sketchRows.some(entry => entry.kind === 'command' && entry.command === 'XLINE'),
    'the Chinese hint search finds XLINE inside its own category',
  );
  assert.deepEqual(
    filterMechanicalHelpEntries(
      MECHANICAL_HELP_ENTRIES, 'mechanical.tab.evaluate', zhQuery, tZh,
    ),
    [],
    'the Chinese hint search respects the category filter',
  );

  const extrude = mechanicalHelpEntryFor('command', 'EXTRUDE');
  assert.ok(extrude);
  assert.equal(mechanicalHelpEntryMatches(extrude, 'extrude', tEn), true,
    'the command token stays searchable');
  assert.equal(mechanicalHelpEntryMatches(extrude, extrude.id, tEn), true,
    'the row id stays searchable');
  assert.equal(mechanicalHelpEntryMatches(extrude, en[extrude.labelKey], tEn), true,
    'the English label stays searchable');
  assert.equal(mechanicalHelpEntryMatches(extrude, zh[extrude.labelKey], tZh), true,
    'the Chinese label stays searchable');
  assert.equal(mechanicalHelpEntryMatches(extrude, '__no_such_command__', tEn), false);
  assert.equal(mechanicalHelpEntryMatches(extrude, '   ', tEn), true,
    'a blank query still shows every row');
});

test('hint search reads the live catalog and the dialog keeps rendering the same hint', async () => {
  const source = await readModule('domains/mechanical/mechanical-help.ts');
  assert.ok(source.includes('const hint = mechanicalHelpHintText(localize, entry);'),
    'the matcher reads the displayed hint through the shared helper');
  assert.ok(source.includes('return hint !== null && hint.toLowerCase().includes(needle);'),
    'only a real, non-null hint text can match');
  assert.equal(source.includes('DISTANCE'), false, 'no hard-coded hint sentence');
  assert.equal(source.includes('两点定义'), false, 'no hard-coded Chinese hint sentence');
  assert.equal(source.includes('draw.kind.line.hint'), false, 'no hard-coded catalog key');

  const dialog = await readModule('domains/mechanical/MechanicalHelpCenter.tsx');
  assert.ok(dialog.includes('const hint = mechanicalHelpHintText(t, entry);'),
    'the dialog still renders the shared hint helper');
  assert.ok(
    dialog.includes('filterMechanicalHelpEntries(MECHANICAL_HELP_ENTRIES, category, query, t)'),
    'the search input still feeds the shared filter with the live localizer',
  );
  assert.equal(dialog.includes('DISTANCE'), false, 'the dialog hard-codes no hint sentence');

  for (const forbidden of ['invoke(', "'cad_command'", 'localStorage', 'sessionStorage', 'indexedDB']) {
    assert.equal(source.includes(forbidden), false, `the matcher adds no ${forbidden}`);
    assert.equal(dialog.includes(forbidden), false, `the dialog adds no ${forbidden}`);
  }
});
