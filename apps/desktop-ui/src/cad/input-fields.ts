/** The Shift modifier payload of a press/release. */
export interface ShiftField {
  readonly shift: boolean;
}

/**
 * The Shift modifier field of a pointer press/release.
 *
 * Only `shift` travels as a modifier this round (ADR 0014 B.4: the first UI
 * version sends `Replace` and Shift sends `Add`), and it matters only on the
 * two phases that decide the selection mode, so the existing button
 * normalization is left untouched. The browser value at the event is forwarded
 * verbatim; a missing/undefined `shiftKey` is **not held** (`false`), never a
 * guessed `true`.
 */
export function shiftField(event: { readonly shiftKey?: boolean } | null | undefined): ShiftField {
  return { shift: event?.shiftKey === true };
}

/** The Shift + Ctrl modifier payload of a press/release. */
export interface ModifierFields {
  readonly shift: boolean;
  readonly control: boolean;
}

/**
 * The press/release modifier bundle. Shift keeps the selection-mode rule; Ctrl
 * is the PressPull face-copy modifier. Both are forwarded verbatim; a missing
 * key is "not held", never a guess.
 */
export function modifierFields(
  event: { readonly shiftKey?: boolean; readonly ctrlKey?: boolean } | null | undefined,
): ModifierFields {
  return { shift: event?.shiftKey === true, control: event?.ctrlKey === true };
}

/** The pointer device a wire input reports (the DOM `pointerType`). */
export type InputDevice = 'mouse' | 'touch' | 'pen';

/**
 * The `device` field of a wire pointer input.
 *
 * The DOM `pointerType` is read per event. Only the three devices the wire
 * models travel; anything else (an empty string on a synthetic event, an
 * unknown future type) omits the field entirely rather than guessing, and the
 * host then reads the absence as `mouse` — exactly the old wire.
 */
export function deviceField(event: { readonly pointerType?: string } | null | undefined): { device?: InputDevice } {
  const type = event?.pointerType;
  return type === 'mouse' || type === 'touch' || type === 'pen' ? { device: type } : {};
}

/**
 * Whether two contacts form a pinch.
 *
 * Touch always wins (`mouse` + `touch` is a hybrid laptop, not a second mouse
 * press), a pen pair pins, and two mouse contacts stay the old "second press is
 * ignored" case.
 */
export function pinchPair(first: InputDevice | undefined, second: InputDevice | undefined): boolean {
  if (first === 'touch' || second === 'touch') return true;
  return first === 'pen' && second === 'pen';
}
