// Command-line input settings: the local preferences behind the AutoCAD 2024
// `Input Search Options` dialog, the Recent Commands submenu, and the pure
// clipboard/selection rules the command line's shortcut menu dispatches to.
//
// The preferences are **local to this machine** (a single `localStorage` entry,
// never a document field and never a host write): whether AutoComplete is
// offered, whether the suggestion filter accepts a mid-string needle, and how
// long the suggestion list waits after typing before it opens. Two consumers
// read the same store — the shared command-line controller (both the desktop
// region and the mobile bar) and the dialog/menu in the desktop region — so a
// toggle in either place takes effect in the other on the next render.
//
// The rest of the file is pure and DOM-free: recent-command extraction from the
// one command history log, the official shortcut-menu order, the two submenu
// models (Recent Commands / Input Settings), and the selection arithmetic the
// Cut/Copy/Paste rows use. Node tests import this module directly.
import { useSyncExternalStore } from 'react';
import type { CommandHistoryEntry } from './command-history.ts';
import { normalizeCommandText } from './command-text.ts';
import type { ContextMenuModel } from './context-menu.ts';

// ---------------------------------------------------------------------------
// Local preferences (Input Search Options)
// ---------------------------------------------------------------------------

/** The one `localStorage` key. Local to this browser profile / machine. */
export const INPUT_SEARCH_STORAGE_KEY = 'yacr.input-search-options';

/** The official 2024 default delay: 300 milliseconds. */
export const INPUT_SEARCH_DELAY_DEFAULT_MS = 300;

/** Accepted delay bounds (documented locally, enforced before any save). */
export const INPUT_SEARCH_DELAY_MIN_MS = 0;
export const INPUT_SEARCH_DELAY_MAX_MS = 5000;

/** The three options this build can actually honour. */
export interface InputSearchPreferences {
  /** `Enable AutoComplete`: offer the suggestion list at all. */
  readonly autoComplete: boolean;
  /** `Enable Mid-string search`: allow matches that are not a prefix. */
  readonly midStringSearch: boolean;
  /** `Suggestion list delay time` in milliseconds (may be 0 = immediate). */
  readonly suggestionDelayMs: number;
}

export const INPUT_SEARCH_DEFAULTS: InputSearchPreferences = Object.freeze({
  autoComplete: true,
  midStringSearch: true,
  suggestionDelayMs: INPUT_SEARCH_DELAY_DEFAULT_MS,
});

/** A structural storage slice (a real `Storage` fits; tests pass fakes). */
export interface InputSearchStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

function defaultStorage(): InputSearchStorage | null {
  try {
    return typeof localStorage === 'undefined' ? null : localStorage;
  } catch {
    // A host that throws on storage access simply has no persisted preference.
    return null;
  }
}

function clampDelay(value: number): number {
  const whole = Math.trunc(value);
  return Math.min(Math.max(whole, INPUT_SEARCH_DELAY_MIN_MS), INPUT_SEARCH_DELAY_MAX_MS);
}

function normalizeDelay(value: unknown): number {
  if (typeof value === 'number' && Number.isFinite(value)) return clampDelay(value);
  if (typeof value === 'string' && /^\d+$/.test(value.trim())) {
    const parsed = Number(value.trim());
    if (Number.isSafeInteger(parsed)) return clampDelay(parsed);
  }
  return INPUT_SEARCH_DEFAULTS.suggestionDelayMs;
}

/**
 * Coerce any stored/partial value into the preference shape.
 *
 * Every field falls back to its default independently (a corrupt delay never
 * discards a valid boolean), and the delay is clamped to the accepted bounds.
 */
export function normalizeInputSearchPreferences(value: unknown): InputSearchPreferences {
  if (typeof value !== 'object' || value === null) return INPUT_SEARCH_DEFAULTS;
  const record = value as Record<string, unknown>;
  return {
    autoComplete: typeof record.autoComplete === 'boolean' ? record.autoComplete : INPUT_SEARCH_DEFAULTS.autoComplete,
    midStringSearch: typeof record.midStringSearch === 'boolean'
      ? record.midStringSearch
      : INPUT_SEARCH_DEFAULTS.midStringSearch,
    suggestionDelayMs: normalizeDelay(record.suggestionDelayMs),
  };
}

/** Parse the raw stored JSON; anything unreadable is the defaults. */
export function parseInputSearchPreferences(raw: unknown): InputSearchPreferences {
  if (typeof raw !== 'string' || raw.trim() === '') return INPUT_SEARCH_DEFAULTS;
  try {
    return normalizeInputSearchPreferences(JSON.parse(raw));
  } catch {
    return INPUT_SEARCH_DEFAULTS;
  }
}

/** Read the persisted preferences (never throws; missing storage = defaults). */
export function loadInputSearchPreferences(
  storage: InputSearchStorage | null = defaultStorage(),
): InputSearchPreferences {
  try {
    return parseInputSearchPreferences(storage?.getItem(INPUT_SEARCH_STORAGE_KEY));
  } catch {
    return INPUT_SEARCH_DEFAULTS;
  }
}

/** Persist the normalized preferences. `false` when storage refused the write. */
export function saveInputSearchPreferences(
  preferences: InputSearchPreferences,
  storage: InputSearchStorage | null = defaultStorage(),
): boolean {
  if (storage === null) return false;
  try {
    storage.setItem(INPUT_SEARCH_STORAGE_KEY, JSON.stringify(normalizeInputSearchPreferences(preferences)));
    return true;
  } catch {
    return false;
  }
}

/**
 * Validate the dialog's delay text: a whole number of milliseconds inside the
 * accepted bounds. `null` means the text is not acceptable and the dialog says
 * so instead of silently clamping what the user typed.
 */
export function parseSuggestionDelayInput(raw: unknown): number | null {
  const text = String(raw ?? '').trim();
  if (!/^\d+$/.test(text)) return null;
  const value = Number(text);
  if (!Number.isSafeInteger(value)) return null;
  if (value < INPUT_SEARCH_DELAY_MIN_MS || value > INPUT_SEARCH_DELAY_MAX_MS) return null;
  return value;
}

/**
 * Whether a typed line is the bare `INPUTSEARCHOPTIONS` dialog selector.
 *
 * Exactly one token after trimming (`trim` + upper-case): the dialog word the
 * chrome answers itself (the Input Search Options dialog is a local preference
 * surface, so it opens with or without a document). The dashed
 * `-INPUTSEARCHOPTIONS` and any argument form stay the host's lines and are
 * never intercepted here; an internal newline or whitespace is a second token
 * and does not match.
 */
export function isInputSearchOptionsDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'INPUTSEARCHOPTIONS';
}

// --- The module-level store both the hook and the menu read -----------------

let currentPreferences: InputSearchPreferences | null = null;
const preferenceListeners = new Set<() => void>();

/** The live preference object (lazy-loaded from `localStorage` once). */
export function currentInputSearchPreferences(): InputSearchPreferences {
  if (currentPreferences === null) currentPreferences = loadInputSearchPreferences();
  return currentPreferences;
}

/** Store normalized preferences, persist them, and notify every subscriber. */
export function setInputSearchPreferences(next: InputSearchPreferences): InputSearchPreferences {
  const normalized = normalizeInputSearchPreferences(next);
  currentPreferences = normalized;
  saveInputSearchPreferences(normalized);
  for (const listener of preferenceListeners) listener();
  return normalized;
}

export function subscribeInputSearchPreferences(listener: () => void): () => void {
  preferenceListeners.add(listener);
  return () => { preferenceListeners.delete(listener); };
}

/** Test hook: forget the cached value so the next read reloads storage. */
export function resetInputSearchPreferencesForTests(): void {
  currentPreferences = null;
}

/** React binding: one shared snapshot for every consumer. */
export function useInputSearchPreferences(): InputSearchPreferences {
  return useSyncExternalStore(
    subscribeInputSearchPreferences,
    currentInputSearchPreferences,
    currentInputSearchPreferences,
  );
}

// ---------------------------------------------------------------------------
// Recent Commands (real history)
// ---------------------------------------------------------------------------

/** How many recent commands the submenu lists (newest first). */
export const RECENT_COMMANDS_LIMIT = 10;

/**
 * The newest **command** entries of the session log, for the Recent Commands
 * submenu.
 *
 * The rule: walk `shell.historyEntries` backwards (newest first), keep only
 * `kind: 'command'` rows (a refusal sentence is a record, never a command to
 * repeat), compare by the normalized command name so `line` and `LINE` count
 * once, keep the newest spelling, and stop at `limit`. Errors and blank rows are
 * skipped. The array is never mutated.
 */
export function recentCommands(
  entries: readonly CommandHistoryEntry[] | null | undefined,
  limit: number = RECENT_COMMANDS_LIMIT,
): string[] {
  if (!Array.isArray(entries)) return [];
  const cap = Number.isFinite(limit) ? Math.max(0, Math.trunc(limit)) : RECENT_COMMANDS_LIMIT;
  if (cap === 0) return [];
  const seen = new Set<string>();
  const commands: string[] = [];
  for (let index = entries.length - 1; index >= 0 && commands.length < cap; index -= 1) {
    const entry = entries[index];
    if (entry?.kind !== 'command') continue;
    const text = String(entry.text ?? '').trim();
    if (text === '') continue;
    const key = normalizeCommandText(text);
    if (seen.has(key)) continue;
    seen.add(key);
    commands.push(text);
  }
  return commands;
}

// ---------------------------------------------------------------------------
// The command line's shortcut menu model (official 2024 order)
// ---------------------------------------------------------------------------

/** Stable ids of the command-line shortcut menu rows. */
export const COMMAND_LINE_MENU_IDS = Object.freeze({
  recent: 'cmdline.recent',
  inputSettings: 'cmdline.input_settings',
  promptHistory: 'cmdline.prompt_history',
  inputSearchOptions: 'cmdline.input_search',
  cut: 'cmdline.cut',
  copy: 'cmdline.copy',
  copyHistory: 'cmdline.copy_history',
  paste: 'cmdline.paste',
  pasteToCommandLine: 'cmdline.paste_to_commandline',
  transparency: 'cmdline.transparency',
  options: 'cmdline.options',
});

/** The official 2024 shortcut menu order, top to bottom. */
export const COMMAND_LINE_MENU_ORDER: readonly string[] = Object.freeze([
  COMMAND_LINE_MENU_IDS.recent,
  COMMAND_LINE_MENU_IDS.inputSettings,
  COMMAND_LINE_MENU_IDS.promptHistory,
  COMMAND_LINE_MENU_IDS.inputSearchOptions,
  COMMAND_LINE_MENU_IDS.cut,
  COMMAND_LINE_MENU_IDS.copy,
  COMMAND_LINE_MENU_IDS.copyHistory,
  COMMAND_LINE_MENU_IDS.paste,
  COMMAND_LINE_MENU_IDS.pasteToCommandLine,
  COMMAND_LINE_MENU_IDS.transparency,
  COMMAND_LINE_MENU_IDS.options,
]);

/** The facts the menu's enabled/pending states are derived from. */
export interface CommandLineMenuInput {
  readonly recentCount: number;
  /** A plain command can be chosen (not while a prompt or text step owns the line). */
  readonly recentAllowed?: boolean;
  /** The input holds a non-empty selection (Cut/Copy). */
  readonly hasSelection: boolean;
  /** The session log has rows (Copy History). */
  readonly hasHistory: boolean;
  /** A clipboard read is available on this host and the field can take text. */
  readonly canPaste: boolean;
  /** `Paste to CommandLine` additionally needs a plain command draft. */
  readonly canPasteToCommandLine: boolean;
}

/**
 * Build the command-line shortcut menu.
 *
 * Every official row is always present in the official order; a row this build
 * cannot run is disabled and carries the catalog key that explains why
 * (`pendingKey`), never dropped and never a fake action. The three sections are
 * the screenshot's separators: input rows, clipboard rows, window rows.
 */
export function buildCommandLineMenu(input: CommandLineMenuInput): ContextMenuModel {
  const recentEnabled = input.recentCount > 0 && input.recentAllowed !== false;
  const recentPendingKey = input.recentAllowed === false
    ? 'command.menu.pending.recent_mode'
    : 'command.menu.recent_empty';
  const pastePendingKey = input.canPaste ? undefined : 'command.menu.pending.clipboard_read';
  const pasteToCommandLinePendingKey = input.canPasteToCommandLine
    ? undefined
    : (input.canPaste ? undefined : 'command.menu.pending.clipboard_read');
  return {
    sections: [
      {
        id: 'commandline-input',
        items: [
          {
            id: COMMAND_LINE_MENU_IDS.recent,
            key: 'command.menu.recent_commands',
            command: null,
            enabled: recentEnabled,
            ...(recentEnabled ? {} : { pendingKey: recentPendingKey }),
          },
          {
            id: COMMAND_LINE_MENU_IDS.inputSettings,
            key: 'command.menu.input_settings',
            command: null,
            enabled: true,
          },
          {
            id: COMMAND_LINE_MENU_IDS.promptHistory,
            key: 'command.menu.lines_prompt_history',
            command: null,
            enabled: false,
            pendingKey: 'command.menu.pending.prompt_history',
          },
          {
            id: COMMAND_LINE_MENU_IDS.inputSearchOptions,
            key: 'command.menu.input_search_options',
            command: null,
            enabled: true,
          },
        ],
      },
      {
        id: 'commandline-clipboard',
        items: [
          {
            id: COMMAND_LINE_MENU_IDS.cut,
            key: 'command.menu.cut',
            command: null,
            enabled: input.hasSelection,
          },
          {
            id: COMMAND_LINE_MENU_IDS.copy,
            key: 'command.menu.copy',
            command: null,
            enabled: input.hasSelection,
          },
          {
            id: COMMAND_LINE_MENU_IDS.copyHistory,
            key: 'command.menu.copy_history',
            command: null,
            enabled: input.hasHistory,
          },
          {
            id: COMMAND_LINE_MENU_IDS.paste,
            key: 'command.menu.paste',
            command: null,
            enabled: input.canPaste,
            ...(pastePendingKey === undefined ? {} : { pendingKey: pastePendingKey }),
          },
          {
            id: COMMAND_LINE_MENU_IDS.pasteToCommandLine,
            key: 'command.menu.paste_to_commandline',
            command: null,
            enabled: input.canPasteToCommandLine,
            ...(pasteToCommandLinePendingKey === undefined ? {} : { pendingKey: pasteToCommandLinePendingKey }),
          },
        ],
      },
      {
        id: 'commandline-window',
        items: [
          {
            id: COMMAND_LINE_MENU_IDS.transparency,
            key: 'command.menu.transparency',
            command: null,
            enabled: false,
            pendingKey: 'command.menu.pending.transparency',
          },
          {
            id: COMMAND_LINE_MENU_IDS.options,
            key: 'command.menu.options',
            command: null,
            enabled: true,
          },
        ],
      },
    ],
  };
}

/** Row prefix of the Recent Commands submenu (one row per history command). */
export const RECENT_COMMAND_MENU_PREFIX = 'recent.';

/**
 * The Recent Commands submenu: one row per real history command (newest first).
 *
 * The label is the command text itself. The shared `ContextMenu` resolves a
 * row's label with `t(item.key)`, which returns an unknown key verbatim — a
 * command token is machine text, not a catalog sentence, so the row shows
 * exactly what the history recorded. `item.command` carries the same token for
 * the dispatcher (fill the field and submit it).
 */
export function buildRecentCommandsMenu(commands: readonly string[]): ContextMenuModel {
  const rows = Array.isArray(commands) ? commands : [];
  return {
    sections: [{
      id: 'commandline-recent',
      items: rows.map((command, index) => ({
        id: `${RECENT_COMMAND_MENU_PREFIX}${index}`,
        key: command,
        command,
        enabled: true,
      })),
    }],
  };
}

/** Stable ids of the Input Settings submenu rows. */
export const INPUT_SETTINGS_MENU_IDS = Object.freeze({
  autoComplete: 'input_settings.autocomplete',
  midStringSearch: 'input_settings.mid_string',
});

/** The Input Settings submenu: the two local toggles that really take effect. */
export function buildInputSettingsMenu(preferences: InputSearchPreferences): ContextMenuModel {
  return {
    sections: [{
      id: 'commandline-input-settings',
      items: [
        {
          id: INPUT_SETTINGS_MENU_IDS.autoComplete,
          key: 'command.menu.input_settings.autocomplete',
          command: null,
          enabled: true,
          checked: preferences.autoComplete,
        },
        {
          id: INPUT_SETTINGS_MENU_IDS.midStringSearch,
          key: 'command.menu.input_settings.mid_string',
          command: null,
          enabled: true,
          checked: preferences.midStringSearch,
        },
      ],
    }],
  };
}

/** Flip one Input Settings toggle; `null` for any other row id. */
export function toggleInputSettings(
  preferences: InputSearchPreferences,
  itemId: string,
): InputSearchPreferences | null {
  if (itemId === INPUT_SETTINGS_MENU_IDS.autoComplete) {
    return { ...preferences, autoComplete: !preferences.autoComplete };
  }
  if (itemId === INPUT_SETTINGS_MENU_IDS.midStringSearch) {
    return { ...preferences, midStringSearch: !preferences.midStringSearch };
  }
  return null;
}

export interface InputSettingsChange {
  readonly preferences: InputSearchPreferences;
  readonly itemId: string;
}

/**
 * Apply one menu row to the live preferences and persist them.
 *
 * Returns the change when the row is one of the two toggles, `null` otherwise
 * (so an unknown row can never silently rewrite the store).
 */
export function applyInputSettingsRow(itemId: string): InputSettingsChange | null {
  const next = toggleInputSettings(currentInputSearchPreferences(), itemId);
  if (next === null) return null;
  return { preferences: setInputSearchPreferences(next), itemId };
}

// ---------------------------------------------------------------------------
// Input selection + clipboard (Cut / Copy / Paste rows)
// ---------------------------------------------------------------------------

export interface InputSelection {
  readonly start: number;
  readonly end: number;
  readonly text: string;
}

function clampIndex(value: unknown, length: number): number {
  const number = typeof value === 'number' && Number.isFinite(value) ? Math.trunc(value) : 0;
  return Math.min(Math.max(number, 0), length);
}

/** The normalized selection of `value` between two input offsets. */
export function inputSelection(value: unknown, start: unknown, end: unknown): InputSelection {
  const text = typeof value === 'string' ? value : '';
  const a = clampIndex(start, text.length);
  const b = clampIndex(end, text.length);
  const from = Math.min(a, b);
  const to = Math.max(a, b);
  return { start: from, end: to, text: text.slice(from, to) };
}

/** Remove the selected range; the caret lands where the selection started. */
export function cutInputSelection(
  value: unknown,
  from: unknown,
  to: unknown,
): { readonly value: string; readonly text: string; readonly caret: number } {
  const text = typeof value === 'string' ? value : '';
  const selection = inputSelection(text, from, to);
  return {
    value: text.slice(0, selection.start) + text.slice(selection.end),
    text: selection.text,
    caret: selection.start,
  };
}

/** Insert `inserted` in place of the selected range; the caret follows it. */
export function insertIntoInput(
  value: unknown,
  from: unknown,
  to: unknown,
  inserted: unknown,
): { readonly value: string; readonly caret: number } {
  const text = typeof value === 'string' ? value : '';
  const selection = inputSelection(text, from, to);
  const paste = typeof inserted === 'string' ? inserted : '';
  return {
    value: text.slice(0, selection.start) + paste + text.slice(selection.end),
    caret: selection.start + paste.length,
  };
}

/**
 * One-line clipboard text for the command line.
 *
 * The command field is single-line, so pasted line breaks become spaces and the
 * ends are trimmed; content (including case) is otherwise kept verbatim.
 */
export function commandLineClipboardText(raw: unknown): string {
  return String(raw ?? '').replace(/[\r\n]+/g, ' ').trim();
}

/** The clipboard read surface the paste rows use (structural; tests inject). */
export interface ClipboardReadNavigatorLike {
  readonly clipboard?: { readonly readText?: () => Promise<unknown> | unknown } | null;
}

export interface ClipboardReadEnvironment {
  readonly navigator?: ClipboardReadNavigatorLike | null;
  readonly isSecureContext?: boolean;
}

function readNavigator(env: ClipboardReadEnvironment): ClipboardReadNavigatorLike | null {
  if (env.navigator !== undefined) return env.navigator;
  return typeof navigator === 'undefined' ? null : navigator;
}

function readSecureContext(env: ClipboardReadEnvironment): boolean | undefined {
  if (env.isSecureContext !== undefined) return env.isSecureContext;
  return typeof window === 'undefined' ? undefined : window.isSecureContext;
}

/**
 * Whether a clipboard read can be attempted at all on this host.
 *
 * Mirrors `clipboard.ts`'s write rule: the async Clipboard API is the only
 * reader, and an observed insecure context skips it rather than letting the
 * call reject. There is no `execCommand('paste')` fallback (hosts do not honour
 * it); when this is `false` the Paste rows are disabled with the pending note.
 */
export function clipboardReadAvailable(env: ClipboardReadEnvironment = {}): boolean {
  const clipboard = readNavigator(env)?.clipboard;
  return Boolean(clipboard && typeof clipboard.readText === 'function' && readSecureContext(env) !== false);
}

/** Read plain text from the clipboard; `null` when unavailable or refused. */
export async function readClipboardText(env: ClipboardReadEnvironment = {}): Promise<string | null> {
  if (!clipboardReadAvailable(env)) return null;
  const clipboard = readNavigator(env)?.clipboard;
  try {
    const answer = await clipboard!.readText!();
    return typeof answer === 'string' ? answer : null;
  } catch {
    return null;
  }
}
