// Find and Replace dialog model: the staged text fields and the exact FIND
// lines the host parses (`cad-ui-core/src/session/commands/filters.rs`).
//
// Grammar: `FIND <needle>` reports matches; `FIND <needle> => <replacement>`
// reports or replaces in one undo step (an empty replacement is an explicit
// delete). The needle is trimmed and non-empty; the first `=>` is the only
// separator, so a needle containing `=>` cannot be expressed and is refused
// locally. Semantics (which text objects match, case/block flags) stay host-owned.
import type { CadFindOptions } from '../cad/cad-status-types.ts';

export interface FindReplaceDraft {
  readonly needle: string;
  readonly replacement: string;
}

export const DEFAULT_FIND_REPLACE_DRAFT: FindReplaceDraft = Object.freeze({
  needle: '',
  replacement: '',
});

const CONTROL = /[\u0000-\u001f\u007f-\u009f\u2028\u2029]/;

/**
 * The host-reported FIND switches, or `null` when the host omitted
 * `cad_status.findOptions` (no document, or an older host) or sent a malformed
 * block. Callers disable the switches on `null` instead of guessing `false`.
 */
export function findOptionsOf(status: unknown): CadFindOptions | null {
  if (!status || typeof status !== 'object') return null;
  const block = (status as { findOptions?: unknown }).findOptions;
  if (!block || typeof block !== 'object' || Array.isArray(block)) return null;
  const record = block as Record<string, unknown>;
  if (typeof record.matchCase !== 'boolean' || typeof record.includeBlocks !== 'boolean') {
    return null;
  }
  return { matchCase: record.matchCase, includeBlocks: record.includeBlocks };
}

/** Whether a typed line is the bare dialog selector (`FIND` with no argument). */
export function isFindReplaceDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'FIND';
}

/** The catalog error key for an invalid needle (or replacement), or `null`. */
export function findReplaceErrorKey(needle: string, replacement = ''): string | null {
  if (CONTROL.test(needle) || CONTROL.test(replacement)) return 'find_replace.control_char';
  const trimmed = needle.trim();
  if (trimmed.length === 0) return 'find_replace.needle_required';
  if (trimmed.includes('=>')) return 'find_replace.needle_arrow';
  return null;
}

/** The catalog error key for the replacement field alone (control characters), or `null`. */
export function findReplaceReplacementErrorKey(replacement: string): string | null {
  return CONTROL.test(replacement) ? 'find_replace.control_char' : null;
}

/** `FIND <needle>` report-only line, or `null` when invalid. */
export function findCommand(needle: string): string | null {
  if (findReplaceErrorKey(needle) !== null) return null;
  return `FIND ${needle.trim()}`;
}

/** `FIND <needle> => <replacement>` line, or `null` when invalid. */
export function replaceAllCommand(needle: string, replacement: string): string | null {
  if (findReplaceErrorKey(needle, replacement) !== null) return null;
  const trimmed = replacement.trim();
  return trimmed.length > 0
    ? `FIND ${needle.trim()} => ${trimmed}`
    : `FIND ${needle.trim()} =>`;
}
