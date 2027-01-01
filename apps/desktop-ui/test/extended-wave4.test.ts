// The 2026-11-09 Wave 4 batch of command-line names.
//
// Twenty-eight names are wired into the chrome so the command line can complete
// them: real selection-based 2D edits (CENTERMARK through CHPROP, plus BURST
// now that block attributes are modeled), the real `BSAVE`/`BSAVEAS`
// block-editor saves (Round 63) and the **named refusals** (BSCALE through
// CHSPACE). The Rust lane
// is the behaviour authority (the twelve edits are Work-only there); this suite
// pins only the user-facing surface: one catalog row each, real label and hint
// keys in both catalogs, membership in the host vocabulary mirror, and the
// "needs an open drawing" rule with no capability gate.
//
// `CLIP`/`CLIPIT` were refusals in this batch and graduated to real clip writes
// on 2026-11-15; their selection gate and typed grammar live in
// `clip-command.test.ts`, and they are deliberately absent from `REFUSALS` here
// (they are selection-gated, not document-scoped).
import test from 'node:test';
import assert from 'node:assert/strict';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import {
  admitCommandText, isSupportedCommand, setCommandCatalog,
} from '../src/commands/commands.ts';
import { CAPABILITY_GATES, DOCUMENT_SCOPED_COMMANDS } from '../src/commands/gating.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

const REAL_EDITS = [
  'CENTERMARK', 'CENTERLINE', 'NCOPY', 'COPYTOLAYER', '-COPYTOLAYER',
  'CDORDER', 'FLATTEN', 'XPLODE', 'BTRIM', 'BEXTEND', 'CHANGE', 'CHPROP',
  // ADR-0055 M3: BURST is now a real write (EXPLODE + value-to-TEXT).
  'BURST',
  // Round 63: BSAVE writes the block-edit working set back into the definition
  // (editor stays open); BSAVEAS saves it as a new named block definition.
  'BSAVE', 'BSAVEAS',
];

const REFUSALS = [
  'BSCALE', 'MINSERT', 'BLOCKREPLACE', 'BREPLACE', '-BREPLACE', 'SPLINEDIT',
  'MLEDIT', '-MLEDIT', 'REGION', 'ADDSELECTED',
  'WBLOCK', '-WBLOCK', 'CHSPACE',
];

const BATCH = [...REAL_EDITS, ...REFUSALS];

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

test('every Wave 4 command is catalogued exactly once with real label and hint keys', async () => {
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

test('the real edits state their transaction boundary and partial gap', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const id of REAL_EDITS) {
    const key = `${labelSlug(id)}.hint`;
    assert.ok(en[key].length > 20, `en ${key} must say something specific`);
    assert.ok(zh[key].length > 10, `zh ${key} must say something specific`);
    assert.match(en[key], /one transaction|in one step/i, `${id} must name its transaction rule`);
    assert.match(en[key], /not supported|not implemented|no /i, `${id} must state its honest partial boundary`);
  }
});

test('the refusals say they are named refusals and promise no effect', async () => {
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

test('the Wave 4 names are advertised and admitted with a drawing', () => {
  for (const id of BATCH) {
    assert.equal(isSupportedCommand(id), true, `${id} must be in the loaded vocabulary`);
    const admission = admitCommandText(id, { status: DOC });
    assert.deepEqual(admission, { kind: 'admitted', command: id, reasonKey: null }, id);
  }
});

test('the Wave 4 names are disabled on the start page with the no-document sentence', () => {
  for (const id of BATCH) {
    const admission = admitCommandText(id, { status: NO_DOC });
    assert.equal(admission.kind, 'unavailable', id);
    assert.equal(admission.reasonKey, 'plot.no_document', `${id} says a drawing must be open`);
  }
});
