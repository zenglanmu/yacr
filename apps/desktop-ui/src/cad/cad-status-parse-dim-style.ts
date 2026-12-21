// Strict validation for one `cad_status.dimStyles[]` row.
//
// Split out of `cad-status-parse.ts` for the code-size gate. The base fields
// are required; the extended variables and the 12 minor-71 Batch A1 fields are
// optional (an older host omits them) but strictly validated when present, so
// a malformed row is refused instead of reaching the dialog as a defaulted
// value.
import { isValidStyleUsage } from './cad-status-parse-styles.ts';

function finite(raw: unknown): raw is number {
  return typeof raw === 'number' && Number.isFinite(raw);
}

function integer(raw: unknown): raw is number {
  return typeof raw === 'number' && Number.isSafeInteger(raw) && raw >= -32768 && raw <= 32767;
}

function nonNegativeInteger(raw: unknown): boolean {
  return typeof raw === 'number' && Number.isSafeInteger(raw) && raw >= 0;
}

/** Whether `value` is one well-formed `dimStyles[]` row. */
export function isDimStyleStatus(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const style = value as Record<string, unknown>;
  const base = typeof style.name === 'string' && style.name.trim().length > 0
    && typeof style.current === 'boolean'
    && isValidStyleUsage(style)
    && finite(style.textHeight) && finite(style.arrowSize)
    && finite(style.extOffset) && finite(style.extBeyond)
    && finite(style.textGap) && finite(style.scale)
    && nonNegativeInteger(style.decimals)
    && finite(style.centerMark) && finite(style.linearFactor)
    && finite(style.rounding)
    && typeof style.textStyleName === 'string'
    && (style.textVertical === undefined
      || (nonNegativeInteger(style.textVertical) && (style.textVertical as number) <= 4))
    && (style.postfix === undefined || typeof style.postfix === 'string')
    && (style.suppressExt1 === undefined || typeof style.suppressExt1 === 'boolean')
    && (style.suppressExt2 === undefined || typeof style.suppressExt2 === 'boolean')
    && (style.suppressDim1 === undefined || typeof style.suppressDim1 === 'boolean')
    && (style.suppressDim2 === undefined || typeof style.suppressDim2 === 'boolean')
    && (style.textVerticalPosition === undefined || finite(style.textVerticalPosition))
    && (style.zeroSuppression === undefined || integer(style.zeroSuppression))
    && (style.linearUnitFormat === undefined || integer(style.linearUnitFormat))
    && (style.decimalSeparator === undefined || integer(style.decimalSeparator))
    && (style.textJustification === undefined || integer(style.textJustification))
    && (style.textInsideHorizontal === undefined || typeof style.textInsideHorizontal === 'boolean')
    && (style.textOutsideHorizontal === undefined || typeof style.textOutsideHorizontal === 'boolean')
    && (style.textFit === undefined || integer(style.textFit))
    && (style.textInsideExtensions === undefined || typeof style.textInsideExtensions === 'boolean')
    && (style.textOutsideFlowLine === undefined || typeof style.textOutsideFlowLine === 'boolean')
    && (style.dimLineColor === undefined || integer(style.dimLineColor))
    && (style.extLineColor === undefined || integer(style.extLineColor))
    && (style.textColor === undefined || integer(style.textColor))
    && (style.dimLineExtension === undefined || finite(style.dimLineExtension))
    && (style.dimLineIncrement === undefined || finite(style.dimLineIncrement))
    && (style.continueMode === undefined || typeof style.continueMode === 'boolean')
    && (style.dimLineLinetype === undefined || typeof style.dimLineLinetype === 'string')
    && (style.dimLineLineweight === undefined || typeof style.dimLineLineweight === 'string')
    && (style.extLineLineweight === undefined || typeof style.extLineLineweight === 'string')
    && (style.textFractionScale === undefined || finite(style.textFractionScale))
    && (style.fractionFormat === undefined || integer(style.fractionFormat))
    && (style.arcLengthSymbol === undefined || integer(style.arcLengthSymbol))
    && (style.arrowBlock1 === undefined || typeof style.arrowBlock1 === 'string')
    && (style.arrowBlock2 === undefined || typeof style.arrowBlock2 === 'string')
    && (style.leaderArrowBlock === undefined || typeof style.leaderArrowBlock === 'string');
  if (!base) return false;
  const optional = (key: string, check: (raw: unknown) => boolean): boolean =>
    style[key] === undefined || check(style[key]);
  // Minor-71 Batch A1 fields: the same ranges the modify grammar enforces, so
  // an out-of-range host row is refused instead of shown as an editable value.
  return optional('fixedLengthExt', raw => typeof raw === 'boolean')
    && optional('fixedLengthExtLength', raw => finite(raw) && raw > 0)
    && optional('radiusJogAngle', raw => finite(raw) && raw >= 5 && raw <= 90)
    && optional('textFill', raw => integer(raw) && raw >= 0 && raw <= 2)
    && optional('textFillColor', raw => integer(raw) && raw >= 0 && raw <= 256)
    && optional('textDirection', raw => typeof raw === 'boolean')
    && optional('suppressOutsideArrows', raw => typeof raw === 'boolean')
    && optional('textMove', raw => integer(raw) && raw >= 0 && raw <= 2)
    && optional('placeTextManually', raw => typeof raw === 'boolean')
    && optional('angularUnitFormat', raw => integer(raw) && raw >= 0 && raw <= 3)
    && optional('angularDecimals', raw => integer(raw) && raw >= -1 && raw <= 8)
    && optional('angularZeroSuppression', raw => integer(raw) && raw >= 0 && raw <= 3);
}
