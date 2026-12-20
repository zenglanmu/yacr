import assert from 'node:assert/strict';
import test from 'node:test';
import {
  dynFieldComplete,
  dynFieldDraft,
  dynFieldEmpty,
  dynFieldFocused,
  dynFieldKeyDown,
  dynFieldLockOps,
  dynFieldLocks,
  dynFieldLockParameter,
  dynFieldOwnsKey,
  dynFieldReset,
  dynFieldState,
  dynFieldSubmitText,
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

test('host dimensional [distance, angle] opens polar in distance then angle order', () => {
  const state = polar();
  assert.equal(state.polar, true, 'the host pair is already the polar form');
  assert.deepEqual(state.fields.map(field => field.kind), ['distance', 'angle']);
  assert.equal(state.focus, 0, 'the focus opens on the distance');
  assert.equal(dynFieldDraft(state), '<');

  let next = type(state, '5');
  assert.equal(dynFieldDraft(next), '5<');
  assert.equal(dynFieldComplete(next), false, 'the angle has no source yet');
  // Enter with no angle neither submits nor invents a 0 degree angle.
  const early = dynFieldKeyDown(next, 'Enter');
  assert.equal(early.effect, 'none');
  assert.equal(dynFieldSubmitText(early.state), '5<');
  assert.notEqual(dynFieldSubmitText(early.state), '5<0');

  // `,` stays Cartesian-only: it never turns the pair into `5,45`.
  const comma = dynFieldKeyDown(next, ',');
  assert.equal(comma.state, next);
  assert.equal(dynFieldDraft(comma.state), '5<');
  assert.ok(!dynFieldSubmitText(comma.state).includes(','));

  // Tab locks the distance and moves the focus to the angle.
  const locked = dynFieldKeyDown(next, 'Tab');
  assert.equal(locked.state.fields[0].locked, 5);
  assert.equal(locked.state.focus, 1);
  const withAngle = type(locked.state, '45');
  assert.equal(dynFieldDraft(withAngle), '5<45');
  assert.equal(dynFieldComplete(withAngle), true);
  // The submit text is the polar `distance<angle` form — never the Cartesian
  // coordinate `5,45` that the typed lexer would read as an absolute point.
  assert.equal(dynFieldSubmitText(withAngle), '5<45');
  assert.notEqual(dynFieldSubmitText(withAngle), '5,45');
  const submit = dynFieldKeyDown(withAngle, 'Enter');
  assert.equal(submit.effect, 'submit');
  assert.equal(submit.state.fields[0].text, '', 'a submitted entry starts empty');
  // The form survives the reset, so the next entry is still polar.
  assert.equal(submit.state.polar, true);
  assert.equal(dynFieldDraft(submit.state), '<');
});

test('draft and submit text never spell a distance/angle pair as 5,45', () => {
  let state = type(polar(), '5');
  state = dynFieldKeyDown(state, 'Tab').state;
  state = type(state, '45');
  assert.equal(dynFieldDraft(state), '5<45');
  assert.equal(dynFieldSubmitText(state), '5<45');
  assert.ok(!dynFieldDraft(state).includes(','));
  assert.ok(!dynFieldSubmitText(state).includes(','));
  // Even a state built with the polar flag missing still submits as polar,
  // never as a comma-separated coordinate.
  const unmarked = { ...state, polar: false };
  assert.equal(dynFieldDraft(unmarked), '5<45');
  assert.equal(dynFieldSubmitText(unmarked), '5<45');
  // Pressing `<` on the dimensional pair just moves the focus to the angle and
  // keeps the polar form (the distance draft is not lost or comma-joined).
  const switched = dynFieldKeyDown(polar(), '<').state;
  assert.equal(switched.focus, 1);
  assert.equal(dynFieldDraft(switched), '<');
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
  // Pointer fields belong to the pointer-input half (`DYNMODE` bit 1): modes 1/3.
  for (const dynMode of [0, 2]) assert.equal(own({ dynMode }), false, `DYNMODE ${dynMode}`);
  for (const dynMode of [1, 3]) assert.equal(own({ dynMode }), true, `DYNMODE ${dynMode}`);
  // Dimensional fields belong to the dimensional-input half (`DYNMODE` bit 2):
  // modes 2/3; mode 1 is pointer input only and never owns them.
  const ownDim = (over: Record<string, unknown> = {}) => dynFieldOwnsKey({
    key: '4', dynMode: 3, fields: ['distance', 'angle'], pickOnly: false, draftEmpty: true,
    composing: false, keyCode: 52, ctrlKey: false, metaKey: false, altKey: false, ...over,
  });
  for (const dynMode of [0, 1]) assert.equal(ownDim({ dynMode }), false, `DYNMODE ${dynMode}`);
  for (const dynMode of [2, 3]) assert.equal(ownDim({ dynMode }), true, `DYNMODE ${dynMode}`);
  for (const key of ['5', '<', ',', 'Tab', 'Enter']) {
    assert.equal(ownDim({ key, draftEmpty: false }), true, key);
  }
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

test('Tab locks the focused value, then the next field; the host lock ops follow', () => {
  // X typed and locked: the value stays fixed while the focus moves to Y.
  let state = type(xy(), '4');
  const lockedX = dynFieldKeyDown(state, 'Tab');
  assert.equal(lockedX.state.fields[0].locked, 4);
  assert.equal(lockedX.state.focus, 1);
  // The one lock transition sends the host the pointer X key.
  assert.deepEqual(dynFieldLocks(lockedX.state), [{ field: 'x', value: 4 }]);
  assert.deepEqual(dynFieldLockOps(state, lockedX.state), [{
    kind: 'lock', field: 'x', parameter: 'dynLockX', value: 4,
  }]);
  assert.equal(dynFieldLockParameter('x'), 'dynLockX');
  assert.equal(dynFieldLockParameter('y'), 'dynLockY');
  assert.equal(dynFieldLockParameter('distance'), 'dynLockDistance');
  assert.equal(dynFieldLockParameter('angle'), 'dynLockAngle');

  // Typing into the locked field is refused; ordinary typing into the focused
  // unlocked field changes nothing on the host.
  const frozen = dynFieldKeyDown(lockedX.state, '9');
  assert.deepEqual(frozen.state.fields[0], lockedX.state.fields[0]);
  assert.deepEqual(dynFieldLockOps(lockedX.state, frozen.state), []);
  const typedY = type(lockedX.state, '7');
  assert.equal(typedY.fields[1].text, '7');
  assert.deepEqual(dynFieldLockOps(lockedX.state, typedY), []);

  // Tab on Y locks it too: only the newly locked Y crosses the wire.
  const both = dynFieldKeyDown(typedY, 'Tab');
  assert.equal(both.state.fields[1].locked, 7);
  assert.deepEqual(dynFieldLocks(both.state), [{ field: 'x', value: 4 }, { field: 'y', value: 7 }]);
  assert.deepEqual(dynFieldLockOps(typedY, both.state), [{
    kind: 'lock', field: 'y', parameter: 'dynLockY', value: 7,
  }]);

  // Escape clears every field and releases both locks on the host.
  const escaped = dynFieldKeyDown(both.state, 'Escape');
  assert.equal(escaped.effect, 'clear');
  assert.deepEqual(dynFieldLocks(escaped.state), []);
  assert.deepEqual(dynFieldLockOps(both.state, escaped.state), [
    { kind: 'clear', parameter: 'dynLockClear' },
  ]);
  // A second Escape on the empty entry asks for nothing.
  assert.deepEqual(dynFieldLockOps(escaped.state, dynFieldKeyDown(escaped.state, 'Escape').state), []);
});

test('a locked field is never re-typed, and Enter/`<` clear the locks', () => {
  // Lock distance, type the angle, submit: the reset releases the lock on the host.
  let polarState = type(polar(), '5');
  const lockedDistance = dynFieldKeyDown(polarState, 'Tab').state;
  assert.equal(lockedDistance.fields[0].locked, 5);
  assert.deepEqual(dynFieldLockOps(polarState, lockedDistance), [{
    kind: 'lock', field: 'distance', parameter: 'dynLockDistance', value: 5,
  }]);
  const withAngle = type(lockedDistance, '45');
  const submit = dynFieldKeyDown(withAngle, 'Enter');
  assert.equal(submit.effect, 'submit');
  assert.deepEqual(dynFieldLocks(submit.state), []);
  assert.deepEqual(dynFieldLockOps(withAngle, submit.state), [
    { kind: 'clear', parameter: 'dynLockClear' },
  ]);

  // `<` replaces the pointer pair with the dimensional pair and drops the X lock
  // (the fields it locked no longer exist), which clears the host lock too.
  const lockedX = dynFieldKeyDown(type(xy(), '3'), 'Tab').state;
  const switched = dynFieldKeyDown(lockedX, '<').state;
  assert.equal(switched.polar, true);
  assert.deepEqual(switched.fields.map(field => field.locked), [null, null]);
  assert.deepEqual(dynFieldLockOps(lockedX, switched), [
    { kind: 'clear', parameter: 'dynLockClear' },
  ]);

  // A locked field keeps its value while the focus moves with the arrows; the
  // same lock set asks the host for nothing.
  const focused = dynFieldKeyDown(lockedX, 'ArrowLeft').state;
  assert.equal(focused.fields[0].locked, 3);
  assert.deepEqual(dynFieldLockOps(lockedX, focused), []);
});

test('a value that overflows to infinity is refused by Tab, never locked', () => {
  const digits = '9'.repeat(400);
  const huge = type(xy(), digits);
  assert.equal(isDynFieldValue(digits), true, 'the shared decimal grammar accepts it');
  const tab = dynFieldKeyDown(huge, 'Tab');
  assert.equal(tab.state.fields[0].locked, null);
  assert.equal(tab.state.fields[0].invalid, true);
  assert.deepEqual(dynFieldLocks(tab.state), []);
  assert.deepEqual(dynFieldLockOps(xy(), tab.state), []);
});
