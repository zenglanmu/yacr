// The host's AutoCAD-style alias table (`cad_command_aliases`), loaded at runtime.
import { normalizeCommandText } from './command-text.ts';

/** One row of the host's alias table (`cad_command_aliases`). */
export interface CommandAlias {
  readonly alias: string;
  readonly target: string;
}

/** One raw `{ alias, command }` pair as the host reports it. */
export interface CommandAliasInput {
  readonly alias?: unknown;
  readonly command?: unknown;
}
/**
 * The host's AutoCAD-style alias table (`cad_command_aliases`), as frozen
 * `{ alias, target }` rows. Empty until [`setCommandAliases`] receives the
 * host's answer, and it stays empty when that answer fails — "no aliases known"
 * is the honest state, never a guessed table.
 *
 * Aliases are a **suggestion** aid only: admission still goes through
 * [`admitCommandText`] and the host's `cad_command`, which canonicalises the
 * typed text itself. A missing alias table therefore costs discoverability, never
 * correctness.
 */
let loadedAliases: readonly CommandAlias[] = Object.freeze([]);
// Bumped on every replacement so a memoized suggestion list recomputes when the
// table arrives (the rows are module state, not React state).
let aliasRevision = 0;

/**
 * Replace the alias table with the `{ alias, command }` pairs the host reported.
 *
 * Rows are normalized like typed text (trim + upper-case) and a row missing
 * either half is dropped rather than completed from a guess. The first row for
 * an alias wins: the host's table has no conflicts (it is contract-tested), so
 * this only bounds a malformed answer.
 */
export function setCommandAliases(pairs?: Iterable<CommandAliasInput> | null): readonly CommandAlias[] {
  const byAlias = new Map<string, CommandAlias>();
  for (const pair of pairs ?? []) {
    const alias = normalizeCommandText(pair?.alias);
    const target = normalizeCommandText(pair?.command);
    if (!alias || !target) continue;
    if (!byAlias.has(alias)) byAlias.set(alias, Object.freeze({ alias, target }));
  }
  loadedAliases = Object.freeze([...byAlias.values()]);
  aliasRevision += 1;
  return loadedAliases;
}

/** The current alias table (empty until the host has answered). */
export function commandAliases(): readonly CommandAlias[] {
  return loadedAliases;
}

/** A counter that changes whenever the alias table is replaced. */
export function commandAliasRevision(): number {
  return aliasRevision;
}

/**
 * The canonical command `text` is an alias for, or `null`.
 *
 * Case-insensitive and trimmed, exactly like the host's normalization. Only real
 * alias rows answer: a canonical name (which is not an alias) returns `null`, so
 * a caller can tell "this is a shorthand" from "this is already the command".
 */
export function aliasTarget(text: unknown): string | null {
  const alias = normalizeCommandText(text);
  if (!alias) return null;
  return loadedAliases.find(row => row.alias === alias)?.target ?? null;
}
