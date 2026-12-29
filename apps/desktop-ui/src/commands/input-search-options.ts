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
import { COMMAND_LINE_MENU_IDS, COMMAND_LINE_MENU_ORDER, INPUT_SEARCH_DEFAULTS, INPUT_SEARCH_DELAY_DEFAULT_MS, INPUT_SEARCH_DELAY_MAX_MS, INPUT_SEARCH_DELAY_MIN_MS, INPUT_SEARCH_STORAGE_KEY, INPUT_SETTINGS_MENU_IDS, RECENT_COMMANDS_LIMIT, RECENT_COMMAND_MENU_PREFIX, applyInputSettingsRow, buildCommandLineMenu, buildInputSettingsMenu, buildRecentCommandsMenu, clampDelay, clampIndex, currentInputSearchPreferences, currentPreferences, defaultStorage, isInputSearchOptionsDialogCommand, loadInputSearchPreferences, normalizeDelay, normalizeInputSearchPreferences, parseInputSearchPreferences, parseSuggestionDelayInput, preferenceListeners, recentCommands, resetInputSearchPreferencesForTests, saveInputSearchPreferences, setInputSearchPreferences, subscribeInputSearchPreferences, toggleInputSettings, useInputSearchPreferences } from "./storage-key.ts";
import type { CommandLineMenuInput, InputSearchPreferences, InputSearchStorage, InputSelection, InputSettingsChange } from "./storage-key.ts";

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
export { COMMAND_LINE_MENU_IDS, COMMAND_LINE_MENU_ORDER, INPUT_SEARCH_DEFAULTS, INPUT_SEARCH_DELAY_DEFAULT_MS, INPUT_SEARCH_DELAY_MAX_MS, INPUT_SEARCH_DELAY_MIN_MS, INPUT_SEARCH_STORAGE_KEY, INPUT_SETTINGS_MENU_IDS, RECENT_COMMANDS_LIMIT, RECENT_COMMAND_MENU_PREFIX, applyInputSettingsRow, buildCommandLineMenu, buildInputSettingsMenu, buildRecentCommandsMenu, currentInputSearchPreferences, isInputSearchOptionsDialogCommand, loadInputSearchPreferences, normalizeInputSearchPreferences, parseInputSearchPreferences, parseSuggestionDelayInput, recentCommands, resetInputSearchPreferencesForTests, saveInputSearchPreferences, setInputSearchPreferences, subscribeInputSearchPreferences, toggleInputSettings, useInputSearchPreferences } from "./storage-key.ts";
export type { CommandLineMenuInput, InputSearchPreferences, InputSearchStorage, InputSelection, InputSettingsChange } from "./storage-key.ts";
