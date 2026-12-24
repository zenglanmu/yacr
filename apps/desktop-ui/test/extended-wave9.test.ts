// The 2026-11-09 Wave 9 batch of command-line names.
//
// Twenty-five names are wired into the chrome: eleven Work-only router/edit
// commands (`ARRAY`/`-ARRAY`/`ARRAYCLASSIC` routers, `BLEND`, `BREAKLINE` and
// the six command-line aliases), six further Work-only real drawing edits
// (`ARCTEXT`, `MLEADERALIGN`, `MLEADEREDIT`, `MLEADERCOLLECT`, `TOLERANCE`,
// `TXTEXP`) and eight reports/refusals/dialog selectors (`UNITS` is the dialog
// over the real header and keeps its own branch below). The Rust lane is the
// behaviour authority; this suite pins only the user-facing surface: one catalog
// row each, real label and hint keys in both catalogs, the honest edit/refusal
// wording of each group, vocabulary membership, the "needs an open drawing"
// rule, and no capability gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import {
  admitCommandText, isSupportedCommand, setCommandCatalog,
} from '../src/commands/commands.ts';
import { CAPABILITY_GATES, DOCUMENT_SCOPED_COMMANDS } from '../src/commands/gating.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

const WORK = [
  'ARRAY', '-ARRAY', 'ARRAYCLASSIC', 'BLEND', 'BREAKLINE',
  '-BLOCK', '-BOUNDARY', '-INSERT', '-HATCH', '-HATCHEDIT', 'EXOFFSET',
];

// Work-only drawing edits in this batch: real commands whose hint must name the
// one-transaction / one-undo-step edit and the nothing-written-on-refusal
// boundary, never a stale "not implemented"/"named refusal" sentence.
const REAL_EDITS = [
  'ARCTEXT', 'MLEADERALIGN', 'MLEADEREDIT', 'MLEADERCOLLECT', 'TOLERANCE', 'TXTEXP',
];

// Genuine Viewer-legal reports/refusals; `UNITS` is the real Drawing Units
// dialog (and typed header write) and keeps its own branch in the test below.
const READ_ONLY = [
  'DIM', 'DIMARC', 'CAL', 'DIMEX', 'DIMIM', 'SPACETRANS', 'UPDATEFIELD', 'UNITS',
];

const BATCH = [...WORK, ...REAL_EDITS, ...READ_ONLY];

const DOC = { documentLabel: 'drawing.dwg', loading: false };
const NO_DOC = { documentLabel: null, loading: false };

setCommandCatalog(HOST_NAMES);

async function iconNames() {
  const map = (await readModule('icons.tsx')).match(/const P = \{([\s\S]*?)\n\};/);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  return new Set([...map[1].matchAll(/\n\s*([A-Za-z][A-Za-z0-9]*):/g)].map(match => match[1]));
}

/** The mechanical label slug; the dash-prefixed selector gets a `dash` prefix. */
function labelSlug(id) {
  return `draw.kind.${id.startsWith('-') ? `dash${id.slice(1)}` : id}`.toLowerCase();
}

test('every Wave 9 command is catalogued exactly once with real label and hint keys', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const glyphs = await iconNames();
  for (const id of BATCH) {
    const rows = COMMAND_CATALOG.filter(command => command.id === id);
    assert.equal(rows.length, 1, `${id} must appear exactly once`);
    const [row] = rows;
    assert.equal(row.labelKey, labelSlug(id), `${id} names its own label key`);
    assert.ok(glyphs.has(row.icon), `icons.tsx must define '${row.icon}' for ${id}`);
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[row.labelKey], 'string', `${locale} missing ${row.labelKey}`);
      assert.equal(typeof catalog[`${row.labelKey}.hint`], 'string', `${locale} missing ${row.labelKey}.hint`);
    }
    assert.equal(HOST_NAMES.includes(id), true, `${id} must be in the vocabulary mirror`);
    assert.equal(DOCUMENT_SCOPED_COMMANDS.includes(id), true, `${id} needs an open drawing`);
    assert.equal(CAPABILITY_GATES[id], undefined, `${id} must not carry a capability gate`);
  }
});

test('the real 2D edits state their declared boundaries', async () => {
  const en = await readCatalog('en');
  for (const id of ['BLEND', 'BREAKLINE']) {
    const key = `${labelSlug(id)}.hint`;
    assert.match(en[key], /Real 2D edit/i, `${id} must say it is a real edit`);
    assert.match(en[key], /declared rule/i, `${id} must name its declared rule`);
  }
  assert.match(en['draw.kind.array.hint'], /ARRAYRECT\/ARRAYPOLAR/);
  assert.match(en['draw.kind.exoffset.hint'], /OFFSET planner/);
});

test('the real edits name their undo step and refusal boundary, never as refusals', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const id of REAL_EDITS) {
    const slug = labelSlug(id);
    const key = `${slug}.hint`;
    // The label promises a real command, not a stub.
    assert.doesNotMatch(en[slug], /not implemented/i, `${id} label: ${en[slug]}`);
    assert.doesNotMatch(zh[slug], /未实现/, `${id} zh label: ${zh[slug]}`);
    // The hint describes the real edit and its boundary; a refusal sentence is
    // reserved for the truly unimplemented names in `READ_ONLY`.
    assert.doesNotMatch(en[key], /Named refusal|not implemented/i, `${id} hint: ${en[key]}`);
    assert.match(en[key], /one undo step/i, `${id} hint names the undo step: ${en[key]}`);
    assert.match(en[key], /nothing written on refusal/i, `${id} hint names the refusal boundary: ${en[key]}`);
    assert.ok(zh[key].length > 8, `zh ${key}`);
    assert.match(zh[key], /一步撤销/, `${id} zh hint names the undo step: ${zh[key]}`);
    assert.match(zh[key], /零写入/, `${id} zh hint names the refusal boundary: ${zh[key]}`);
  }
});

test('the reports and refusals promise no drawing effect', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const id of READ_ONLY) {
    const key = `${labelSlug(id)}.hint`;
    if (id === 'UNITS') {
      // UNITS now opens the Drawing Units dialog over the real header and writes
      // through the typed UNITS forms; the hint names the dialog and the gap.
      assert.match(en[key], /Drawing Units dialog/i, `UNITS hint: ${en[key]}`);
      assert.match(en[key], /not supported/i, `UNITS hint names the gap: ${en[key]}`);
      assert.ok(zh[key].length > 8, `zh ${key}`);
      continue;
    }
    assert.match(
      en[key],
      /not available|unavailable|not supported|^no |\bno\b|unsupported|refused|cannot|never|read-only|owned by|does not|is not|are not/i,
      `${id} hint must be honest: ${en[key]}`,
    );
    assert.ok(zh[key].length > 8, `zh ${key}`);
  }
});

test('the Wave 9 names are advertised and admitted with a drawing', () => {
  for (const id of BATCH) {
    assert.equal(isSupportedCommand(id), true, `${id} must be in the loaded vocabulary`);
    const admission = admitCommandText(id, { status: DOC });
    assert.deepEqual(admission, { kind: 'admitted', command: id, reasonKey: null }, id);
  }
});

test('the Wave 9 names are disabled on the start page with the no-document sentence', () => {
  for (const id of BATCH) {
    const admission = admitCommandText(id, { status: NO_DOC });
    assert.equal(admission.kind, 'unavailable', id);
    assert.equal(admission.reasonKey, 'plot.no_document', `${id} says a drawing must be open`);
  }
});
