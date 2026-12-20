// The near-cursor dynamic-input field state machine (pure, no DOM, no IPC).
//
// Background: with dynamic input on, the crosshair carries editable value fields
// (an X/Y pair, or a distance/angle pair) and the keyboard types *into them*, not
// into the command line. This module is that machine as pure data plus one
// reducer, so it is testable without a renderer and without a host:
//
//   * **focus** — exactly one field is focused; it starts at the first field
//     (X for pointer input, distance for dimensional input), so a typed number
//     seeds that field directly.
//   * **lock** — `Tab` commits the focused field: the parsed value is stored as a
//     lock and the focus moves on. Only `Tab` locks; `,` never does (the official
//     behavior is "type a value, press Tab, the field displays a lock icon").
//   * **polar / dimensional** — `<` switches the pointer `x,y` pair to
//     `distance<angle` and focuses the angle. A host-projected dimensional
//     `[distance, angle]` field set starts in that polar form (focus on the
//     distance), so it is never joined with a comma. `,` stays Cartesian-only: in
//     the polar/dimensional form it does not append a comma or move the focus.
//   * **prefix** — `#` (absolute), `@` (relative) and `*` (WCS absolute) are only
//     accepted at the first character position; they are kept out of the field
//     text and reported separately, exactly as the typed grammar treats them.
//   * **invalid** — a value the field cannot hold paints the error outline and
//     **never** submits; correcting the text clears it.
//   * **Enter** submits (only a complete, valid entry), **Escape** clears the
//     entry and nothing else — the tool stays active.
//
// The machine deliberately has no `<input>`: the app's `.native-input` surface is
// contractually childless, so a real DOM field would take pointer ownership, IME
// and paste semantics away from it. Ownership is instead decided by
// `dynFieldOwnsKey`, a pure predicate the command line consults *before* its
// type-ahead grab.
import type { CadDynFieldKind } from './cad-status-shape.ts';

/**
 * The one numeric token grammar every dynamic-input value field and the typed
 * coordinate lexer share, so a value that a field accepts can never be rejected
 * by the parser (or vice versa).
 */
export const DYN_DECIMAL_SOURCE = String.raw`[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?`;

const DYN_DECIMAL = new RegExp(`^${DYN_DECIMAL_SOURCE}$`);

/** One editable field kind. `angle` appears after `<` or in the host's dimensional pair. */
export type DynFieldKind = CadDynFieldKind;

/** The `#`/`@`/`*` entry prefix, or `null` for "whatever the coordinate default is". */
export type DynFieldPrefix = '#' | '@' | '*';

/** One editable value field. */
export interface DynField {
  readonly kind: DynFieldKind;
  /** The raw text the user typed; never reformatted while it is being edited. */
  readonly text: string;
  /** The value `Tab` committed for this field, or `null` while it is unlocked. */
  readonly locked: number | null;
  /** Whether the field paints its error outline (the official red border). */
  readonly invalid: boolean;
}

/** The whole near-cursor field entry. */
export interface DynFieldState {
  readonly fields: readonly DynField[];
  /** Index into `fields` of the field that owns typing. */
  readonly focus: number;
  /** Whether the pair is in the `distance<angle` form. */
  readonly polar: boolean;
  /** The `#`/`@`/`*` prefix in force, or `null`. */
  readonly prefix: DynFieldPrefix | null;
}

/** What one key press asks the chrome to do after the state update. */
export type DynFieldEffect = 'none' | 'submit' | 'clear';

/** The reducer's whole result: the next state and the one action to take. */
export interface DynFieldStep {
  readonly state: DynFieldState;
  readonly effect: DynFieldEffect;
}

/** One field value the local machine has locked with `Tab`. */
export interface DynFieldLock {
  readonly field: DynFieldKind;
  readonly value: number;
}

/**
 * The typed tool-parameter key each lock field rides to the host.
 *
 * The lock is host state (the pointer preview and the commit are constrained by
 * it), so the command line sends each change over the one typed
 * `cad_set_tool_parameter` channel rather than keeping a private copy.
 */
export const DYN_LOCK_PARAMETERS: Readonly<Record<DynFieldKind, string>> = Object.freeze({
  x: 'dynLockX',
  y: 'dynLockY',
  distance: 'dynLockDistance',
  angle: 'dynLockAngle',
});

/** The tool-parameter key that drops every host-side lock. */
export const DYN_LOCK_CLEAR_PARAMETER = 'dynLockClear';

/** The wire request for one host lock transition. */
export type DynLockHostOp =
  | {
    readonly kind: 'lock';
    readonly field: DynFieldKind;
    readonly parameter: string;
    readonly value: number;
  }
  | { readonly kind: 'clear'; readonly parameter: string };

/** Whether `text` is one complete numeric token (the shared grammar). */
export function isDynFieldValue(text: string): boolean {
  return DYN_DECIMAL.test(text);
}

/** Whether one character can seed/continue a numeric field. */
export function isDynEntryChar(key: string): boolean {
  return key.length === 1 && /[0-9.+-]/.test(key);
}

/** The tool-parameter key for one lock field. */
export function dynFieldLockParameter(field: DynFieldKind): string {
  return DYN_LOCK_PARAMETERS[field];
}

/**
 * The field values the local machine currently holds locked, in field order.
 *
 * Only finite numbers are reported: a text the decimal grammar accepts but
 * `Number()` overflows to infinity is never a lock the host could accept.
 */
export function dynFieldLocks(state: DynFieldState | null): readonly DynFieldLock[] {
  if (state === null) return [];
  return state.fields
    .filter(field => field.locked !== null && Number.isFinite(field.locked))
    .map(field => Object.freeze({ field: field.kind, value: field.locked as number }));
}

function lockOp(lock: DynFieldLock): DynLockHostOp {
  return Object.freeze({
    kind: 'lock',
    field: lock.field,
    parameter: dynFieldLockParameter(lock.field),
    value: lock.value,
  });
}

/**
 * The host lock requests one machine transition implies.
 *
 * Only two transitions can change the lock set: `Tab` commits one new value
 * (the others stay), and `Escape`/`Enter`/`<` (or a new step) clears them all.
 * The diff is general anyway: a removed or changed lock clears first, then the
 * surviving locks are sent; an unchanged set asks for nothing. The list is empty
 * for a no-op key, so ordinary typing sends no IPC.
 */
export function dynFieldLockOps(
  previous: DynFieldState | null,
  next: DynFieldState | null,
): readonly DynLockHostOp[] {
  const before = dynFieldLocks(previous);
  const after = dynFieldLocks(next);
  if (after.length === 0) {
    return before.length === 0 ? [] : [Object.freeze({ kind: 'clear', parameter: DYN_LOCK_CLEAR_PARAMETER })];
  }
  const changed = before.some(previousLock => {
    const current = after.find(lock => lock.field === previousLock.field);
    return current === undefined || current.value !== previousLock.value;
  });
  if (changed) {
    return [
      Object.freeze({ kind: 'clear', parameter: DYN_LOCK_CLEAR_PARAMETER }),
      ...after.map(lockOp),
    ];
  }
  return after
    .filter(lock => !before.some(previousLock => previousLock.field === lock.field))
    .map(lockOp);
}

/** The kind sequence for one projected field set (the host's cycle order). */
function kindsOf(fields: readonly CadDynFieldKind[]): CadDynFieldKind[] {
  return fields.filter(
    (kind): kind is CadDynFieldKind =>
      kind === 'x' || kind === 'y' || kind === 'distance' || kind === 'angle',
  );
}

/** Whether the field kinds are the host's dimensional `distance`, `angle` pair. */
function isDistanceAngle(fields: readonly DynField[]): boolean {
  return fields.length === 2 && fields[0].kind === 'distance' && fields[1].kind === 'angle';
}

/**
 * Start a fresh entry for `fields` (the host's projected set, in cycle order).
 *
 * An empty projection is refused: a state with no field has nothing to focus and
 * no entry to own, and `dynFieldOwnsKey` never lets the machine start from one.
 */
export function dynFieldState(fields: readonly CadDynFieldKind[]): DynFieldState | null {
  const kinds = kindsOf(fields);
  if (kinds.length === 0) return null;
  // The host's dimensional pair is already the polar `distance<angle` form: the
  // machine opens focused on the distance and never joins the two with a comma.
  const polar = kinds.length === 2 && kinds[0] === 'distance' && kinds[1] === 'angle';
  return Object.freeze({
    fields: Object.freeze(
      kinds.map(kind => Object.freeze({ kind, text: '', locked: null, invalid: false })),
    ),
    // The documented default: the tooltip the focus opens on is the first field
    // (X for pointer input, distance for dimensional input).
    focus: 0,
    polar,
    prefix: null,
  });
}

/** The focused field, or `null` for a state without fields. */
export function dynFieldFocused(state: DynFieldState): DynField | null {
  return state.fields[state.focus] ?? null;
}

/**
 * The entry as the typed-command grammar would receive it.
 *
 * Cartesian fields join with `,`, the polar form with `<`, and the prefix is
 * prepended — so the draft is exactly the line `toolInputFor` parses, never a
 * second grammar the command line does not know.
 */
export function dynFieldDraft(state: DynFieldState): string {
  const prefix = state.prefix ?? '';
  if ((state.polar || isDistanceAngle(state.fields)) && state.fields.length >= 2) {
    const [distance, angle] = state.fields;
    // The polar separator stays in the draft even while the angle is empty: the
    // mirror must show the form the entry is in, and `dynFieldComplete` — not the
    // draft's spelling — is what decides whether it may be submitted.
    return `${prefix}${distance.text}<${angle.text}`;
  }
  return `${prefix}${state.fields.map(field => field.text).join(',').replace(/,+$/, '')}`;
}

/**
 * The text one complete entry submits to the tool-input lane.
 *
 * A polar or host-dimensional `distance`/`angle` entry **always** submits as
 * `distance<angle`; it is never joined with a comma, because `5,45` is a
 * Cartesian coordinate to the typed lexer and would name a different point.
 * Every other form submits exactly as its draft (`x,y` or a bare distance).
 */
export function dynFieldSubmitText(state: DynFieldState): string {
  if ((state.polar || isDistanceAngle(state.fields)) && state.fields.length === 2) {
    const [distance, angle] = state.fields;
    const prefix = state.prefix === '@' ? '@' : '';
    return `${prefix}${distance.text}<${angle.text}`;
  }
  return dynFieldDraft(state);
}

/**
 * Whether the entry holds nothing at all (no value, no lock, no prefix).
 *
 * This — not the draft's spelling — is what an empty entry means: the Cartesian
 * draft of a later field starts with `,`, and the polar form always carries `<`,
 * so only the values can answer "is this entry empty?".
 */
export function dynFieldEmpty(state: DynFieldState): boolean {
  return state.prefix === null
    && state.fields.every(field => field.text === '' && field.locked === null);
}

/** Whether every field is filled and valid, i.e. the entry may be submitted. */
export function dynFieldComplete(state: DynFieldState): boolean {
  return state.fields.length > 0
    && state.fields.every(field => !field.invalid && isDynFieldValue(field.text));
}

function replaceField(
  state: DynFieldState,
  index: number,
  patch: Partial<DynField>,
): DynFieldState {
  const fields = state.fields.map((field, at) => (at === index ? { ...field, ...patch } : field));
  return { ...state, fields };
}

function withFocus(state: DynFieldState, focus: number): DynFieldState {
  const clamped = Math.min(Math.max(focus, 0), state.fields.length - 1);
  return { ...state, focus: clamped };
}

/**
 * Apply one key press to the entry.
 *
 * Unrecognised keys (letters, function keys, space) leave the state untouched and
 * ask for nothing: they belong to the command line, which is what lets a command
 * name still be typed while a tool is live. `Enter` on an incomplete or invalid
 * entry is a no-op on purpose — the error outline stays until the text is fixed.
 */
export function dynFieldKeyDown(state: DynFieldState, key: string): DynFieldStep {
  const focus = state.focus;
  const focused = dynFieldFocused(state);
  if (focused === null) return { state, effect: 'none' };

  if (isDynEntryChar(key)) {
    // A locked field is committed: it takes no further text until Escape.
    if (focused.locked !== null) return { state, effect: 'none' };
    return {
      state: replaceField(state, focus, { text: focused.text + key, invalid: false }),
      effect: 'none',
    };
  }
  if (key === '#' || key === '@' || key === '*') {
    // The polar/dimensional form only carries the explicit relative `@` prefix:
    // absolute polar is not a form the host accepts, so `#`/`*` are dropped here
    // rather than kept as a false claim.
    if (state.polar || isDistanceAngle(state.fields)) {
      if (key === '@' && dynFieldEmpty(state)) {
        return { state: { ...state, polar: true, prefix: '@' }, effect: 'none' };
      }
      return { state, effect: 'none' };
    }
    // Only the first character position is a prefix; a prefix typed later is an
    // entry error, never a silently dropped key.
    if (!dynFieldEmpty(state)) {
      return { state: replaceField(state, focus, { invalid: true }), effect: 'none' };
    }
    return { state: { ...state, prefix: key }, effect: 'none' };
  }
  switch (key) {
    case ',':
      // Cartesian only: in the polar/dimensional form the pair is
      // `distance<angle`; a comma never appends a Cartesian separator.
      if (state.polar || isDistanceAngle(state.fields)) return { state, effect: 'none' };
      return { state: withFocus(state, focus + 1), effect: 'none' };
    case 'Tab': {
      // Tab commits the focused value (the lock) and moves on; an empty or
      // unparsable value cannot be committed and paints the error outline.
      if (focused.locked !== null) return { state: withFocus(state, focus + 1), effect: 'none' };
      if (!isDynFieldValue(focused.text)) {
        return { state: replaceField(state, focus, { invalid: true }), effect: 'none' };
      }
      const locked = Number(focused.text);
      // The decimal grammar accepts exponents that overflow to ±Infinity; such a
      // lock could never be carried to the host, so it is refused like any other
      // unparsable value rather than kept as a lock nobody can obey.
      if (!Number.isFinite(locked)) {
        return { state: replaceField(state, focus, { invalid: true }), effect: 'none' };
      }
      const next = replaceField(state, focus, { locked, invalid: false });
      return { state: withFocus(next, focus + 1), effect: 'none' };
    }
    case '<': {
      if (state.polar || isDistanceAngle(state.fields)) {
        return { state: withFocus({ ...state, polar: true }, 1), effect: 'none' };
      }
      // The first Cartesian value becomes the distance; the angle starts empty and
      // takes the focus. An absolute polar pair is not a form this build accepts,
      // so `#`/`*` are dropped rather than kept as a false claim.
      const distanceText = state.fields[0]?.text ?? '';
      const prefix = state.prefix === '@' ? '@' : null;
      return {
        state: {
          ...state,
          polar: true,
          prefix,
          focus: 1,
          fields: [
            { kind: 'distance', text: distanceText, locked: null, invalid: false },
            { kind: 'angle', text: '', locked: null, invalid: false },
          ],
        },
        effect: 'none',
      };
    }
    case 'Backspace':
      if (focused.locked !== null) return { state, effect: 'none' };
      return {
        state: replaceField(state, focus, { text: focused.text.slice(0, -1), invalid: false }),
        effect: 'none',
      };
    case 'Delete':
      if (focused.locked !== null) return { state, effect: 'none' };
      return { state: replaceField(state, focus, { text: '', invalid: false }), effect: 'none' };
    case 'ArrowLeft':
      return { state: withFocus(state, focus - 1), effect: 'none' };
    case 'ArrowRight':
      return { state: withFocus(state, focus + 1), effect: 'none' };
    case 'Enter': {
      // Only a complete, valid entry submits: an invalid field keeps its outline
      // and nothing is sent, so a refusal can never come from a documented error
      // state.
      if (dynFieldComplete(state)) return { state: dynFieldReset(state), effect: 'submit' };
      // A value that is not a number at all paints its outline here too (the
      // official error border), instead of a silent no-op Enter.
      if (!state.fields.some(field => field.text !== '' && !isDynFieldValue(field.text)
        && !field.invalid)) {
        return { state, effect: 'none' };
      }
      return {
        state: {
          ...state,
          fields: state.fields.map(field =>
            field.text !== '' && !isDynFieldValue(field.text)
              ? { ...field, invalid: true }
              : field),
        },
        effect: 'none',
      };
    }
    case 'Escape':
      // Escape clears the entry only. The tool stays active — the shell's own
      // Escape (CANCEL) takes over once the fields are empty.
      return dynFieldEmpty(state)
        ? { state, effect: 'none' }
        : { state: dynFieldReset(state), effect: 'clear' };
    default:
      return { state, effect: 'none' };
  }
}

/** Clear every value and lock, keeping the form and the focus (the Escape rule). */
export function dynFieldReset(state: DynFieldState): DynFieldState {
  return {
    ...state,
    prefix: null,
    fields: state.fields.map(field =>
      field.text === '' && field.locked === null && !field.invalid
        ? field
        : { ...field, text: '', locked: null, invalid: false }),
  };
}

/** The keys the machine handles at all (used by the ownership predicate). */
const FIELD_KEYS: ReadonlySet<string> = new Set([
  ',', '<', 'Tab', 'Enter', 'Escape', 'Backspace', 'Delete', 'ArrowLeft', 'ArrowRight',
]);

/** The input the ownership predicate reads (all values from the live status). */
export interface DynFieldOwnsKeyInput {
  readonly key: string;
  /** The resolved `DYNMODE` (`0..=3`). */
  readonly dynMode: number;
  /** The host-projected fields for the pending step. */
  readonly fields: readonly CadDynFieldKind[];
  /** Whether the pending step is an entity pick only. */
  readonly pickOnly: boolean;
  /** Whether the entry is still empty (no field text and no prefix). */
  readonly draftEmpty: boolean;
  readonly composing: boolean;
  readonly keyCode: number;
  readonly ctrlKey: boolean;
  readonly metaKey: boolean;
  readonly altKey: boolean;
}

/**
 * Whether the near-cursor fields own this keystroke, i.e. the command line must
 * not take it.
 *
 * The rules are the boundary, in order:
 *
 * 1. the matching **dynamic-input half** must be on: dimensional fields
 *    (`distance`/`angle`) belong to `DYNMODE` bit `2` (dimensional input), the
 *    pointer pair (`x`/`y`) belongs to bit `1` (pointer input), mode `3` has both,
 *    and mode `0` is off. A negative stored value ("off, remembered") resolves
 *    to `0` before it reaches here. Dynamic prompts are `DYNPROMPT`, not mode `2`.
 * 2. a value field must really be pending: not an entity pick, and the host
 *    projected at least one field. A ready capture (`fields: []`) owns nothing.
 * 3. IME composition (including `keyCode 229`) and any Ctrl/Meta/Alt chord belong
 *    to the platform and to the command line — **Chinese input always falls back
 *    to the command line**, which is the hard boundary of this design.
 * 4. **entry characters** (`0-9 . + -` and the `#`/`@`/`*` prefixes) always seed
 *    the field; the **editing/navigation keys** (`,`, `<`, `Tab`, `Enter`,
 *    `Escape`, `Backspace`, `Delete`, arrows) are owned only while the entry is
 *    not empty, so an empty field never steals `Enter` (tool confirm) or
 *    `Escape` (cancel).
 * 5. every other key — letters, space, function keys — is **not** owned: command
 *    names stay on the command line.
 */
export function dynFieldOwnsKey(input: DynFieldOwnsKeyInput): boolean {
  if (input.pickOnly || input.fields.length === 0) return false;
  const dimensional = input.fields.some(kind => kind === 'distance' || kind === 'angle');
  if (dimensional) {
    if ((input.dynMode & 2) === 0) return false;
  } else if ((input.dynMode & 1) === 0) {
    return false;
  }
  if (input.composing || input.keyCode === 229) return false;
  if (input.ctrlKey || input.metaKey || input.altKey) return false;
  const key = input.key;
  if (key === '#' || key === '@' || key === '*') return true;
  if (isDynEntryChar(key)) return true;
  if (!FIELD_KEYS.has(key)) return false;
  return !input.draftEmpty;
}
