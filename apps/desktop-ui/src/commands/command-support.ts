// Admission support: the loaded host vocabulary, selection preconditions and the
// one refusal-reason table the command line, ribbon and start panel share.
import { selectionCount } from '../cad/selection-wire.ts';
import {
  CAPABILITY_GATES, GESTURE_ONLY_COMMANDS, LOCAL_CHROME_COMMANDS, SELECTION_REQUIREMENTS,
} from './gating.ts';
import { SELECTION_REQUIREMENTS_BY_TEXT } from './gating-selection.ts';
import type { CommandStatusView, SelectionRequirement } from './gating.ts';
import { normalizeCommandText } from './command-text.ts';
import { revCloudArgumentBuildsFromPoints } from './argument-revcloud.ts';
import { COMMAND_DOMAIN_REFUSAL_KEY, commandAllowedInDomain } from './command-domains.ts';
import type { DomainId } from '../domains/domains.ts';

/** The status/pending slice the admission rules read. */
export interface AvailabilityOptions {
  readonly status?: CommandStatusView | null;
  readonly pending?: boolean;
  /** The rendered application domain; absent keeps the host-only historical rule. */
  readonly domain?: DomainId | null;
}

/**
 * The loaded host vocabulary, uppercased and deduped. Empty until
 * [`setCommandCatalog`] receives the `cad_commands` answer.
 */
let loadedCatalog: readonly string[] = Object.freeze([]);

/** Replace the admission catalog with the names the host reported. */
export function setCommandCatalog(names?: Iterable<unknown> | null): readonly string[] {
  const seen = new Set<string>();
  for (const name of names ?? []) {
    const id = normalizeCommandText(name);
    if (id) seen.add(id);
  }
  loadedCatalog = Object.freeze([...seen]);
  return loadedCatalog;
}

/** The current admission catalog (empty until the host has answered). */
export function commandCatalog(): readonly string[] {
  return loadedCatalog;
}
/**
 * Canonical key for the selection tables: trimmed, upper-cased and with every
 * internal whitespace run folded to one space. The host router tokenizes a
 * command line on any whitespace, so `LOFT   CLOSED` is the same selector as
 * `LOFT CLOSED`; folding here lets the tables hold one spelling per command.
 * Multi-word keys already in `SELECTION_REQUIREMENTS` (`AREA OBJECT`,
 * `CHAMFER POLYLINE`, …) are compared whole — there is deliberately no
 * first-token fallback, because a whole selector such as `MEASURE AREA` is
 * admitted without inheriting `MEASURE`'s selection row (see
 * `area-object-layerp.test.ts`).
 */
function selectionLookupKey(id: unknown): string {
  return normalizeCommandText(id).replace(/\s+/g, ' ');
}

/**
 * The selection requirement of `id` (a bare command name **or** a full command
 * text such as `LOFT CLOSED`), or `null` when it has none.
 *
 * A full-text row in `SELECTION_REQUIREMENTS_BY_TEXT` wins over the bare-name
 * table, so argument forms can require a different count than their base
 * command while every existing bare-name row keeps its meaning.
 */
export function selectionRequirement(id: unknown): SelectionRequirement | null {
  const key = selectionLookupKey(id);
  if (!key) return null;
  return SELECTION_REQUIREMENTS_BY_TEXT[key] ?? SELECTION_REQUIREMENTS[key] ?? null;
}

/**
 * Whether the current selection satisfies `id`'s requirement.
 *
 * A command with no requirement, or one asked without a status (the host has not
 * answered yet), is never blocked here — an unknown selection is not evidence of
 * an empty one, and the status-less path already refuses everything it cannot
 * prove elsewhere. With **no drawing** it is always `false`: there is no
 * selection block to read, so the requirement can never be met (the callers say
 * "no drawing is open" in that case rather than "select more objects").
 */
export function selectionRequirementMet(
  id: unknown,
  status: CommandStatusView | null | undefined,
): boolean {
  const requirement = selectionRequirement(id);
  if (!requirement || !status) return true;
  if (status.documentLabel === null) return false;
  return selectionCount(status.selection) >= requirement.count;
}

/**
 * Whether `id`'s selection requirement applies to this typed line.
 *
 * Only `REVCLOUD`'s coordinate construction forms relax the gate: `RECT`,
 * `POLY`/`POLYGONAL` and `FREEHAND` with typed points build their path from
 * those points and read no selection. The bare and `OBJECT`/`ARC`/`MODIFY`
 * forms still take the one selected `LWPOLYLINE`, so they keep the requirement.
 * Every other command is unaffected.
 */
export function selectionRequirementApplies(
  id: unknown,
  argument: string | null | undefined,
): boolean {
  const name = normalizeCommandText(id);
  return !(name === 'REVCLOUD' && revCloudArgumentBuildsFromPoints(argument ?? null));
}

/** Whether `id` is one of the chrome-local selectors (`LOCAL_CHROME_COMMANDS`). */
export function isLocalChromeCommand(id: unknown): boolean {
  return LOCAL_CHROME_COMMANDS.includes(normalizeCommandText(id));
}

/**
 * The catalog key the chrome uses for "open a drawing first". The catalog
 * already words this sentence once (`plot.no_document`); reusing the key keeps
 * one wording for one fact instead of growing a second copy.
 */
export const NO_DOCUMENT_KEY = 'plot.no_document';

/**
 * The catalog key for "another operation is in progress" (`linux.busy`). A
 * capability can read `false` merely because the host is still importing or
 * publishing, and the honest sentence there is the busy one — never
 * `command.unsupported`, which would claim a permanent limitation for a
 * temporary state. The key is reused as-is; no new copy is invented here.
 */
export const BUSY_KEY = 'linux.busy';

export function isSupportedCommand(id: unknown): boolean {
  const name = normalizeCommandText(id);
  if (!name || GESTURE_ONLY_COMMANDS.includes(name)) return false;
  // A chrome-local selector is supported by definition: the shell answers it
  // without the router, so it cannot be missing from the host vocabulary.
  if (LOCAL_CHROME_COMMANDS.includes(name)) return true;
  return loadedCatalog.includes(name);
}

/**
 * Why a false capability blocks `name`: `canNew` needs no document, so a false
 * value there means the host cannot create a blank drawing at all;
 * `canSave`/`canPlot` also require an open document, and on the start page that
 * is the whole reason (with the status not loading — that case is [`BUSY_KEY`]).
 */
export function capabilityRefusalKey(name: string, status: CommandStatusView): string {
  return CAPABILITY_GATES[name] === 'canNew' || status.documentLabel !== null
    ? 'command.unsupported'
    : NO_DOCUMENT_KEY;
}

/**
 * The catalog key for why `id` is unavailable in this chrome: the real gesture
 * hint for a drag-only command (`ORBIT`), the busy sentence while the host is
 * loading or a command is already in flight, "no drawing is open" for a
 * save/plot gate that only lacks a document, and otherwise the generic
 * unsupported reason. It keeps the refusal explicit instead of telling the user
 * a command "is not supported" when the real answer is "drag on the canvas" or
 * "a load is still running".
 *
 * This is the one reason table: the command line (through
 * [`admitCommandText`] and [`queueCadCommand`]), the ribbon hints and the QAT /
 * start-panel titles all resolve their sentence through it, so a disabled button
 * and a refused submission can never word the same fact differently.
 */
export function unavailableReasonKey(
  id: unknown,
  { status = null, pending = false, domain = null }: AvailabilityOptions = {},
): string {
  const name = normalizeCommandText(id);
  if (GESTURE_ONLY_COMMANDS.includes(name)) return 'view.orbit.gesture';
  // A command owned by another application domain is a permanent limitation of
  // this profile, not a temporary busy state. It is answered before the
  // capability gates so a cross-domain command never claims a missing document.
  if (!commandAllowedInDomain(name, domain)) return COMMAND_DOMAIN_REFUSAL_KEY;
  // Busy/loading is answered **before** the capability table, for every command.
  // A capability gate used to be the only way into this branch, so a gate-less
  // command (ERASE, MATCHPROP, …) told the reader "Command not available" while a
  // load or another command was merely still running — the permanent-limitation
  // sentence for a temporary state. The module's own contract is the opposite
  // ("the busy sentence while the host is loading or a command is already in
  // flight"), so the temporary fact is worded first.
  if (status && (pending || status.loading)) return BUSY_KEY;
  // A selection precondition is answered next: MATCHPROP has no capability gate,
  // yet with fewer than two selected objects the real reason is the selection, not
  // "unsupported". With no drawing open the honest reason is the catalog's own "no
  // drawing is open" sentence — there is no selection to count.
  const requirement = selectionRequirement(name);
  if (requirement && status) {
    if (status.documentLabel === null) return NO_DOCUMENT_KEY;
    if (!selectionRequirementMet(name, status)) return requirement.reasonKey;
  }
  const gate = CAPABILITY_GATES[name];
  if (!gate || !status) return 'command.unsupported';
  if (!status[gate]) return capabilityRefusalKey(name, status);
  return 'command.unsupported';
}
