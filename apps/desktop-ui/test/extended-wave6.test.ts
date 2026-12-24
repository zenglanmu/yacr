// The 2026-11-09 Wave 6 batch of command-line names.
//
// Thirty names are wired into the chrome so the command line can complete them:
// three **session tokens** (DWGLOG, LOGFILEON, LOGFILEOFF), two **read-only
// reports** (DWGPROPS, DWFFORMAT), the real multi-page **EXPORTPDF** export
// (bare command opens the path prompt) and twenty-three **named refusals**
// (SAVEALL through AUTOPUBLISH). The Rust lane is the behaviour authority; this
// suite pins only the user-facing surface: one catalog row each, real label and
// hint keys in both catalogs, membership in the host vocabulary mirror, and the
// "needs an open drawing" rule with no capability gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import {
  admitCommandText, isSupportedCommand, setCommandCatalog,
} from '../src/commands/commands.ts';
import { CAPABILITY_GATES, DOCUMENT_SCOPED_COMMANDS } from '../src/commands/gating.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

const TOKENS = ['DWGLOG', 'LOGFILEON', 'LOGFILEOFF'];

const REPORTS = ['DWGPROPS', 'DWFFORMAT'];

const REFUSALS = [
  'SAVEALL', 'QNEW', 'REVERT', 'CLOSEALL', 'CLOSEALLOTHER', 'QQUIT', 'QUIT',
  // STYLESMANAGER moved to a chrome-local read-only inspector (see plot-style-table.test.ts).
  'PROPULATE', 'PLOTTERMANAGER', 'EXPORTSETTINGS', 'PREVIEW',
  'EXPORTLAYOUT', 'PLOTSTAMP', '-PLOTSTAMP', '-PLOT', '-EXPORT', 'ETRANSMIT',
  '-ETRANSMIT', 'ARCHIVE', '-ARCHIVE', 'PUBLISH', '-PUBLISH', 'AUTOPUBLISH',
];

const BATCH = [...TOKENS, ...REPORTS, ...REFUSALS];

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

test('every Wave 6 command is catalogued exactly once with real label and hint keys', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const glyphs = await iconNames();
  for (const id of BATCH) {
    const rows = COMMAND_CATALOG.filter(command => command.id === id);
    assert.equal(rows.length, 1, `${id} must appear exactly once`);
    const [row] = rows;
    assert.equal(row.labelKey, labelSlug(id), `${id} names its own label key`);
    // An unknown icon name would silently render the `dot` fallback.
    assert.ok(glyphs.has(row.icon), `icons.tsx must define '${row.icon}' for ${id}`);
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[row.labelKey], 'string', `${locale} missing ${row.labelKey}`);
      assert.equal(typeof catalog[`${row.labelKey}.hint`], 'string', `${locale} missing ${row.labelKey}.hint`);
    }
    assert.equal(HOST_NAMES.includes(id), true, `${id} must be in the vocabulary mirror`);
    assert.equal(DOCUMENT_SCOPED_COMMANDS.includes(id), true, `${id} needs an open drawing`);
    // No file I/O is involved here, so no capability boolean may gate these names.
    assert.equal(CAPABILITY_GATES[id], undefined, `${id} must not carry a capability gate`);
  }
});

test('the three tokens and two reports state their read-only boundaries', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const id of [...TOKENS, ...REPORTS]) {
    const key = `${labelSlug(id)}.hint`;
    assert.ok(en[key].length > 20, `en ${key} must say something specific`);
    assert.ok(zh[key].length > 10, `zh ${key} must say something specific`);
    assert.match(en[key], /read-only|session .*token|no-op/i, `${id} must state its boundary`);
    assert.match(en[key], /not supported|no |not implemented/i, `${id} must state its honest gap`);
  }
});

test('the Wave 6 named refusals say they are named refusals and promise no effect', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const id of REFUSALS) {
    const key = `${labelSlug(id)}.hint`;
    assert.match(
      en[key],
      /not available|unavailable|not supported|^no |\bno\b|unsupported|refused|cannot|owned by|does not|is not|are not/i,
      `${id} hint must state its unavailability: ${en[key]}`,
    );
    assert.ok(zh[key].length > 10, `zh ${key}`);
  }
});

test('the Wave 6 names are advertised and admitted with a drawing', () => {
  for (const id of BATCH) {
    assert.equal(isSupportedCommand(id), true, `${id} must be in the loaded vocabulary`);
    const admission = admitCommandText(id, { status: DOC });
    assert.deepEqual(admission, { kind: 'admitted', command: id, reasonKey: null }, id);
  }
});

test('the Wave 6 names are disabled on the start page with the no-document sentence', () => {
  for (const id of BATCH) {
    const admission = admitCommandText(id, { status: NO_DOC });
    assert.equal(admission.kind, 'unavailable', id);
    assert.equal(admission.reasonKey, 'plot.no_document', `${id} says a drawing must be open`);
  }
});

test('EXPORTPDF is a real multi-page export with its own path prompt', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const rows = COMMAND_CATALOG.filter(command => command.id === 'EXPORTPDF');
  assert.equal(rows.length, 1, 'EXPORTPDF appears exactly once in the catalog');
  const [row] = rows;
  assert.equal(row.labelKey, 'draw.kind.exportpdf');
  assert.equal(HOST_NAMES.includes('EXPORTPDF'), true);
  assert.equal(DOCUMENT_SCOPED_COMMANDS.includes('EXPORTPDF'), true);
  assert.equal(CAPABILITY_GATES.EXPORTPDF, undefined);

  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    assert.match(catalog['draw.kind.exportpdf.hint'], /EXPORTPDF <path\.pdf>/, locale);
    for (const key of [
      'title', 'close', 'note', 'path_label', 'path_placeholder', 'export_action',
      'path_invalid', 'unavailable', 'failed', 'submitted',
    ]) {
      assert.equal(
        typeof catalog[`exportpdf_dialog.${key}`],
        'string',
        `${locale} missing exportpdf_dialog.${key}`,
      );
    }
  }

  // Bare EXPORTPDF is admitted with a drawing (the chrome opens its path
  // prompt); the typed form is admitted with its typed-case path intact.
  assert.deepEqual(admitCommandText('EXPORTPDF', { status: DOC }), {
    kind: 'admitted', command: 'EXPORTPDF', reasonKey: null,
  });
  assert.deepEqual(admitCommandText('EXPORTPDF /tmp/My Sheets.PDF', { status: DOC }), {
    kind: 'admitted', command: 'EXPORTPDF /tmp/My Sheets.PDF', reasonKey: null,
  });
  // A non-PDF destination is outside the local grammar and never reaches IPC.
  assert.deepEqual(admitCommandText('EXPORTPDF /tmp/sheets.txt', { status: DOC }), {
    kind: 'unsupported', command: 'EXPORTPDF /tmp/sheets.txt', reasonKey: 'command.unsupported',
  });
  // It is a shared-base command: every application domain admits it.
  for (const domain of ['cad2d', 'bim', 'concept', 'mechanical']) {
    assert.equal(
      admitCommandText('EXPORTPDF /tmp/sheets.pdf', { status: DOC, domain }).kind,
      'admitted',
      domain,
    );
  }
  // The batch publisher stays a named refusal: EXPORTPDF is not a publish
  // command and must not claim DSD/multi-document/DWF support.
  for (const id of ['PUBLISH', '-PUBLISH']) {
    const [refusal] = COMMAND_CATALOG.filter(command => command.id === id);
    assert.match(
      en[`${refusal.labelKey}.hint`],
      /remain unsupported|not available|no batch publish model/i,
      id,
    );
    assert.ok(zh[`${refusal.labelKey}.hint`].length > 10, id);
  }
});
