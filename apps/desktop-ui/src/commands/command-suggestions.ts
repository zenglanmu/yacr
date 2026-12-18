// Command-line autocomplete over the display catalog and the host alias table.
import { COMMAND_CATALOG } from './catalog.ts';
import type { CommandCatalogEntry } from './catalog.ts';
import type { CommandAlias } from './command-aliases.ts';
import { commandAliases } from './command-aliases.ts';
import { isSupportedCommand, unavailableReasonKey } from './command-support.ts';
import { COMMAND_DOMAIN_REFUSAL_KEY, commandAllowedInDomain } from './command-domains.ts';
import type { DomainId } from '../domains/domains.ts';
import { normalizeCommandText, splitCommandText } from './command-text.ts';

/** One autocomplete row: a canonical command or an alias shorthand. */
export interface CommandSuggestion {
  readonly id: string;
  readonly labelKey: string | null;
  readonly icon: string;
  readonly supported: boolean;
  /** Why the row is disabled, when it is (`command.domain`, `command.unsupported`, …). */
  readonly reasonKey?: string;
  readonly group?: string;
  readonly target?: string;
}

export interface FilterCommandSuggestionsOptions {
  readonly history?: readonly string[];
  readonly limit?: number;
  readonly catalog?: readonly CommandCatalogEntry[];
  readonly aliases?: readonly CommandAlias[];
  /** The rendered application domain; absent keeps the host-only historical rule. */
  readonly domain?: DomainId | null;
  /**
   * `Enable Mid-string search` (local Input Search Options preference): when
   * `false`, only prefix matches are offered — a command that merely contains
   * the needle (`LINE` for `ine`) is not suggested. Defaults to `true`, the
   * historical behaviour.
   */
  readonly midString?: boolean;
}
interface ScoredCatalogSuggestion extends CommandCatalogEntry {
  supported: boolean;
  reasonKey?: string;
  score: number;
  usage: number;
}

interface ScoredAliasSuggestion {
  id: string;
  target: string;
  icon: string;
  labelKey: string | null;
  supported: boolean;
  reasonKey?: string;
  score: number;
  usage: number;
}

type ScoredSuggestion = ScoredCatalogSuggestion | ScoredAliasSuggestion;
const CATALOG_BY_ID = new Map<string, CommandCatalogEntry>(COMMAND_CATALOG.map(command => [command.id, command]));

export function commandById(id: unknown): CommandCatalogEntry | null {
  return CATALOG_BY_ID.get(normalizeCommandText(id)) ?? null;
}

/**
 * The suggestion rank of an alias row: after canonical prefix matches (`0`),
 * before canonical mid-string matches (`1`). See [`filterCommandSuggestions`].
 */
const ALIAS_SUGGESTION_SCORE = 0.5;

/**
 * Autocomplete over the command catalog **plus** the host's alias table.
 * Ordering follows the command-window convention: prefix matches before
 * mid-string matches, then commands used more often in history float up, then
 * alphabetical for stability. `query` is the raw typed text.
 *
 * Alias rows (`{ id: <alias>, target: <canonical> }`) are matched as a *prefix*
 * of the alias only (`l` finds `L`, `L → LINE`; `ine` does not). They rank
 * between canonical prefix matches and canonical mid-string matches, so an exact
 * canonical match is never pushed down by a shorthand, and a shorthand is never
 * starved by a canonical name that merely *contains* the needle (`PLINE` for
 * `l`). Among themselves they follow the same usage-frequency order. The `limit`
 * applies to the merged list. An empty alias table (or a failed
 * `cad_command_aliases` answer) changes nothing but the extra rows.
 */
export function filterCommandSuggestions(query: unknown, {
  history = [],
  limit = 8,
  catalog = COMMAND_CATALOG,
  aliases = commandAliases(),
  domain = null,
  midString = true,
}: FilterCommandSuggestionsOptions = {}): CommandSuggestion[] {
  // The needle is the **base name**: a typed argument belongs to the
  // submission, not to the lookup, so `ZOOM 2` keeps suggesting `ZOOM` while
  // the line (argument included) is what reaches the host.
  const needle = splitCommandText(query).name;
  const usage = new Map<string, number>();
  history.forEach((entry, index) => {
    const id = splitCommandText(entry).name;
    usage.set(id, (usage.get(id) ?? 0) + (history.length - index));
  });
  const matches: ScoredSuggestion[] = [];
  for (const command of catalog) {
    const at = needle ? command.id.indexOf(needle) : 0;
    if (needle && at === -1) continue;
    if (needle && !midString && at !== 0) continue;
    const allowed = commandAllowedInDomain(command.id, domain);
    const supported = isSupportedCommand(command.id) && allowed;
    matches.push({
      ...command,
      supported,
      reasonKey: supported ? undefined : (allowed
        ? unavailableReasonKey(command.id, { domain })
        : COMMAND_DOMAIN_REFUSAL_KEY),
      score: needle ? (at === 0 ? 0 : 1) : 2,
      usage: usage.get(command.id) ?? 0,
    });
  }
  // Alias rows only make sense once something is typed: an empty query is the
  // browse-the-catalog case, not a shorthand lookup.
  if (needle) {
    for (const { alias, target } of aliases) {
      if (!alias.startsWith(needle)) continue;
      const command = commandById(target);
      const allowed = commandAllowedInDomain(target, domain);
      const supported = isSupportedCommand(alias) && allowed;
      matches.push({
        id: alias,
        target,
        icon: command?.icon ?? 'terminal',
        labelKey: command?.labelKey ?? null,
        supported,
        reasonKey: supported ? undefined : (allowed
          ? unavailableReasonKey(target, { domain })
          : COMMAND_DOMAIN_REFUSAL_KEY),
        score: ALIAS_SUGGESTION_SCORE,
        usage: usage.get(alias) ?? 0,
      });
    }
  }
  matches.sort((a, b) => a.score - b.score || b.usage - a.usage || a.id.localeCompare(b.id));
  return matches.slice(0, limit).map(({ score, usage: _usage, ...rest }) => rest);
}

/** The suggestion shown highlighted after `query` changes. */
export function defaultSuggestionIndex(suggestions: readonly CommandSuggestion[], query: unknown): number {
  if (!suggestions.length) return -1;
  // A typed argument does not change which name is highlighted: `ZOOM 2` still
  // highlights the `ZOOM` row.
  const needle = splitCommandText(query).name;
  if (!needle) return 0;
  const exact = suggestions.findIndex(suggestion => suggestion.id === needle);
  return exact === -1 ? 0 : exact;
}

/**
 * Step the history cursor. `null` means "the draft line". Up moves to older
 * entries, Down moves back toward the draft.
 *
 * The array is the **command-only** recall list (`commandOnly` in
 * `commands/command-history.ts`), never the full log: a refusal sentence is a
 * record, not something Enter may resend. The log itself is modelled in
 * `command-history.ts`; this is the cursor rule over its derived commands.
 */
export function stepHistoryCursor(history: readonly string[], index: number | null, direction: number): number | null {
  if (!history.length) return null;
  const size = history.length;
  if (direction < 0) {
    const base = index === null ? size : index;
    return Math.max(0, base - 1);
  }
  if (index === null) return null;
  const next = index + 1;
  return next >= size ? null : next;
}

/** Text for the current history cursor position. */
export function historyText(history: readonly string[], index: number | null, draft: string): string {
  return index === null || index < 0 || index >= history.length ? draft : history[index];
}
