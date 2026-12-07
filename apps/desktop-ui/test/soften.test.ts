// The Soften Edges panel: a real tray body with one validated angle.
//
// All semantics live in the `SOFTENEDGES` command; the panel only refuses an
// out-of-range input locally (so a click is never meaningless) and dispatches
// the typed line through the ordinary command path.

import test from 'node:test';
import assert from 'node:assert/strict';
import { CONCEPT_TRAY } from '../src/domains/concept/tray.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { HOST_NAMES, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);
const LOADED = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 3, empty: false, rows: [], mixedKeys: [] },
};

test('the concept tray carries a real Soften Edges panel, not a pending one', () => {
  const panel = CONCEPT_TRAY.find(entry => entry.id === 'concept.soften_edges');
  assert.ok(panel);
  assert.equal(panel.kind, 'soften');
  assert.equal(panel.pendingKey, undefined);
});

test('the catalog names SOFTENEDGES once with a real label', () => {
  const rows = COMMAND_CATALOG.filter(command => command.id === 'SOFTENEDGES');
  assert.equal(rows.length, 1);
  assert.equal(rows[0].labelKey, 'draw.kind.softenedges');
});

test('the panel validates 0..=180 and dispatches the typed SCENE-like line', async () => {
  // The soften body moved to the display-bodies module.
  const source = await readModule('domains/ui/tray-display-bodies.tsx');
  assert.match(source, /shell\.canCommand\('SOFTENEDGES'\)/);
  assert.match(source, /parsed >= 0 && parsed <= 180/);
  assert.match(source, /SOFTENEDGES \$\{parsed\}/);
});

test('the Soften Edges panel dispatches an admitted angle', () => {
  for (const line of ['SOFTENEDGES 0', 'SOFTENEDGES 20', 'SOFTENEDGES 22.5', 'SOFTENEDGES 180']) {
    assert.deepEqual(admitCommandText(line, { status: LOADED }), {
      kind: 'admitted',
      command: line,
      reasonKey: null,
    });
  }
  for (const malformed of ['SOFTENEDGES 181', 'SOFTENEDGES -1', 'SOFTENEDGES abc', 'SOFTENEDGES 20 extra']) {
    const admission = admitCommandText(malformed, { status: LOADED });
    assert.equal(admission.kind, 'unsupported', malformed);
    assert.equal(admission.reasonKey, 'command.unsupported', malformed);
  }
});
