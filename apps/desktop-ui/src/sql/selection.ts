// What a Run press should execute.
//
// A SQL console normally runs the selection when the editor has one and the
// whole script otherwise. This is the pure rule behind that choice, so the
// component stays a thin wire layer and the edge cases (reversed ranges, an
// empty or whitespace-only selection, stale offsets) are testable without a
// DOM.

/**
 * The statement a Run press runs: the selected text when the selection has real
 * content, otherwise the whole editor text.
 *
 * `start`/`end` are the textarea's selection offsets. A reversed range is
 * normalised, out-of-range offsets are clamped, and anything that does not
 * produce a non-blank selection falls back to the whole text rather than
 * silently running an empty statement.
 */
export function selectedStatement(text: string, start: number, end: number): string {
  if (typeof text !== 'string') return '';
  if (!Number.isFinite(start) || !Number.isFinite(end)) return text;
  const from = Math.max(0, Math.min(start, end));
  const to = Math.min(text.length, Math.max(start, end));
  const selected = text.slice(from, to);
  return selected.trim().length > 0 ? selected : text;
}
