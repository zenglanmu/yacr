// The ribbon's document-wide panel entries, as one action table.
//
// The `runAction` chain in `App.tsx` is the file closest to the code-size gate,
// so the entries that only open a module-store panel live here instead of adding
// one branch each. The stores are plain modules (no React), so this table has no
// hook dependency and a test can resolve an action without a DOM.
import { openBimPanel } from '../bim/panel.ts';
import { focusTrayPanel, toggleSwitcher, toggleTray } from '../domains/store.ts';
import { openParamsPanel } from '../params/panel.ts';
import { openRecorderPanel } from '../recorder/panel.ts';
import { openConceptToolbarsDialog } from '../domains/concept/dialogs.ts';
import {
  openManageTraysDialog,
  openManageTraysDialogForNewTray,
} from '../domains/concept/manage-trays-dialog.ts';
import { openConceptPreferencesDialog } from '../domains/concept/preferences-dialog.ts';
import { openConceptModelInfoDialog } from '../domains/concept/model-info-dialog.ts';
import { openConceptHelpDialog } from '../domains/concept/help-dialog.ts';
import { openConceptSectionPlaneDialog } from '../domains/concept/section-plane-dialog.ts';
import { CONCEPT_TRAY } from '../domains/concept/tray.ts';
import { conceptTrayPanelAction } from '../domains/concept/tray-menu.ts';
import { toggleConceptTrayPanel } from '../domains/concept/tray-layout.ts';
import {
  clearDrawingSymbolTool,
  requestDrawingSymbolTool,
} from '../domains/drawing/symbol-tool.ts';
import { requestModelViewTool } from '../domains/drawing/model-view-tool.ts';
import { openFindReplace, openSqlConsole, openTableCellFormatDialog } from './surfaces.ts';

/** One real action entry per concept Default Tray panel row. */
function conceptTrayPanelActions(): Record<string, () => void> {
  const entries: Record<string, () => void> = {};
  for (const panel of CONCEPT_TRAY) {
    entries[conceptTrayPanelAction(panel.id)] = () => toggleConceptTrayPanel(panel.id);
  }
  return entries;
}

/** Shell action token → the panel it opens (a repeat press re-focuses). */
export const PANEL_ACTIONS: Readonly<Record<string, () => void>> = Object.freeze({
  ...conceptTrayPanelActions(),
  bim: openBimPanel,
  parameters: openParamsPanel,
  actionRecorder: openRecorderPanel,
  sqlConsole: openSqlConsole,
  // Not a palette: flips the domain tray's visibility (the reference apps'
  // Show/Hide Tray). It is a plain store transition, so it belongs here rather
  // than as another `runAction` branch in `App.tsx`.
  domainTray: toggleTray,
  // The concept menu's Make 2D row: show the tray and open/scroll the panel that
  // owns direction, cut coordinate and the hidden-line switch. The panel itself
  // dispatches the real `MAKE2D` command.
  make2d: () => focusTrayPanel('concept.make2d'),
  // The concept View > Toolbars row: open the chrome-local Toolbars window.
  conceptToolbars: openConceptToolbarsDialog,
  // The concept Window > Manage Trays row (and the tray header menu): open the
  // chrome-local Manage Trays window.
  conceptManageTrays: openManageTraysDialog,
  // The concept Window > New Tray row: open Manage Trays with its inline New
  // Tray name form focused; confirming there creates the real named tray.
  conceptNewTray: openManageTraysDialogForNewTray,
  // The concept Window > Preferences row: open the chrome-local Preferences window.
  conceptPreferences: openConceptPreferencesDialog,
  // The concept Help > Shortcuts row: open the same Preferences window on its
  // Shortcuts page (a deep link, not a second dialog).
  conceptShortcuts: () => openConceptPreferencesDialog('shortcuts'),
  // The concept Window > Model Info row: open the chrome-local Model Info window.
  conceptModelInfo: openConceptModelInfoDialog,
  // The concept Help > Help Center row: open the chrome-local Help Center window.
  conceptHelp: openConceptHelpDialog,
  // The concept View > Section Planes > Set Section Plane... row: open the
  // chrome-local dialog that assembles one typed `SECTIONPLANE SET` line.
  conceptSectionPlane: openConceptSectionPlaneDialog,
  // The BIM Analyze > Schedules row: show the tray and open the live component
  // schedule panel (the same `cad_bim_query` answer the browse panel reads).
  schedule: () => focusTrayPanel('bim.schedule_view'),
  // The BIM Systems > System Browser row: show the tray and open the MEP
  // discipline/category hierarchy panel (the same `cad_bim_query` rows).
  systemBrowser: () => focusTrayPanel('bim.system_browser'),
  // The BIM Add-Ins tab's manifest row: show the tray and open the Add-Ins
  // panel, which lists the shell's plugin registry snapshot.
  addins: () => focusTrayPanel('bim.addins'),
  // The BIM Structure > Reinforcement cover row: show the tray and open the
  // cover settings panel, which dispatches `COVER <distance> [name]`.
  cover: () => focusTrayPanel('bim.cover'),
  // The BIM Manage > Project Settings phasing row: show the tray and open the
  // phasing panel, which dispatches `PHASING <name>`.
  phasing: () => focusTrayPanel('bim.phasing'),
  // The BIM Manage > Project Settings project-information row: show the tray
  // and open the panel, which dispatches `PROJECTINFO SET`/`CLEAR`.
  projectInfo: () => focusTrayPanel('bim.project_info'),
  // The BIM Architecture > Rooms color scheme row: show the tray and open the
  // color scheme panel, which dispatches `COLORSCHEME <label> <min> <max> <color>`.
  colorScheme: () => focusTrayPanel('bim.color_scheme'),
  // The BIM Insert > Library family rows: show the tray and open the
  // load-family panel, which dispatches `LOADFAMILY`/`LOADFAMILYTYPE`.
  loadFamily: () => focusTrayPanel('bim.load_family'),
  // The BIM link-model rows: show the tray and open the link panel, which
  // dispatches the typed `LINKIFC`/`LINKREVIT` lines.
  linkModel: () => focusTrayPanel('bim.link'),
  // The BIM worksharing rows: show the tray and open the worksets panel, which
  // dispatches `WORKSETS <name> [ASSIGN]`, `SYNC` and `RELOADLATEST`.
  worksets: () => focusTrayPanel('bim.worksets'),
  // The BIM view control bar's crop row: show the tray and open the view range
  // panel, which owns the four elevations and the crop rectangle and dispatches
  // `VIEWRANGE SET ...`, `VIEWRANGE CROP ...` and `VIEWRANGE CROP OFF`.
  viewRange: () => focusTrayPanel('bim.view_range'),
  // The BIM Manage > Project Settings view-templates row: show the tray and
  // open the view templates panel, which dispatches `VIEWTEMPLATE`.
  viewTemplates: () => focusTrayPanel('bim.view_templates'),
  // The BIM Manage > Project Settings view-filters row: show the tray and open
  // the view filters panel, which dispatches `VIEWFILTER`.
  viewFilters: () => focusTrayPanel('bim.view_filters'),
  // The BIM Manage > Project Settings global-parameters row: show the tray and
  // open the global parameters panel, which dispatches `GLOBALPARAM`.
  globalParameters: () => focusTrayPanel('bim.global_parameters'),
  // The BIM Annotate > Tag annotation-tools row: show the tray and open the
  // annotation tools panel, which dispatches the annotation lines.
  annotationTools: () => focusTrayPanel('bim.annotation_tools'),
  // The BIM Annotate > Tag keynote-library row: show the tray and open the
  // keynote library panel, which dispatches `KEYNOTEKEY ADD`/`DELETE`.
  keynoteLibrary: () => focusTrayPanel('bim.keynote_library'),
  // The BIM Manage > Project Settings design-options row: show the tray and
  // open the design options panel, which dispatches `DESIGNOPTIONS`.
  designOptions: () => focusTrayPanel('bim.design_options'),
  // The BIM Architecture > Build opening-tools row: show the tray and open the
  // opening tools panel, which dispatches `OPENINGPROFILE`/`OPENINGPROFILESLAB`/`OPENINGFREE`.
  openingTools: () => focusTrayPanel('bim.opening_tools'),
  // The BIM Massing & Site > Model by Face mullion row: show the tray and open
  // the mullion tools panel, which dispatches `MULLION ...`.
  mullion: () => focusTrayPanel('bim.mullion'),
  // The BIM Massing & Site > Model by Face curtain-grid row: show the tray and
  // open the curtain-grid panel, which dispatches `CURTAINGRID ...`.
  curtainGrid: () => focusTrayPanel('bim.curtaingrid'),
  // The BIM Massing & Site > Model by Face curtain-by-face row: show the tray
  // and open the curtain-by-face panel, which dispatches `CURTAINBYFACE ...`.
  curtainByFace: () => focusTrayPanel('bim.curtainbyface'),
  // The BIM Manage > Project Settings datum-and-scope row: show the tray and
  // open the datum tools panel, which dispatches `PROJECTBASEPOINT`,
  // `SURVEYPOINT`, `SCOPEBOX`, `SECTIONBOX` and `SCOPECROP`.
  datumTools: () => focusTrayPanel('bim.datum_tools'),
  // The BIM Analyze > Schedules placement-tables row: show the tray and open
  // the placement tables panel, which dispatches `SCHEDULE`/`LEGEND`.
  placementTables: () => focusTrayPanel('bim.placement_tables'),
  // The BIM Manage > Project Settings sheets row: show the tray and open the
  // shared sheet-management panel, which dispatches the existing
  // `SPACE`/`NEWSHEET`/`SHEETFORMAT`/`LAYOUT ...` lines.
  sheets: () => focusTrayPanel('bim.sheets'),
  // The BIM Manage > Project Settings title-block row: show the tray and open
  // the shared title-fields panel, which dispatches `DRAWTITLE`/`DRAWDIM`.
  titleFields: () => focusTrayPanel('bim.title_fields'),
  // The BIM Manage > Settings materials row: show the tray and open the shared
  // material browser/editor, which reads `cad_materials` and edits through the
  // shared `PAINT`/`MATERIAL`/`MATERIALS` commands.
  materials: () => focusTrayPanel('bim.materials'),
  // The concept Window > Panels > Outliner row: show the tray and open the
  // document tree panel.
  outliner: () => focusTrayPanel('concept.outliner'),
  // The concept Camera > Match Photo row: show the tray and open the real
  // capability-report panel; the panel's action button dispatches `MATCHPHOTO`,
  // which the host answers with its stable refusal.
  matchPhoto: () => focusTrayPanel('concept.match_photo'),
  // The mechanical assembly "More mates" row: show the tray and open the mate
  // list rather than firing a value-less `MATE`.
  assemblyMates: () => focusTrayPanel('mechanical.mates'),
  // The assembly "Replace Component" row: show the tray and open the panel that
  // chooses the block; it dispatches the typed `REPLACECOMPONENT <name>`.
  replaceComponent: () => focusTrayPanel('assembly.replace'),
  // The assembly "Insert Component" row: show the tray and open the panel that
  // lists the document's named blocks and dispatches the typed
  // `INSERTCOMPONENT <name> <x> <y>` line at the chosen insertion point.
  insertComponent: () => focusTrayPanel('assembly.insert'),
  // The assembly Linear Component Pattern row: show the tray and open the
  // panel that owns count/offset; it dispatches the typed `COMPONENTPATTERN` line.
  componentPattern: () => focusTrayPanel('assembly.pattern'),
  // The assembly Mirror Components row: show the tray and open the panel that
  // owns the plane/offset; it dispatches the typed `MIRRORCOMPONENT` line.
  mirrorComponent: () => focusTrayPanel('assembly.mirrorComponent'),
  // The mechanical Extruded Cut row: show the tray and open the panel that
  // dispatches the bare, selection-based `EXTRUDECUT` command.
  extrudeCut: () => focusTrayPanel('feature.extrudeCut'),
  // The mechanical Sketch Slot row: show the tray and open the panel that owns
  // the five typed values; it dispatches the typed `SLOT …` line.
  slot: () => focusTrayPanel('sketch.slot'),
  // The mechanical Sketch Fillet row: show the tray and open the panel that owns
  // the radius; it dispatches the typed `SKETCHFILLET …` line.
  sketchFillet: () => focusTrayPanel('sketch.fillet'),
  // The mechanical Sketch Chamfer row: show the tray and open the panel that owns
  // the distances; it dispatches the typed `SKETCHCHAMFER …` line.
  sketchChamfer: () => focusTrayPanel('sketch.chamfer'),
  // The mechanical Hole row: show the tray and open the panel that owns the
  // centre/diameter/depth; it dispatches the typed `HOLE …` line.
  hole: () => focusTrayPanel('feature.hole'),
  // The mechanical Weldment row: show the tray and open the panel that owns the
  // structural-member, end-cap, gusset, weld-bead, end-trim and profile-catalog
  // values; it dispatches their typed lines.
  weldmentPanel: () => focusTrayPanel('assembly.weldment'),
  // The mechanical MIRROR3D/ROTATE3D rows: show the tray and open the panel that
  // owns the axis/angle choice; it dispatches the typed transform line.
  transform3d: () => focusTrayPanel('modify.transform3d'),
  // The mechanical feature-history rows: show the tray and open the panel that
  // owns the order/new-order choice; it dispatches `FEATUREDELETE`/`FEATUREREORDER`.
  featureOps: () => focusTrayPanel('feature.ops'),
  // The drawing table rows: show the tray and open the panel that owns the x/y
  // coordinates; it dispatches `WELDCUTLIST`/`SHEETLIST`/`MATLIST`.
  drawingTables: () => focusTrayPanel('drawing.tables'),
  // The drawing symbol rows: show the tray and open the panel that owns the
  // paper coordinates and text; it dispatches `BALLOON`/`DATUMFEATURE`/
  // `GEOMTOL`/`SURFACEFINISH`/`HOLECALLOUT`/`WELDSYMBOL`. The per-tool entries
  // ask the panel to show one section only; the general Symbols entry clears
  // that filter and shows all seven.
  drawingSymbols: () => {
    clearDrawingSymbolTool();
    focusTrayPanel('drawing.symbols');
  },
  drawingBalloon: () => {
    requestDrawingSymbolTool('balloon');
    focusTrayPanel('drawing.symbols');
  },
  drawingBalloonStack: () => {
    requestDrawingSymbolTool('balloon_stack');
    focusTrayPanel('drawing.symbols');
  },
  drawingDatumFeature: () => {
    requestDrawingSymbolTool('datum_feature');
    focusTrayPanel('drawing.symbols');
  },
  drawingGeomTol: () => {
    requestDrawingSymbolTool('geom_tol');
    focusTrayPanel('drawing.symbols');
  },
  drawingSurfaceFinish: () => {
    requestDrawingSymbolTool('surface_finish');
    focusTrayPanel('drawing.symbols');
  },
  drawingHoleCallout: () => {
    requestDrawingSymbolTool('hole_callout');
    focusTrayPanel('drawing.symbols');
  },
  drawingWeldSymbol: () => {
    requestDrawingSymbolTool('weld_symbol');
    focusTrayPanel('drawing.symbols');
  },
  // The drawing note row: show the tray and open the panel that owns the paper
  // coordinates, text, border, alignment, padding and style; it dispatches the
  // typed `DRAWNOTE …` line.
  drawingNote: () => focusTrayPanel('drawing.note_panel'),
  // The drawing Section View row: show the tray and open the panel that owns
  // the cut-line coordinates, hatch angle/scale, view scale and hatch pattern;
  // it dispatches the typed `SECTIONVIEW …` line.
  drawingSection: () => focusTrayPanel('drawing.section_panel'),
  // The drawing Detail View row: show the tray and open the panel that owns the
  // circular/rectangular/polygonal/elliptical boundary and scale; it dispatches
  // the typed `DETAILVIEW …` line.
  drawingDetail: () => focusTrayPanel('drawing.detail_panel'),
  // Round 63: the model-document view rows show the tray and open the Model
  // Views panel, asking it to show one tool section; the panel dispatches the
  // typed `VIEWBASE`/`VIEWPROJ`/`VIEWUPDATE`/`VIEWDETAIL`/`VIEWSECTION` lines.
  drawingViewBase: () => {
    requestModelViewTool('base');
    focusTrayPanel('drawing.model_views');
  },
  drawingViewProj: () => {
    requestModelViewTool('proj');
    focusTrayPanel('drawing.model_views');
  },
  drawingViewUpdate: () => {
    requestModelViewTool('update');
    focusTrayPanel('drawing.model_views');
  },
  drawingViewDetail: () => {
    requestModelViewTool('detail');
    focusTrayPanel('drawing.model_views');
  },
  drawingViewSection: () => {
    requestModelViewTool('section');
    focusTrayPanel('drawing.model_views');
  },
  // The drawing View Palette (Insert > Model View and the Drawing tab): show the
  // tray and open the standard-view panel, which dispatches `DRAWVIEW`.
  viewPalette: () => focusTrayPanel('drawing.view_palette'),
  // The application-domain switcher: one popover flag shared with the dock's
  // app button and the typed `DOMAIN` command. BIM/concept have no command line,
  // so their ribbon/menu entries are the in-profile path to it.
  domainSwitcher: toggleSwitcher,
  findReplace: openFindReplace,
  // The contextual Table > Cell Format > Data Format row: a chrome-local dialog
  // that reads `cad_status.tableCell.format` and assembles `TABLEDIT FORMAT`.
  tableCellFormat: openTableCellFormatDialog,
});
