// The BIM load-family panel's pure model: validation and command construction.
//
// The host owns the user-named file read, the PartAtom parse, every document
// semantic refusal and the definition-table write. These helpers only answer
// whether the typed path and type name have a usable shape and build the typed
// line. No DOM, no React, no I/O and no local file access.

/** The load-family panel's inputs. `path` and `typeName` are the raw field text. */
export interface LoadFamilyInput {
  readonly path: string;
  readonly typeName?: string;
}

/** The i18n key shown when the family path is unusable. */
export const LOAD_FAMILY_INVALID_KEY = 'bim.loadfamily.invalid';

const CONTROL_CHARS = /[\u0000-\u001f\u007f-\u009f]/;

function isFamilyPath(path: string): boolean {
  if (path === '' || CONTROL_CHARS.test(path)) return false;
  const lower = path.toLowerCase();
  return lower.endsWith('.rfa') || lower.endsWith('.rft');
}

/** Trim and validate a family path; null when it is not a usable .rfa/.rft path. */
export function normalizedLoadFamilyPath(path: string): string | null {
  const trimmed = path.trim();
  return isFamilyPath(trimmed) ? trimmed : null;
}

function normalizedFamilyTypeName(name: string): string | null {
  const trimmed = name.trim();
  if (trimmed === '' || CONTROL_CHARS.test(trimmed)) return null;
  return trimmed;
}

/**
 * Split one `LOADFAMILYTYPE` tail like the host grammar: the shortest prefix
 * ending in `.rfa`/`.rft` at a whitespace boundary is the path and the trimmed
 * remainder is the type name.
 */
function splitFamilyTypeTail(text: string): { path: string; typeName: string } | null {
  for (let index = 0; index < text.length; index += 1) {
    if (!/\s/.test(text[index])) continue;
    const path = text.slice(0, index).trimEnd();
    if (!isFamilyPath(path)) continue;
    const typeName = text.slice(index).trim();
    return typeName === '' ? null : { path, typeName };
  }
  return null;
}

/**
 * `LOADFAMILY <path>`, or null for an unusable path.
 *
 * The host still owns the file read, the parse and the refusal sentence.
 */
export function loadFamilyCommand(input: LoadFamilyInput): string | null {
  const path = normalizedLoadFamilyPath(input.path);
  return path === null ? null : `LOADFAMILY ${path}`;
}

/**
 * `LOADFAMILYTYPE <path> <type-name>`, or null when the path is unusable or the
 * type name is missing. The host treats a missing type name as a syntax
 * refusal, so the type-only action stays disabled until one is typed.
 */
export function loadFamilyTypeCommand(input: LoadFamilyInput): string | null {
  const path = normalizedLoadFamilyPath(input.path);
  const typeName = normalizedFamilyTypeName(input.typeName ?? '');
  if (path === null || typeName === null) return null;
  // Reject a combination whose first `.rfa`/`.rft` boundary would split at a
  // different boundary than the two fields the user typed.
  const split = splitFamilyTypeTail(`${path} ${typeName}`);
  if (split === null || split.path !== path || split.typeName !== typeName) return null;
  return `LOADFAMILYTYPE ${path} ${typeName}`;
}

/** The i18n key for an unusable path, or null when the path is usable. */
export function loadFamilyPathError(path: string): string | null {
  return normalizedLoadFamilyPath(path) === null ? LOAD_FAMILY_INVALID_KEY : null;
}
