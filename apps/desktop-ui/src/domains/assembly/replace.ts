// The assembly "Replace Component" command line.
//
// The host grammar takes the component/block name as the trimmed tail of
// `REPLACECOMPONENT <name>`, so the name is written verbatim (spaces included,
// never quoted) after it is trimmed. This module only refuses a name it cannot
// send at all; whether the block exists, whether anything is selected and how
// the replacement keeps its transform stay the host's verdict.
//
// Bounds (matching the panel): non-empty after trimming, at most 128 UTF-8
// bytes, and no control characters (C0, DEL or C1) that a command line cannot
// carry.

/** The longest name tail, in UTF-8 bytes. */
export const REPLACE_COMPONENT_MAX_BYTES = 128;

// C0 controls (including NUL, tab and newline), DEL and C1 controls.
const CONTROL = /[\u0000-\u001f\u007f-\u009f]/;

/**
 * Build the typed `REPLACECOMPONENT <name>` line, or `null` when the name
 * cannot be sent (empty, too long, or carrying a control character).
 */
export function replaceComponentCommand(name: string): string | null {
  const trimmed = name.trim();
  if (trimmed === '') return null;
  if (CONTROL.test(trimmed)) return null;
  if (new TextEncoder().encode(trimmed).length > REPLACE_COMPONENT_MAX_BYTES) return null;
  return `REPLACECOMPONENT ${trimmed}`;
}
