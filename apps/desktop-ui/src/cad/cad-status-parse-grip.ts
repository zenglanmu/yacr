// Strict validation for the additive grip blocks: `cad_status.gripSize`
// (`{ sizeDip }`, the effective `GRIPSIZE`) and `cad_status.gripSession`
// (a hot handle and its mode; validated in `cad/grip-session.ts`, beside the
// model that reads it).
//
// Split out of `cad-status-parse.ts` for the code-size gate, exactly like the
// polar blocks. The block is optional as a whole: a host that predates it omits
// the key and must keep parsing, and the readers then fall back to "not
// reported" rather than a guessed size. When it is present, the value is the
// host's own `1..=255` logical-pixel range — the same range the Options row
// carries — so a zero, a fraction or an out-of-range size is a contract
// violation, never a value to clamp.

/** The smallest accepted grip square size in logical pixels (`GRIPSIZE` floor). */
const GRIP_SIZE_MIN = 1;
/** The largest accepted grip square size in logical pixels. */
const GRIP_SIZE_MAX = 255;

/** The additive grip size block (`cad_status.gripSize`). */
export interface RawGripSize {
  readonly sizeDip: number;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return Boolean(value) && typeof value === 'object' && !Array.isArray(value);
}

/**
 * Validate `cad_status.gripSize` in place.
 *
 * Absent (or `null`, the host's own "nothing to report") is tolerated: an older
 * host's payload keeps parsing. A present block must be an object whose
 * `sizeDip` is an integer in `1..=255`; anything else throws the chrome's
 * `CAD_STATUS_INVALID` contract error instead of being coerced.
 */
export function parseGripSizeBlock(status: Record<string, unknown>): void {
  if (status.gripSize === undefined || status.gripSize === null) return;
  const block = status.gripSize;
  if (!isRecord(block)) throw Error('CAD_STATUS_INVALID');
  const sizeDip = block.sizeDip;
  if (typeof sizeDip !== 'number'
    || !Number.isInteger(sizeDip)
    || sizeDip < GRIP_SIZE_MIN
    || sizeDip > GRIP_SIZE_MAX) {
    throw Error('CAD_STATUS_INVALID');
  }
}
