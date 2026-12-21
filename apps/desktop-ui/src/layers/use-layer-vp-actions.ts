// The Layer Properties Manager row menu's three real per-viewport actions.
//
// This hook is the palette-side glue: it projects the live `cad_status` facts
// into the pure [`layerVpContextFrom`] context, routes **VP Freeze Layer** and
// **VP Thaw Layer in All Viewports** to the layer store's `VPLAYER` writers, and
// opens the scope confirmation for **Remove Viewport Overrides For**. The
// store owns the single-flight write, the command line, the `cad_layers`
// read-back and the host's own refusal; the dialog only states the real scope
// before the user confirms.
import { createElement, useMemo, useState, useSyncExternalStore } from 'react';
import type { ReactNode } from 'react';
import { useShell } from '../context.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import type { LayerRow, LayersStore } from './layers.ts';
import { layerVpContextFrom, layerVpUnavailableReason } from './layer-vp-actions.ts';
import type { LayerVpContext } from './layer-vp-actions.ts';
import { LayerViewportOverridesDialog } from '../components/LayerViewportOverridesDialog.tsx';

/** The callbacks the palette hands `runLayerMenuAction`. */
export interface LayerVpMenuActions {
  readonly vpFreeze: (layer: LayerRow) => void;
  readonly vpThawAll: (layer: LayerRow) => void;
  readonly removeViewportOverrides: (layer: LayerRow) => void;
}

/** What the palette spreads into the row menu and renders once. */
export interface LayerVpActions {
  /** The live paper/viewport facts for `layerContextMenu`. */
  readonly context: LayerVpContext;
  /** The three real dispatcher callbacks. */
  readonly actions: LayerVpMenuActions;
  /** The open Remove Viewport Overrides scope confirmation, or `null`. */
  readonly dialog: ReactNode;
}

interface PendingRemoval {
  readonly name: string;
  readonly viewportIndex: number | null;
  readonly viewportCount: number;
}

export function useLayerVpActions(store: LayersStore): LayerVpActions {
  const shell = useShell();
  const state = useSyncExternalStore(store.subscribe, store.getState);
  const [removal, setRemoval] = useState<PendingRemoval | null>(null);
  const status = (shell.status ?? null) as Partial<CadStatus> | null;
  const context = useMemo(
    () => layerVpContextFrom(status, shell.documentOpen),
    [status, shell.documentOpen],
  );
  const latestContext = (): LayerVpContext => layerVpContextFrom(
    (shell.status ?? null) as Partial<CadStatus> | null,
    shell.documentOpen,
  );
  const run = (layer: LayerRow, action: 'freeze' | 'thaw_all'): void => {
    const latest = latestContext();
    if (layerVpUnavailableReason(layer, latest) !== null) return;
    if (store.getState().busy) return;
    if (action === 'freeze') {
      void store.freezeInViewport(layer.name, latest.cvportIndex);
    } else {
      void store.thawInViewports(layer.name, latest.layoutViewportCount);
    }
  };
  const dialog = removal === null ? null : createElement(LayerViewportOverridesDialog, {
    layerName: removal.name,
    viewportIndex: removal.viewportIndex,
    viewportCount: removal.viewportCount,
    busy: state.busy,
    onRemove: (scope: 'current' | 'all') => {
      const target = removal;
      setRemoval(null);
      void store.removeViewportOverrides(
        target.name,
        scope,
        scope === 'current' ? target.viewportIndex : null,
      );
    },
    onClose: () => setRemoval(null),
  });
  return {
    context,
    actions: {
      vpFreeze: layer => run(layer, 'freeze'),
      vpThawAll: layer => run(layer, 'thaw_all'),
      removeViewportOverrides: layer => {
        const latest = latestContext();
        if (layerVpUnavailableReason(layer, latest) !== null) return;
        if (store.getState().busy) return;
        setRemoval({
          name: layer.name,
          viewportIndex: latest.cvportIndex,
          viewportCount: latest.layoutViewportCount,
        });
      },
    },
    dialog,
  };
}
