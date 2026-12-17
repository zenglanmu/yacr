// One host-backed layer store shared by every layer surface in the chrome.
//
// AutoCAD's layer surfaces (the Layer Properties Manager window and the Layers
// panel's current-layer gallery in the ribbon) always agree: making a layer
// current, renaming, deleting or toggling a flag in one is visible in the other
// on the next published state. A per-mount store would leave the ribbon gallery
// reading a stale snapshot, so both surfaces subscribe to this one store.
//
// The store still reads `cad_layers` on the palette's mount/focus and on the
// gallery's mount/open (see the components), so opening a surface refreshes it
// from the host instead of trusting whatever was cached.
import { invoke } from '../host/invoke.ts';
import { createLayersStore } from './layers.ts';
import type { LayersStore } from './layers.ts';

let shared: LayersStore | null = null;

/** The chrome's one layer store, created on first use. */
export function sharedLayersStore(): LayersStore {
  if (!shared) shared = createLayersStore(invoke);
  return shared;
}
