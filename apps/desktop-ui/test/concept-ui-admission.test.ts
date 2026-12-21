// The concept tray's complete command surface: every action a panel can fire is
// admitted locally and reaches exactly one `cad_command` with the line as built.
//
// This is the whole-tray counterpart to the per-panel tests. The bug class is the
// one commit 0473a4a6 fixed for Materials: a panel builder existed, the host
// parser existed, but the chrome argument table had no row, so admission answered
// `command.unsupported` and the button never reached the host. Each family below
// therefore checks both halves: `admitCommandText` says `admitted`, and
// `queueCadCommand` sends one `cad_command` carrying that exact line.
import test from 'node:test';
import assert from 'node:assert/strict';

import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { queueCadCommand } from '../src/cad/cad-command.ts';
import { HOST_NAMES } from './helpers.ts';
import {
  BUILTIN_MATERIALS,
  materialDeleteCommand,
  paintCommand,
} from '../src/domains/concept/materials.ts';
import {
  componentDefineCommand,
  componentInsertCommand,
  componentMakeUniqueCommand,
  componentReplaceCommand,
} from '../src/domains/concept/components.ts';
import {
  guideStyleColorCommand,
  guideStyleDashCommand,
  styleCommand,
} from '../src/domains/concept/styles.ts';
import { make2dCommand } from '../src/domains/concept/make2d.ts';
import {
  groupCreateCommand,
  groupEditCommand,
  groupRenameCommand,
  outlinerRowKey,
  parseOutlinerAnswer,
  reorderPlan,
  ungroupCommands,
} from '../src/domains/concept/outliner.ts';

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

function recorder() {
  const calls: unknown[][] = [];
  const invoke = async (...args: unknown[]) => { calls.push(args); return { accepted: true }; };
  return { calls, invoke };
}

async function assertDispatches(line: string | null) {
  assert.ok(line);
  const admission = admitCommandText(line, { status: LOADED });
  assert.equal(admission.kind, 'admitted', line);
  assert.equal(admission.command, line, line);
  const { calls, invoke } = recorder();
  const result = await queueCadCommand(invoke as never, line, LOADED, false);
  assert.deepEqual(result, { kind: 'accepted', command: line }, line);
  assert.deepEqual(calls, [['cad_command', { command: line }]], line);
}

const OUTLINER_ROWS = parseOutlinerAnswer({ rows: [
  { kind: 'group', id: 1, label: 'Walls', depth: 0, selectable: true, selectIds: [10, 11] },
  { kind: 'entity', id: 10, label: 'a', depth: 1, parentGroup: 'Walls', selectable: true, selectIds: [10] },
  { kind: 'entity', id: 11, label: 'b', depth: 1, parentGroup: 'Walls', selectable: true, selectIds: [11] },
] }).rows;

test('every concept tray action reaches cad_command exactly once', async () => {
  const key = '4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png';
  const material = BUILTIN_MATERIALS[0];
  const lines: Array<string | null> = [
    // Materials: the palette swatch, one edited row and a delete.
    paintCommand('Red'),
    paintCommand('Dark Wood'),
    `MATERIAL "Red" COLOR 10 20 30`,
    `MATERIAL "Red" TRANSPARENCY 0.5`,
    `MATERIAL "Red" TEXTURE ${key}`,
    `MATERIAL "Red" TEXTURE NONE`,
    `MATERIAL "Red" RENAME "Dark Red"`,
    `MATERIAL "Steel" NEW 10 20 30`,
    `MATERIAL "Glass" NEW 10 20 30 0.5`,
    `MATERIAL "Red" COPY "Dark Red"`,
    materialDeleteCommand(material.name),
    // Components.
    componentInsertCommand('Widget'),
    componentInsertCommand('Cabin Two'),
    componentDefineCommand('Cabin'),
    componentMakeUniqueCommand(),
    componentReplaceCommand('Widget'),
    componentReplaceCommand('Cabin Two'),
    // Styles and the guide/edge writes.
    styleCommand('WIREFRAME'),
    styleCommand('SHADED'),
    guideStyleColorCommand([10, 20, 30]),
    guideStyleDashCommand(true),
    guideStyleDashCommand(false),
    'EDGES',
    'EDGECOLOR 255 128 0',
    'EDGECOLOR DEFAULT',
    // Make2D and Soften.
    make2dCommand({ direction: 'TOP', cut: '', hidden: false }),
    make2dCommand({ direction: 'FRONT', cut: '2.5', hidden: true }),
    'SOFTENEDGES 20',
    // Outliner: create, rename, regroup, ungroup and draw order.
    groupCreateCommand('My Group'),
    groupRenameCommand('Walls', 'Walls 2'),
    groupEditCommand('Walls', 'ADD', [10, 11]),
    groupEditCommand('My Group', 'REMOVE', [10]),
    ...ungroupCommands(OUTLINER_ROWS, new Set([
      outlinerRowKey(OUTLINER_ROWS[1]),
      outlinerRowKey(OUTLINER_ROWS[2]),
    ])),
    reorderPlan(OUTLINER_ROWS, outlinerRowKey(OUTLINER_ROWS[2]), 'up')?.command ?? null,
    'HIDEOBJECTS',
    'SHOWOBJECTS',
    'UNISOLATEOBJECTS',
    // Scenes.
    'SCENE SAVE Overview',
    'SCENE SAVE My Scene',
    'SCENE RESTORE Overview',
    'SCENE DELETE My Scene',
    // Shadows and Fog.
    'SHADOWS ON',
    'SHADOWS OFF',
    'SHADOWS CAST ON',
    'SHADOWS CAST OFF',
    'SHADOWS SUN 90 45',
    'FOG ON',
    'FOG OFF',
    'FOG RANGE 100 1000',
    'FOG COLOR 200 210 220',
    // Capability-report panels and the document read button.
    'MATCHPHOTO',
    'OVERLAYS',
    'MATERIALS',
  ];
  for (const line of lines) await assertDispatches(line);
});

test('the Tags tray uses the chrome-local LAYER selector, never IPC', async () => {
  // `LAYER` opens the layers palette in the chrome; it has no router command.
  // It is still admitted, and the funnel must answer `local` instead of sending
  // a name the host would refuse.
  assert.equal(admitCommandText('LAYER', { status: LOADED }).kind, 'admitted');
  const { calls, invoke } = recorder();
  const result = await queueCadCommand(invoke as never, 'LAYER', LOADED, false);
  assert.deepEqual(result, { kind: 'local', command: 'LAYER' });
  assert.deepEqual(calls, []);
});

test('the tray builders never emit a line chrome admission refuses', () => {
  // The local-syntax gates mirror the host grammars; a malformed shape is the
  // shared refusal before IPC, never an invented argument.
  for (const malformed of [
    'SCENE SAVE',
    'SHADOWS CAST MAYBE',
    'SHADOWS SUN 90',
    'FOG RANGE 100',
    'FOG COLOR 1 2 256',
    'SOFTENEDGES 181',
    'MAKE2D SIDE VISIBLE',
    'GROUPEDIT "Walls" RENAME',
    'INSERT A\nB',
    'BLOCK A\rB',
  ]) {
    const admission = admitCommandText(malformed, { status: LOADED });
    assert.equal(admission.kind, 'unsupported', malformed);
    assert.equal(admission.reasonKey, 'command.unsupported', malformed);
  }
});
