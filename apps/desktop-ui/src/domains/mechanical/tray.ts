// The mechanical domain's left-hand tray.
//
// Mechanical design is one domain, so the tray collects the part/assembly/
// drawing inspectors instead of exposing a separate tray per product surface.
// The profile docks it on the **left**, which is why `traySide` is `left` (see
// `domains.ts`). Only panels with a real body are live:
//
//   * the design tree reads the host's `cad_mechanical_tree` projection
//     (features in evaluation order, then bodies, including mate rows);
//   * PropertyManager shows the active feature edit (real order/distance through
//     `FEATUREEDIT`) and falls back to the shared entity-info body over the real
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
  { id: 'mechanical.properties', titleKey: 'mechanical.panel.properties', kind: 'mechanicalProperty' },
  {
    id: 'mechanical.configurations',
    titleKey: 'mechanical.panel.configurations',
    kind: 'configurations',
  },
  { id: 'sketch.slot', titleKey: 'mechanical.panel.slot', kind: 'sketchSlot' },
  { id: 'modify.transform3d', titleKey: 'modify.panel.transform3d', kind: 'transform3d' },
  { id: 'mechanical.mates', titleKey: 'assembly.panel.mates', kind: 'assemblyMates' },
  { id: 'assembly.replace', titleKey: 'assembly.panel.replace', kind: 'assemblyReplace' },
  { id: 'drawing.sheets', titleKey: 'drawing.panel.sheets', kind: 'drawingSheets' },
  { id: 'drawing.fields', titleKey: 'drawing.panel.fields', kind: 'drawingFields' },
  { id: 'drawing.section_panel', titleKey: 'drawing.panel.section', kind: 'drawingSection' },
  { id: 'drawing.detail_panel', titleKey: 'drawing.panel.detail', kind: 'drawingDetail' },
  { id: 'drawing.note_panel', titleKey: 'drawing.panel.note', kind: 'drawingNote' },
  { id: 'drawing.symbols', titleKey: 'drawing.panel.symbols', kind: 'drawingSymbols' },
  { id: 'drawing.bom_panel', titleKey: 'drawing.panel.bom', kind: 'drawingBom' },
  { id: 'drawing.view_palette', titleKey: 'drawing.panel.view_palette', kind: 'drawingViewPalette' },
  // Round 63: the model-document view family (VIEWBASE/VIEWPROJ/VIEWUPDATE/
  // VIEWDETAIL/VIEWSECTION). Inserted after the View Palette so no shipped
  // tray row below moves (the tail position assertions stay valid).
  { id: 'drawing.model_views', titleKey: 'drawing.panel.model_views', kind: 'drawingModelViews' },
  { id: 'mechanical.display', titleKey: 'mechanical.manager.display', kind: 'mechanicalDisplay' },
  { id: 'mechanical.instructor', titleKey: 'mechanical.panel.instructor', kind: 'instructor' },
  // The feature-history edits and the paper-table placements are typed writes
  // with their own panels; append last so no shipped tray row moves.
  { id: 'feature.ops', titleKey: 'feature.panel.ops', kind: 'featureOps' },
  { id: 'drawing.tables', titleKey: 'drawing.panel.tables', kind: 'drawingTables' },
  { id: 'assembly.pattern', titleKey: 'assembly.panel.pattern', kind: 'componentPattern' },
  // The simple vertical hole panel: typed centre/diameter/depth or THROUGH.
  // Appended last so no shipped tray row moves.
  { id: 'feature.hole', titleKey: 'mechanical.panel.hole', kind: 'hole' },
  // The assembly Insert Component panel: lists the document's named block
  // definitions and sends the typed `INSERTCOMPONENT <name> <x> <y>` line.
  // Appended last so no shipped tray row moves.
  { id: 'assembly.insert', titleKey: 'assembly.panel.insert', kind: 'assemblyInsert' },
  // The weldment panel: exposes the existing STRUCTURALMEMBER/ENDCAP/GUSSET/
  // WELDBEAD/ENDTRIM/WELDPROFILE commands. Appended last so no shipped tray
  // row moves.
  { id: 'assembly.weldment', titleKey: 'weldment.panel.title', kind: 'weldmentPanel' },
  // The sketch-fillet panel: exposes the existing `SKETCHFILLET <radius>`
  // command. Appended last so no shipped tray row moves.
  { id: 'sketch.fillet', titleKey: 'sketchfillet.panel.title', kind: 'sketchFillet' },
  // The sketch-chamfer panel: exposes the existing `SKETCHCHAMFER …` command.
  // Appended last so no shipped tray row moves.
  { id: 'sketch.chamfer', titleKey: 'sketchchamfer.panel.title', kind: 'sketchChamfer' },
  // The mirror-components panel: exposes the existing `MIRRORCOMPONENT <X|Y|Z>
  // [<offset>]` command. Appended last so no shipped tray row moves.
  { id: 'assembly.mirrorComponent', titleKey: 'mirrorcomponent.panel.title', kind: 'mirrorComponent' },
  // The extruded-cut panel: dispatches the existing bare, selection-based
  // `EXTRUDECUT` command (through-all, no payload). Appended last so no
  // shipped tray row moves.
  { id: 'feature.extrudeCut', titleKey: 'extrudecut.panel.title', kind: 'extrudeCut' },
]);
