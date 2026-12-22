// Local syntax admission for `PAGESETUP` / `-PAGESETUP`.
//
// Kept out of `argument-command-predicates.ts` (already at the file-size
// ceiling). It mirrors the host parser's quote-aware name grammar and the
// optional tail: `<num>:<den>`, one of the four quarter turns, and the trailing
// `AREA <kind>` plot-area option. The host remains the authority for semantics
// and for the stable `pagesetup.invalid_area` refusal.
const PLOT_AREA_TOKENS: readonly string[] = Object.freeze([
  'layout', 'extents', 'limits', 'view', 'window', 'display',
]);

function splitWord(text: string): readonly [string, string] {
  const trimmed = text.trim();
  const index = trimmed.search(/[ \t]/);
  return index < 0
    ? [trimmed, '']
    : [trimmed.slice(0, index), trimmed.slice(index).trim()];
}

/** Split an optional quoted name from the rest, mirroring the host's `split_name`. */
function splitName(text: string): readonly [string, string] {
  const trimmed = text.trim();
  if (trimmed.startsWith('"')) {
    const end = trimmed.indexOf('"', 1);
    if (end >= 0) {
      return [trimmed.slice(0, end + 1), trimmed.slice(end + 1).trim()];
    }
  }
  return splitWord(trimmed);
}

/** One quoted-or-single-token name, exactly like the host's `parse_name`. */
function bareOrQuotedName(token: string): string | null {
  const text = token.trim();
  if (text.startsWith('"')) {
    if (!text.endsWith('"') || text.length < 3) return null;
    const name = text.slice(1, -1).trim();
    return name !== '' && !name.includes('"') ? name : null;
  }
  return text !== '' && !/\s/.test(text) ? text : null;
}

function isPositiveDecimal(text: string): boolean {
  if (!/^[0-9]+(\.[0-9]+)?$/.test(text)) return false;
  const value = Number(text);
  return Number.isFinite(value) && value > 0;
}

/**
 * `PAGESETUP`/`-PAGESETUP`: `<layout> <paper> <width> <height> [<num>:<den>]
 * [0|90|180|270] [AREA <kind>]`, plus the named-library forms (`APPLY`,
 * `MODIFY`, `SAVE`, `RENAME`, `DELETE`).
 */
export function parsePageSetupArgument(argument: string): boolean {
  const [headToken, afterHead] = splitName(argument);
  if (!headToken.startsWith('"')) {
    const verb = headToken.toUpperCase();
    if (verb === 'APPLY' || verb === 'SAVE' || verb === 'RENAME') return isTwoPageSetupNames(afterHead);
    if (verb === 'DELETE') return bareOrQuotedName(afterHead) !== null;
    if (verb === 'MODIFY') {
      const [name, afterName] = splitName(afterHead);
      const [paper, afterPaper] = splitName(afterName);
      return bareOrQuotedName(name) !== null && bareOrQuotedName(paper) !== null
        && isPageSetupNumberTail(afterPaper, false);
    }
  }
  const [layoutToken, afterLayout] = splitName(argument);
  if (bareOrQuotedName(layoutToken) === null) return false;
  const [paperToken, afterPaper] = splitName(afterLayout);
  return bareOrQuotedName(paperToken) !== null && isPageSetupNumberTail(afterPaper, true);
}

/**
 * The numeric tail: positive width/height, optional scale, optional rotation
 * and, on the record form only, the trailing `AREA <kind>`.
 */
function isPageSetupNumberTail(afterPaper: string, allowArea: boolean): boolean {
  const parts = afterPaper === '' ? [] : afterPaper.split(/\s+/);
  if (parts.length < 2) return false;
  if (!isPositiveDecimal(parts[0]) || !isPositiveDecimal(parts[1])) return false;
  const tail = parts.slice(2);
  let scale = false;
  let rotation = false;
  for (let index = 0; index < tail.length; index += 1) {
    const part = tail[index];
    if (part.toUpperCase() === 'AREA') {
      if (!allowArea || index !== tail.length - 2) return false;
      return PLOT_AREA_TOKENS.includes(tail[index + 1].toLowerCase());
    }
    if (part.includes(':')) {
      if (scale) return false;
      const ratio = part.split(':');
      if (ratio.length !== 2 || !ratio.every(isPositiveDecimal)) return false;
      scale = true;
    } else {
      if (rotation || !['0', '90', '180', '270'].includes(part)) return false;
      rotation = true;
    }
  }
  return true;
}

/** Exactly two quoted-or-single-token names and nothing left over. */
function isTwoPageSetupNames(text: string): boolean {
  const [first, rest] = splitName(text);
  const [second, tail] = splitName(rest);
  return tail === '' && bareOrQuotedName(first) !== null && bareOrQuotedName(second) !== null;
}
