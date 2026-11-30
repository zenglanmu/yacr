// The mechanical domain's left-hand tray.
//
// Mechanical design is one domain, so the tray collects the part/assembly/
// drawing inspectors instead of exposing a separate tray per product surface.
// The profile docks it on the **left**, which is why `traySide` is `left` (see
// `domains.ts`). Only panels with a real body are live:
//
//   * the design tree reads the host's `cad_mechanical_tree` projection
//     (features in evaluation order, then bodies, including mate rows);
//   * PropertyManager reuses the shared entity-info body over the real
//     `cad_status.selection` rows and points at the full Properties palette;
//   * the mate list edits component mates through the same `MATE`/`DELMATE`
//     commands as the ribbon;
//   * the sheet/title/dimension/BOM panels read and write the real drawing
//     tables;
//   * Instructor names the active tool and its real next step.
//
// The ConfigurationManager lists the real named parameter configurations from
// the host's `cad_param_list` read and activates one through the same
// `-PARAMETERS CONFIG` write path as the command line. Creating/editing a
// configuration and the (runtime-only) active selection staying unsaved are said
// in the panel, not hidden behind buttons that cannot work.
import type { TrayPanel } from '../ui/slots.ts';

export const MECHANICAL_TRAY: readonly TrayPanel[] = Object.freeze<TrayPanel[]>([
  { id: 'mechanical.tree', titleKey: 'mechanical.panel.tree', kind: 'mechanicalTree' },
  { id: 'mechanical.properties', titleKey: 'mechanical.panel.properties', kind: 'entityInfo' },
  {
    id: 'mechanical.configurations',
    titleKey: 'mechanical.panel.configurations',
    kind: 'configurations',
  },
  { id: 'mechanical.mates', titleKey: 'assembly.panel.mates', kind: 'assemblyMates' },
  { id: 'drawing.sheets', titleKey: 'drawing.panel.sheets', kind: 'drawingSheets' },
  { id: 'drawing.fields', titleKey: 'drawing.panel.fields', kind: 'drawingFields' },
  { id: 'drawing.section_panel', titleKey: 'drawing.panel.section', kind: 'drawingSection' },
  { id: 'drawing.detail_panel', titleKey: 'drawing.panel.detail', kind: 'drawingDetail' },
  { id: 'drawing.note_panel', titleKey: 'drawing.panel.note', kind: 'drawingNote' },
  { id: 'drawing.bom_panel', titleKey: 'drawing.panel.bom', kind: 'drawingBom' },
  {
    id: 'drawing.view_palette',
    titleKey: 'drawing.panel.view_palette',
    kind: 'pending',
    pendingKey: 'drawing.pending.view_palette',
  },
  { id: 'mechanical.appearance', titleKey: 'mechanical.panel.appearance', kind: 'materials' },
  { id: 'mechanical.instructor', titleKey: 'mechanical.panel.instructor', kind: 'instructor' },
]);
