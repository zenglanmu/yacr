// Strict validation of `cad_status.selectionCycling` (the session variable,
// the real overlap stack and the real candidate label rows).
//
// The block is additive: an older host omits it and every reader renders
// nothing. When it is present every field is validated strictly — a wrong
// value, a mismatched `enabled` flag, an overlap stack claimed while the
// variable is off, an index outside the stack (or for fewer than two
// candidates, which is never a cycle), or a `candidateRows` array that is not
// exactly one real label per candidate is a contract violation, never a
// guessed state or a fabricated row.
import type {
  CadSelectionCycleCandidate,
  CadSelectionCycling,
} from './cad-status-types.ts';

/** The smallest accepted `SELECTIONCYCLING` value (`-2`: off, remembers `2`). */
export const SELECTION_CYCLING_MIN = -2;
/** The largest accepted `SELECTIONCYCLING` value (`2`: badge + dialog). */
export const SELECTION_CYCLING_MAX = 2;
/**
 * The host's per-query candidate bound
 * (`cad_app::picking::MAX_SELECTION_CYCLE_CANDIDATES`). A reported stack can
 * never exceed it, so a larger count is a contract violation rather than a
 * value to render.
 */
export const MAX_SELECTION_CYCLE_CANDIDATES = 16;

/** Whether `raw` is a non-empty string (real labels never render blank). */
function nonEmptyString(raw: unknown): raw is string {
  return typeof raw === 'string' && raw.trim().length > 0;
}

/** Whether `raw` is a plain object (not null, not an array). */
function plainObject(raw: unknown): raw is Record<string, unknown> {
  return typeof raw === 'object' && raw !== null && !Array.isArray(raw);
}

/** Validate one candidate row at `position`, or `null` when malformed. */
function parseCandidateRow(
  raw: unknown,
  position: number,
): CadSelectionCycleCandidate | null {
  if (!plainObject(raw)) return null;
  if (raw.index !== position) return null;
  if (!nonEmptyString(raw.kind) || !nonEmptyString(raw.layer)) return null;
  for (const optional of ['handle', 'instance', 'subElement'] as const) {
    if (raw[optional] !== undefined && !nonEmptyString(raw[optional])) return null;
  }
  return raw as unknown as CadSelectionCycleCandidate;
}

/**
 * Strictly validate one `cad_status.selectionCycling` block, or `null` when it
 * is malformed.
 *
 * `candidateRows` is optional (older hosts). When present it must carry
 * exactly `candidates` rows — one real label per candidate, indices `0..n` in
 * order — so a shortened or invented list is refused as a whole.
 */
export function parseSelectionCyclingBlock(raw: unknown): CadSelectionCycling | null {
  if (!plainObject(raw)) return null;
  const { value, enabled, candidates, index, candidateRows } = raw;
  if (typeof value !== 'number' || !Number.isInteger(value)
    || value < SELECTION_CYCLING_MIN || value > SELECTION_CYCLING_MAX) return null;
  if (typeof enabled !== 'boolean' || enabled !== value > 0) return null;
  if (typeof candidates !== 'number' || !Number.isInteger(candidates)
    || candidates < 0 || candidates > MAX_SELECTION_CYCLE_CANDIDATES) return null;
  // The host projects an empty stack while the variable is off (`0` and the
  // remembered-off negatives): a claimed overlap stack contradicts `value`.
  if (value <= 0 && candidates !== 0) return null;
  if (index !== null) {
    if (typeof index !== 'number' || !Number.isInteger(index)
      || index < 0 || index >= candidates) return null;
    // A cycling step only exists for a real overlap of at least two objects.
    if (candidates < 2) return null;
  }
  if (candidateRows !== undefined) {
    if (!Array.isArray(candidateRows) || candidateRows.length !== candidates) return null;
    for (let position = 0; position < candidateRows.length; position += 1) {
      if (parseCandidateRow(candidateRows[position], position) === null) return null;
    }
  }
  return raw as unknown as CadSelectionCycling;
}
