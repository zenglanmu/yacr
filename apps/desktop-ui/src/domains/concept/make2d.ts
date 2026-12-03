// The `MAKE2D` command line written by the concept panel.
//
// The host owns every semantic refusal; this module only refuses a malformed
// local form (unknown direction, non-finite cut) so the input never becomes a
// surprising command. Leaving the cut blank preserves the host rule that an
// active, view-aligned document section plane supplies the cut.

/** The six orthographic directions `MAKE2D` accepts. */
export const MAKE2D_DIRECTIONS = Object.freeze([
  'TOP',
  'BOTTOM',
  'FRONT',
  'BACK',
  'RIGHT',
  'LEFT',
] as const);

export type Make2DDirection = (typeof MAKE2D_DIRECTIONS)[number];

/** One panel form, before it becomes a command line. */
export interface Make2DForm {
  readonly direction: string;
  readonly cut: string;
  readonly hidden: boolean;
}

/** Normalise a direction token, or `null` when it is not one of the six. */
export function make2dDirection(value: unknown): Make2DDirection | null {
  const token = String(value ?? '').trim().toUpperCase();
  return (MAKE2D_DIRECTIONS as readonly string[]).includes(token)
    ? token as Make2DDirection
    : null;
}

/**
 * Build the command line, or `null` for a malformed form.
 *
 * `cut` is a world coordinate on the view axis. A blank cut is omitted, not
 * defaulted to zero: that is what lets the host use the document section plane.
 */
export function make2dCommand(form: Make2DForm): string | null {
  const direction = make2dDirection(form.direction);
  if (direction === null) return null;
  const words = ['MAKE2D', direction];
  const cut = form.cut.trim();
  if (cut !== '') {
    const value = Number(cut);
    if (!Number.isFinite(value)) return null;
    words.push('CUT', String(value));
  }
  words.push(form.hidden ? 'HIDDEN' : 'VISIBLE');
  return words.join(' ');
}
