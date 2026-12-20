// The additive layout-viewport status blocks on the `cad_status` wire.
//
// `viewport` (the active paper layout's current layout viewport, carrying the
// display on/off flag) and `maxActiveViewports` (the drawing header's
// `$MAXACTVP`) are optional for an older host, but a present value is validated
// strictly: a malformed block is a contract violation, never a coerced state.

/** Validate the optional `viewport` / `maxActiveViewports` blocks in place. */
export function parseViewportStatusBlocks(status: Record<string, unknown>): void {
  if (status.viewport !== undefined && status.viewport !== null) {
    const viewport = status.viewport;
    if (!viewport || typeof viewport !== 'object' || Array.isArray(viewport)
      || typeof (viewport as Record<string, unknown>).off !== 'boolean') {
      throw Error('CAD_STATUS_INVALID');
    }
  }
  if (status.maxActiveViewports !== undefined && status.maxActiveViewports !== null) {
    const value = status.maxActiveViewports;
    if (typeof value !== 'number'
      || !Number.isSafeInteger(value)
      || value < 1
      || value > 256) {
      throw Error('CAD_STATUS_INVALID');
    }
  }
}
