// Validation for the additive `cad_status.layerStates` block (the session's
// saved named layer states).
//
// The block is optional as a whole: an older host or a carrier with no session
// omits it, which reads as "not published" and leaves the manager to its own
// typed layer-state read. When the block is present it must be a real store
// summary: `states` is an array and `capacity` a non-negative integer, and
// every row carries a non-empty string name, a non-negative integer layer count,
// and (when present) a string description and an integer restore mask. A
// malformed value is a contract violation, never coerced into an empty store.

function nonNegativeInteger(value: unknown): value is number {
  return typeof value === 'number' && Number.isInteger(value) && value >= 0;
}

/** Validate `status.layerStates` when present; absent stays tolerated. */
export function parseLayerStatesBlock(status: Record<string, unknown>): void {
  if (status.layerStates === undefined) return;
  const block = status.layerStates;
  if (!block || typeof block !== 'object' || Array.isArray(block)) {
    throw Error('CAD_STATUS_INVALID');
  }
  const record = block as Record<string, unknown>;
  if (!Array.isArray(record.states) || !nonNegativeInteger(record.capacity)) {
    throw Error('CAD_STATUS_INVALID');
  }
  for (const row of record.states) {
    if (!row || typeof row !== 'object' || Array.isArray(row)) {
      throw Error('CAD_STATUS_INVALID');
    }
    const state = row as Record<string, unknown>;
    if (typeof state.name !== 'string' || state.name.trim().length === 0) {
      throw Error('CAD_STATUS_INVALID');
    }
    if (state.description !== undefined && typeof state.description !== 'string') {
      throw Error('CAD_STATUS_INVALID');
    }
    if (!nonNegativeInteger(state.layerCount)) {
      throw Error('CAD_STATUS_INVALID');
    }
    if (state.restoreMask !== undefined
      && !(typeof state.restoreMask === 'number' && Number.isInteger(state.restoreMask))) {
      throw Error('CAD_STATUS_INVALID');
    }
  }
}
