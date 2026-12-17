// The typed `DWGPROPS` summary-metadata grammar.
//
// Mirrors the host's `DWGPROPS TITLE/AUTHOR/SUBJECT/KEYWORDS/COMMENTS <text>`
// and `DWGPROPS CUSTOM <name> <value>` reader: quoted runs keep their spaces,
// an unbalanced quote is refused, and every named field needs at least one
// value token (including an explicitly quoted empty token, which clears it).

/** Split whitespace tokens while honouring double quotes; null on imbalance. */
export function splitQuotedTokens(text: unknown): string[] | null {
  const input = String(text ?? '');
  const tokens: string[] = [];
  let current = '';
  let quoted = false;
  let started = false;
  for (const ch of input) {
    if (ch === '"') {
      quoted = !quoted;
      started = true;
    } else if (/\s/.test(ch) && !quoted) {
      if (started || current.length > 0) {
        tokens.push(current);
        current = '';
        started = false;
      }
    } else {
      current += ch;
      started = true;
    }
  }
  if (quoted) return null;
  if (started || current.length > 0) tokens.push(current);
  return tokens;
}

const NAMED_FIELDS = new Set(['TITLE', 'AUTHOR', 'SUBJECT', 'KEYWORDS', 'COMMENTS']);

export function isDwgPropsArgument(text: unknown): boolean {
  const tokens = splitQuotedTokens(String(text ?? '').trim());
  if (tokens === null || tokens.length === 0) return false;
  const field = tokens[0].toUpperCase();
  if (field === 'CUSTOM') {
    if (tokens.length < 3) return false;
    return tokens[1].trim().length > 0;
  }
  if (!NAMED_FIELDS.has(field)) return false;
  return tokens.length >= 2;
}
