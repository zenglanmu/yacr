// The mechanical selection context toolbar's data.
//
// Pure data so the contract test can walk the same rows without a DOM. Every
// row names an existing router command or an existing chrome action; there is
// no second dispatch table here and no selection, document or execution state.
// The component binds these rows to the shared shell (`canCommand`,
// `runCommand`, `runAction`).
import type { IconName } from '../../icons.tsx';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';

/** One toolbar row: exactly one of `command` or `action` is present. */
export interface SelectionContextToolbarEntry {
  readonly id: string;
  readonly icon: IconName;
  readonly labelKey: string;
  readonly command?: string;
  readonly action?: string;
}

/**
 * The toolbar rows, left to right: edit appearance, hide, zoom to the
 * selection, open the properties palette, erase, isolate the selection and
 * unisolate. The appearance, hide, zoom and delete rows are the real
 * `MATERIALS`, `HIDEOBJECTS`, `ZOOM OBJECT` and `ERASE` commands; properties
 * is the chrome-local `SHELL_ACTIONS.properties` action (`PROPERTIES` has no
 * router command), so it must never be sent through `runCommand`. Delete only
 * names the existing `ERASE` command: the host is authoritative for whether
 * anything is removed, and nothing clears the selection locally.
 *
 * The two session-visibility rows reuse the existing `ISOLATEOBJECTS` and
 * `UNISOLATEOBJECTS` commands and their `draw.kind.*` labels/icons, appended
 * after the reference five-row run so those rows keep their positions. Their
 * admission is the shell's existing rule: isolate needs a selection, unisolate
 * needs none, and a disabled row is kept rather than dropped.
 */
export const SELECTION_CONTEXT_TOOLBAR_ENTRIES: readonly SelectionContextToolbarEntry[] = Object.freeze([
  {
    id: 'mechanical.selection_toolbar.appearance',
    icon: 'palette',
    labelKey: 'mechanical.item.appearance',
    command: 'MATERIALS',
  },
  {
    id: 'mechanical.selection_toolbar.hide',
    icon: 'eyeOff',
    labelKey: 'draw.kind.hideobjects',
    command: 'HIDEOBJECTS',
  },
  {
    id: 'mechanical.selection_toolbar.zoom',
    icon: 'fit',
    labelKey: 'toolbar.zoom_object',
    command: 'ZOOM OBJECT',
  },
  {
    id: 'mechanical.selection_toolbar.properties',
    icon: 'properties',
    labelKey: 'properties.panel',
    action: SHELL_ACTIONS.properties,
  },
  {
    id: 'mechanical.selection_toolbar.delete',
    icon: 'erase',
    labelKey: 'draw.kind.erase',
    command: 'ERASE',
  },
  {
    id: 'mechanical.selection_toolbar.isolate',
    icon: 'layers',
    labelKey: 'draw.kind.isolateobjects',
    command: 'ISOLATEOBJECTS',
  },
  {
    id: 'mechanical.selection_toolbar.unisolate',
    icon: 'layers',
    labelKey: 'draw.kind.unisolateobjects',
    command: 'UNISOLATEOBJECTS',
  },
]);

/** The shared shell facts a row reads to decide whether it is enabled. */
export interface SelectionContextToolbarShell {
  readonly canCommand: (command: string) => boolean;
  readonly palettesAvailable: boolean;
}

/**
 * Whether one row may run right now. A router command uses the same admission
 * as the ribbon and heads-up toolbar; the properties action is a palette
 * toggle, so it follows the carrier's palette availability and never calls
 * `canCommand`.
 */
export function selectionContextToolbarEnabled(
  entry: SelectionContextToolbarEntry,
  shell: SelectionContextToolbarShell,
): boolean {
  if (entry.command !== undefined) return shell.canCommand(entry.command);
  if (entry.action !== undefined) return shell.palettesAvailable;
  return false;
}
