// Block Attribute Manager Edit.../Remove contract (ADR-0055 P1).
//
// The host is the authority for every write and refusal; this suite pins the
// pure command builders, the frontend grammar mirror, admission through the one
// funnel, the dialog wiring and the bilingual catalog.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { isBattmanArgument } from '../src/commands/argument-attribute-grammar.ts';
import {
  BLOCK_ATTRIBUTE_EDIT_MODES,
  BLOCK_ATTRIBUTE_REFUSAL,
  battmanEditCommand,
  battmanRemoveCommand,
  blockAttributeEditDraftFor,
  isBattmanDialogCommand,
} from '../src/cad/block-attribute-dialog.ts';

setCommandCatalog([...HOST_NAMES]);

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const PRODUCT = /autocad|2024/i;

const NO_FLAGS = Object.freeze({
  invisible: false,
  constant: false,
  verify: false,
  preset: false,
  lockedPosition: false,
  annotative: false,
  multipleLines: false,
});

function definition(overrides: Record<string, unknown> = {}) {
  return {
    tag: 'DOOR1',
    prompt: 'Enter value',
    defaultValue: '',
    order: 0,
    flags: { ...NO_FLAGS },
    ...overrides,
  };
}

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0, cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('BATTMAN EDIT sends only the changed fields with the host quoting rules', () => {
  const original = definition();
  const draft = blockAttributeEditDraftFor(original);
  assert.equal(draft.tag, 'DOOR1');
  assert.equal(draft.prompt, 'Enter value');
  assert.equal(draft.defaultValue, '');
  assert.equal(draft.verify, false);
  // An unchanged form is refused instead of sending a no-op line.
  assert.deepEqual(battmanEditCommand('door', original, draft), {
    kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noChange,
  });

  assert.deepEqual(
    battmanEditCommand('door', original, { ...draft, tag: 'DOOR2' }),
    { kind: 'command', command: 'BATTMAN EDIT door DOOR1 TAG DOOR2' },
  );
  assert.deepEqual(
    battmanEditCommand('door', original, { ...draft, prompt: 'Which door?' }),
    { kind: 'command', command: 'BATTMAN EDIT door DOOR1 PROMPT "Which door?"' },
  );
  assert.deepEqual(
    battmanEditCommand('door', original, { ...draft, defaultValue: 'A 1' }),
    { kind: 'command', command: 'BATTMAN EDIT door DOOR1 DEFAULT "A 1"' },
  );
  // Clearing a non-empty prompt/default sends an explicit empty token.
  assert.deepEqual(
    battmanEditCommand('door', original, { ...draft, prompt: '' }),
    { kind: 'command', command: 'BATTMAN EDIT door DOOR1 PROMPT ""' },
  );
  // The six real modes are always sent as a complete list.
  assert.deepEqual(
    battmanEditCommand('door', original, { ...draft, verify: true, lockedPosition: true }),
    { kind: 'command', command: 'BATTMAN EDIT door DOOR1 MODES VERIFY,LOCK' },
  );
  const allOn = definition({
    flags: {
      invisible: true, constant: false, verify: true, preset: true, lockedPosition: true, annotative: true,
      multipleLines: true,
    },
  });
  assert.deepEqual(
    battmanEditCommand('door', allOn, { ...blockAttributeEditDraftFor(allOn), verify: false }),
    {
      kind: 'command',
      command: 'BATTMAN EDIT door DOOR1 MODES INVISIBLE,PRESET,LOCK,ANNOTATIVE,MULTILINE',
    },
  );
  // Clearing every mode is spelled NONE.
  assert.deepEqual(
    battmanEditCommand('door', definition({
      flags: { ...NO_FLAGS, verify: true },
    }), { ...blockAttributeEditDraftFor(definition({ flags: { ...NO_FLAGS, verify: true } })), verify: false }),
    { kind: 'command', command: 'BATTMAN EDIT door DOOR1 MODES NONE' },
  );
  // Every field in the documented order, with spaced block/tag/prompt quoted.
  assert.deepEqual(
    battmanEditCommand(
      'My Block',
      definition({ tag: 'DOOR 1', prompt: 'P', defaultValue: 'D' }),
      {
        tag: 'DOOR 2', prompt: 'New P', defaultValue: 'New D',
        invisible: true, constant: true, verify: true, preset: true, lockedPosition: true, annotative: true,
        multipleLines: true,
      },
    ),
    {
      kind: 'command',
      command: 'BATTMAN EDIT "My Block" "DOOR 1" TAG "DOOR 2" PROMPT "New P" DEFAULT "New D" '
        + 'MODES INVISIBLE,CONSTANT,VERIFY,PRESET,LOCK,ANNOTATIVE,MULTILINE',
    },
  );
});

test('BATTMAN EDIT refuses missing names, unrepresentable text and constant loopholes', () => {
  const original = definition();
  const draft = blockAttributeEditDraftFor(original);
  for (const [block, next, reasonKey] of [
    ['', { ...draft, tag: 'X' }, BLOCK_ATTRIBUTE_REFUSAL.noBlockName],
    [null, { ...draft, tag: 'X' }, BLOCK_ATTRIBUTE_REFUSAL.noBlockName],
    ['door', { ...draft, tag: '  ' }, BLOCK_ATTRIBUTE_REFUSAL.invalidTag],
    ['door', { ...draft, tag: 'A"B' }, BLOCK_ATTRIBUTE_REFUSAL.unrepresentable],
    ['door', { ...draft, prompt: 'say "hi"' }, BLOCK_ATTRIBUTE_REFUSAL.unrepresentable],
    ['door', { ...draft, prompt: 'A\nB' }, BLOCK_ATTRIBUTE_REFUSAL.unrepresentable],
    ['door', { ...draft, defaultValue: 'A\rB' }, BLOCK_ATTRIBUTE_REFUSAL.unrepresentable],
    ['a"b', { ...draft, tag: 'X' }, BLOCK_ATTRIBUTE_REFUSAL.unrepresentable],
  ] as const) {
    assert.deepEqual(
      battmanEditCommand(block, original, next),
      { kind: 'refused', reasonKey },
      `${String(block)} / ${String(next.tag)}`,
    );
  }

  const constant = definition({
    tag: 'SERIAL',
    flags: { ...NO_FLAGS, constant: true },
  });
  const constantDraft = blockAttributeEditDraftFor(constant);
  assert.deepEqual(
    battmanEditCommand('door', constant, { ...constantDraft, tag: 'SERIAL2' }),
    { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.constantTag },
  );
  assert.deepEqual(
    battmanEditCommand('door', constant, { ...constantDraft, verify: true }),
    { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.constantMode },
  );
  assert.deepEqual(
    battmanEditCommand('door', constant, { ...constantDraft, constant: false }),
    { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.constantMode },
  );
  // Prompt/default edits stay available on a constant attribute.
  assert.deepEqual(
    battmanEditCommand('door', constant, { ...constantDraft, prompt: 'Serial number?' }),
    { kind: 'command', command: 'BATTMAN EDIT door SERIAL PROMPT "Serial number?"' },
  );
  assert.equal(BLOCK_ATTRIBUTE_EDIT_MODES.length, 7);
  assert.deepEqual(BLOCK_ATTRIBUTE_EDIT_MODES.map(mode => mode.token), [
    'INVISIBLE', 'CONSTANT', 'VERIFY', 'PRESET', 'LOCK', 'ANNOTATIVE', 'MULTILINE',
  ]);
});

test('BATTMAN REMOVE names the block and tag with explicit refusals', () => {
  assert.deepEqual(battmanRemoveCommand('door', 'DOOR1'), {
    kind: 'command', command: 'BATTMAN REMOVE door DOOR1',
  });
  assert.deepEqual(battmanRemoveCommand('My Block', 'DOOR 1'), {
    kind: 'command', command: 'BATTMAN REMOVE "My Block" "DOOR 1"',
  });
  for (const [block, tag, reasonKey] of [
    ['', 'DOOR1', BLOCK_ATTRIBUTE_REFUSAL.noBlockName],
    ['door', '  ', BLOCK_ATTRIBUTE_REFUSAL.noTag],
    ['door', null, BLOCK_ATTRIBUTE_REFUSAL.noTag],
    ['door', 'A"B', BLOCK_ATTRIBUTE_REFUSAL.unrepresentable],
    ['door', 'A\nB', BLOCK_ATTRIBUTE_REFUSAL.unrepresentable],
    ['a"b', 'DOOR1', BLOCK_ATTRIBUTE_REFUSAL.unrepresentable],
  ] as const) {
    assert.deepEqual(
      battmanRemoveCommand(block, tag),
      { kind: 'refused', reasonKey },
      `${String(block)} / ${String(tag)}`,
    );
  }
});

test('the frontend grammar mirror and admission accept exactly the host forms', () => {
  const valid = [
    'EDIT door DOOR1 TAG DOOR2',
    'EDIT door DOOR1 PROMPT "Which door?"',
    'EDIT door DOOR1 PROMPT "" DEFAULT ""',
    'EDIT door DOOR1 DEFAULT "A 1" MODES INVISIBLE,VERIFY,LOCK,ANNOTATIVE',
    'EDIT door DOOR1 MODES MULTILINE',
    'EDIT door DOOR1 MODES NONE',
    'REMOVE door DOOR1',
    'REMOVE "My Block" "DOOR 1"',
    'APPLY door',
    'APPLY "My Block"',
    'SETTINGS APPLY ON',
    'settings apply off',
  ];
  for (const text of valid) {
    assert.equal(isBattmanArgument(text), true, text);
    assert.equal(admitCommandText(`BATTMAN ${text}`, { status: baseStatus }).kind, 'admitted', text);
  }
  const invalid = [
    '',
    'EDIT',
    'EDIT door',
    'EDIT door DOOR1',
    'EDIT door DOOR1 TAG',
    'EDIT "" DOOR1 TAG X',
    'EDIT door "" TAG X',
    'EDIT door DOOR1 TAG A TAG B',
    'EDIT door DOOR1 PROMPT A PROMPT B',
    'EDIT door DOOR1 DEFAULT A DEFAULT B',
    'EDIT door DOOR1 MODES',
    'EDIT door DOOR1 MODES NONE,VERIFY',
    'EDIT door DOOR1 MULTILINE',
    'EDIT door DOOR1 UNKNOWN X',
    'REMOVE',
    'REMOVE door',
    'REMOVE door DOOR1 EXTRA',
    'REMOVE "" DOOR1',
    'REMOVE door ""',
    'APPLY',
    'APPLY door DOOR1',
    'APPLY ""',
    'SETTINGS',
    'SETTINGS APPLY',
    'SETTINGS APPLY MAYBE',
    'SETTINGS NOPE ON',
    'LIST door DOOR1',
    'EDIT door DOOR1 PROMPT "oops',
  ];
  for (const text of invalid) {
    assert.equal(isBattmanArgument(text), false, text);
    if (text === '') {
      // A bare `BATTMAN` (even with trailing space) is the dialog/report form,
      // never an argument form.
      assert.equal(admitCommandText(`BATTMAN ${text}`, { status: baseStatus }).kind, 'admitted');
      continue;
    }
    assert.equal(admitCommandText(`BATTMAN ${text}`, { status: baseStatus }).kind, 'unsupported', text);
  }
  // User text keeps its typed spelling; only the selector is upper-cased.
  const admitted = admitCommandText('battman edit door DOOR1 prompt "Which Door"', {
    status: baseStatus,
  });
  assert.equal(admitted.kind, 'admitted');
  assert.equal(admitted.command, 'BATTMAN edit door DOOR1 prompt "Which Door"');
  // Bare BATTMAN stays the dialog selector; argument forms are never intercepted.
  assert.equal(isBattmanDialogCommand('BATTMAN'), true);
  assert.equal(isBattmanDialogCommand('BATTMAN EDIT door DOOR1 TAG X'), false);
});

test('the manager wires real Edit and Remove layers and the confirm keeps Cancel safe', async () => {
  const manager = await readModule('components/BlockAttributeManagerDialog.tsx');
  assert.ok(manager.includes("import { EditAttributeDialog } from './EditAttributeDialog.tsx'"));
  assert.ok(manager.includes('<EditAttributeDialog'));
  assert.ok(manager.includes('battmanRemoveCommand('));
  assert.ok(manager.includes('onClick={openEdit}'));
  assert.ok(manager.includes('onClick={openRemove}'));
  assert.ok(manager.includes('await shell.submitCommand(plan.command)'));
  assert.ok(manager.includes('battmanApplyCommand(active.name)'));
  assert.ok(manager.includes('blockAttributeSelectedBlockId(model)'));
  assert.ok(manager.includes('onClick={() => { void apply(); }}'));
  assert.ok(manager.includes('onClick={selectBlock}'));
  assert.ok(manager.includes('block_attribute.manager.remove_confirm_message'));
  assert.ok(manager.includes('data-testid="block-attribute-remove-confirm"'));
  assert.ok(manager.includes('role="alertdialog"'));
  assert.ok(manager.includes('autoFocus'));
  assert.ok(manager.includes('BLOCK_ATTRIBUTE_REFUSAL.lastAttribute'));
  assert.ok(manager.includes('setConfirmRemoveTag(null)'));
  assert.ok(manager.includes('setEditTarget(null)'));
  assert.equal(/[\u3400-\u9fff]/.test(manager), false, 'no hardcoded CJK');

  const edit = await readModule('components/EditAttributeDialog.tsx');
  assert.ok(edit.includes('battmanEditCommand(block, definition, draft)'));
  assert.ok(edit.includes('await shell.submitCommand(plan.command)'));
  assert.ok(edit.includes('BLOCK_ATTRIBUTE_EDIT_MODES.map'));
  assert.ok(edit.includes('blockAttributeEditDraftFor(definition)'));
  assert.equal(edit.includes('data-pending="true"'), false, 'no pending mode remains in the edit layer');
  assert.ok(edit.includes('disabled={constant || shellBusy}'));
  assert.ok(edit.includes('block_attribute.edit.apply_existing_note'));
  assert.ok(edit.includes('block_attribute.edit.constant_locked'));
  assert.equal(/[\u3400-\u9fff]/.test(edit), false, 'no hardcoded CJK');
});

test('every new block-attribute edit/remove key exists in both catalogs', () => {
  const keys = [
    'block_attribute.manager.edit_hint',
    'block_attribute.manager.remove_hint',
    'block_attribute.manager.remove_confirm_title',
    'block_attribute.manager.remove_confirm_message',
    'block_attribute.manager.pending',
    'block_attribute.manager.apply_hint',
    'block_attribute.manager.apply_disabled_hint',
    'block_attribute.manager.apply_unavailable',
    'block_attribute.manager.select_block_hint',
    'block_attribute.manager.select_block_unavailable',
    'block_attribute.manager.select_block_none',
    'block_attribute.manager.sync_hint',
    'block_attribute.settings.pending',
    'block_attribute.settings.apply_existing_hint',
    'block_attribute.settings.apply_existing_session_note',
    'block_attribute.settings.apply_existing_unavailable',
    'block_attribute.settings.apply_existing',
    'block_attribute.edit.title',
    'block_attribute.edit.group.attribute',
    'block_attribute.edit.group.modes',
    'block_attribute.edit.constant_locked',
    'block_attribute.edit.apply_existing_note',
    'block_attribute.edit.ok_hint',
    'block_attribute.field.invisible',
    'block_attribute.field.constant',
    'block_attribute.field.verify',
    'block_attribute.field.preset',
    'block_attribute.field.lock_position',
    'block_attribute.field.multiple_lines',
    'block_attribute.refusal.no_change',
    'block_attribute.refusal.constant_tag',
    'block_attribute.refusal.constant_mode',
    'block_attribute.refusal.last_attribute',
    'block_attribute.refusal.invalid_tag',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(zh[key].length > 0, true, `zh non-empty ${key}`);
    assert.equal(en[key].length > 0, true, `en non-empty ${key}`);
    assert.equal(PRODUCT.test(en[key]) || PRODUCT.test(zh[key]), false, `product name in ${key}`);
    assert.equal(/[\u3400-\u9fff]/.test(en[key]), false, `CJK in English row ${key}`);
  }
  assert.equal(
    en['block_attribute.manager.remove_confirm_message'].includes('{tag}'),
    true,
  );
  assert.equal(
    en['block_attribute.manager.remove_confirm_message'].includes('{block}'),
    true,
  );
  assert.equal('block_attribute.edit.pending' in en, false);
  assert.equal('block_attribute.edit.pending.multiple_lines' in en, false);
  assert.equal('block_attribute.edit.pending' in zh, false);
  assert.equal('block_attribute.edit.pending.multiple_lines' in zh, false);
});
