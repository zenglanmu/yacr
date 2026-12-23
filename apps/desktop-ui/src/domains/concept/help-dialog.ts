// Open flag and deep-linked command for the concept Help Center window.
//
// Plain module state with no React dependency: the Help menu row, the
// Instructor panel, the window and the tests all read and change the same
// state. A deep link names one real catalog command; with no command, or an
// unknown one, a fresh open starts at the tool list and an already open window
// keeps its current selection. Opening an already open window on the same
// command, and closing an already closed one, do not notify.
import { conceptHelpEntryForCommand } from './help.ts';

const LISTENERS = new Set<() => void>();
let windowOpen = false;
let activeCommand: string | null = null;

function resolveCommand(command: unknown): string | null {
  return conceptHelpEntryForCommand(command)?.command ?? null;
}

function publish(nextOpen: boolean, nextCommand: string | null): void {
  if (windowOpen === nextOpen && activeCommand === nextCommand) return;
  windowOpen = nextOpen;
  activeCommand = nextCommand;
  for (const listener of [...LISTENERS]) listener();
}

/** Whether the Help Center window is currently shown. */
export function conceptHelpDialogOpen(): boolean {
  return windowOpen;
}

/** The real command the window should show selected, or `null` for the plain list. */
export function conceptHelpDialogCommand(): string | null {
  return activeCommand;
}

/** Subscribe to open/close and deep-link changes; returns the unsubscribe function. */
export function subscribeConceptHelpDialog(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Open the Help Center window, optionally selecting one real tool command.
 *
 * A valid command selects that tool; while open it replaces the current deep
 * link. With no command or an unknown token, a fresh open starts on the plain
 * list and an already open window keeps its current selection. Repeating the
 * same open is a no-op.
 */
export function openConceptHelpDialog(command?: unknown): void {
  const requested = resolveCommand(command);
  const nextCommand = requested ?? (windowOpen ? activeCommand : null);
  publish(true, nextCommand);
}

/** Close the Help Center window; already closed is a no-op and the link clears. */
export function closeConceptHelpDialog(): void {
  publish(false, null);
}
