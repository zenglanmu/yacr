// The layers palette's row-selection hook: local view state only.
//
// It wraps the pure transitions in `layer-row-selection.ts` with the two pieces
// of React state the palette and its Layer List Shortcut Menu need (the selected
// name set and the Shift-click anchor). The selection is pruned when the host's
// layer table stops listing a name, and cleared when another drawing opens; it
// never calls the host and never writes a layer attribute.
import { useEffect, useRef, useState } from 'react';
import type { LayerRow } from './layers.ts';
import {
  clickLayerSelection,
  invertLayerSelection,
  pruneLayerSelection,
  selectAllButCurrentLayers,
  selectAllLayers,
} from './layer-row-selection.ts';
import type { LayerSelectionClick } from './layer-row-selection.ts';

export interface LayerRowSelection {
  readonly selected: ReadonlySet<string>;
  readonly selectRow: (layer: LayerRow, click: LayerSelectionClick) => void;
  readonly setSelection: (names: Iterable<string>) => void;
  readonly clearSelection: () => void;
  readonly selectAllRows: () => void;
  readonly selectAllButCurrentRows: () => void;
  readonly invertRowSelection: () => void;
}

export function useLayerRowSelection(
  allLayers: readonly LayerRow[],
  rows: readonly LayerRow[],
  documentLabel: string | null,
): LayerRowSelection {
  const [selected, setSelected] = useState<ReadonlySet<string>>(() => new Set<string>());
  const [anchor, setAnchor] = useState<string | null>(null);
  const tableKey = allLayers.map(layer => layer.name).join('\u0000');
  const seenDocument = useRef(documentLabel);

  // A different drawing starts with no selection.
  useEffect(() => {
    if (seenDocument.current === documentLabel) return;
    seenDocument.current = documentLabel;
    setSelected(new Set<string>());
    setAnchor(null);
  }, [documentLabel]);

  // A delete, a rename or a fresh read can drop names the selection held.
  useEffect(() => {
    setSelected(previous => {
      const next = pruneLayerSelection(previous, allLayers.map(layer => layer.name));
      return next.size === previous.size ? previous : next;
    });
    setAnchor(previous => (
      previous !== null && allLayers.some(layer => layer.name === previous) ? previous : null
    ));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [tableKey]);

  const selectRow = (layer: LayerRow, click: LayerSelectionClick) => {
    const next = clickLayerSelection(rows, { selected, anchor }, layer.name, click);
    setSelected(next.selected);
    setAnchor(next.anchor);
  };

  const setSelection = (names: Iterable<string>) => {
    setSelected(new Set(names));
    setAnchor(null);
  };

  const clearSelection = () => {
    setSelected(new Set<string>());
    setAnchor(null);
  };

  return {
    selected,
    selectRow,
    setSelection,
    clearSelection,
    selectAllRows: () => setSelection(selectAllLayers(rows)),
    selectAllButCurrentRows: () => setSelection(selectAllButCurrentLayers(rows)),
    invertRowSelection: () => setSelection(invertLayerSelection(rows, selected)),
  };
}
