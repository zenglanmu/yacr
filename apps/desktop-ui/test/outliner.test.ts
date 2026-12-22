// The Outliner tray wire: the host's row shape is kept verbatim, malformed rows
// are dropped instead of invented, and the collapse projection hides exactly a
// collapsed row's subtree. Selection is a separate dispatch (`cad_select_entities`).

import assert from 'node:assert/strict';
import test from 'node:test';

import {
  OUTLINER_ERASE_COMMAND,
  OUTLINER_COMMAND,
  OUTLINER_ZOOM_COMMAND,
  groupCreateCommand,
  groupEditCommand,
  groupRenameCommand,
  outlinerEraseSelectionCommand,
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

const ROWS = [
  { kind: 'group', id: 1, label: 'walls', depth: 0, hasChildren: true, selectable: true, selectIds: [10, 11] },
  { kind: 'entity', id: 10, label: 'AcDbLine #10', depth: 1, hasChildren: false, selectable: true, selectIds: [10] },
  { kind: 'entity', id: 11, label: 'AcDbLine #11', depth: 1, hasChildren: false, selectable: true, selectIds: [11] },
  { kind: 'insert', id: 4, label: 'Widget #4', depth: 0, hasChildren: true, selectable: true, selectIds: [4] },
  { kind: 'member', id: 5, label: 'AcDbCircle #5', depth: 1, hasChildren: false, selectable: false, selectIds: [] },
];

test('a full answer keeps the host rows, order and select ids', () => {
  const answer = parseOutlinerAnswer({ revision: 7, rows: ROWS, total: 5, truncated: false });
  assert.equal(answer.revision, 7);
  assert.equal(answer.total, 5);
  assert.equal(answer.truncated, false);
  assert.deepEqual(answer.rows.map(row => row.label), ROWS.map(row => row.label));
  assert.deepEqual(answer.rows[0].selectIds, [10, 11]);
});

test('a malformed row is dropped, never invented', () => {
  const answer = parseOutlinerAnswer({
    rows: [
      null,
      { kind: '', id: 1, label: 'x' },
      { kind: 'entity', id: 1.5, label: 'x' },
      { kind: 'entity', id: 2, label: null },
      ROWS[1],
    ],
    total: 9,
  });
  assert.deepEqual(answer.rows.map(row => row.id), [10]);
  assert.equal(answer.total, 9, 'the host total is not recomputed');
});

test('a member row without select ids is not selectable', () => {
  const answer = parseOutlinerAnswer({ rows: [
    { kind: 'member', id: 5, label: 'm', depth: 1, hasChildren: false, selectable: true, selectIds: [] },
  ] });
  assert.equal(answer.rows[0].selectable, false);
});

test('a non-object answer is a named transport fault', () => {
  assert.throws(() => parseOutlinerAnswer(null), /outliner\.invalid_answer/);
});

test('collapsing a container hides exactly its contiguous subtree', () => {
  const rows = parseOutlinerAnswer({ rows: ROWS }).rows;
  assert.equal(visibleOutlinerRows(rows, new Set()).length, 5);
  const groupKey = outlinerRowKey({ kind: 'group', id: 1 });
  const collapsedGroup = visibleOutlinerRows(rows, new Set([groupKey]));
  assert.deepEqual(collapsedGroup.map(row => row.id), [1, 4, 5]);

  const insertKey = outlinerRowKey({ kind: 'insert', id: 4 });
  const collapsedInsert = visibleOutlinerRows(rows, new Set([insertKey]));
  assert.deepEqual(collapsedInsert.map(row => row.id), [1, 10, 11, 4]);

  const both = visibleOutlinerRows(rows, new Set([groupKey, insertKey]));
  assert.deepEqual(both.map(row => row.id), [1, 4]);
});

test('zoom to selection needs a real selection and the admitted ZOOM OBJECT line', () => {
  assert.equal(OUTLINER_ZOOM_COMMAND, 'ZOOM OBJECT');
  assert.equal(outlinerZoomSelectionCommand(3, true), 'ZOOM OBJECT');
  assert.equal(outlinerZoomSelectionCommand(1, true), 'ZOOM OBJECT');
  for (const [selected, available] of [
    [0, true],
    [-1, true],
    [Number.NaN, true],
    [1.5, true],
    ['3', true],
    [null, true],
    [undefined, true],
    [3, false],
    [3, undefined],
    [0, false],
  ]) {
    assert.equal(
      outlinerZoomSelectionCommand(selected, available),
      null,
      `${String(selected)} / ${String(available)}`,
    );
  }
  // The line is admitted verbatim in the concept domain: the words are an
  // argument form of ZOOM, not a separate selector.
  assert.deepEqual(
    admitCommandText('ZOOM OBJECT', { status: LOADED, domain: 'concept' }),
    { kind: 'admitted', command: 'ZOOM OBJECT', reasonKey: null },
  );
});

test('erase needs a real selection and the admitted ERASE line', () => {
  assert.equal(OUTLINER_ERASE_COMMAND, 'ERASE');
  assert.equal(outlinerEraseSelectionCommand(3, true), 'ERASE');
  assert.equal(outlinerEraseSelectionCommand(1, true), 'ERASE');
  for (const [selected, available] of [
    [0, true],
    [-1, true],
    [Number.NaN, true],
    [1.5, true],
    ['3', true],
    [null, true],
    [undefined, true],
    [true, true],
    [3, false],
    [3, undefined],
    [3, 'yes'],
    [0, false],
  ]) {
    assert.equal(
      outlinerEraseSelectionCommand(selected, available),
      null,
      `${String(selected)} / ${String(available)}`,
    );
  }
  // ERASE is a shared payload-free selection command, admitted in the concept
  // domain; a zero-selection status does not stop admission, the panel gate
  // does.
  assert.deepEqual(
    admitCommandText('ERASE', { status: LOADED, domain: 'concept' }),
    { kind: 'admitted', command: 'ERASE', reasonKey: null },
  );
  assert.deepEqual(
    admitCommandText('ERASE', {
      status: { ...LOADED, selection: { count: 0, empty: true, rows: [], mixedKeys: [] } },
      domain: 'concept',
    }),
    { kind: 'admitted', command: 'ERASE', reasonKey: null },
  );
});

test('the read goes through the one frozen command', async () => {
  const seen: string[] = [];
  const answer = await readOutliner(async (command: string) => {
    seen.push(command);
    return { revision: 1, rows: ROWS, total: 5, truncated: false };
  });
  assert.deepEqual(seen, [OUTLINER_COMMAND]);
  assert.equal(answer.rows.length, 5);
});

test('a group rename uses the quoted GROUPEDIT grammar', () => {
  assert.equal(
    groupRenameCommand('walls', 'Walls 2'),
    'GROUPEDIT "walls" RENAME "Walls 2"',
  );
  assert.equal(
    groupRenameCommand('  walls  ', '  walls  '),
    'GROUPEDIT "walls" RENAME "walls"',
  );
});

test('a group name with a quote or line break cannot be addressed', () => {
  for (const value of ['a"b', 'a\nb', 'a\rb', '   ', null, 3]) {
    assert.equal(groupRenameCommand('walls', value), null, String(value));
    assert.equal(groupRenameCommand(value, 'walls'), null, String(value));
  }
});

test('the host hidden flag is preserved, never inferred', () => {
  const answer = parseOutlinerAnswer({
    rows: [
      { kind: 'entity', id: 1, label: 'a', hidden: true, selectIds: [1] },
      { kind: 'entity', id: 2, label: 'b', selectIds: [2] },
    ],
  });
  assert.equal(answer.rows[0].hidden, true);
  assert.equal(answer.rows[1].hidden, false);
});

test('multi-selection unions the selected rows and drops duplicates', () => {
  const rows = parseOutlinerAnswer({ rows: ROWS }).rows;
  const ids = selectedOutlinerIds(rows, new Set([
    outlinerRowKey(rows[0]),
    outlinerRowKey(rows[1]),
    outlinerRowKey(rows[2]),
  ]));
  assert.deepEqual(ids, [10, 11]);
  assert.deepEqual(selectedOutlinerIds(rows, new Set([
    outlinerRowKey(rows[4]),
  ])), [], 'a member row has no selectable ids');
});

test('group-create uses the quoted GROUP grammar and refuses unsafe names', () => {
  assert.equal(groupCreateCommand('Walls'), 'GROUP CREATE "Walls"');
  assert.equal(groupCreateCommand('  My Group  '), 'GROUP CREATE "My Group"');
  for (const name of ['', '   ', 'a"b', 'a\nb', null, 3]) {
    assert.equal(groupCreateCommand(name), null, String(name));
  }
});

test('the parent group is preserved for member rows and null otherwise', () => {
  const answer = parseOutlinerAnswer({ rows: [
    { kind: 'entity', id: 10, label: 'a', parentGroup: 'Walls', selectIds: [10] },
    { kind: 'entity', id: 11, label: 'b', selectIds: [11] },
    { kind: 'group', id: 1, label: 'Walls', selectIds: [10] },
  ] });
  assert.equal(answer.rows[0].parentGroup, 'Walls');
  assert.equal(answer.rows[1].parentGroup, null);
  assert.equal(answer.rows[2].parentGroup, null);
});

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
