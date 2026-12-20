// Materials Browser/Editor dialog selectors (chrome-local).
//
// `MATBROWSEROPEN` and `MATEDITOROPEN` graduated out of the named-refusal
// catalog: the typed words are intercepted by the chrome, which opens the local
// Materials Browser/Editor dialogs. The dialogs read `cad_materials` /
// `cad_textures` and write through the real typed `MATERIAL`/`PAINT` commands.
// Appended last so no shipped catalog row moves.
import type { CommandCatalogEntry } from './catalog.ts';

/** The Materials dialog catalog rows, in declaration order. */
export const MATERIALS_DIALOG_COMMAND_CATALOG: readonly CommandCatalogEntry[] = Object.freeze([
  { id: 'MATBROWSEROPEN', labelKey: 'draw.kind.matbrowseropen', icon: 'palette', group: 'modify' },
  { id: 'MATEDITOROPEN', labelKey: 'draw.kind.mateditoropen', icon: 'palette', group: 'modify' },
]);
