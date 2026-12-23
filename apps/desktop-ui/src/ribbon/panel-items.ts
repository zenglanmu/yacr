// The AutoCAD profile's panel catalog (ADR-0053 D7/D8).
//
// One panel per reference panel, in reference order inside each tab (see
// `tabs.ts`). Items still name the same command tokens as before: moving a
// button between tabs never changes what it dispatches. A `<name>_PENDING`
// panel is an explicit "not wired in this build" marker — it renders a note
// instead of a fake button, so the reference structure is visible without
// claiming the reference command.
//
// Extension panels (this build's own additions, not in AutoCAD 2024's Drafting
// & Annotation ribbon) are named where they sit: File, BIM, Standard views,
// View state, Display, Diagnostics, Fonts/resources. They stay after the
// reference panels so the reference order is stable.
import type { RibbonItem, RibbonPanel } from './ribbon-model.ts';
import { POPUP_KEYS } from '../popup/popup.ts';
import { OPTIONS_KEYS } from '../options/options.ts';
import { STANDARD_VIEWS } from '../cad/view3d.ts';
import { HOME_MODIFY_ITEMS, SOLID_MODIFY_ITEM } from './ribbon-modify.ts';
import { LAYER_PANEL_ITEMS } from './layers-panel.ts';
import { CURRENT_COLOR_GALLERY, DIM_STYLE_GALLERY, LAYER_GALLERY, TEXT_STYLE_GALLERY, VISUAL_STYLES_GALLERY } from './gallery.ts';
import type { RibbonGallerySpec } from './gallery.ts';
import { BIM_PANEL } from './bim-panel.ts';
import { ANNOTATE_TEXT_COMMAND_ITEMS } from './annotate-text-commands.ts';
import { CIRCLE_ITEM, HATCHEDIT_ITEM, MEASUREGEOM_ITEM, POLYGON_ITEM } from './variants.ts';
import { DIMEDIT_OPTION_ITEMS, DIMTEDIT_OPTION_ITEMS } from './contextual-dimension.ts';
import { EXPORT_ITEM } from './ribbon-file-export.ts';
import { INTERFACE_PANEL } from './ribbon-interface.ts';
import { SHELL_ACTIONS } from './actions.ts';

function panel(
  id: string,
  titleKey: string,
  items: readonly RibbonItem[],
  extra: { readonly launcher?: boolean; readonly launcherCommand?: string; readonly rows?: number; readonly gallery?: RibbonGallerySpec } = {},
): RibbonPanel {
  return Object.freeze({ id, titleKey, items: Object.freeze([...items]), ...extra });
}

function pending(id: string, titleKey: string): RibbonPanel {
  return Object.freeze({ id, titleKey, items: Object.freeze([]), pending: true });
}

// --- File (extension: AutoCAD's File is the application menu) ----------------

// `PLOT` and `CAPTURE` are the two ways to write an image: the vector/paper
// plot and the current-viewport frame. The File panel keeps six items by making
// Capture a caret row on Plot (a seventh item would turn the whole File menu
// into a submenu — see `RIBBON_MENU_SUBMENU_MIN`).
const PLOT_ITEM: RibbonItem = Object.freeze({
  id: 'PLOT',
  labelKey: 'file.plot',
  icon: 'printer',
  command: 'PLOT',
  large: true,
  variants: Object.freeze([
    { id: 'PLOT', labelKey: 'file.plot', icon: 'printer', command: 'PLOT' },
    { id: 'CAPTURE', labelKey: 'file.capture', icon: 'image', command: 'CAPTURE' },
  ]),
});

export const FILE_PANEL = panel('file', 'ribbon.file', [
  { id: 'OPEN', labelKey: 'file.open', icon: 'open', command: 'OPEN', large: true },
  { id: 'NEW', labelKey: 'qat.new', icon: 'new', command: 'NEW', large: true },
  { id: 'SAVE', labelKey: 'qat.save', icon: 'save', command: 'SAVE', large: true },
  EXPORT_ITEM,
  PLOT_ITEM,
  { id: 'CLOSE', labelKey: 'doctabs.close', icon: 'close', command: 'CLOSE' },
]);

// The application-wide utilities panel. Every application domain puts this same
// panel (and `FILE_PANEL`) under its File menu, so File, Diagnostics, Options,
// the domain switcher and the SQL console have exactly one home in the chrome
// instead of a copy per profile. The domain-specific commands stay in the
// profile's own tabs/menus; only these cross-domain entries live here.
export const FILE_UTILITIES_PANEL = panel('utilities', 'ribbon.panel.utilities', [
  { id: 'fileinfo', labelKey: 'fileinfo.title', icon: 'info', action: 'fileinfo' },
  { id: 'diagnostics', labelKey: 'diagnostics.title', icon: 'diagnostics', action: 'diagnostics' },
  { id: 'audit', labelKey: 'audit.title', icon: 'audit', command: 'AUDIT' },
  { id: 'recover', labelKey: 'draw.kind.recover', icon: 'recover', command: 'RECOVER' },
  // Application ▸ Drawing Utilities ▸ Purge (the 2024 reference names two entry
  // points for the command: this application-menu one and Manage ▸ Cleanup ▸
  // Purge). Both dispatch the same bare `PURGE` dialog selector; Manage keeps
  // its copy, so the reference's second path stays wired as well.
  { id: 'PURGE', labelKey: 'draw.kind.purge', icon: 'trash', command: 'PURGE' },
  { id: 'DWGPROPS', labelKey: 'drawing_properties.title', icon: 'properties', command: 'DWGPROPS', hintKey: 'drawing_properties.hint' },
  {
    id: 'clean',
    labelKey: 'status.clean_screen',
    icon: 'cleanScreen',
    action: 'cleanScreen',
    variants: [
      { id: 'clean-on', labelKey: 'status.clean_screen_on', icon: 'cleanScreen', command: 'CLEANSCREENON' },
      { id: 'clean-off', labelKey: 'status.clean_screen_off', icon: 'cleanScreen', command: 'CLEANSCREENOFF' },
    ],
  },
  { id: 'cmdline', labelKey: 'status.command_line', icon: 'terminal', action: 'commandLine' },
  { id: 'about', labelKey: POPUP_KEYS.ribbonEntry, icon: 'app', action: 'about' },
  { id: 'options', labelKey: OPTIONS_KEYS.ribbonEntry, icon: 'settings', action: 'options' },
  { id: 'plugins', labelKey: 'file.plugins', icon: 'plugins', action: SHELL_ACTIONS.plugins },
  { id: 'sql', labelKey: 'sql.title', icon: 'sql', action: SHELL_ACTIONS.sqlConsole },
]);

// --- Home: Draw | Modify | Annotation | Layers | Block | Properties | Groups
//     | Utilities | Clipboard (reference order) ------------------------------

export const DRAW_PANEL = panel('draw', 'ribbon.panel.draw', [
  { id: 'LINE', labelKey: 'draw.kind.line', icon: 'line', command: 'LINE', large: true },
  CIRCLE_ITEM,
  { id: 'ARC', labelKey: 'draw.kind.arc', icon: 'arc', command: 'ARC' },
  { id: 'XLINE', labelKey: 'draw.kind.xline', icon: 'xline', command: 'XLINE', hintKey: 'draw.kind.xline.hint' },
  { id: 'RAY', labelKey: 'draw.kind.ray', icon: 'ray', command: 'RAY', hintKey: 'draw.kind.ray.hint' },
  { id: 'PLINE', labelKey: 'draw.kind.polyline', icon: 'polyline', command: 'PLINE' },
  { id: 'RECTANG', labelKey: 'draw.kind.rectang', icon: 'rectang', command: 'RECTANG' },
  { id: 'ELLIPSE', labelKey: 'draw.kind.ellipse', icon: 'ellipse', command: 'ELLIPSE' },
  POLYGON_ITEM,
  { id: 'POINT', labelKey: 'draw.kind.point', icon: 'point', command: 'POINT' },
  { id: 'SPLINE', labelKey: 'draw.kind.spline', icon: 'spline', command: 'SPLINE' },
  { id: 'HATCH', labelKey: 'draw.kind.hatch', icon: 'hatch', command: 'HATCH' },
  { id: 'HATCHPOINT', labelKey: 'draw.kind.hatchpoint', icon: 'hatch', command: 'HATCHPOINT' },
  { id: 'BOUNDARY', labelKey: 'draw.kind.boundary', icon: 'polyline', command: 'BOUNDARY', hintKey: 'draw.kind.boundary.hint' },
  { id: 'HATCHGENERATEBOUNDARY', labelKey: 'draw.kind.hatchgenerateboundary', icon: 'hatch', command: 'HATCHGENERATEBOUNDARY' },
  { id: 'REVCLOUD', labelKey: 'draw.kind.revcloud', icon: 'polyline', command: 'REVCLOUD' },
  { id: 'GRADIENT', labelKey: 'draw.kind.gradient', icon: 'hatch', command: 'GRADIENT' },
  { id: 'WIPEOUT', labelKey: 'draw.kind.wipeout', icon: 'erase', command: 'WIPEOUT' },
]);

export const HOME_MODIFY_PANEL = panel('modify', 'ribbon.panel.modify', [
  ...HOME_MODIFY_ITEMS,
  SOLID_MODIFY_ITEM,
  HATCHEDIT_ITEM,
]);

export const HOME_ANNOTATION_PANEL = panel('annotation', 'ribbon.panel.annotation', [
  { id: 'TEXT', labelKey: 'draw.kind.text', icon: 'text', command: 'TEXT', large: true },
  { id: 'MTEXT', labelKey: 'draw.kind.mtext', icon: 'mtext', command: 'MTEXT' },
  { id: 'SCALETEXT', labelKey: 'draw.kind.scaletext', icon: 'scale', command: 'SCALETEXT' },
  { id: 'DIMLINEAR', labelKey: 'draw.kind.dimlinear', icon: 'dimlinear', command: 'DIMLINEAR', large: true },
  { id: 'MLEADER', labelKey: 'draw.kind.mleader', icon: 'mleader', command: 'MLEADER' },
  { id: 'TABLE', labelKey: 'draw.kind.table', icon: 'table', command: 'TABLE' },
  // Home ▸ Annotation (expanded) ▸ Dimension Style. The reference keeps this
  // manager one expansion away in the same panel; it is appended last so the
  // compact reference set (TEXT … TABLE) keeps its exact order and spacing. The
  // bare word opens the same Dimension Style Manager the contextual tab offers.
  { id: 'DIMSTYLE', labelKey: 'draw.kind.dimstyle', icon: 'properties', command: 'DIMSTYLE', hintKey: 'draw.kind.dimstyle.hint' },
]);

export const HOME_LAYERS_PANEL = panel('layers', 'layers.panel', LAYER_PANEL_ITEMS, {
  launcher: true,
  launcherCommand: 'LAYER',
  gallery: LAYER_GALLERY,
});

export const HOME_BLOCK_PANEL = panel('block', 'ribbon.panel.block', [
  { id: 'INSERT', labelKey: 'draw.kind.insertblock', icon: 'copy', command: 'INSERT', large: true },
  { id: 'BLOCK', labelKey: 'draw.kind.blockdefine', icon: 'copy', command: 'BLOCK', large: true },
]);

export const HOME_PROPERTIES_PANEL = panel('properties', 'properties.panel', [
  { id: 'PROPERTIES', labelKey: 'properties.panel', icon: 'properties', action: 'properties', large: true },
  // AutoCAD 2024's command reference puts Match Properties on Home > Properties
  // ("Click Home tab > Properties panel > Match Properties"), not the Clipboard
  // panel the older tips listed: the painter reads and writes entity properties.
  { id: 'MATCHPROP', labelKey: 'draw.kind.matchprop', icon: 'matchprop', command: 'MATCHPROP' },
  { id: 'LIST', labelKey: 'draw.kind.list', icon: 'list', command: 'LIST', hintKey: 'draw.kind.list.hint' },
  { id: 'MASSPROP', labelKey: 'draw.kind.massprop', icon: 'massprop', command: 'MASSPROP', hintKey: 'draw.kind.massprop.hint' },
], { launcher: true, launcherCommand: 'PROPERTIES', gallery: CURRENT_COLOR_GALLERY });

export const HOME_GROUPS_PANEL = panel('groups', 'ribbon.panel.groups', [
  { id: 'GROUP', labelKey: 'draw.kind.group', icon: 'group', command: 'GROUP', large: true },
  { id: 'UNGROUP', labelKey: 'draw.kind.ungroup', icon: 'explode', command: 'UNGROUP' },
  { id: 'GROUPEDIT', labelKey: 'draw.kind.groupedit', icon: 'pencil', command: 'GROUPEDIT' },
]);

export const HOME_UTILITIES_PANEL = panel('utilities', 'ribbon.panel.utilities', [
  { id: 'DIST', labelKey: 'measure.kind.distance', icon: 'distance', command: 'DIST', large: true },
  { id: 'PLINE', labelKey: 'measure.kind.polyline', icon: 'polyline', command: 'MEASUREPOLYLINE', large: true },
  { id: 'ANGLE', labelKey: 'measure.kind.angle', icon: 'angle', command: 'MEASUREANGLE', large: true },
  {
    id: 'AREA',
    labelKey: 'measure.kind.area',
    icon: 'area',
    command: 'AREA',
    large: true,
    variants: [
      { id: 'AREA', labelKey: 'measure.kind.area', icon: 'area', command: 'AREA' },
      { id: 'AREA OBJECT', labelKey: 'measure.kind.area_object', icon: 'area', command: 'AREA OBJECT' },
    ],
  },
  { id: 'ID', labelKey: 'measure.kind.id', icon: 'point', command: 'ID', large: true },
  MEASUREGEOM_ITEM,
  { id: 'STATUS', labelKey: 'draw.kind.status', icon: 'report', command: 'STATUS', hintKey: 'draw.kind.status.hint' },
]);

// The Home > Clipboard panel in AutoCAD 2024's reference order: Paste leads as
// the large split button whose caret offers Paste as Block and Paste to Original
// Coordinates, followed by Cut, Copy Clip and Copy with Base Point. Every row is
// a real router selector in the clipboard family; Paste Special/OLE linking has
// no host model, so no caret row promises it. Cut with Base Point stays on its
// Ctrl+Shift+X chord and shortcut menu (the reference panel has no tile for it),
// Select All lives on Ctrl+A and the shortcut menu, and Match Properties belongs
// to Home > Properties (the 2024 command reference's placement).
export const HOME_CLIPBOARD_PANEL = panel('clipboard', 'ribbon.panel.clipboard', [
  {
    id: 'PASTECLIP',
    labelKey: 'draw.kind.pasteclip',
    icon: 'paste',
    command: 'PASTECLIP',
    large: true,
    hintKey: 'draw.kind.pasteclip.hint',
    variants: [
      { id: 'PASTECLIP', labelKey: 'draw.kind.pasteclip', icon: 'paste', command: 'PASTECLIP', hintKey: 'draw.kind.pasteclip.hint' },
      { id: 'PASTEBLOCK', labelKey: 'draw.kind.pasteblock', icon: 'copy', command: 'PASTEBLOCK', hintKey: 'draw.kind.pasteblock.hint' },
      { id: 'PASTEORIG', labelKey: 'draw.kind.pasteorig', icon: 'copy', command: 'PASTEORIG', hintKey: 'draw.kind.pasteorig.hint' },
    ],
  },
  { id: 'CUTCLIP', labelKey: 'draw.kind.cutclip', icon: 'cut', command: 'CUTCLIP', hintKey: 'draw.kind.cutclip.hint' },
  { id: 'COPYCLIP', labelKey: 'draw.kind.copyclip', icon: 'copy', command: 'COPYCLIP', hintKey: 'draw.kind.copyclip.hint' },
  { id: 'COPYBASE', labelKey: 'draw.kind.copybase', icon: 'copy', command: 'COPYBASE', hintKey: 'draw.kind.copybase.hint' },
]);

// --- Insert: Block | Block Definition | Reference | Import | Data | Linking
//     & Extraction | Content (+ BIM extension) -------------------------------

export const INSERT_BLOCK_PANEL = panel('block', 'ribbon.panel.block', [
  { id: 'INSERT', labelKey: 'draw.kind.insertblock', icon: 'copy', command: 'INSERT', large: true },
]);

export const INSERT_BLOCK_DEFINITION_PANEL = panel('block_definition', 'ribbon.panel.block_definition', [
  { id: 'BLOCK', labelKey: 'draw.kind.blockdefine', icon: 'copy', command: 'BLOCK', large: true },
  // ADR-0055 M3: block attributes are now a real model. Each button dispatches
  // its canonical selector: the bare form is the report (ATTDEF/BATTORDER) or
  // the selection-driven sync (ATTSYNC), and the typed command line performs the
  // write. No fake dialog button is offered.
  { id: 'ATTDEF', labelKey: 'draw.kind.attdef', icon: 'properties', command: 'ATTDEF' },
  { id: 'ATTSYNC', labelKey: 'draw.kind.attsync', icon: 'properties', command: 'ATTSYNC' },
  { id: 'BATTMAN', labelKey: 'draw.kind.battman', icon: 'properties', command: 'BATTMAN' },
  { id: 'BATTORDER', labelKey: 'draw.kind.battorder', icon: 'properties', command: 'BATTORDER' },
]);

export const INSERT_REFERENCE_PANEL = panel('reference', 'ribbon.panel.reference', [
  { id: 'XREF', labelKey: 'draw.kind.xref', icon: 'reference', command: 'XREF', large: true },
  { id: 'IMAGE', labelKey: 'draw.kind.image', icon: 'reference', command: 'IMAGE', large: true },
]);

export const INSERT_IMPORT_PANEL = panel('import', 'ribbon.panel.import', [
  { id: 'IMPORT', labelKey: 'draw.kind.import', icon: 'open', command: 'IMPORT', large: true },
]);

// --- Annotate: Text | Dimension | Leader | Table | Markup | Scaling ---------

export const ANNOTATE_TEXT_PANEL = panel('text', 'ribbon.panel.text', [
  { id: 'TEXT', labelKey: 'draw.kind.text', icon: 'text', command: 'TEXT', large: true },
  { id: 'MTEXT', labelKey: 'draw.kind.mtext', icon: 'mtext', command: 'MTEXT', large: true },
  { id: 'SCALETEXT', labelKey: 'draw.kind.scaletext', icon: 'scale', command: 'SCALETEXT' },
  ...ANNOTATE_TEXT_COMMAND_ITEMS,
  // Find and Replace Text: a chrome-local dialog fed by the existing host FIND
  // selector (`FIND <needle>` / `FIND <needle> => <replacement>`).
  { id: 'FIND', labelKey: 'draw.kind.find', icon: 'search', action: SHELL_ACTIONS.findReplace },
  // Annotate ▸ Text ▸ Text Style: the reference's style drop-down is this
  // panel's gallery control (see `TEXT_STYLE_GALLERY`), and this button opens
  // the same Text Style Manager the bare `STYLE` selector does. It is not
  // `FONTS` — that entry is the font-resource registry, an annotation
  // dependency, not the drawing's stored text styles.
  { id: 'STYLE', labelKey: 'draw.kind.style', icon: 'font', command: 'STYLE', hintKey: 'draw.kind.style.hint' },
  // Extension: the font registry is an annotation dependency, not a reference
  // panel of its own.
  { id: 'FONTS', labelKey: 'resources.fonts', icon: 'font', command: 'FONTS' },
], { gallery: TEXT_STYLE_GALLERY });

export const ANNOTATE_DIMENSION_PANEL = panel('dimension', 'ribbon.panel.dimension', [
  { id: 'DIMLINEAR', labelKey: 'draw.kind.dimlinear', icon: 'dimlinear', command: 'DIMLINEAR', large: true },
  { id: 'DIMALIGNED', labelKey: 'draw.kind.dimaligned', icon: 'dimaligned', command: 'DIMALIGNED', large: true },
  { id: 'DIMRADIUS', labelKey: 'draw.kind.dimradius', icon: 'dimradius', command: 'DIMRADIUS', large: true },
  { id: 'DIMDIAMETER', labelKey: 'draw.kind.dimdiameter', icon: 'dimdiameter', command: 'DIMDIAMETER', large: true },
  { id: 'DIMCENTER', labelKey: 'draw.kind.dimcenter', icon: 'dimcenter', command: 'DIMCENTER', large: true },
  { id: 'DIMANGULAR', labelKey: 'draw.kind.dimangular', icon: 'dimangular', command: 'DIMANGULAR', large: true },
  { id: 'DIMORDINATE', labelKey: 'draw.kind.dimordinate', icon: 'dimordinate', command: 'DIMORDINATE', large: true },
  { id: 'DIMBASELINE', labelKey: 'draw.kind.dimbaseline', icon: 'dimbaseline', command: 'DIMBASELINE', large: true },
  { id: 'DIMCONTINUE', labelKey: 'draw.kind.dimcontinue', icon: 'dimcontinue', command: 'DIMCONTINUE', large: true },
  { id: 'DIMROTATED', labelKey: 'draw.kind.dimrotated', icon: 'dimrotated', command: 'DIMROTATED', large: true },
  { id: 'DIMSPACE', labelKey: 'draw.kind.dimspace', icon: 'dimspace', command: 'DIMSPACE', large: true },
  // Dimension editing closes the panel with the two caret heads whose option
  // rows the contextual Dimension tab also offers. Both are real selectors: the
  // selection gate disables them until a dimension is selected
  // (`commands/gating-selection.ts`), and every caret row that carries a value
  // stays a labelled pending row instead of a button that cannot run.
  {
    id: 'DIMEDIT',
    labelKey: 'draw.kind.dimedit',
    icon: 'pencil',
    command: 'DIMEDIT',
    hintKey: 'draw.kind.dimedit.hint',
    variants: DIMEDIT_OPTION_ITEMS,
  },
  {
    id: 'DIMTEDIT',
    labelKey: 'draw.kind.dimtedit',
    icon: 'pencil',
    command: 'DIMTEDIT',
    hintKey: 'draw.kind.dimtedit.hint',
    variants: DIMTEDIT_OPTION_ITEMS,
  },
], { gallery: DIM_STYLE_GALLERY });

export const ANNOTATE_LEADER_PANEL = panel('leader', 'ribbon.panel.leader', [
  { id: 'MLEADER', labelKey: 'draw.kind.mleader', icon: 'mleader', command: 'MLEADER', large: true },
  // Annotate ▸ Leaders ▸ multileader style. The reference panel leads with a
  // multileader-style drop-down; this build's host publishes no leader-style
  // list to fill one, so the panel offers the real `MLEADERSTYLE` manager button
  // instead of an empty or invented drop-down. Add Leader / Remove Leader stay
  // absent: the host has no such selectors.
  { id: 'MLEADERSTYLE', labelKey: 'draw.kind.mleaderstyle', icon: 'properties', command: 'MLEADERSTYLE', hintKey: 'draw.kind.mleaderstyle.hint' },
]);

export const ANNOTATE_TABLE_PANEL = panel('table', 'ribbon.panel.table', [
  { id: 'TABLE', labelKey: 'draw.kind.table', icon: 'table', command: 'TABLE', large: true },
]);

export const ANNOTATE_MARKUP_PANEL = panel('markup', 'ribbon.panel.markup', [
  { id: 'REVCLOUD', labelKey: 'draw.kind.revcloud', icon: 'polyline', command: 'REVCLOUD', large: true },
]);

// --- View: Navigate | Visualize | Coordinates | Viewports | Palettes |
//     Interface (+ Standard views / View state / Display extensions) ----------

/**
 * The one real `ZOOM WINDOW` item shared by the View navigate panel, the View
 * menu's Navigate submenu, the Large Tool Set camera group and the Getting
 * Started top bar. `ZOOM WINDOW` is the typed argument form of the existing
 * `ZOOM` selector: same command text, label, icon and hint everywhere, so no
 * surface can drift into a second definition.
 */
export const VIEW_ZOOM_WINDOW_ITEM: RibbonItem = {
  id: 'ZOOM WINDOW',
  labelKey: 'toolbar.zoom_window',
  icon: 'zoomWindow',
  command: 'ZOOM WINDOW',
  hintKey: 'toolbar.zoom_window.hint',
};

export const VIEW_NAVIGATE_PANEL = panel('navigate', 'ribbon.panel.navigate', [
  {
    id: 'FIT',
    labelKey: 'toolbar.fit',
    icon: 'fit',
    command: 'FIT',
    large: true,
    variants: [
      { id: 'FIT', labelKey: 'toolbar.zoom_extents', icon: 'fit', command: 'FIT' },
      { id: 'ZOOMIN', labelKey: 'toolbar.zoom_in', icon: 'zoomIn', command: 'ZOOMIN' },
      { id: 'ZOOMOUT', labelKey: 'toolbar.zoom_out', icon: 'zoomOut', command: 'ZOOMOUT' },
    ],
  },
  { id: 'PAN', labelKey: 'toolbar.pan', icon: 'pan', command: 'PAN' },
  { id: 'ORBIT', labelKey: 'view.orbit_label', icon: 'orbit', command: 'ORBIT' },
  { id: 'ZOOMIN', labelKey: 'toolbar.zoom_in', icon: 'zoomIn', command: 'ZOOMIN' },
  { id: 'ZOOMOUT', labelKey: 'toolbar.zoom_out', icon: 'zoomOut', command: 'ZOOMOUT' },
  VIEW_ZOOM_WINDOW_ITEM,
  { id: 'ZOOM OBJECT', labelKey: 'toolbar.zoom_object', icon: 'selectAll', command: 'ZOOM OBJECT', hintKey: 'toolbar.zoom_object.hint' },
  { id: 'ZOOM PREVIOUS', labelKey: 'toolbar.zoom_previous', icon: 'zoomPrevious', command: 'ZOOM PREVIOUS', hintKey: 'toolbar.zoom_previous.hint' },
  { id: 'RESETVIEW', labelKey: 'view.reset', icon: 'view', command: 'RESETVIEW' },
], { launcher: true });

export const VIEW_VISUALIZE_PANEL = panel('view3d', 'ribbon.panel.visualize', [
  { id: 'SWITCH2D3D', labelKey: 'ribbon.command.view_switch2d3d', icon: 'view', command: 'SWITCH2D3D', large: true, activeView: '3d' },
  { id: 'PROJECTION', labelKey: 'view.projection', icon: 'axes', command: 'PROJECTION', activeView: 'perspective' },
  { id: 'IBL', labelKey: 'ribbon.command.ibl', icon: 'sun', command: 'IBL', hintKey: 'ribbon.command.ibl.hint', activeKey: 'iblEnabled' },
], { gallery: VISUAL_STYLES_GALLERY });

export const VIEW_STANDARD_PANEL = panel('standard', 'ribbon.panel.standard', [
  ...STANDARD_VIEWS.map(entry => ({ ...entry })),
  { id: 'PLAN', labelKey: 'view.plan', icon: 'view', command: 'PLAN' },
], { rows: 2 });

// View ▸ Named Views (the reference's panel name; the catalog value behind
// `ribbon.panel.viewstate` now reads "Named Views" in both locales). Its `VIEW`
// entry is the view manager and VIEWBACK/VIEWFORWARD walk the view stack;
// REDRAW/REGEN are this build's extension rows in the same panel. The key keeps
// its historical identifier so no saved layout, title key or test string
// changes.
export const VIEW_STATE_PANEL = panel('viewstate', 'ribbon.panel.viewstate', [
  { id: 'REDRAW', labelKey: 'draw.kind.redraw', icon: 'view', command: 'REDRAW', hintKey: 'draw.kind.redraw.hint' },
  { id: 'REDRAWALL', labelKey: 'draw.kind.redrawall', icon: 'view', command: 'REDRAWALL', hintKey: 'draw.kind.redrawall.hint' },
  { id: 'REGEN', labelKey: 'draw.kind.regen', icon: 'view', command: 'REGEN', hintKey: 'draw.kind.regen.hint' },
  { id: 'REGENALL', labelKey: 'draw.kind.regenall', icon: 'view', command: 'REGENALL', hintKey: 'draw.kind.regenall.hint' },
  { id: 'VIEW', labelKey: 'draw.kind.view', icon: 'view', command: 'VIEW', hintKey: 'named_views.hint' },
  { id: 'VIEWBACK', labelKey: 'draw.kind.viewback', icon: 'zoomPrevious', command: 'VIEWBACK', hintKey: 'draw.kind.viewback.hint' },
  { id: 'VIEWFORWARD', labelKey: 'draw.kind.viewforward', icon: 'view', command: 'VIEWFORWARD', hintKey: 'draw.kind.viewforward.hint' },
]);

export const VIEW_DISPLAY_PANEL = panel('display', 'ribbon.panel.display', [
  { id: 'GRID', labelKey: 'overlay.grid', icon: 'grid', command: 'GRID' },
  { id: 'SNAP', labelKey: 'status.toggle.snap', icon: 'snap', command: 'SNAP' },
  { id: 'ORTHO', labelKey: 'status.toggle.ortho', icon: 'angle', command: 'ORTHO' },
  // ATTDISP is **not** here: the reference's View ▸ Display panel has no such
  // button, so this build no longer offers a tile in that position. The command
  // itself stays fully wired (catalog, typed `ATTDISP NORMAL|ON|OFF`, and the
  // attribute-selection contextual tab); only the invented ribbon slot is gone.
]);

// View keeps the one drawing-status report; the application-wide entries
// (file info, diagnostics, clean screen) live once under File.
export const VIEW_PALETTES_PANEL = panel('palettes', 'ribbon.panel.inquiry', [
  { id: 'STATUS', labelKey: 'draw.kind.status', icon: 'report', command: 'STATUS', hintKey: 'draw.kind.status.hint', large: true },
]);

// --- Manage: CAD Standards | Action Recorder | Customization | Cleanup -------
//     (Options/Plugins/SQL/Diagnostics live once under the shared File menu.) --

// Cleanup keeps the two removals that have no other home; AUDIT and RECOVER are
// part of the shared application utilities under File.
export const MANAGE_CLEANUP_PANEL = panel('cleanup', 'ribbon.panel.cleanup', [
  { id: 'PURGE', labelKey: 'draw.kind.purge', icon: 'trash', command: 'PURGE', large: true },
  { id: 'OVERKILL', labelKey: 'draw.kind.overkill', icon: 'erase', command: 'OVERKILL' },
]);

// --- Output: Plot | Export | Send -------------------------------------------

export const OUTPUT_PLOT_PANEL = panel('plot', 'ribbon.panel.plot', [
  { id: 'PLOT', labelKey: 'file.plot', icon: 'printer', command: 'PLOT', large: true },
  { id: 'CAPTURE', labelKey: 'file.capture', icon: 'image', command: 'CAPTURE' },
]);

export const OUTPUT_EXPORT_PANEL = panel('export', 'ribbon.panel.export', [
  EXPORT_ITEM,
]);

// --- Pending reference panels ------------------------------------------------
//
// The reference Add-Ins tab's plugin manager is the shared File > Plugins entry,
// so the tab keeps only the vendor/loader placeholder this build cannot service.

export const PARAMETRIC_MANAGE_PANEL = panel('parametric_manage', 'ribbon.panel.parametric_manage', [
  // The Parameters Manager surface. It is chrome-local (`SHELL_ACTIONS.parameters`)
  // because the panel reads `cad_param_list` and writes through the
  // `-PARAMETERS` command line; there is no payload-free `PARAMETERS` router
  // command, so the ribbon must never send `cad_command` for it.
  { id: 'PARAMETERS', labelKey: 'parameters.open', icon: 'properties', action: SHELL_ACTIONS.parameters, large: true },
]);
export const INSERT_DATA_PANEL = pending('data', 'ribbon.panel.data');
export const INSERT_LINKING_PANEL = pending('linking', 'ribbon.panel.linking');
// Content: the Tool Palettes float is this build's real Blocks surface (the
// reference's Blocks palette/DesignCenter remain named refusals, so they are
// not offered as dead entries).
export const INSERT_CONTENT_PANEL = panel('content', 'ribbon.panel.content', [
  { id: 'TOOLPALETTES', labelKey: 'draw.kind.toolpalettes', icon: 'palette', command: 'TOOLPALETTES', large: true, hintKey: 'draw.kind.toolpalettes.hint' },
]);
// Annotation scaling: the read-only Scale List report is the one implemented
// member of the reference panel; OBJECTSCALE/ANNOSCALE are named refusals.
export const ANNOTATE_SCALING_PANEL = panel('annotation_scaling', 'ribbon.panel.annotation_scaling', [
  { id: 'SCALELISTEDIT', labelKey: 'draw.kind.scalelistedit', icon: 'scale', command: 'SCALELISTEDIT', large: true, hintKey: 'draw.kind.scalelistedit.hint' },
]);
// Coordinates: the reference panel's UCS Icon toggle plus its Named UCS button
// (the bare `UCSMAN` manager). Both are real selectors: UCSICON flips the icon
// overlay, UCSMAN opens the UCS Manager over the document's named-UCS table.
export const VIEW_COORDINATES_PANEL = panel('coordinates', 'ribbon.panel.coordinates', [
  { id: 'UCSICON', labelKey: 'draw.kind.ucsicon', icon: 'axes', command: 'UCSICON', hintKey: 'draw.kind.ucsicon.hint' },
  { id: 'UCSMAN', labelKey: 'draw.kind.ucsman', icon: 'properties', command: 'UCSMAN', hintKey: 'draw.kind.ucsman.hint' },
]);
// Viewports: every button here is a real router command (VPMIN/VPMAX are
// payload-free session moves, the rest take their documented typed argument or
// pick flow). MVSETUP stays a named refusal and is deliberately absent.
export const VIEW_VIEWPORTS_PANEL = panel('viewports', 'ribbon.panel.viewports', [
  { id: 'VPORTS', labelKey: 'draw.kind.vports', icon: 'rectang', command: 'VPORTS', large: true, hintKey: 'draw.kind.vports.hint' },
  { id: 'MVIEW', labelKey: 'draw.kind.mview', icon: 'view', command: 'MVIEW', hintKey: 'draw.kind.mview.hint' },
  { id: 'VPCLIP', labelKey: 'draw.kind.vpclip', icon: 'rectang', command: 'VPCLIP', hintKey: 'draw.kind.vpclip.hint' },
  { id: 'VPMAX', labelKey: 'draw.kind.vpmax', icon: 'view', command: 'VPMAX' },
  { id: 'VPMIN', labelKey: 'draw.kind.vpmin', icon: 'view', command: 'VPMIN' },
  { id: 'VPSCALE', labelKey: 'draw.kind.vpscale', icon: 'properties', command: 'VPSCALE', hintKey: 'draw.kind.vpscale.hint' },
  { id: 'LAYVPI', labelKey: 'draw.kind.layvpi', icon: 'layers', command: 'LAYVPI', hintKey: 'draw.kind.layvpi.hint' },
]);
export const MANAGE_STANDARDS_PANEL = pending('cad_standards', 'ribbon.panel.cad_standards');
export const MANAGE_RECORDER_PANEL = panel('action_recorder', 'ribbon.panel.action_recorder', [
  // The panel is chrome-local (the same shape as Parameters): it reads
  // `cad_action_recorder` and writes through the typed ACT* command lines. No
  // dialog is offered because none exists; the typed path is the file surface.
  { id: 'ACTIONRECORDER', labelKey: 'recorder.title', icon: 'record', action: SHELL_ACTIONS.actionRecorder, large: true },
]);
export const MANAGE_CUSTOMIZATION_PANEL = pending('customization', 'ribbon.panel.customization');
export const OUTPUT_SEND_PANEL = pending('send', 'ribbon.panel.send');
export const ADDINS_VENDOR_PANEL = pending('vendor', 'ribbon.panel.vendor');

// --- Collaborate: Share ------------------------------------------------------
//
// The 2024 "About the Ribbon" image puts Collaborate after Add-ins, and the
// 2024 "To Share a View From AutoCAD or AutoCAD LT" page names its command path
// as Collaborate tab > Share panel > Shared Views. Shared Views has no model in
// this build, so the item is disabled with its own refusal sentence and carries
// no dispatch token — never a fake command.
export const COLLABORATE_SHARE_PANEL = panel('share', 'ribbon.panel.share', [
  {
    id: 'SHAREDVIEWS',
    labelKey: 'ribbon.share.shared_views',
    icon: 'reference',
    pendingKey: 'ribbon.share.shared_views.pending',
  },
]);

// Panels imported whole from their own modules.
export { BIM_PANEL, INTERFACE_PANEL };
export { PARAMETRIC_DIMENSIONAL_PANEL, PARAMETRIC_GEOMETRIC_PANEL } from './parametric-panels.ts';
export {
  EXPRESS_BLOCKS_PANEL,
  EXPRESS_DIMENSION_PANEL,
  EXPRESS_MODIFY_PANEL,
  EXPRESS_REPORTS_PANEL,
  EXPRESS_TEXT_PANEL,
  EXPRESS_TOOLS_PANEL,
} from './express-panels.ts';
