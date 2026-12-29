// The Outliner tray wire: the host's row shape is kept verbatim, malformed rows
// are dropped instead of invented, and the collapse projection hides exactly a
// collapsed row's subtree. Selection is a separate dispatch (`cad_select_entities`).

import assert from 'node:assert/strict';
import test from 'node:test';

import {
  OUTLINER_ERASE_COMMAND,
  OUTLINER_COMMAND,
  OUTLINER_MENU_ITEMS,
  OUTLINER_ZOOM_COMMAND,
  buildOutlinerRowMenu,
  groupCreateCommand,
  groupEditCommand,
  groupRenameCommand,
  outlinerEraseSelectionCommand,
  outlinerMenuItems,
  outlinerRowDeletable,
  outlinerRowRenamable,
  selectedOutlinerIds,
  ungroupCommands,
  outlinerRowKey,
  outlinerZoomSelectionCommand,
  parseOutlinerAnswer,
  reorderPlan,
  readOutliner,
  visibleOutlinerRows,
} from '../src/domains/concept/outliner.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { CONCEPT_TRAY } from '../src/domains/concept/tray.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import { HOST_NAMES, readModule } from './helpers.ts';
import { LOADED, ROWS } from "./full-answer.ts";

test('regroup commands use GROUPEDIT with quoted names and deduplicated ids', () => {
  assert.equal(groupEditCommand('Walls', 'ADD', [10, 11, 10]), 'GROUPEDIT "Walls" ADD 10,11');
  assert.equal(groupEditCommand('  Walls  ', 'REMOVE', [10]), 'GROUPEDIT "Walls" REMOVE 10');
  for (const group of ['', 'a"b', 'a\nb', null]) {
    assert.equal(groupEditCommand(group, 'ADD', [10]), null, String(group));
  }
  for (const ids of [[], ['10'], [1.5], [-2]]) {
    assert.equal(groupEditCommand('Walls', 'ADD', ids), null, String(ids));
  }
});

test('ungroup commands group the selected rows by their old parent', () => {
  const rows = parseOutlinerAnswer({ rows: [
    { kind: 'group', id: 1, label: 'Walls', selectable: true, selectIds: [10, 11] },
    { kind: 'entity', id: 10, label: 'a', parentGroup: 'Walls', selectable: true, selectIds: [10] },
    { kind: 'entity', id: 11, label: 'b', parentGroup: 'Walls', selectable: true, selectIds: [11] },
    { kind: 'entity', id: 12, label: 'c', parentGroup: 'Roof', selectable: true, selectIds: [12] },
    { kind: 'entity', id: 13, label: 'd', selectable: true, selectIds: [13] },
  ] }).rows;
  const commands = ungroupCommands(rows, new Set([
    outlinerRowKey(rows[0]),
    outlinerRowKey(rows[1]),
    outlinerRowKey(rows[2]),
    outlinerRowKey(rows[3]),
    outlinerRowKey(rows[4]),
  ]));
  assert.deepEqual(commands, [
    'GROUPEDIT "Walls" REMOVE 10,11',
    'GROUPEDIT "Roof" REMOVE 12',
  ]);
  assert.deepEqual(ungroupCommands(rows, new Set([outlinerRowKey(rows[4])])), []);
});

test('reorder plans use the sibling as reference and skip groups', () => {
  const rows = parseOutlinerAnswer({ rows: [
    { kind: 'group', id: 1, label: 'Walls', depth: 0, selectable: true, selectIds: [10] },
    { kind: 'entity', id: 10, label: 'a', depth: 0, selectable: true, selectIds: [10] },
    { kind: 'entity', id: 11, label: 'b', depth: 0, selectable: true, selectIds: [11] },
  ] }).rows;
  assert.deepEqual(
    reorderPlan(rows, outlinerRowKey(rows[2]), 'up'),
    { ids: [10, 11], command: 'DRAWORDER BELOW' },
  );
  assert.deepEqual(
    reorderPlan(rows, outlinerRowKey(rows[1]), 'down'),
    { ids: [11, 10], command: 'DRAWORDER ABOVE' },
  );
  assert.equal(reorderPlan(rows, outlinerRowKey(rows[0]), 'up'), null);
  assert.equal(reorderPlan(rows, outlinerRowKey(rows[1]), 'up'), null);
  assert.equal(reorderPlan(rows, outlinerRowKey(rows[2]), 'down'), null);
});

test('group members can be reordered among their own siblings', () => {
  const rows = parseOutlinerAnswer({ rows: [
    { kind: 'group', id: 1, label: 'Walls', depth: 0, selectable: true, selectIds: [10, 11] },
    { kind: 'entity', id: 10, label: 'a', depth: 1, parentGroup: 'Walls', selectable: true, selectIds: [10] },
    { kind: 'entity', id: 11, label: 'b', depth: 1, parentGroup: 'Walls', selectable: true, selectIds: [11] },
    { kind: 'entity', id: 12, label: 'c', depth: 1, parentGroup: 'Roof', selectable: true, selectIds: [12] },
  ] }).rows;
  assert.deepEqual(
    reorderPlan(rows, outlinerRowKey(rows[2]), 'up'),
    { ids: [10, 11], command: 'DRAWORDER BELOW' },
  );
  assert.equal(reorderPlan(rows, outlinerRowKey(rows[1]), 'up'), null);
  assert.equal(reorderPlan(rows, outlinerRowKey(rows[2]), 'down'), null);
  assert.equal(reorderPlan(rows, outlinerRowKey(rows[0]), 'down'), null);
});

test('every Outliner write passes chrome admission verbatim', () => {
  const lines = [
    groupCreateCommand('Walls'),
    groupCreateCommand('My Group'),
    groupRenameCommand('Walls', 'Walls 2'),
    groupEditCommand('Walls', 'ADD', [10, 11]),
    groupEditCommand('My Group', 'REMOVE', [10]),
    'HIDEOBJECTS',
    'SHOWOBJECTS',
    'UNISOLATEOBJECTS',
    'DRAWORDER BELOW',
    'DRAWORDER ABOVE',
  ];
  for (const line of lines) {
    assert.ok(line);
    const admission = admitCommandText(line, { status: LOADED });
    assert.equal(admission.kind, 'admitted', line);
    assert.equal(admission.command, line, line);
  }
  // The same builders over the parsed rows: ungroup and reorder plans.
  const rows = parseOutlinerAnswer({ rows: [
    { kind: 'group', id: 1, label: 'Walls', depth: 0, selectable: true, selectIds: [10, 11] },
    { kind: 'entity', id: 10, label: 'a', depth: 1, parentGroup: 'Walls', selectable: true, selectIds: [10] },
    { kind: 'entity', id: 11, label: 'b', depth: 1, parentGroup: 'Walls', selectable: true, selectIds: [11] },
  ] }).rows;
  const ungroup = ungroupCommands(rows, new Set([outlinerRowKey(rows[1]), outlinerRowKey(rows[2])]));
  assert.deepEqual(ungroup, ['GROUPEDIT "Walls" REMOVE 10,11']);
  const plan = reorderPlan(rows, outlinerRowKey(rows[2]), 'up');
  assert.ok(plan);
  for (const line of [...ungroup, plan.command]) {
    const admission = admitCommandText(line, { status: LOADED });
    assert.equal(admission.kind, 'admitted', line);
    assert.equal(admission.command, line, line);
  }
  // A quoted rename target with spaces is one name, not three tokens.
  for (const malformed of ['GROUPEDIT "Walls" RENAME', 'GROUPEDIT "Walls" MOVE 1', 'GROUP CREATE "Walls']) {
    const admission = admitCommandText(malformed, { status: LOADED });
    assert.equal(admission.kind, 'unsupported', malformed);
    assert.equal(admission.reasonKey, 'command.unsupported', malformed);
  }
});

test('the Outliner body routes every write through the shared builders', async () => {
  const source = await readModule('domains/ui/outliner-body.tsx');
  // Grouping, renaming, regrouping, ungrouping and reordering all use the
  // builders the tests above pin; the body never assembles its own grammar.
  assert.match(source, /groupCreateCommand\(groupName\)/);
  assert.match(source, /groupRenameCommand\(row\.label, renameValue\)/);
  assert.match(source, /groupEditCommand\(/);
  assert.match(source, /ungroupCommands\(rows, dragKeys\)/);
  assert.match(source, /reorderPlan\(rows/);
  // Hide/show and reorder run the ordinary command path, gated by the shell.
  assert.match(source, /shell\.runCommand\('HIDEOBJECTS'\)/);
  assert.match(source, /shell\.runCommand\('SHOWOBJECTS'\)/);
  for (const gate of ['GROUP', 'GROUPEDIT', 'DRAWORDER', 'HIDEOBJECTS', 'SHOWOBJECTS']) {
    assert.match(source, new RegExp(`canCommand\\('${gate}'\\)`), gate);
  }
  // Erase goes through the host selection gate and the one command funnel, not
  // a local row mutation or a confirmation dialog.
  assert.match(source, /outlinerEraseSelectionCommand\(/);
  assert.match(source, /shell\.canCommand\('ERASE'\)/);
  assert.match(source, /shell\.submitCommand\(eraseCommand\)/);
  assert.doesNotMatch(source, /window\.confirm|globalThis\.confirm/);
  // No direct document mutation: no group/reorder wire bypasses the command
  // path, and the body never calls `invoke('<command>', …)` itself (its only
  // `invoke` uses are the read/selection helpers, passed by reference).
  assert.doesNotMatch(source, /cad_group|cad_reorder/);
  assert.doesNotMatch(source, /invoke\(\s*'/);
});

test('the Outliner menu action opens the tray panel through the shared action table', () => {
  assert.ok(
    CONCEPT_TRAY.some(panel => panel.id === 'concept.outliner'),
    'concept.outliner must exist in the concept tray',
  );
  resetDomainStore();
  PANEL_ACTIONS.outliner();
  assert.equal(domainStoreSnapshot().trayHidden, false);
  assert.equal(domainStoreSnapshot().focusedPanel, 'concept.outliner');
  resetDomainStore();
});
