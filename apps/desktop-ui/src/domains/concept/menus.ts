// SketchUp-derived top menu model (clean-room transcription of the official
// menu names and the commands the official Help pages document).
//
// The rows are the same `RibbonTab`/`RibbonPanel`/`RibbonItem` the drafting
// ribbon uses; `RibbonMenuBar` renders them as a real menubar. A command that
// exists in this build keeps its stable token; a reference tool with no kernel
// operation is a `RibbonPendingItem` that names the missing capability instead
// of pretending to run. No SketchUp icon, screenshot or help prose is copied:
// labels are our own catalog strings and glyphs are our own line icons.
import type { RibbonItem, RibbonPanel, RibbonTab } from '../../ribbon/ribbon-model.ts';
import type { RibbonPendingItem } from '../../ribbon/ribbon-model.ts';
import { STANDARD_VIEWS } from '../../cad/view3d.ts';
import { CIRCLE_ITEM, POLYGON_ITEM } from '../../ribbon/variants.ts';
import { DOMAIN_PANEL } from '../../ribbon/domain-entry.ts';
import { FILE_PANEL, FILE_UTILITIES_PANEL } from '../../ribbon/panel-items.ts';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';
import { CONCEPT_TRAY } from './tray.ts';
import { conceptTrayMenuItemId, conceptTrayPanelAction } from './tray-menu.ts';

function panel(id: string, titleKey: string, items: readonly RibbonItem[]): RibbonPanel {
  return Object.freeze({ id, titleKey, items: Object.freeze([...items]) });
}

function tab(id: string, labelKey: string, panels: readonly RibbonPanel[]): RibbonTab {
  return Object.freeze({ id, labelKey, panels: Object.freeze([...panels]) });
}

/** A reference tool this build cannot run; the row says so and is disabled. */
function pending(id: string, labelKey: string, icon: string, pendingKey = 'concept.pending.kernel'): RibbonPendingItem {
  return { id, labelKey, icon, pendingKey };
}

/** The seven standard views, shared by View and Camera (same tokens as the band). */
export function standardViewItems(): readonly RibbonItem[] {
  return STANDARD_VIEWS.map(entry => ({ ...entry }));
}

const EDIT_BASIC = panel('concept.edit.basic', 'concept.section.basic', [
  { id: 'UNDO', labelKey: 'menu.edit.undo', icon: 'undo', command: 'UNDO' },
  { id: 'REDO', labelKey: 'menu.edit.redo', icon: 'redo', command: 'REDO' },
  { id: 'CUT', labelKey: 'menu.clipboard.cut', icon: 'cut', command: 'CUTCLIP' },
  { id: 'COPY', labelKey: 'menu.clipboard.copy', icon: 'copy', command: 'COPYCLIP' },
  { id: 'PASTE', labelKey: 'menu.clipboard.paste', icon: 'paste', command: 'PASTECLIP' },
  { id: 'ERASE', labelKey: 'draw.kind.erase', icon: 'erase', command: 'ERASE' },
]);

const EDIT_SELECTION = panel('concept.edit.selection', 'concept.section.selection', [
  { id: 'SELECTALL', labelKey: 'selection.all', icon: 'selectAll', command: 'SELECTALL' },
]);

const EDIT_GROUPS = panel('concept.edit.groups', 'concept.section.group', [
  { id: 'GROUP', labelKey: 'concept.tool.make_group', icon: 'group', command: 'GROUP' },
  { id: 'MAKECOMPONENT', labelKey: 'concept.tool.make_component', icon: 'copy', command: 'BLOCK' },
  { id: 'UNGROUP', labelKey: 'draw.kind.ungroup', icon: 'explode', command: 'UNGROUP' },
  { id: 'EXPLODE', labelKey: 'draw.kind.explode', icon: 'explode', command: 'EXPLODE' },
]);

const EDIT_VISIBILITY = panel('concept.edit.visibility', 'concept.section.visibility', [
  { id: 'HIDE', labelKey: 'concept.tool.hide', icon: 'eyeOff', command: 'HIDEOBJECTS' },
  { id: 'UNHIDEALL', labelKey: 'concept.tool.unhide_all', icon: 'eye', command: 'UNISOLATEOBJECTS' },
]);

const EDIT_CLEANUP = panel('concept.edit.cleanup', 'concept.section.cleanup', [
  { id: 'PURGEUNUSED', labelKey: 'concept.tool.purge_unused', icon: 'trash', command: 'PURGE' },
]);

const VIEW_INTERFACE = panel('concept.view.interface', 'concept.section.interface', [
  { id: 'TOOLBAR', labelKey: 'concept.toolbars.menu', icon: 'menu', action: SHELL_ACTIONS.conceptToolbars },
  { id: 'GRID', labelKey: 'overlay.grid', icon: 'grid', command: 'GRID' },
  // The bare `UCSICON` toggles the host's UCS-icon flag. The View row shows
  // the live `cad_status.ucs.iconVisible` check; the Construction toolbar's
  // `UCS` work-plane tool keeps its own command.
  { id: 'UCSICON', labelKey: 'draw.kind.ucsicon', icon: 'axes', command: 'UCSICON', hintKey: 'draw.kind.ucsicon.hint' },
]);

const VIEW_STANDARD = panel('concept.view.standard', 'concept.section.standard_views', standardViewItems());

// View > Display > Section Planes: the Section Plane selector and its typed
// option rows. The parent keeps the bare `SECTIONPLANE` toggle for the command
// catalog, shortcuts and Help; the five typed rows below are the same option
// forms the command line already admits. `SET` needs an origin and a normal, so
// its row opens the numeric dialog (a real shell action) instead of carrying a
// made-up command payload.
const SECTION_PLANE_VARIANTS: readonly RibbonItem[] = Object.freeze([
  {
    id: 'SECTIONPLANE ON',
    labelKey: 'concept.tool.section_plane_on',
    icon: 'eye',
    command: 'SECTIONPLANE ON',
  },
  {
    id: 'SECTIONPLANE OFF',
    labelKey: 'concept.tool.section_plane_off',
    icon: 'eyeOff',
    command: 'SECTIONPLANE OFF',
  },
  {
    id: 'SECTIONPLANE TOGGLE',
    labelKey: 'concept.tool.section_plane_toggle',
    icon: 'view',
    command: 'SECTIONPLANE TOGGLE',
  },
  {
    id: 'SECTIONPLANE LIST',
    labelKey: 'concept.tool.section_plane_list',
    icon: 'list',
    command: 'SECTIONPLANE LIST',
  },
  {
    id: 'SECTIONPLANE CLEAR',
    labelKey: 'concept.tool.section_plane_clear',
    icon: 'trash',
    command: 'SECTIONPLANE CLEAR',
  },
  {
    id: 'SECTIONPLANE SET',
    labelKey: 'concept.tool.section_plane_set',
    icon: 'settings',
    action: SHELL_ACTIONS.conceptSectionPlane,
  },
]);

const SECTION_PLANE_ITEM: RibbonItem = Object.freeze({
  id: 'SECTIONPLANES',
  labelKey: 'concept.tool.section_plane',
  icon: 'view',
  command: 'SECTIONPLANE',
  variants: SECTION_PLANE_VARIANTS,
});

const VIEW_DISPLAY = panel('concept.view.display', 'concept.section.display', [
  SECTION_PLANE_ITEM,
  pending('HIDDENGEOMETRY', 'concept.tool.hidden_geometry', 'eyeOff'),
]);

const CAMERA_NAVIGATE = panel('concept.camera.navigate', 'concept.section.navigate', [
  { id: 'ORBIT', labelKey: 'view.orbit_label', icon: 'orbit', command: 'ORBIT' },
  { id: 'PAN', labelKey: 'toolbar.pan', icon: 'pan', command: 'PAN' },
  { id: 'ZOOMIN', labelKey: 'toolbar.zoom_in', icon: 'zoomIn', command: 'ZOOMIN' },
  { id: 'ZOOMOUT', labelKey: 'toolbar.zoom_out', icon: 'zoomOut', command: 'ZOOMOUT' },
  { id: 'FIT', labelKey: 'toolbar.zoom_extents', icon: 'fit', command: 'FIT' },
  { id: 'VIEWBACK', labelKey: 'toolbar.zoom_previous', icon: 'zoomPrevious', command: 'VIEWBACK' },
]);

const CAMERA_MORE = panel('concept.camera.more', 'concept.section.other_cameras', [
  { id: 'CAMERA', labelKey: 'concept.tool.position_camera', icon: 'view', command: 'CAMERA', hintKey: 'concept.tool.position_camera.hint' },
  { id: 'WALK', labelKey: 'concept.tool.walk', icon: 'pan', command: 'WALK', hintKey: 'concept.tool.walk.hint' },
  { id: 'LOOKAROUND', labelKey: 'concept.tool.look_around', icon: 'eye', command: 'LOOKAROUND', hintKey: 'concept.tool.look_around.hint' },
  { id: 'MATCHPHOTO', labelKey: 'concept.tool.match_photo', icon: 'reference', action: SHELL_ACTIONS.matchPhoto },
  { id: 'PROJECTION', labelKey: 'view.projection', icon: 'axes', command: 'PROJECTION', activeView: 'perspective' },
]);

const DRAW_LINES = panel('concept.draw.lines', 'concept.section.lines', [
  { id: 'LINE', labelKey: 'draw.kind.line', icon: 'line', command: 'LINE' },
  { id: 'FREEHAND', labelKey: 'concept.tool.freehand', icon: 'spline', command: 'SKETCH', hintKey: 'concept.tool.freehand.hint' },
]);

const DRAW_SHAPES = panel('concept.draw.shapes', 'concept.section.shapes', [
  { id: 'RECTANG', labelKey: 'draw.kind.rectang', icon: 'rectang', command: 'RECTANG' },
  { id: 'RECTANGROTATED', labelKey: 'concept.tool.rotated_rectangle', icon: 'rectang', command: 'RECTANGROTATED', hintKey: 'draw.kind.rectangrotated.hint' },
  CIRCLE_ITEM,
  POLYGON_ITEM,
]);

const DRAW_ARCS = panel('concept.draw.arcs', 'concept.section.arcs', [
  { id: 'ARC', labelKey: 'draw.kind.arc', icon: 'arc', command: 'ARC' },
  // Official A = 2 Point Arc; the 3-point form is the existing ARC capture.
  { id: 'ARC2POINT', labelKey: 'concept.tool.arc_2point', icon: 'arc', command: 'ARC2POINT' },
  { id: 'ARC3POINT', labelKey: 'concept.tool.arc_3point', icon: 'arc', command: 'ARC' },
  { id: 'PIE', labelKey: 'concept.tool.pie', icon: 'circle', command: 'PIE', hintKey: 'draw.kind.pie.hint' },
]);

const TOOLS_SELECT = panel('concept.tools.select', 'concept.section.selection', [
  { id: 'SELECT', labelKey: 'concept.tool.select', icon: 'select', action: SHELL_ACTIONS.select, hintKey: 'concept.tool.select.hint' },
  { id: 'TOOLSERASE', labelKey: 'concept.tool.eraser', icon: 'erase', command: 'ERASE' },
]);

const TOOLS_MODIFY = panel('concept.tools.modify', 'concept.section.modify', [
  { id: 'MOVE', labelKey: 'draw.kind.move', icon: 'move', command: 'MOVE' },
  { id: 'ROTATE', labelKey: 'draw.kind.rotate', icon: 'rotate', command: 'ROTATE' },
  { id: 'SCALE', labelKey: 'draw.kind.scale', icon: 'scale', command: 'SCALE' },
  { id: 'OFFSET', labelKey: 'draw.kind.offset', icon: 'offset', command: 'OFFSET' },
  { id: 'MIRROR', labelKey: 'draw.kind.mirror', icon: 'mirror', command: 'MIRROR' },
  { id: 'PRESSPULL', labelKey: 'concept.tool.push_pull', icon: 'pushPull', command: 'PRESSPULL', hintKey: 'concept.tool.push_pull.hint' },
]);

const TOOLS_MEASURE = panel('concept.tools.measure', 'concept.section.measure', [
  { id: 'DIST', labelKey: 'measure.kind.distance', icon: 'distance', command: 'DIST' },
  { id: 'MEASUREGEOM', labelKey: 'measure.kind.measuregeom', icon: 'angle', command: 'MEASUREGEOM' },
  { id: 'PROTRACTOR', labelKey: 'concept.tool.protractor', icon: 'angle', command: 'PROTRACTOR', hintKey: 'concept.tool.protractor.hint' },
]);

const TOOLS_ANNOTATE = panel('concept.tools.annotate', 'concept.section.annotate', [
  { id: 'TEXT', labelKey: 'draw.kind.text', icon: 'text', command: 'TEXT' },
  { id: 'TEXT3D', labelKey: 'concept.tool.text3d', icon: 'pushPull', command: 'TEXT3D', hintKey: 'concept.tool.text3d.hint' },
  { id: 'DIMLINEAR', labelKey: 'draw.kind.dimlinear', icon: 'dimlinear', command: 'DIMLINEAR' },
]);

const TOOLS_SOLID = panel('concept.tools.solid', 'concept.section.solid', [
  { id: 'UNION', labelKey: 'draw.kind.union', icon: 'dot', command: 'UNION' },
  { id: 'SUBTRACT', labelKey: 'draw.kind.subtract', icon: 'dot', command: 'SUBTRACT' },
  { id: 'INTERSECT', labelKey: 'draw.kind.intersect', icon: 'dot', command: 'INTERSECT' },
  { id: 'OUTERSHELL', labelKey: 'concept.tool.outer_shell', icon: 'dot', command: 'OUTERSHELL', hintKey: 'concept.tool.outer_shell.hint' },
  { id: 'TRIMSOLID', labelKey: 'concept.tool.trim_solid', icon: 'trim', command: 'TRIMSOLID', hintKey: 'concept.tool.trim_solid.hint' },
  { id: 'SPLITSOLID', labelKey: 'concept.tool.split_solid', icon: 'explode', command: 'SPLITSOLID', hintKey: 'concept.tool.split_solid.hint' },
]);

const TOOLS_OTHER = panel('concept.tools.other', 'concept.section.other', [
  { id: 'MAKE2D', labelKey: 'concept.tool.make2d', icon: 'viewTop', action: SHELL_ACTIONS.make2d, hintKey: 'concept.tool.make2d.hint' },
  { id: 'FOLLOWME', labelKey: 'concept.tool.follow_me', icon: 'spline', command: 'FOLLOWME', hintKey: 'concept.tool.follow_me.hint' },
  { id: 'LAYER', labelKey: 'layers.panel', icon: 'layers', command: 'LAYER' },
]);

/** The panel rows of Window > Default Tray, in the tray's own panel order. */
function conceptTrayPanelItems(): RibbonItem[] {
  return CONCEPT_TRAY.map(entry => ({
    id: conceptTrayMenuItemId(entry.id),
    labelKey: entry.titleKey,
    icon: 'palette',
    action: conceptTrayPanelAction(entry.id),
  }));
}

const WINDOW_DEFAULT_TRAY = panel('concept.window.default_tray', 'concept.tool.default_tray', [
  // The official Window > Default Tray submenu: Show/Hide Tray followed by one
  // checkable row per tray panel. Fifteen rows clear the shared submenu
  // threshold, so the panel renders as the Default Tray submenu parent rather
  // than an inline section. The panel list is the tray's own `CONCEPT_TRAY`
  // order and every row runs the real chrome-local visibility transition.
  { id: 'DEFAULTTRAY', labelKey: 'concept.tray.toggle', icon: 'palette', action: SHELL_ACTIONS.domainTray },
  ...conceptTrayPanelItems(),
]);

const WINDOW_TRAYS = panel('concept.window.trays', 'concept.section.trays', [
  // The official Window order after Default Tray: Manage Trays, then New Tray.
  // Both are chrome-local actions: Manage Trays opens its window, and New Tray
  // opens that window with the inline New Tray name form focused. Options,
  // Plugins and the diagnostics reports have one home in the shared File menu.
  { id: 'MANAGETRAYS', labelKey: 'concept.trays.manage', icon: 'palette', action: SHELL_ACTIONS.conceptManageTrays },
  { id: 'NEWTRAY', labelKey: 'concept.tool.new_tray', icon: 'palette', action: SHELL_ACTIONS.conceptNewTray },
]);

const WINDOW_PREFERENCES = panel('concept.window.preferences', 'concept.section.preferences', [
  // Model Info and Preferences follow the tray rows in the official order. Both
  // are chrome-local actions; the dialogs manage their own state and send no
  // router command.
  { id: 'MODELINFO', labelKey: 'concept.preferences.model_info', icon: 'info', action: SHELL_ACTIONS.conceptModelInfo },
  { id: 'PREFERENCES', labelKey: 'concept.preferences.menu_preferences', icon: 'settings', action: SHELL_ACTIONS.conceptPreferences },
]);

const WINDOW_SERVICES = panel('concept.window.services', 'concept.section.services', [
  // The 2026 Help documents two service entries between Preferences and the
  // component dialogs. Neither service has a host seam in this build, so both
  // rows are disabled with the shared neutral sentence.
  pending('WAREHOUSE3D', 'concept.tool.warehouse_3d', 'open'),
  pending('COLLABORATIONBAR', 'concept.tool.collaboration_bar', 'palette'),
]);

const WINDOW_COMPONENTS = panel('concept.window.components', 'concept.section.components', [
  pending('COMPONENTOPTIONS', 'concept.tool.component_options', 'settings'),
  // The bare `BATTMAN` selector opens the real Block Attribute Manager
  // (block definitions, tags, order and Apply through the one command funnel).
  // Component Options has no such backing surface and stays pending.
  {
    id: 'COMPONENTATTRIBUTES',
    labelKey: 'concept.tool.component_attributes',
    icon: 'properties',
    command: 'BATTMAN',
    hintKey: 'concept.tool.component_attributes.hint',
  },
]);

const WINDOW_PANELS = panel('concept.window.panels', 'concept.section.panels', [
  { id: 'MATERIALS', labelKey: 'concept.tool.materials', icon: 'palette', command: 'MATERIALS', hintKey: 'concept.tool.materials.hint' },
  { id: 'OUTLINER', labelKey: 'concept.tool.outliner', icon: 'layers', action: SHELL_ACTIONS.outliner },
]);

const EXTENSIONS = panel('concept.extensions.manage', 'concept.section.extensions', [
  // The shared Options dialog's Plugins page is the one real plugin manager in
  // this build. Its concept-specific action token opens that page without
  // duplicating the shared File > Plugins action in another menu.
  { id: 'EXTENSIONMANAGER', labelKey: 'concept.tool.extension_manager', icon: 'plugins', action: SHELL_ACTIONS.conceptExtensionManager },
  pending('EXTENSIONWAREHOUSE', 'concept.tool.extension_warehouse', 'open'),
]);

const HELP = panel('concept.help.about', 'concept.section.about', [
  // The in-app Help Center reads the real toolbar/menu command catalog and the
  // live shortcut bindings; it is a chrome-local action with no router command.
  { id: 'HELPCENTER', labelKey: 'concept.tool.help_center', icon: 'info', action: SHELL_ACTIONS.conceptHelp },
  { id: 'ABOUT', labelKey: 'file.about', icon: 'app', action: SHELL_ACTIONS.about },
  // The real Shortcuts editor lives on the Preferences window; this row opens
  // that window on its Shortcuts page through the shared preferences store.
  { id: 'SHORTCUTS', labelKey: 'concept.tool.shortcuts', icon: 'terminal', action: SHELL_ACTIONS.conceptShortcuts },
]);

/** The nine official top-level menus, in the documented order. */
export const CONCEPT_MENUS: readonly RibbonTab[] = Object.freeze([
  // The shared File panel is titled `ribbon.file`; using the same key here keeps
  // the menu from printing a redundant caption above its own rows.
  tab('file', 'ribbon.file', [FILE_PANEL, FILE_UTILITIES_PANEL, DOMAIN_PANEL]),
  tab('edit', 'concept.menu.edit', [EDIT_BASIC, EDIT_SELECTION, EDIT_GROUPS, EDIT_VISIBILITY, EDIT_CLEANUP]),
  tab('view', 'concept.menu.view', [VIEW_INTERFACE, VIEW_STANDARD, VIEW_DISPLAY]),
  tab('camera', 'concept.menu.camera', [CAMERA_NAVIGATE, VIEW_STANDARD, CAMERA_MORE]),
  tab('draw', 'concept.menu.draw', [DRAW_LINES, DRAW_SHAPES, DRAW_ARCS]),
  tab('tools', 'concept.menu.tools', [TOOLS_SELECT, TOOLS_MEASURE, TOOLS_MODIFY, TOOLS_ANNOTATE, TOOLS_SOLID, TOOLS_OTHER]),
  tab('window', 'concept.menu.window', [WINDOW_DEFAULT_TRAY, WINDOW_TRAYS, WINDOW_PREFERENCES, WINDOW_SERVICES, WINDOW_COMPONENTS, WINDOW_PANELS]),
  tab('extensions', 'concept.menu.extensions', [EXTENSIONS]),
  tab('help', 'concept.menu.help', [HELP]),
]);
