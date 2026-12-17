// Layer Walk dialog model (pure data, no React/DOM).
//
// AutoCAD's bare LAYWALK opens the Layer Walk palette. The host still owns the
// write: LAYWALK <name>[,<name>...] hides every layer not named (plus the
// active layer) with session-only overrides, and LAYUNISO clears them. This
// module only owns the keep-set, the local validation the comma-separated
// grammar requires, and the exact command lines.
import type { LayerRow } from './layers-wire.ts';

/** The one command that clears every temporary visibility override. */
export const LAYER_WALK_RESTORE_COMMAND = 'LAYUNISO';

const CONTROL = /[\u0000-\u001f\u007f]/;

/** Whether typed text is the bare `LAYWALK` dialog selector (never its list form). */
export function isLayerWalkDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'LAYWALK';
}

/**
 * The initial keep-set for an open dialog: every currently effective-visible
 * layer plus the current layer (which LAYWALK always keeps visible). The order
 * is the host layer-table order; duplicates are impossible in a valid table.
 */
export function layerWalkInitialSelection(layers: readonly LayerRow[] | null | undefined): Set<string> {
  const selected = new Set<string>();
  for (const layer of Array.isArray(layers) ? layers : []) {
    if (layer.visible || layer.current) selected.add(layer.name);
  }
  return selected;
}

/** The selected layer names in the host layer-table order. */
export function layerWalkSelectedNames(
  layers: readonly LayerRow[] | null | undefined,
  selected: ReadonlySet<string> | null | undefined,
): string[] {
  if (!(selected instanceof Set) || selected.size === 0) return [];
  return (Array.isArray(layers) ? layers : [])
    .filter(layer => selected.has(layer.name))
    .map(layer => layer.name);
}

/** Local validation key for a keep-set, or `null` when `LAYWALK` can take it. */
export function layerWalkErrorKey(names: readonly unknown[] | null | undefined): string | null {
  if (!Array.isArray(names) || names.length === 0) return 'layer_walk.error.none';
  for (const raw of names) {
    const name = String(raw ?? '').trim();
    if (name.length === 0 || CONTROL.test(name) || name.includes(',')) {
      return 'layer_walk.error.name';
    }
  }
  return null;
}

/** `LAYWALK <name>[,<name>...]` for the selected keep-set, or `null`. */
export function layerWalkCommand(names: readonly unknown[] | null | undefined): string | null {
  if (layerWalkErrorKey(names) !== null) return null;
  return `LAYWALK ${(names ?? []).map(raw => String(raw ?? '').trim()).join(',')}`;
}
