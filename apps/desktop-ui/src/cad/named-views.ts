// Named Views dialog model (pure data + the bare `VIEW` selector match).
//
// AutoCAD's VIEW command opens the Named Views manager, while its argument forms
// (`VIEW SAVE/RESTORE/DELETE <name>`, `NEWVIEW <name>`) are the actual host
// writes. This module keeps the dialog's local grammar and command builders
// DOM-free so the Node contract tests can drive them directly; the host remains
// the authority for duplicates, caps and view restoration.
import type { CadViewStatus } from './cad-status-drawing.ts';

/** Control characters a single-line view name cannot carry. */
const CONTROL = /[\u0000-\u001f\u007f]/;

/** Whether typed text is the bare `VIEW` selector (never `VIEW SAVE …`). */
export function isNamedViewsDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'VIEW';
}

/** Local validation key for a new view name, or `null` when it can be sent. */
export function namedViewNameErrorKey(rawName: unknown): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0) return 'named_views.error.name_required';
  if (CONTROL.test(name)) return 'named_views.error.name_invalid';
  // `NEWVIEW WINDOW …` is the rectangular-window form; a current-view name
  // beginning with WINDOW would be parsed as that form and refused by the host.
  if (/^WINDOW(?:\s|$)/i.test(name)) return 'named_views.error.name_reserved';
  return null;
}

/** `NEWVIEW <name>` for the current display, or `null` for an invalid name. */
export function namedViewSaveCommand(rawName: unknown): string | null {
  if (namedViewNameErrorKey(rawName) !== null) return null;
  return `NEWVIEW ${String(rawName ?? '').trim()}`;
}

function existingName(raw: unknown): string | null {
  const name = String(raw ?? '').trim();
  if (name.length === 0 || CONTROL.test(name)) return null;
  return name;
}

/** `VIEW RESTORE <name>` for one stored view row, or `null` for an invalid name. */
export function namedViewRestoreCommand(name: unknown): string | null {
  const valid = existingName(name);
  return valid === null ? null : `VIEW RESTORE ${valid}`;
}

/** `VIEW DELETE <name>` for one stored view row, or `null` for an invalid name. */
export function namedViewDeleteCommand(name: unknown): string | null {
  const valid = existingName(name);
  return valid === null ? null : `VIEW DELETE ${valid}`;
}

/** The catalog key for the drawing space a saved view belongs to. */
export function namedViewSpaceKey(space: CadViewStatus['space'] | string): string {
  if (space === 'paper') return 'named_views.space.paper';
  if (space === 'block') return 'named_views.space.block';
  return 'named_views.space.model';
}
