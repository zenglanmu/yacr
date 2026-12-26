// The mechanical selection context toolbar's Quick Mates model.
//
// Pure data so the contract test can walk the same rows without a DOM. Every
// command row names an existing assembly mate command: the real `MATE
// COINCIDENT`, `MATE CONCENTRIC`, `MATE PARALLEL`, `MATE SYMMETRIC` and `MATE
// TANGENT` commands;
// the last row is the shared `SHELL_ACTIONS.assemblyMates` chrome action that
// focuses the existing mates tray panel. There is no second command
// vocabulary, no fabricated mate kind (no distance/angle/perpendicular/lock
// row is offered here) and no selection, document, execution or IPC state in
// this module.
import type { IconName } from '../../icons.tsx';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';

/** The one catalog key naming the control (title and aria-label). */
export const QUICK_MATES_LABEL_KEY = 'mechanical.context_toolbar.quick_mates';

/** One menu row: exactly one of `command` or `action` is present. */
export interface SelectionQuickMateEntry {
  readonly id: string;
  readonly icon: IconName;
  readonly labelKey: string;
  readonly command?: string;
  readonly action?: string;
}

/**
 * The Quick Mates menu rows, top to bottom: coincident, concentric, parallel,
 * symmetric, tangent and the existing More Mates panel action. The rows reuse the
 * assembly mate labels, icons and dispatch tokens verbatim.
 */
export const SELECTION_QUICK_MATES_ENTRIES: readonly SelectionQuickMateEntry[] = Object.freeze([
  {
    id: 'mechanical.selection_toolbar.mate_coincident',
    icon: 'align',
    labelKey: 'assembly.item.mate_coincident',
    command: 'MATE COINCIDENT',
  },
  {
    id: 'mechanical.selection_toolbar.mate_concentric',
    icon: 'align',
    labelKey: 'assembly.item.mate_concentric',
    command: 'MATE CONCENTRIC',
  },
  {
    id: 'mechanical.selection_toolbar.mate_parallel',
    icon: 'align',
    labelKey: 'assembly.item.mate_parallel',
    command: 'MATE PARALLEL',
  },
  {
    id: 'mechanical.selection_toolbar.mate_symmetric',
    icon: 'align',
    labelKey: 'assembly.item.mate_symmetric',
    command: 'MATE SYMMETRIC',
  },
  {
    id: 'mechanical.selection_toolbar.mate_tangent',
    icon: 'align',
    labelKey: 'assembly.item.mate_tangent',
    command: 'MATE TANGENT',
  },
  {
    id: 'mechanical.selection_toolbar.more_mates',
    icon: 'align',
    labelKey: 'assembly.item.more_mates',
    action: SHELL_ACTIONS.assemblyMates,
  },
]);

/** The shared shell fact a row reads to decide whether it is enabled. */
export interface SelectionQuickMatesShell {
  readonly canCommand: (command: string) => boolean;
}

/**
 * Whether one row may run right now: a router command uses the shared
 * `canCommand` admission; a chrome action exists on every carrier the shell
 * renders, so it follows the same always-available rule as the ribbon and
 * heads-up toolbar.
 */
export function quickMateEntryEnabled(
  entry: SelectionQuickMateEntry,
  shell: SelectionQuickMatesShell,
): boolean {
  if (entry.command !== undefined) return shell.canCommand(entry.command);
  if (entry.action !== undefined) return true;
  return false;
}
