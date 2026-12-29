// The mechanical simple vertical Hole surface contract.
//
// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
// CSINK <diameter> <angle>]` (or `HOLE POINT ...` when the centre comes from
// the selected sketch point, or `HOLE FACE ...` when it comes from the selected
// planar face) is the already-typed host command. The builder
// only refuses inputs the grammar cannot carry (non-finite centre in the
// explicit form, non-positive diameter/depth, non-positive counterbore values,
// a non-positive countersink diameter or an angle outside (0, 180), and CBORE
// + CSINK together); the tray row and ribbon entry are chrome-local and open
// the panel, which owns the typed values and sends the line through the one
// `cad_command` funnel. This is the simple vertical hole slice, not a full
// Hole Wizard.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule, readSplitSource } from './helpers.ts';
import { holeCommand } from '../src/domains/mechanical/hole.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { items, physicalLines } from "./line-exact.ts";

test('the new hole files stay under the 1000-line code ceiling', async () => {
  for (const [label, text] of [
    ['hole.ts', await readModule('domains/mechanical/hole.ts')],
    ['HolePanel.tsx', await readModule('domains/mechanical/HolePanel.tsx')],
    ['app_hole.rs', await readSplitSource(new URL('../../../crates/cad-app/src/app_hole.rs', import.meta.url))],
    ['hole.rs', await readSplitSource(new URL('../../../crates/cad-app/src/tests/drawing/hole.rs', import.meta.url))],
  ] as const) {
    assert.ok(physicalLines(text) <= 1000, `${label} is ${physicalLines(text)} lines`);
  }
});
