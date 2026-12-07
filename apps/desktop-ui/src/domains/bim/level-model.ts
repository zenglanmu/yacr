// The BIM level manager's pure model: command construction and validation.
//
// The host is the authority for whether a level exists, whether a name is
// unique and whether an elevation is finite; these helpers only answer "does
// this line have a usable shape". No DOM, no React, no local level store.

/** One row from `cad_status.levels[]` (already sorted by the host). */
export interface LevelRow {
  readonly name: string;
  readonly elevation: number;
}

/** Parse one elevation input; an empty or non-finite string is `null`. */
export function parseElevation(text: string): number | null {
  const trimmed = text.trim();
  if (trimmed.length === 0) return null;
  const value = Number(trimmed);
  return Number.isFinite(value) ? value : null;
}

/** `LEVEL <elevation> [name]`, or `null` for a non-finite elevation. */
export function levelAddCommand(elevation: number, name: string): string | null {
  if (!Number.isFinite(elevation)) return null;
  const trimmed = name.trim();
  return trimmed.length === 0
    ? `LEVEL ${elevation}`
    : `LEVEL ${elevation} ${trimmed}`;
}

/** `LEVELEDIT <name> ELEVATION <value>`, or `null` for an unusable row. */
export function levelElevationCommand(name: string, elevation: number): string | null {
  const trimmed = name.trim();
  if (trimmed.length === 0 || !Number.isFinite(elevation)) return null;
  return `LEVELEDIT ${trimmed} ELEVATION ${elevation}`;
}

/** `LEVELEDIT <name> NAME <new-name>`, or `null` for an empty old/new name. */
export function levelRenameCommand(name: string, newName: string): string | null {
  const oldName = name.trim();
  const next = newName.trim();
  if (oldName.length === 0 || next.length === 0) return null;
  return `LEVELEDIT ${oldName} NAME ${next}`;
}

/** `LEVELEDIT <name> DELETE`, or `null` for an empty name. */
export function levelDeleteCommand(name: string): string | null {
  const trimmed = name.trim();
  return trimmed.length === 0 ? null : `LEVELEDIT ${trimmed} DELETE`;
}

/** A stable presentation order: elevation ascending, then name. */
export function levelRows<T extends LevelRow>(levels: readonly T[]): readonly T[] {
  return [...levels].sort(
    (a, b) => a.elevation - b.elevation || a.name.localeCompare(b.name),
  );
}
