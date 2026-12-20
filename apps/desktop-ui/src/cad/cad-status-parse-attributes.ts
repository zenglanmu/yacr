// Strict validation for the stored INSATT-style text-option and property-token
// rows on `blockAttributes.selectedInsert.attributes[]`.
//
// Split out of `cad-status-parse.ts` for the code-size gate (the file had
// reached 1020 lines); the rules are unchanged.
//
// Both blocks are optional on an insert attribute row (absent or `null` means
// not stored), but a present value is strict: a non-object, a missing/non-finite
// or non-positive height, rotation or width factor, an unknown alignment word
// or a wrong-typed token is a contract violation, never a coerced default. The
// minor-68 `backwards`/`upsideDown` generation flags are required booleans once
// the `text` row is present.

/** Whether `value` is one well-formed stored text-option row. */
export function isInsertAttributeText(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const text = value as Record<string, unknown>;
  const finite = (entry: unknown): boolean =>
    typeof entry === 'number' && Number.isFinite(entry);
  return finite(text.height) && (text.height as number) > 0
    && finite(text.rotation)
    && (text.style === null || typeof text.style === 'string')
    && finite(text.widthFactor) && (text.widthFactor as number) > 0
    && (text.hAlign === 'left' || text.hAlign === 'center' || text.hAlign === 'right')
    && (text.vAlign === 'baseline' || text.vAlign === 'bottom'
      || text.vAlign === 'middle' || text.vAlign === 'top')
    && (text.wrapWidth === null
      || (finite(text.wrapWidth) && (text.wrapWidth as number) > 0))
    && finite(text.oblique)
    && typeof text.backwards === 'boolean'
    && typeof text.upsideDown === 'boolean';
}

/** Whether `value` is one well-formed stored property-token row. */
export function isInsertAttributeProperties(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const properties = value as Record<string, unknown>;
  return (properties.layer === null || typeof properties.layer === 'string')
    && typeof properties.color === 'string'
    && typeof properties.linetype === 'string'
    && typeof properties.lineweight === 'string';
}
