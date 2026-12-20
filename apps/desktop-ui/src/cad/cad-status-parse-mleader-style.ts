// Strict validation for one `cad_status.mleaderStyles[]` row.
//
// Split out of `cad-status-parse.ts` for the code-size gate. The base fields
// are required; the 22 minor-70 extended fields are optional (an older host
// omits them) but strictly validated when present, so a malformed row is
// refused instead of reaching the dialog as a defaulted value.
import { isValidStyleUsage } from './cad-status-parse-styles.ts';

function finite(raw: unknown): raw is number {
  return typeof raw === 'number' && Number.isFinite(raw);
}

function nonNegativeInteger(raw: unknown): raw is number {
  return typeof raw === 'number' && Number.isSafeInteger(raw) && raw >= 0;
}

function text(raw: unknown): raw is string {
  return typeof raw === 'string' && !/[\u0000-\u001f\u007f]/.test(raw);
}

/** `ByBlock`, `ByLayer`, `None`, an ACI index `0..=257`, or `#rrggbb`. */
function colorToken(raw: unknown): boolean {
  if (typeof raw !== 'string') return false;
  if (raw === 'ByBlock' || raw === 'ByLayer' || raw === 'None') return true;
  if (/^#[0-9a-fA-F]{6}$/.test(raw)) return true;
  return /^\d{1,3}$/.test(raw) && Number(raw) <= 257;
}

/** Whether `value` is one well-formed `mleaderStyles[]` row. */
export function isMLeaderStyleStatus(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const style = value as Record<string, unknown>;
  const path = style.pathType;
  const angle = style.textAngleType;
  const base = typeof style.name === 'string' && style.name.trim().length > 0
    && typeof style.current === 'boolean'
    && isValidStyleUsage(style)
    && (path === 'INVISIBLE' || path === 'STRAIGHT' || path === 'SPLINE')
    && nonNegativeInteger(style.contentType) && (style.contentType as number) <= 3
    && finite(style.textHeight) && finite(style.arrowheadSize)
    && finite(style.landingGap) && finite(style.doglegLength)
    && typeof style.textStyleName === 'string'
    && nonNegativeInteger(style.leftAttachment) && (style.leftAttachment as number) <= 10
    && (angle === 'PARALLEL' || angle === 'HORIZONTAL' || angle === 'OPTIMIZED');
  if (!base) return false;
  const optional = (key: string, check: (raw: unknown) => boolean): boolean =>
    style[key] === undefined || check(style[key]);
  return optional('leaderColor', colorToken)
    && optional('leaderLinetype', raw => text(raw) && raw.length > 0)
    && optional('leaderLineweight', raw => text(raw) && raw.length > 0)
    && optional('arrowheadBlock', text)
    && optional('breakSize', raw => finite(raw) && raw >= 0)
    && optional('maxLeaderPoints', nonNegativeInteger)
    && optional('firstSegmentAngle', finite)
    && optional('secondSegmentAngle', finite)
    && optional('autoLanding', raw => typeof raw === 'boolean')
    && optional('annotative', raw => typeof raw === 'boolean')
    && optional('scaleFactor', raw => finite(raw) && raw > 0)
    && optional('defaultText', text)
    && optional('textColor', colorToken)
    && optional('alwaysLeftJustify', raw => typeof raw === 'boolean')
    && optional('frameText', raw => typeof raw === 'boolean')
    && optional('rightAttachment', raw => nonNegativeInteger(raw) && raw <= 10)
    && optional('topAttachment', raw => nonNegativeInteger(raw) && raw <= 10)
    && optional('bottomAttachment', raw => nonNegativeInteger(raw) && raw <= 10)
    && optional('blockName', text)
    && optional('blockConnection', raw => raw === 0 || raw === 1)
    && optional('blockColor', colorToken)
    && optional('blockScale', raw => finite(raw) && raw > 0);
}
