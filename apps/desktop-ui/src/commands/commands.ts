// Command catalog, admission rules and command-line autocomplete.
//
// Admission is **not** a hand-written mirror any more: the exact set of command
// names the Rust router accepts is loaded once at runtime from the `cad_commands`
// IPC command (backed by `cad_ui_core::session::admissible_names`, the single
// source of truth). Until that answer arrives the catalog is empty, so every
// command is explicitly unsupported — never "everything allowed by default".
//
// On top of the router's vocabulary the chrome keeps explicit **refusal** rules:
// gesture-only names (a click cannot supply a drag payload), document-scoped
// selectors (meaningless on the start page), the selectors the chrome answers
// itself, the host **capability booleans** (`NEW`/`SAVE`/`PLOT` and their
// aliases), and the commands that act on the **current selection** and can
// therefore only run once that selection is big enough (`SELECTION_REQUIREMENTS`).
// No name is disabled merely because it is "host-owned": the host publishes
// `canNew`/`canSave`/`canPlot` in `cad_status` and those booleans decide. Every
// refusal is explicit and named, not a silent omission — the buttons stay visible
// but disabled with the real reason key.
//
// The declarative tables live in same-directory siblings — `catalog.ts` (the display
// catalog) and `gating.ts` (the refusal/gating rows) — which this module imports
// directly. The text/alias/suggestion/support helpers live in `command-*.ts` beside
// this file; `admitCommandText` and the keyboard mapping stay here.
import {
  ARGUMENT_COMMANDS, CAPABILITY_GATES, DOCUMENT_SCOPED_COMMANDS, LOCAL_CHROME_COMMANDS,
} from './gating.ts';
import type { CommandStatusView } from './gating.ts';
import {
  BUSY_KEY, NO_DOCUMENT_KEY, capabilityRefusalKey, isSupportedCommand,
  selectionRequirement, selectionRequirementApplies, selectionRequirementMet,
  unavailableReasonKey,
} from './command-support.ts';
import { commandTextForHost, splitCommandText } from './command-text.ts';
import { COMMAND_DOMAIN_REFUSAL_KEY, commandAllowedInDomain } from './command-domains.ts';
import type { AvailabilityOptions } from './command-support.ts';

export type { SplitCommandText } from './command-text.ts';
export { normalizeCommandText, splitCommandText } from './command-text.ts';
export type { CommandAlias, CommandAliasInput } from './command-aliases.ts';
export {
  aliasTarget, commandAliasRevision, commandAliases, setCommandAliases,
} from './command-aliases.ts';
export type { CommandSuggestion, FilterCommandSuggestionsOptions } from './command-suggestions.ts';
export {
  commandById, defaultSuggestionIndex, filterCommandSuggestions, historyText, stepHistoryCursor,
} from './command-suggestions.ts';
export {
  BUSY_KEY, NO_DOCUMENT_KEY, commandCatalog, isLocalChromeCommand, isSupportedCommand,
  selectionRequirement, selectionRequirementApplies, selectionRequirementMet, setCommandCatalog,
  unavailableReasonKey,
} from './command-support.ts';

export type { AvailabilityOptions } from './command-support.ts';

export interface ToolCommandOptions {
  readonly toolActive?: boolean;
  /**
   * Whether a **grip drag** is armed (`cad_status.gripDrag`).
   *
   * A drag is not a tool (`tool` stays `null` while it is armed), so it only
   * widens `Escape`: the host drops the armed drag on `CANCEL`, and without this
   * flag the drag would be un-cancellable from the keyboard. `Enter` stays
   * tool-only, so a drag never sends a `CONFIRM` for a capture that does not exist.
   */
  readonly gripDragActive?: boolean;
  /**
   * Whether a **grip is hot** (`cad_status.gripSession`): a clicked handle whose
   * session is open but which is not (yet) being dragged.
   *
   * The host reads both `Enter` and `Space` as the session's **mode cycle**
   * (`Stretch → Move → Rotate → Scale → Mirror`), sent as the same `CONFIRM` the
   * command line uses — one funnel, one key path. It also widens `Escape`,
   * because the first `Escape` ends the session (the second is the ordinary
   * cancel). The session's two options share the same ownership: `C` sends
   * `GRIPCOPY` (toggle Copy) and `B` sends `GRIPBASE` (arm/cancel a base-point
   * pick, or restore the selected grip), exactly the selectors the shortcut
   * menu's `Copy` / `Base point` rows dispatch. Without this flag a hot grip
   * could only be cycled by clicking the shortcut menu, and its session would be
   * unreachable from the keyboard.
   */
  readonly gripSessionActive?: boolean;
  /**
   * Whether a **plugin prompt** is pending (`cad_status.pendingPrompt`).
   *
   * A prompt is not a tool either (`tool` may stay `null` while one waits for a
   * point), but the host resolves it from the same interactions: `Enter` applies
   * the prompt's default (`CONFIRM`) and `Escape` cancels it (`CANCEL`). Both
   * keys therefore reach the session from the drawing surface too, and only while
   * the block is really pending — with no prompt, Escape keeps closing panels.
   */
  readonly promptPending?: boolean;
  readonly typing?: boolean;
  readonly composing?: boolean;
  readonly repeat?: boolean;
  /** Modifiers on the press: only an unmodified letter is a grip option key. */
  readonly ctrlKey?: boolean;
  readonly metaKey?: boolean;
  readonly altKey?: boolean;
}

/** What `cad_command` would do with a typed line. */
export type AdmissionKind = 'empty' | 'admitted' | 'unavailable' | 'unsupported';

export interface CommandAdmission {
  readonly kind: AdmissionKind;
  readonly command: string;
  readonly reasonKey: string | null;
}
/**
 * Catalog key for a host tool selector (`draw.line` -> `tool.draw.line`), or
 * `null` when there is no selector so the caller renders no name.
 */
export function toolLabelKey(toolKey?: unknown): string | null {
  const key = String(toolKey ?? '').trim().toLowerCase();
  return key ? `tool.${key}` : null;
}

/**
 * The CAD command a global key press should submit while an interactive tool (or
 * an armed grip drag) owns the pointer, or `null` when the press is not ours.
 *
 * `Enter` confirms the active **tool**; `Escape` cancels whatever owns the
 * pointer — the active tool or an armed grip drag — but only when the key was not
 * typed into a field (`typing`), was not an IME composition, and was not an
 * auto-repeat. A missing tool *and* no drag returns `null` for every key, so
 * Escape keeps its panel-closing behaviour when nothing is in progress.
 *
 * The drag case deliberately only widens **Escape**: a grip drag is not a tool
 * (`cad_status.tool` is `null`), so it must not enable `CONFIRM` or any other
 * tool-only key. `CANCEL` is the one selector the host needs from the keyboard
 * here — it drops the armed drag as a pure state drop (`reset_grip_gesture`).
 *
 * A pending **plugin prompt** widens both keys, because the host reads them as
 * the prompt's own answers: `Enter` is the default/`None` answer (`CONFIRM`) and
 * `Escape` cancels the prompt instead of closing a panel. It is deliberately its
 * own flag rather than a tool: the tool block stays whatever it was while a
 * plugin waits for a point.
 */
export function toolCommandForKey(key: string, {
  toolActive = false,
  gripDragActive = false,
  gripSessionActive = false,
  promptPending = false,
  typing = false,
  composing = false,
  repeat = false,
  ctrlKey = false,
  metaKey = false,
  altKey = false,
}: ToolCommandOptions = {}): 'CONFIRM' | 'CANCEL' | 'GRIPCOPY' | 'GRIPBASE' | null {
  if (typing || composing || repeat) return null;
  if (key === 'Escape') {
    return toolActive || gripDragActive || gripSessionActive || promptPending ? 'CANCEL' : null;
  }
  // A hot grip owns `Enter` **and** `Space`: the host's `Confirm` arm cycles the
  // session's mode while one is open (it is answered before the tool arms), and
  // `Space` is the documented grip-cycle key. Both resolve to the same selector,
  // so there is no second key authority to keep in sync.
  if (gripSessionActive && !toolActive) {
    if (key === 'Enter' || key === ' ') return 'CONFIRM';
    if (!gripDragActive && !ctrlKey && !metaKey && !altKey) {
      if (key === 'c' || key === 'C') return 'GRIPCOPY';
      if (key === 'b' || key === 'B') return 'GRIPBASE';
    }
  }
  if (gripSessionActive && (key === 'Enter' || key === ' ')) return 'CONFIRM';
  if (!toolActive && !promptPending) return null;
  if (key === 'Enter') return 'CONFIRM';
  return null;
}
/**
 * Admission for the command line: what would `cad_command` do with this text?
 * Uses the vocabulary loaded from the host ([`isSupportedCommand`]) plus the
 * capability gates, without touching IPC.
 *
 * A line may carry the one typed argument form ([`ARGUMENT_COMMANDS`]):
 * admission runs on the **base name** through the same vocabulary/capability
 * gates, and the returned `command` is the **full normalized line** so the host
 * receives (and validates) the value itself. A case-preserving tail
 * ([`CASE_PRESERVING_ARGUMENTS`]: `IMAGEATTACH <file>`,
 * `HATCHEDIT PATTERNFILE <path>`, `TOLERANCE <x> <y> <text…>`,
 * `TABLEEXPORT <path.csv>`, `LINETYPE CREATE … DESCRIPTION <text>`) is the one
 * exception: its selector is upper-cased and the tail keeps the typed spelling,
 * so a mixed-case path or frame text is not silently rewritten. An argument on a
 * selector that takes none, or an argument outside the local syntax predicate,
 * is an explicit
 * `unsupported` answer with the shared reason key — the host remains the
 * authority for semantics, and a bare `ZOOM` keeps its existing payload-refusal
 * path unchanged.
 *
 * Every non-admitted answer carries the `reasonKey` that words **why** (see
 * [`unavailableReasonKey`]) so the caller never has to re-derive — or invent — a
 * second explanation for the same refusal.
 */
export function admitCommandText(text: unknown, { status = null, pending = false, domain = null }: AvailabilityOptions = {}): CommandAdmission {
  const split = splitCommandText(text);
  // The wire text: the shared normal form, or the typed spelling of a
  // case-preserving tail (see `commandTextForHost`). `whole` below still tests the
  // normal form, because a whole-line selector is a name, never such a tail.
  const command = commandTextForHost(split, text);
  // A canonical selector may contain a space (`MEASURE AREA`, `AREA OBJECT`,
  // `ZOOM EXTENTS`). The host router resolves the **whole** trimmed line against its
  // command table first and only then falls back to base-plus-argument, so the
  // chrome must use the same order: otherwise a real selector is refused locally as
  // "`BASE` with a bad argument" while the host would have accepted it.
  const whole = split.argument !== null && isSupportedCommand(command) ? command : null;
  const id = whole ?? split.name;
  const argument = whole === null ? split.argument : null;
  if (!id) return { kind: 'empty', command: id, reasonKey: null };
  // A typed argument is gated by its base selector and its local grammar before
  // anything else: `LINE 2` and `ZOOM 0` never reach IPC.
  if (argument !== null) {
    const spec = ARGUMENT_COMMANDS[id];
    if (!spec || !spec.parse(argument)) {
      return { kind: 'unsupported', command, reasonKey: 'command.unsupported' };
    }
  }
  // A local selector is admitted without a status/document: it only toggles
  // chrome. The submit path intercepts it before `queueCadCommand`.
  if (LOCAL_CHROME_COMMANDS.includes(id)) return { kind: 'admitted', command, reasonKey: null };
  if (!isSupportedCommand(id)) {
    return { kind: 'unsupported', command, reasonKey: unavailableReasonKey(id, { status, pending, domain }) };
  }
  // A name owned by another application domain is refused before any capability
  // or document check: the command exists, but this profile may not run it
  // (frontend admission; the host vocabulary itself stays global).
  if (!commandAllowedInDomain(id, domain)) {
    return { kind: 'unsupported', command, reasonKey: COMMAND_DOMAIN_REFUSAL_KEY };
  }
  // No status means the host has not answered yet: nothing is admitted on a
  // guess, and the honest reason is that this build cannot say yet.
  if (!status) return { kind: 'unavailable', command, reasonKey: 'command.unsupported' };
  if (pending || status.loading) return { kind: 'unavailable', command, reasonKey: BUSY_KEY };
  if (id === 'OPEN' && !status.canOpen) return { kind: 'unavailable', command, reasonKey: 'command.unsupported' };
  const gate = CAPABILITY_GATES[id];
  if (gate && !status[gate]) {
    return { kind: 'unavailable', command, reasonKey: capabilityRefusalKey(id, status) };
  }
  if (DOCUMENT_SCOPED_COMMANDS.includes(id) && status.documentLabel === null) {
    return { kind: 'unavailable', command, reasonKey: NO_DOCUMENT_KEY };
  }
  // A selector whose typed tail is its **only** form (`ATTOUT`/`ATTIN` and the
  // `ATTEXT`/`-EATTEXT`/`EATTEXT` extraction spellings) has no bare command:
  // the host's bare fallback is a stable named refusal, so answer the shared key
  // instead of forwarding a line that can only be refused. This runs after the
  // document check so the start page still says a drawing must be open first.
  if (argument === null && ARGUMENT_COMMANDS[id]?.requiresArgument) {
    return { kind: 'unsupported', command, reasonKey: 'command.unsupported' };
  }
  // A selection precondition is checked before the command reaches the host: with
  // no drawing open there is no selection to read, and with too small a selection
  // MATCHPROP can only be refused (`matchprop.needs_two`). Either way the line is
  // answered here with the sentence that says what to do first.
  // The selection row is resolved on the **full** line first, so an argument
  // form can carry its own minimum (`LOFT CLOSED`: three sections) while the
  // base-selector rows keep the existing argument-form behaviour (`REVCLOUD
  // OBJECT`, `REVCLOUD RECT …`, `AREA OBJECT`). `id` is the whole selector when
  // the host catalog knows it as one name, otherwise the first token.
  const textRequirement = selectionRequirement(command);
  const requirementKey = textRequirement ? command : id;
  const requirement = textRequirement ?? selectionRequirement(id);
  if (requirement) {
    // A typed coordinate construction form relaxes the count check only; it
    // still needs an open drawing to write into.
    if (status.documentLabel === null) {
      return { kind: 'unavailable', command, reasonKey: NO_DOCUMENT_KEY };
    }
    if (selectionRequirementApplies(id, argument) && !selectionRequirementMet(requirementKey, status)) {
      return { kind: 'unavailable', command, reasonKey: requirement.reasonKey };
    }
  }
  // `FIT` needs a host that can reframe **and** an open document to frame. It does
  // not need `entityCount`: that is a count, and a carrier may honestly not have
  // one — the `dom-canvas` session releases the imported database and reports
  // `entityCount: null`, while its `canFit` already answers exactly this question
  // ("the extents are retained, so a refit can run"). Requiring the count here
  // would disable a command that really executes.
  if (id === 'FIT' && !(status.canFit && status.documentLabel !== null)) {
    return { kind: 'unavailable', command, reasonKey: 'command.unsupported' };
  }
  return { kind: 'admitted', command, reasonKey: null };
}
