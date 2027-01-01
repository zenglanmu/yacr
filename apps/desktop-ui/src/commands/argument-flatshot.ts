// `FLATSHOT` typed options (Round 63): `REPLACE` and `EXPORT <path.dxf>`.
//
// The predicate mirrors the host tokenizer
// (`cad_app::parse_flatshot_argument` / `flatshot_path_reason`) only: a single
// `REPLACE` token, or `EXPORT` followed by a non-empty destination ending in
// `.dxf` (ASCII case-insensitive, may contain spaces, no control characters, no
// trailing path separator). The host stays the authority for the selection,
// the projection, the budget, the DXF bytes and every named refusal
// (`flatshot.argument`, `flatshot.path`, `flatshot.selection`, ...,
// `unsupported-runtime: flatshot`).
/** Whether `argument` is one admitted `FLATSHOT` option tail. */
export function isFlatShotArgument(argument: string): boolean {
  const trimmed = argument.trim();
  if (trimmed === '') return false;
  const parts = trimmed.split(/\s+/);
  if (parts.length === 1 && parts[0].toUpperCase() === 'REPLACE') return true;
  if (parts[0].toUpperCase() !== 'EXPORT') return false;
  const path = trimmed.slice(parts[0].length).trim();
  if (path === '') return false;
  if (/[\u0000-\u001f\u007f-\u009f]/.test(path)) return false;
  if (path.endsWith('/') || path.endsWith('\\')) return false;
  return path.toLowerCase().endsWith('.dxf');
}

/** The `ARGUMENT_COMMANDS` row for `FLATSHOT` (bare stays the base command). */
export const FLATSHOT_ARGUMENT_COMMANDS = Object.freeze({
  FLATSHOT: Object.freeze({ parse: isFlatShotArgument }),
});
