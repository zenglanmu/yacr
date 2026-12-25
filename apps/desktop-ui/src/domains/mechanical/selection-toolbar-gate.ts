// Shared visibility gate for the mechanical selection context toolbar.
//
// The toolbar beside the selection breadcrumbs and the same toolbar inside the
// CAD shortcut menu must appear for exactly the same live selection. Keeping
// the gate in one pure function prevents the two mounts from drifting apart.
// It reads only real shell/manager state and owns no document, command, IPC or
// storage state.
import { selectionCount } from '../../cad/selection-wire.ts';
import { renderedDomain } from '../store.ts';
import { isAnnotationDimensionSelection } from './selection-breadcrumb.ts';
import type { BreadcrumbSelectionSlice } from './selection-breadcrumb.ts';

const PROPERTIES_MANAGER = 'mechanical.properties';

/** The shell fields the toolbar gate reads (structurally satisfied by ShellValue). */
export interface SelectionToolbarGateShell {
  readonly status: {
    readonly selection?: unknown;
    readonly applicationDomain?: unknown;
    readonly documentLabel?: unknown;
  } | null;
  readonly mobile: boolean;
  readonly viewerMode: boolean;
  readonly documentVisible: boolean;
  readonly documentLabel: string | null;
}

/**
 * True only when the selection toolbar has real content to show: the rendered
 * domain is mechanical, the desktop non-viewer layout has a visible document,
 * exactly one object is selected, the active manager is not the PropertyManager
 * and the selected object is not an annotation/dimension object.
 */
export function selectionContextToolbarActive(
  shell: SelectionToolbarGateShell,
  managerActive: string,
): boolean {
  const selection = (shell.status?.selection ?? null) as BreadcrumbSelectionSlice | null;
  const documentLabel = shell.documentLabel
    ?? (shell.status?.documentLabel as string | null | undefined)
    ?? null;
  return renderedDomain(shell.status) === 'mechanical'
    && !shell.mobile
    && !shell.viewerMode
    && shell.documentVisible
    && documentLabel !== null
    && selectionCount(selection) === 1
    && managerActive !== PROPERTIES_MANAGER
    && !isAnnotationDimensionSelection(selection);
}
