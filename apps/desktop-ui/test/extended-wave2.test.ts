// The 2026-11-09 Wave 2 batch of payload-free command-line names.
//
// Thirty names are wired into the chrome so the command line can complete them:
// ten session tokens with **no renderer effect** (DRAGMODE/APERTURE/ISOPLANE/
// HIGHLIGHTNEW/TRAYSETTINGS/TEXTSCR/GRAPHSCR/FINDINCLUDE/FINDMATCH/
// REVCLOUDPROPERTIES), eight **read-only reports** (SYSVARMONITOR/SYSVDLG/
// VTOPTIONS/ALIASEDIT/WHOHAS/ACADINFO/PTYPE/SCALELISTEDIT) and twelve **named
// refusals** (HYPERLINKOPTIONS through MVSETUP). The Rust lane is the behaviour
// authority; this suite pins only the user-facing surface: one catalog row each,
// real label and hint keys in both catalogs, membership in the host vocabulary
// mirror, and the "needs an open drawing" rule with no capability gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import {
  admitCommandText, isSupportedCommand, setCommandCatalog,
} from '../src/commands/commands.ts';
import { CAPABILITY_GATES, DOCUMENT_SCOPED_COMMANDS } from '../src/commands/gating.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

const BATCH = [
  // Session tokens with no renderer/chrome consumer left.
  'DRAGMODE', 'APERTURE', 'ISOPLANE', 'HIGHLIGHTNEW', 'FINDINCLUDE',
  'REVCLOUDPROPERTIES',
  // TEXTSCR/GRAPHSCR/FINDMATCH are wired to real consumers (the text-screen
  // surface and the FIND matcher) and are checked separately below.
  'TEXTSCR', 'GRAPHSCR', 'FINDMATCH',
  // Read-only reports.
  'SYSVARMONITOR', 'SYSVDLG', 'VTOPTIONS', 'ALIASEDIT', 'WHOHAS', 'ACADINFO',
  'PTYPE', 'SCALELISTEDIT',
  // Named refusals (and MVIEW, which is now a real rectangular write).
  'HYPERLINKOPTIONS', 'INPUTSEARCHOPTIONS', '-INPUTSEARCHOPTIONS', 'SIGVALIDATE',
  'BASE', 'LIMITS', 'VIEWPLOTDETAILS', 'VPLAYER', 'MVIEW', 'PSBSCALE', 'PSTSCALE',
  'MVSETUP',
];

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

test('every Wave 2 command is catalogued exactly once with real label and hint keys', async () => {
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
    // No file I/O is involved, so no capability boolean may gate these names.
    assert.equal(CAPABILITY_GATES[id], undefined, `${id} must not carry a capability gate`);
  }
});

test('the Wave 2 hints state the honest boundary and never promise an effect', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const id of BATCH) {
    const key = `${labelSlug(id)}.hint`;
    // Every hint says the command is read-only, a token, or a named refusal.
    for (const [locale, catalog] of [['en', en], ['zh-CN', zh]]) {
      const hint = catalog[key];
      assert.equal(typeof hint, 'string', `${locale} ${key}`);
      assert.ok(hint.length > 20, `${locale} ${key} must say something specific`);
    }
    const english = en[key];
    if (id === 'MVIEW') {
      // MVIEW is a real write now, not a named refusal.
      assert.match(english, /rectangular paper-space viewport/i, `${id} hint: ${english}`);
      continue;
    }
    if (id === 'TEXTSCR' || id === 'GRAPHSCR') {
      assert.match(english, /text screen/i, `${id} hint names its surface: ${english}`);
      continue;
    }
    if (id === 'FINDMATCH') {
      assert.match(english, /case-sensitive/i, `${id} hint names the matching mode: ${english}`);
      continue;
    }
    if (id === 'REVCLOUDPROPERTIES') {
      // A real session-token setter/consumer now, not a read-only refusal.
      assert.match(english, /reports the session arc-length token/i, `${id} hint: ${english}`);
      assert.match(english, /sets it/i, `${id} hint names the setter: ${english}`);
      assert.match(english, /REVCLOUD consumes it/i, `${id} hint names the consumer: ${english}`);
      assert.match(english, /explicit ARC/i, `${id} hint states the explicit override: ${english}`);
      continue;
    }
    assert.match(
      english,
      /read-only|session token|never|not available|unavailable|not supported|^no |\bno\b|unsupported|refused|cannot|owned by|does not|is not|are not/i,
      `${id} hint must state its boundary: ${english}`,
    );
  }
});

test('TRAYSETTINGS owns a real chrome surface and is not document-scoped', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const rows = COMMAND_CATALOG.filter(command => command.id === 'TRAYSETTINGS');
  assert.equal(rows.length, 1, 'TRAYSETTINGS must appear exactly once');
  for (const catalog of [zh, en]) {
    assert.ok(catalog[rows[0].labelKey].length > 0);
    assert.ok(catalog[`${rows[0].labelKey}.hint`].length > 20);
  }
  // The typed word opens the chrome's Tray Settings surface; the programmatic
  // form toggles the session flag. Neither needs a drawing, so the start page
  // must not disable it.
  assert.equal(HOST_NAMES.includes('TRAYSETTINGS'), true);
  assert.equal(DOCUMENT_SCOPED_COMMANDS.includes('TRAYSETTINGS'), false);
  assert.equal(CAPABILITY_GATES.TRAYSETTINGS, undefined);
  assert.deepEqual(admitCommandText('TRAYSETTINGS', { status: NO_DOC }), {
    kind: 'admitted', command: 'TRAYSETTINGS', reasonKey: null,
  });
});

test('the Wave 2 names are advertised by the host vocabulary and admitted with a drawing', () => {
  for (const id of BATCH) {
    assert.equal(isSupportedCommand(id), true, `${id} must be in the loaded vocabulary`);
    const admission = admitCommandText(id, { status: DOC });
    assert.deepEqual(admission, { kind: 'admitted', command: id, reasonKey: null }, id);
  }
});

test('the Wave 2 names are disabled on the start page with the no-document sentence', () => {
  for (const id of BATCH) {
    const admission = admitCommandText(id, { status: NO_DOC });
    assert.equal(admission.kind, 'unavailable', id);
    assert.equal(admission.reasonKey, 'plot.no_document', `${id} says a drawing must be open`);
  }
});
