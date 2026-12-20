// Key ownership between the near-cursor dynamic-input fields and the command
// line.
//
// The two entry channels are separate predicates and the chrome resolves them in
// one fixed order (the capture-phase handler in `use-command-line.ts`):
//
//   dynFieldOwnsKey ? -> field machine
//   commandLineTypeAhead ? -> command line grab
//   otherwise -> the shell's tool Enter/Escape binding
//
// This file pins that contract from both sides: every key that the fields own is
// asserted to be one the type-ahead grab *would* otherwise have taken (so the
// order is load-bearing and cannot be "optimised" away), and every key the fields
// decline is asserted to still reach the command line or the shell exactly as
// before.
import test from 'node:test';
import assert from 'node:assert/strict';
import { dynFieldOwnsKey } from '../src/cad/dyn-field.ts';
import { commandLineTypeAhead } from '../src/commands/command-line-model.ts';
import { readModule } from './helpers.ts';

/** The composed ownership decision, in the chrome's order. */
function owner(
  key: string,
  over: Partial<Parameters<typeof dynFieldOwnsKey>[0]> = {},
): 'dyn' | 'line' | 'shell' {
  const fields = dynFieldOwnsKey({
    key, dynMode: 3, fields: ['x', 'y'], pickOnly: false, draftEmpty: false,
    composing: false, keyCode: 52, ctrlKey: false, metaKey: false, altKey: false, ...over,
  });
  if (fields) return 'dyn';
  // The command line's grab reads the very same modifiers and the IME flag.
  const line = commandLineTypeAhead({
    key,
    keyCode: over.keyCode ?? 52,
    typing: false,
    modal: false,
    disabled: false,
    ctrlKey: over.ctrlKey ?? false,
    metaKey: over.metaKey ?? false,
    altKey: over.altKey ?? false,
    composing: over.composing ?? false,
  });
  return line ? 'line' : 'shell';
}

test('an owned key is one the type-ahead grab would otherwise have taken', () => {
  // Every printable entry character is also a type-ahead character, so the field
  // decision *must* be consulted first — that is the whole point of the order.
  for (const key of ['0', '4', '.', '-', '+', '#', '@', '*']) {
    assert.equal(owner(key), 'dyn', key);
    assert.equal(commandLineTypeAhead({ key, keyCode: 52, typing: false, modal: false, disabled: false }),
      true, `${key} would been grabbed by the line`,);
  }
  // A lock/navigation key on a typed entry is the fields' too.
  for (const key of [',', '<', 'Tab', 'Enter', 'Escape', 'Backspace', 'Delete', 'ArrowLeft']) {
    assert.equal(owner(key), 'dyn', key);
  }
});

test('a declined key still reaches the command line or the shell', () => {
  // Letters stay with the command line: a command name is never swallowed by a
  // value field. Space is deliberately *not* type-ahead (the drawing/tool
  // vocabulary owns it), so it reaches the shell exactly as before.
  for (const key of ['L', 'C', 'U']) {
    assert.equal(owner(key), 'line', key);
  }
  assert.equal(owner(' '), 'shell');
  for (const key of ['F2', 'F3', 'F8', 'Shift']) {
    assert.equal(owner(key, { draftEmpty: false }), 'shell', key);
  }
  // An empty entry never steals the tool's Enter (confirm) or Escape (cancel).
  assert.equal(owner('Enter', { draftEmpty: true }), 'shell');
  assert.equal(owner('Escape', { draftEmpty: true }), 'shell');
  // Pointer fields (`x`/`y`) follow the pointer-input half (`DYNMODE` bit 1):
  // mode 0/2 leaves them with the line, mode 1/3 owns them.
  for (const dynMode of [0, 2]) {
    assert.equal(owner('4', { dynMode }), 'line', `DYNMODE ${dynMode}`);
    assert.equal(owner('Enter', { dynMode, draftEmpty: false }), 'shell', `DYNMODE ${dynMode}`);
  }
  // Dimensional fields (`distance`/`angle`) follow the dimensional-input half
  // (bit 2): mode 2 owns them even though pointer input is off.
  for (const dynMode of [0, 1]) {
    assert.equal(owner('4', { dynMode, fields: ['distance', 'angle'] }), 'line',
      `DYNMODE ${dynMode}`);
  }
  for (const dynMode of [2, 3]) {
    for (const key of ['5', '<', ',', 'Tab', 'Enter']) {
      assert.equal(owner(key, { dynMode, fields: ['distance', 'angle'], draftEmpty: false }), 'dyn',
        `DYNMODE ${dynMode} ${key}`);
    }
  }
  // A pick step and a step with no field own nothing.
  assert.equal(owner('4', { pickOnly: true }), 'line');
  assert.equal(owner('4', { fields: [] }), 'line');
});

test('IME composition and chords always fall back to the platform and the line', () => {
  // A composing keystroke (and its Safari `keyCode 229` spelling) belongs to the
  // IME: the fields decline it *and* the type-ahead grab declines it, so the key
  // stays with the composition. Chinese input is therefore typed on the command
  // line (or into whatever text surface owns it), never into a virtual field.
  for (const over of [{ composing: true }, { keyCode: 229 }]) {
    assert.equal(owner('4', over), 'shell', JSON.stringify(over));
    assert.equal(
      commandLineTypeAhead({
        key: '4', keyCode: over.keyCode ?? 52, composing: over.composing ?? false,
        typing: false, modal: false, disabled: false,
      }),
      false,
      'the type-ahead grab declines the same keystroke',
    );
  }
  // A chord is never field entry (Ctrl+W, Ctrl+0 and the accelerators keep it).
  for (const chord of [{ ctrlKey: true }, { metaKey: true }, { altKey: true }]) {
    assert.equal(owner('4', chord), 'shell', JSON.stringify(chord));
  }
  // A focused text field or an open modal keeps everything it already had.
  assert.equal(
    commandLineTypeAhead({ key: '4', keyCode: 52, typing: true, modal: false, disabled: false }),
    false,
  );
});

test('the command line submits the polar submit text, never a comma-joined draft', async () => {
  const file = await readModule('commands/use-command-line.ts');
  assert.ok(file.includes('dynFieldSubmitText(entry)'));
  assert.ok(file.includes('shell.submitCommand(submitText)'));
  assert.ok(!file.includes('shell.submitCommand(draft)'),
    'the raw draft must not be the submitted text');
});

test('the command line sends lock transitions to the host and never displays a local lock', async () => {
  const file = await readModule('commands/use-command-line.ts');
  // Tab/Esc/`<` lock transitions are diffed by the pure machine and sent over
  // the one typed tool-parameter channel; the padlock itself is read back from
  // the host's `dynamicInput.locked` projection in the overlay.
  assert.ok(file.includes('dynFieldLockOps(entry, nextState)'));
  assert.ok(file.includes('sendDynLockOps(dynFieldLockOps(entry, nextState))'));
  assert.ok(file.includes("invoke('cad_set_tool_parameter'"));
  assert.ok(file.includes('parameter: op.parameter, number: op.value'));
  assert.ok(file.includes('parameter: op.parameter, flag: true'));
  const overlay = await readModule('components/DynamicInput.tsx');
  assert.ok(overlay.includes('dynFieldHostLocks(shell.status)'));
  assert.ok(overlay.includes('hostLocked'));
});
