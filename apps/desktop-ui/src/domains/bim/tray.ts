// The BIM profile's tray panel list (Revit-derived panel order).
//
// Revit docks Properties and the Project Browser on the left; this profile
// declares `traySide: 'left'`, and `DomainTray` renders the two live palettes as
// the BIM dock. The panel **order and meaning** follow the reference.
//
// Only panels with a real body are live:
//
//   * Properties (`bimProperties`) reads the host's `cad_status.selection` rows;
//     the Type Selector shows a selected `bim_type` value read-only and points
//     to the Families panel for imported family types;
//   * Project Browser (`bimBrowser`) builds its tree from the host's own
//     `layouts`, `blocks`, `groups`, `references` and `bimFamilies` blocks; the
//     schedule leaf only launches the existing BIM browse panel;
//   * Visibility/Graphics opens the existing Layers palette, which owns the real
//     visibility state;
//   * BIM Browse opens the read-only component panel over `cad_bim_query`;
//   * Schedules are a live report over the same `cad_bim_query` answer the
//     browse panel reads: the host's facet summary is the group list and a
//     drill-down selects that component's geometry;
//   * Families lists the host's imported family definitions/types/parameters,
//     selects a type's drawing instances through `cad_bim_query` +
//     `cad_select_entities`, and edits a type parameter through
//     `FAMILYTYPEEDIT`;
//   * Materials reuses the shared material browser/editor over the host's
//     `cad_materials` rows and the shared `PAINT`/`MATERIAL`/`MATERIALS`
//     commands;
//   * Assembly tools build `ASSEMBLY <name...>` from the current selection and
//     a typed name; the host validates the selection and creates the assembly;
//   * Mullion tools build `MULLION <x> <y> <z> <height> <width> <depth>
//     [name...]` from typed position/section fields and dispatch it on the one
//     command funnel; the host creates the vertical mullion solid;
//   * Curtain grid tools build `CURTAINGRID <x> <y> <z> <width> <height>
//     <spacing> <mullion> <depth>` from typed origin/extent/section fields and
//     dispatch it on the one command funnel; the host creates the grid frame;
//   * Curtain-by-face tools build `CURTAINBYFACE <spacing> <mullion> <depth>
//     [PANEL <thickness>] [name]` for the selected planar face and dispatch it
//     on the one command funnel; the host creates the grid frame;
//   * Sheets and Title Block & Dimensions reuse the shared drawing panels over
//     the host's `cad_status.layouts` rows and existing sheet/title commands
//     (`SPACE`, `NEWSHEET`, `SHEETFORMAT`, `LAYOUT ...`, `DRAWTITLE`, `DRAWDIM`);
//   * Project Information edits the host's `shell.status.projectInfo` block
//     through `PROJECTINFO SET`/`CLEAR` and never paints a local value;
//   * Instructor names the active tool and its real next step.
import type { TrayPanel } from '../ui/slots.ts';

export const BIM_TRAY: readonly TrayPanel[] = Object.freeze<TrayPanel[]>([
  { id: 'bim.properties', titleKey: 'bim.panel.properties', kind: 'bimProperties' },
  { id: 'bim.project_browser', titleKey: 'bim.panel.project_browser', kind: 'bimBrowser' },
  { id: 'bim.visibility', titleKey: 'bim.panel.visibility', kind: 'tags' },
  { id: 'bim.browse', titleKey: 'bim.panel.browse', kind: 'bimQuery' },
  { id: 'bim.schedule_view', titleKey: 'bim.panel.schedules', kind: 'bimSchedule' },
  { id: 'bim.system_browser', titleKey: 'bim.item.system_browser', kind: 'bimSystemBrowser' },
  { id: 'bim.cover', titleKey: 'bim.item.cover', kind: 'bimCover' },
  { id: 'bim.addins', titleKey: 'bim.item.addin_manifest', kind: 'bimAddins' },
  { id: 'bim.view_range', titleKey: 'bim.viewrange.title', kind: 'bimViewRange' },
  { id: 'bim.levels', titleKey: 'bim.panel.levels', kind: 'bimLevels' },
  { id: 'bim.families', titleKey: 'bim.panel.families', kind: 'bimFamilies' },
  { id: 'bim.materials', titleKey: 'concept.panel.materials', kind: 'materials' },
  { id: 'bim.link', titleKey: 'bim.link.title', kind: 'bimLink' },
  { id: 'bim.load_family', titleKey: 'bim.item.load_family', kind: 'bimLoadFamily' },
  { id: 'bim.assembly', titleKey: 'bim.assembly.title', kind: 'bimAssembly' },
  { id: 'bim.mullion', titleKey: 'bim.mullion.title', kind: 'bimMullion' },
  { id: 'bim.curtaingrid', titleKey: 'bim.curtaingrid.title', kind: 'bimCurtainGrid' },
  { id: 'bim.curtainbyface', titleKey: 'bim.curtainbyface.title', kind: 'bimCurtainByFace' },
  { id: 'bim.phasing', titleKey: 'bim.item.phasing', kind: 'bimPhasing' },
  { id: 'bim.project_info', titleKey: 'bim.projectinfo.title', kind: 'bimProjectInfo' },
  { id: 'bim.worksets', titleKey: 'bim.item.worksets', kind: 'bimWorksets' },
  { id: 'bim.color_scheme', titleKey: 'bim.item.color_scheme', kind: 'bimColorScheme' },
  { id: 'bim.view_templates', titleKey: 'bim.viewtemplates.title', kind: 'bimViewTemplates' },
  { id: 'bim.design_options', titleKey: 'bim.designoptions.title', kind: 'bimDesignOptions' },
  { id: 'bim.view_filters', titleKey: 'bim.viewfilters.title', kind: 'bimViewFilters' },
  { id: 'bim.opening_tools', titleKey: 'bim.openingtools.title', kind: 'bimOpeningTools' },
  { id: 'bim.placement_tables', titleKey: 'bim.placement.tables.title', kind: 'bimPlacementTables' },
  { id: 'bim.global_parameters', titleKey: 'bim.globalparams.title', kind: 'bimGlobalParameters' },
  { id: 'bim.annotation_tools', titleKey: 'bim.annotationtools.title', kind: 'bimAnnotationTools' },
  { id: 'bim.keynote_library', titleKey: 'bim.keynotelib.title', kind: 'bimKeynoteLibrary' },
  { id: 'bim.datum_tools', titleKey: 'bim.datumtools.title', kind: 'bimDatumTools' },
  { id: 'bim.sheets', titleKey: 'drawing.panel.sheets', kind: 'drawingSheets' },
  { id: 'bim.title_fields', titleKey: 'drawing.panel.fields', kind: 'drawingFields' },
  { id: 'bim.instructor', titleKey: 'bim.panel.instructor', kind: 'instructor' },
]);
