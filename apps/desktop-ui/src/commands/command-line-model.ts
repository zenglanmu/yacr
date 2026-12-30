// The command line's decisions, as pure functions.
//
// Both presentations of the command line — the desktop docked region and the
// mobile bottom bar — must answer the same questions in the same way: what the
// field shows, when the suggestion list is offered, which row is the one Enter
// submits, what Up/Down does, and which rows the history sheet shows. Those
// answers live here so neither view can drift from the other, and so they are
// testable with plain Node (the hook that holds the React state is
// `use-command-line.ts`; it owns no rule of its own).
//
// The rules themselves are unchanged from the docked region they were extracted
// from: a text step has no suggestions, a typed argument belongs to the line
// (`ZOOM 2` is not replaced by `ZOOM`), Up/Down steps the suggestion list only
// while it is open and otherwise steps the history cursor, and Tab accepts the
// highlighted name.
import { filterCommandSuggestions, splitCommandText, stepHistoryCursor } from './commands.ts';
import type { CommandAlias, CommandSuggestion } from './commands.ts';
import type { DomainId } from '../domains/domains.ts';
import { historyRows } from './command-history.ts';
import type { CommandHistoryEntry } from './command-history.ts';
import { PROMPT_ANSWER_PLACEHOLDER_KEY } from './plugin-prompt.ts';
import { TEXT_PROMPT_KEY } from '../tools/text.ts';

/**
 * The catalog key the field's placeholder comes from.
 *
 * Three modes, in the order they can own the line: a plugin prompt asks for an
 * **answer** (the prompt's own sentence is the chip beside the field, so the
 * placeholder only says how to answer), a text step asks for text, and the
 * ordinary line asks for a command name.
 */
export function commandLinePlaceholderKey(textMode: boolean, promptMode: boolean = false): string {
  if (promptMode) return PROMPT_ANSWER_PLACEHOLDER_KEY;
  return textMode ? TEXT_PROMPT_KEY : 'command.placeholder';
}

/**
 * The text the field displays.
 *
 * A text step keeps its own draft and never mirrors it into `shell.command`, so
 * the command line's content is still there when the tool ends. A pending plugin
 * prompt does the same (`use-command-line.ts`), which is what keeps an answer
 * from ever becoming a command.
 */
export function commandLineValue(textMode: boolean, command: string, textDraft: string): string {
  return textMode ? textDraft : command;
}

/** The IME facts a key event exposes: the modern flag and the legacy `229`. */
export interface CommandLineImeInput {
  readonly composing?: boolean;
  readonly keyCode?: number;
}

/**
 * Whether an IME composition owns the key.
 *
 * Both markers are honoured because implementations disagree: modern WebViews
 * set `isComposing`, older ones only report `keyCode === 229`. While composing,
 * arrows/Tab belong to the candidate list and Escape cancels the composition —
 * the command line must neither navigate nor blur on those presses.
 */
export function commandLineImeOwnsKey({ composing = false, keyCode }: CommandLineImeInput): boolean {
  return composing || keyCode === 229;
}

/** One key event, reduced to the facts the type-ahead rule reads. */
export interface CommandLineTypeAheadInput {
  readonly key: string;
  readonly ctrlKey?: boolean;
  readonly metaKey?: boolean;
  readonly altKey?: boolean;
  /** The IME is composing; the key belongs to the composition, not to us. */
  readonly composing?: boolean;
  /** The legacy IME marker (`229`); some IMEs set only this one. */
  readonly keyCode?: number;
  /** A text-entry surface (input/textarea/contenteditable/select) owns the key. */
  readonly typing?: boolean;
  /** A host dialog or an `aria-modal` chrome surface owns the keyboard. */
  readonly modal?: boolean;
  /** The command field cannot take a draft (no session yet, or a queued command). */
  readonly disabled?: boolean;
}

/**
 * Whether a key pressed on the drawing belongs to the command line.
 *
 * AutoCAD does not require clicking the command line before typing: with the
 * drawing area active, the first printable key is routed to the command input.
 * That stays true for the multi-step prompts (`HATCH` and friends), which are
 * answered by typing keywords into the same line. This predicate is that habit,
 * and it deliberately refuses everything a click would have refused:
 *
 * * any focused text field, `contenteditable` host or `<select>`;
 * * a host dialog or an `aria-modal` chrome surface;
 * * a disabled field (queued command / no session);
 * * modified chords (`Ctrl`/`Meta`/`Alt` — accelerators, platform text entry);
 * * an IME composition, and every non-printable key (`Enter`, arrows, `F2`…).
 *
 * Space is **not** type-ahead: it is reserved for the drawing/tool vocabulary
 * (the concept domain binds it), so it must not seed a command name with a
 * blank.
 */
export function commandLineTypeAhead({
  key, ctrlKey = false, metaKey = false, altKey = false,
  composing = false, keyCode, typing = false, modal = false, disabled = false,
}: CommandLineTypeAheadInput): boolean {
  if (typing || modal || disabled) return false;
  if (ctrlKey || metaKey || altKey) return false;
  if (commandLineImeOwnsKey({ composing, keyCode })) return false;
  return typeof key === 'string' && key.length === 1 && key !== ' ';
}

export interface CommandLineDisabledInput {
  readonly cadReady: boolean;
  readonly pending: boolean;
  readonly textMode: boolean;
  readonly promptMode?: boolean;
}

/**
 * Whether the field is disabled.
 *
 * A queued command disables the field, **except** while the line belongs to a
 * step: disabling it there would drop focus mid-edit and lose the user's text
 * (the submit guard, not the `disabled` attribute, handles a double Enter).
 */
export function commandLineDisabled({ cadReady, pending, textMode, promptMode = false }: CommandLineDisabledInput): boolean {
  return !cadReady || (pending && !textMode && !promptMode);
}

export interface CommandLineListInput {
  readonly textMode: boolean;
  readonly focused: boolean;
  readonly command: string;
  readonly historyOpen: boolean;
  /** Whether a plugin prompt owns the line: then no command row is offered. */
  readonly promptMode?: boolean;
  /**
   * The local `Enable AutoComplete` preference. Absent / `true` keeps the
   * historical behaviour; `false` closes the suggestion list entirely (the
   * typed line is submitted as typed).
   */
  readonly autoComplete?: boolean;
}

/**
 * Whether the suggestion list is offered.
 *
 * Only while typing a command name (`focused`, non-empty) and while the history
 * panel is closed — the two lists never compete for the same space. A pending
 * plugin prompt is **not** a command draft: the suggestion list stays shut so a
 * host command can never be chosen into an answer line.
 */
export function commandLineListOpen({
  textMode, focused, command, historyOpen, promptMode = false, autoComplete = true,
}: CommandLineListInput): boolean {
  return autoComplete && !textMode && !promptMode && focused && command.trim().length > 0 && !historyOpen;
}

export interface CommandLineSuggestionInput {
  readonly textMode: boolean;
  readonly command: string;
  readonly history: readonly string[];
  readonly aliases: readonly CommandAlias[];
  /** Whether a plugin prompt owns the line: then there are no rows. */
  readonly promptMode?: boolean;
  /** The rendered application domain; absent keeps the host-only historical rule. */
  readonly domain?: DomainId | null;
  /** The local `Enable Mid-string search` preference (default `true`). */
  readonly midString?: boolean;
}

/** The suggestion rows for the current draft; none during a text step or a prompt. */
export function commandLineSuggestions({
  textMode, command, history, aliases, promptMode = false, domain = null, midString = true,
}: CommandLineSuggestionInput): CommandSuggestion[] {
  if (textMode || promptMode) return [];
  return filterCommandSuggestions(command, { history, aliases, domain, midString });
}

export interface CommandLineSubmitInput {
  readonly command: string;
  readonly highlight: number;
  readonly suggestions: readonly CommandSuggestion[];
}

/**
 * The line Enter submits.
 *
 * A highlighted completion row is a **name**; a typed argument belongs to the
 * line (`ZOOM 2`), so Enter keeps the full text instead of replacing it with the
 * bare name. Tab (the `accept` intent below) is the key that replaces the line.
 */
export function commandLineSubmitText({ command, highlight, suggestions }: CommandLineSubmitInput): string {
  if (command.trim() && splitCommandText(command).argument === null
    && highlight >= 0 && suggestions[highlight]) return suggestions[highlight].id;
  return command;
}

/**
 * Whether the line has something to send right now.
 *
 * A prompt answer always has one: an empty line is Enter with nothing typed,
 * which the host reads as `CONFIRM`/`None` — so the field's send affordance must
 * stay live instead of looking disabled on the one key that works.
 */
export function commandLineCanSubmit(
  textMode: boolean,
  command: string,
  textEmpty: boolean,
  textTooLong: boolean,
  promptMode: boolean = false,
): boolean {
  if (promptMode) return true;
  return textMode ? !textEmpty && !textTooLong : command.trim().length > 0;
}

/** A stable, whitespace-free DOM id for one suggestion row. */
export function commandLineOptionId(suggestion: { readonly id: string }): string {
  return `completion-${suggestion.id.replace(/\s+/g, '-')}`;
}

/** The DOM id of the suggestion listbox the command field controls. */
export const COMMAND_SUGGESTIONS_ID = 'command-suggestions';

/**
 * What ArrowUp/ArrowDown/Tab should do with the field's current state.
 *
 * A listed suggestion consumes the arrow keys; otherwise they step the history
 * cursor. Tab is an accept only while the list is open and a row is highlighted.
 * Every other key answers `null`, which means "not a navigation key" — the
 * caller then hands the press to the Enter/chat rule.
 */
export type CommandLineNavIntent =
  | { readonly kind: 'suggestion'; readonly delta: number }
  | { readonly kind: 'accept' }
  | { readonly kind: 'history'; readonly delta: number };

export interface CommandLineNavInput {
  readonly key: string;
  readonly listOpen: boolean;
  readonly suggestionCount: number;
  readonly highlight: number;
  /** The IME is composing: arrows and Tab belong to its candidate list. */
  readonly composing?: boolean;
}

export function commandLineNavIntent({
  key, listOpen, suggestionCount, highlight, composing = false,
}: CommandLineNavInput): CommandLineNavIntent | null {
  if (composing) return null;
  const delta = key === 'ArrowDown' ? 1 : key === 'ArrowUp' ? -1 : 0;
  if (delta !== 0) {
    return listOpen && suggestionCount > 0
      ? { kind: 'suggestion', delta }
      : { kind: 'history', delta };
  }
  if (key === 'Tab' && listOpen && suggestionCount > 0 && highlight >= 0 && highlight < suggestionCount) {
    return { kind: 'accept' };
  }
  return null;
}

export interface CommandLineHistoryInput {
  readonly history: readonly string[];
  readonly cursor: number | null;
  readonly delta: number;
  readonly draft: string;
}

/** One history step: the new cursor, the line it shows, and whether it moved. */
export interface CommandLineHistoryStep {
  readonly cursor: number | null;
  readonly text: string;
  readonly changed: boolean;
}

/** Step the history cursor (see `stepHistoryCursor`) and read the line it lands on. */
export function commandLineHistoryStep({ history, cursor, delta, draft }: CommandLineHistoryInput): CommandLineHistoryStep {
  const next = stepHistoryCursor(history, cursor, delta);
  return {
    cursor: next,
    text: next === null || next < 0 || next >= history.length ? draft : history[next],
    changed: next !== cursor,
  };
}

/**
 * Visible rows in the mobile sheet (newest first), commands and refusals alike.
 *
 * Capped so the upward sheet stays a sheet: a long session's 64-entry log would
 * otherwise run past the 45dvh cap and read as a wall. The oldest entries are
 * still in `shell.historyEntries` and remain step-able with Up/Down (the commands
 * among them); the sheet is a shortcut list, not the whole record.
 */
export const MOBILE_HISTORY_ROWS = 12;

export function mobileHistoryRows(
  entries: readonly CommandHistoryEntry[],
  limit: number = MOBILE_HISTORY_ROWS,
): CommandHistoryEntry[] {
  return historyRows(entries, limit);
}
