// Strict validation for the seven dynamic-input preference fields of
// `cad_status` (`DYNPIVIS`, `DYNPICOORDS`, `DYNPIFORMAT`, `DYNDIGRIP`,
// `DYNDIVIS`, `DYNTOOLTIPS`, `DYNINFOTIPS`).
//
// Split out of `cad-status-parse.ts` for the code-size gate. Each field is
// optional for an older host, but a present value must be one integer in its
// closed domain; a fractional, negative, oversized or non-numeric value is a
// contract violation rather than a guessed default. `DYNDIGRIP` is the 0..=31
// bitcode.

/** The closed integer domain of each dynamic-input status field. */
const DYN_SETTING_DOMAINS: readonly (readonly [string, number])[] = Object.freeze([
  ['dynPiVis', 2],
  ['dynPiCoords', 1],
  ['dynPiFormat', 1],
  ['dynDigrip', 31],
  ['dynDiVis', 2],
  ['dynTooltips', 1],
  ['dynInfoTips', 1],
]);

/**
 * Validate the seven optional dynamic-input fields of one status payload.
 *
 * Throws `CAD_STATUS_INVALID` for a malformed value; an absent field is accepted
 * and the readers apply the documented default.
 */
export function parseDynSettingFields(status: Record<string, unknown>): void {
  for (const [field, max] of DYN_SETTING_DOMAINS) {
    const value = status[field];
    if (value !== undefined
      && !(typeof value === 'number' && Number.isInteger(value) && value >= 0 && value <= max)) {
      throw Error('CAD_STATUS_INVALID');
    }
  }
}
