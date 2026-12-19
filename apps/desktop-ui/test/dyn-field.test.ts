import assert from 'node:assert/strict';
import test from 'node:test';
import {
  dynFieldComplete,
  dynFieldDraft,
  dynFieldEmpty,
  dynFieldFocused,
  dynFieldKeyDown,
  dynFieldOwnsKey,
  dynFieldReset,
  dynFieldState,
  isDynFieldValue,
} from '../src/cad/dyn-field.ts';
import type { DynFieldState } from '../src/cad/dyn-field.ts';

const xy = () => {
  const state = dynFieldState(['x', 'y']);
  assert.ok(state);
  return state;
};

const polar = () => {
  const state = dynFieldState(['distance', 'angle']);
  assert.ok(state);
  return state;
};

/** Type a whole string one key at a time (the chrome does exactly this). */
function type(state: DynFieldState, text: string): DynFieldState {
  let current = state;
  for (const key of text) current = dynFieldKeyDown(current, key).state;
  return current;
}

test('a projected field set opens on the X field and an empty entry is empty', () => {
  const state = xy();
  // The prompt box is the first tooltip, so the focus opens on the second one: X.
  assert.equal(state.focus, 0);
  assert.deepEqual(state.fields.map(field => field.kind), ['x', 'y']);
  assert.equal(dynFieldDraft(state), '');
  assert.equal(dynFieldEmpty(state), true);
  // A single distance prompt has one field and focuses it.
  const distance = dynFieldState(['distance']);
  assert.ok(distance);
  assert.equal(distance.focus, 0);
  // An empty projection has no entry at all.
  assert.equal(dynFieldState([]), null);
});

test('comma moves the focus and never locks; Tab locks the parsed value', () => {
  let state = type(xy(), '4');
  assert.equal(state.fields[0].text, '4');
  state = dynFieldKeyDown(state, ',').state;
  assert.equal(state.focus, 1);
  assert.equal(state.fields[0].locked, null, '`,` is navigation, not a lock');

  state = type(state, '7');
  const locked = dynFieldKeyDown(state, 'Tab');
  assert.equal(locked.state.fields[1].locked, 7);
  // A locked field takes no more text until the entry is cleared.
  const after = dynFieldKeyDown(locked.state, '9');
  assert.equal(after.state.fields[1].text, '7');
  assert.equal(after.state.fields[1].locked, 7);
  // Tab on an unparsable box paints the error outline and does not lock.
  const broken = dynFieldKeyDown(type(xy(), '4..'), 'Tab');
  assert.equal(broken.state.fields[0].invalid, true);
  assert.equal(broken.state.fields[0].locked, null);
});

test('the angle bracket switches the pair to the polar form and focuses the angle', () => {
  let state = type(xy(), '3.5');
  state = dynFieldKeyDown(state, '<').state;
  assert.equal(state.polar, true);
  assert.deepEqual(state.fields.map(field => field.kind), ['distance', 'angle']);
  assert.equal(state.focus, 1);
  assert.equal(state.fields[0].text, '3.5', 'the X value becomes the distance');
  assert.equal(dynFieldDraft(state), '3.5<');
  state = type(state, '45');
  assert.equal(dynFieldDraft(state), '3.5<45');
  assert.equal(dynFieldComplete(state), true);
  // `,` is Cartesian only: inside the polar form it neither moves nor appends.
  const comma = dynFieldKeyDown(state, ',');
  assert.equal(comma.state, state);
  // A distance/angle prompt from the host is already polar-shaped; `<` keeps it.
  const ready = dynFieldKeyDown(polar(), '<').state;
  assert.equal(ready.polar, true);
  assert.equal(ready.focus, 1);
});

test('the #/@/* prefixes are held apart from the field text and only seed an empty entry', () => {
  for (const prefix of ['#', '@', '*']) {
    const state = dynFieldKeyDown(dynFieldKeyDown(xy(), prefix).state, '4').state;
    assert.equal(state.prefix, prefix);
    assert.equal(state.fields[0].text, '4');
    assert.equal(dynFieldDraft(state), `${prefix}4`);
    assert.equal(dynFieldEmpty(state), false, 'a prefix is an entry');
  }
  // A prefix typed after the first character is an entry error, not a silent drop.
  const late = dynFieldKeyDown(type(xy(), '4'), '#');
  assert.equal(late.state.prefix, null);
  assert.equal(late.state.fields[0].invalid, true);
  // `<` keeps only the relative prefix: absolute polar is not a host form.
  const absolutePolar = dynFieldKeyDown(dynFieldKeyDown(xy(), '#').state, '<').state;
  assert.equal(absolutePolar.prefix, null, '`#` cannot survive into the polar form');
  const relativePolar = dynFieldKeyDown(dynFieldKeyDown(xy(), '@').state, '<').state;
  assert.equal(relativePolar.prefix, '@');
});

test('an invalid entry is never submitted; fixing it clears the outline', () => {
  let state = type(xy(), '1.2.3');
  assert.equal(dynFieldComplete(state), false);
  const enter = dynFieldKeyDown(state, 'Enter');
  assert.equal(enter.effect, 'none', 'an invalid entry does not submit');
  assert.equal(enter.state.fields[0].invalid, true);
  // Backspace back to a number clears the outline and completes the pair.
  state = dynFieldKeyDown(state, 'Backspace').state;
  state = dynFieldKeyDown(state, 'Backspace').state;
  state = type(state, '4');
  state = dynFieldKeyDown(state, ',').state;
  state = type(state, '6');
  const submit = dynFieldKeyDown(state, 'Enter');
  assert.equal(submit.effect, 'submit');
  assert.equal(dynFieldDraft(submit.state), '', 'a submitted entry starts empty');
  // An incomplete entry (a missing second value) does not submit either.
  const half = dynFieldKeyDown(type(xy(), '3'), 'Enter');
  assert.equal(half.effect, 'none');
});

test('Escape clears the entry only, never the command', () => {
  const typed = type(xy(), '4');
  const escaped = dynFieldKeyDown(typed, 'Escape');
  assert.equal(escaped.effect, 'clear');
  assert.equal(dynFieldEmpty(escaped.state), true);
  assert.equal(dynFieldFocused(escaped.state)?.text, '');
  // An already-empty entry asks for nothing: the shell keeps Escape (CANCEL).
  assert.equal(dynFieldKeyDown(xy(), 'Escape').effect, 'none');
  assert.equal(dynFieldKeyDown(xy(), 'Enter').effect, 'none');
  // Reset keeps the form and drops the text/locks/prefix.
  const switched = dynFieldKeyDown(type(xy(), '2'), '<').state;
  const reset = dynFieldReset(switched);
  assert.equal(reset.polar, true);
  assert.equal(dynFieldDraft(reset), '<');
});

test('Delete clears one field, Backspace edits it, arrows move the focus', () => {
  let state = type(xy(), '12');
  state = dynFieldKeyDown(state, 'Backspace').state;
  assert.equal(state.fields[0].text, '1');
  state = dynFieldKeyDown(state, 'Delete').state;
  assert.equal(state.fields[0].text, '');
  assert.equal(dynFieldKeyDown(state, 'ArrowRight').state.focus, 1);
  assert.equal(dynFieldKeyDown(state, 'ArrowLeft').state.focus, 0);
});

test('the shared numeric grammar accepts exactly the typed lexer decimals', () => {
  for (const value of ['1', '1.', '.5', '-2.5', '+3', '1e-5', '1.5E+3']) {
    assert.equal(isDynFieldValue(value), true, value);
  }
  for (const value of ['', '.', '-', 'e5', '1,2', '1<2', ' 1']) {
    assert.equal(isDynFieldValue(value), false, value);
  }
});

test('unrecognised keys leave the entry untouched for the command line', () => {
  const state = type(xy(), '4');
  for (const key of ['L', ' ', 'F2']) {
    assert.deepEqual(dynFieldKeyDown(state, key).state, state, key);
  }
});

test('ownership: pointer half, live field, no IME and no chord', () => {
  const own = (over: Record<string, unknown> = {}) => dynFieldOwnsKey({
    key: '4', dynMode: 3, fields: ['x', 'y'], pickOnly: false, draftEmpty: true,
    composing: false, keyCode: 52, ctrlKey: false, metaKey: false, altKey: false, ...over,
  });
  assert.equal(own(), true);
  // Entry characters always seed the field.
  for (const key of ['0', '9', '.', '-', '+', '#', '@', '*']) {
    assert.equal(own({ key }), true, key);
  }
  // Editing/navigation keys need a non-empty entry, so an empty field never
  // steals Enter (tool confirm) or Escape (cancel).
  for (const key of [',', '<', 'Tab', 'Enter', 'Escape', 'Backspace', 'Delete', 'ArrowLeft']) {
    assert.equal(own({ key, draftEmpty: true }), false, `${key} on an empty entry`);
    assert.equal(own({ key, draftEmpty: false }), true, `${key} on a typed entry`);
  }
  // The pointer half: mode 0/2 (and a negative stored value resolved to 0) never own.
  for (const dynMode of [0, 2]) assert.equal(own({ dynMode }), false, `DYNMODE ${dynMode}`);
  for (const dynMode of [1, 3]) assert.equal(own({ dynMode }), true, `DYNMODE ${dynMode}`);
  // A pick step and a step with no field own nothing at all.
  assert.equal(own({ pickOnly: true }), false);
  assert.equal(own({ fields: [] }), false);
  // IME composition always falls back to the command line, and so does any chord.
  assert.equal(own({ composing: true }), false);
  assert.equal(own({ keyCode: 229 }), false);
  for (const chord of [{ ctrlKey: true }, { metaKey: true }, { altKey: true }]) {
    assert.equal(own(chord), false);
  }
  // Letters, space and function keys always belong to the command line.
  for (const key of ['L', ' ', 'F2', 'Shift']) {
    assert.equal(own({ key, draftEmpty: false }), false, key);
  }
});
