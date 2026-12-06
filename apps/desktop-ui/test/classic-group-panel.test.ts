// Contract tests for the classic group panel's pure helpers.
//
// Groups are persisted document data (`tables/groups.json`); the panel sends the
// typed `GROUP` / `GROUPEDIT` / `GROUP DELETE` lines and reconstructs the
// `cad_select_entities` payload. These tests pin the command quoting, the name
// validation, the safe-id rules and the exact selection request, so a regression
// cannot silently truncate a u128 id or invent a group.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  createGroupCommand,
  deleteGroupCommand,
  groupMemberSelection,
  groupNameError,
  removeGroupMemberCommand,
  renameGroupCommand,
  selectGroupMembers,
} from '../src/classic/group-commands.ts';

const members = [
  { entityId: '20', instancePath: [] },
  { entityId: '21', instancePath: [] },
];

test('group commands quote the name and validate empty/quote names', () => {
  assert.equal(groupNameError(''), 'classicgroup.invalid.empty_name');
  assert.equal(groupNameError('   '), 'classicgroup.invalid.empty_name');
  assert.equal(groupNameError('Walls "A"'), 'classicgroup.invalid.quote');
  assert.equal(groupNameError(' Walls '), null);

  assert.equal(createGroupCommand(' Walls '), 'GROUP CREATE "Walls"');
  assert.equal(renameGroupCommand('Walls', 'Inner Walls'), 'GROUPEDIT "Walls" RENAME "Inner Walls"');
  assert.equal(deleteGroupCommand('Walls'), 'GROUP DELETE "Walls"');
  assert.equal(removeGroupMemberCommand('Walls', '20'), 'GROUPEDIT "Walls" REMOVE 20');
});

test('member ids parse only when every id is a safe top-level handle', () => {
  assert.deepEqual(groupMemberSelection(members), { ok: true, entityIds: [20, 21] });
  assert.deepEqual(groupMemberSelection([]), {
    ok: false, reasonKey: 'classicgroup.refusal.no_members',
  });
  assert.deepEqual(groupMemberSelection([{ entityId: '20', instancePath: ['7'] }]), {
    ok: false, reasonKey: 'classicgroup.refusal.instance_path',
  });
  assert.deepEqual(groupMemberSelection([{ entityId: '9007199254740993', instancePath: [] }]), {
    ok: false,
    reasonKey: 'classicgroup.refusal.unsafe_id',
    params: { entityId: '9007199254740993' },
  });
  assert.deepEqual(groupMemberSelection([{ entityId: '1e3', instancePath: [] }]), {
    ok: false,
    reasonKey: 'classicgroup.refusal.unsafe_id',
    params: { entityId: '1e3' },
  });
});

test('select members sends the exact cad_select_entities payload', async () => {
  const calls = [];
  const invoke = async (command, args) => {
    calls.push({ command, args });
    return { accepted: true };
  };
  assert.deepEqual(await selectGroupMembers(invoke, members), { ok: true });
  assert.deepEqual(calls, [
    { command: 'cad_select_entities', args: { entityIds: [20, 21] } },
  ]);
});

test('a refused id/path never reaches the host and its text is surfaced', async () => {
  const calls = [];
  const invoke = async (command, args) => {
    calls.push({ command, args });
    return { accepted: true };
  };
  const unsafe = await selectGroupMembers(invoke, [
    { entityId: '340282366920938463463374607431768211455', instancePath: [] },
  ]);
  assert.equal(unsafe.ok, false);
  assert.equal(calls.length, 0, 'an unsafe id is refused before invoke');

  const failing = async () => { throw new Error('selection.unknown_entity: 20'); };
  assert.deepEqual(await selectGroupMembers(failing, members), {
    ok: false,
    reasonKey: 'classicgroup.select_failed',
    params: { reason: 'selection.unknown_entity: 20' },
  });
});
