// The mechanical domain's top menu bar (SolidWorks-derived structure).
//
// SolidWorks puts a real menu bar **above** the CommandManager: File, Edit,
// View, Insert, Tools, Window, Help. The CommandManager band is the contextual
// surface, but the menu bar is where the reference keeps its exhaustive command
// lists and submenus, so a mechanical shell without one reads as a different
// application.
//
// The rows are the same `RibbonTab`/`RibbonPanel`/`RibbonItem` the ribbon uses,
// rendered by the shared `RibbonMenuBar`. Nothing here is a second dispatch
// path: a command token goes through the one admission (`runItem`), and a
// reference-only tool is a `RibbonPendingItem` that names the missing
// capability instead of hiding. Labels are our own catalog strings and glyphs
// our own line icons.
import type { RibbonItem, RibbonPanel, RibbonTab } from '../../ribbon/ribbon-model.ts';
import type { RibbonPendingItem } from '../../ribbon/ribbon-model.ts';
import { STANDARD_VIEWS } from '../../cad/view3d.ts';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';

function panel(id: string, titleKey: string, items: readonly RibbonItem[]): RibbonPanel {
  return Object.freeze({ id, titleKey, items: Object.freeze([...items]) });
}

function tab(id: string, labelKey: string, panels: readonly RibbonPanel[]): RibbonTab {
  return Object.freeze({ id, labelKey, panels: Object.freeze([...panels]) });
}

/** A reference tool this build cannot run; the row says so and is disabled. */
function pending(id: string, labelKey: string, icon: string, pendingKey: string): RibbonPendingItem {
  return { id, labelKey, icon, pendingKey };
}

const NO_KERNEL = 'mechanical.pending.kernel';
const NO_ASSEMBLY = 'mechanical.pending.assembly';
const NO_DRAWING = 'mechanical.pending.drawing';

/** The seven standard views, shared with the band (same typed IPC). */
function standardViewItems(): readonly RibbonItem[] {
  return STANDARD_VIEWS.map(entry => ({ ...entry }));
}

const FILE = panel('mechanical.menu.file', 'mechanical.section.file', [
  { id: 'mechanical.menu.new', labelKey: 'qat.new', icon: 'new', command: 'NEW' },
  { id: 'mechanical.menu.open', labelKey: 'file.open', icon: 'open', command: 'OPEN' },
  { id: 'mechanical.menu.save', labelKey: 'qat.save', icon: 'save', command: 'SAVE' },
  { id: 'mechanical.menu.export', labelKey: 'file.export', icon: 'export', command: 'EXPORT' },
  { id: 'mechanical.menu.plot', labelKey: 'file.plot', icon: 'printer', command: 'PLOT' },
  { id: 'mechanical.menu.close', labelKey: 'doctabs.close', icon: 'close', command: 'CLOSE' },
  { id: 'mechanical.menu.options', labelKey: 'file.options', icon: 'settings', action: SHELL_ACTIONS.options },
  { id: 'mechanical.menu.domain', labelKey: 'domain.switcher_label', icon: 'menu', action: SHELL_ACTIONS.domainSwitcher },
]);

const EDIT_CLIPBOARD = panel('mechanical.menu.edit_clipboard', 'mechanical.section.clipboard', [
  { id: 'mechanical.menu.undo', labelKey: 'menu.edit.undo', icon: 'undo', command: 'UNDO' },
  { id: 'mechanical.menu.redo', labelKey: 'menu.edit.redo', icon: 'redo', command: 'REDO' },
  { id: 'mechanical.menu.cut', labelKey: 'menu.clipboard.cut', icon: 'close', command: 'CUTCLIP' },
  { id: 'mechanical.menu.copy', labelKey: 'menu.clipboard.copy', icon: 'copy', command: 'COPYCLIP' },
  { id: 'mechanical.menu.paste', labelKey: 'menu.clipboard.paste', icon: 'copy', command: 'PASTECLIP' },
]);

const EDIT_SELECTION = panel('mechanical.menu.edit_selection', 'mechanical.section.selection', [
  { id: 'mechanical.menu.erase', labelKey: 'draw.kind.erase', icon: 'erase', command: 'ERASE' },
  { id: 'mechanical.menu.selectall', labelKey: 'selection.all', icon: 'selectAll', command: 'SELECTALL' },
]);

const VIEW_DISPLAY = panel('mechanical.menu.view_display', 'mechanical.panel.view_display', [
  { id: 'mechanical.menu.vscurrent', labelKey: 'draw.kind.vscurrent', icon: 'view', command: 'VSCURRENT' },
  { id: 'mechanical.menu.projection', labelKey: 'view.projection', icon: 'axes', command: 'PROJECTION' },
  { id: 'mechanical.menu.grid', labelKey: 'overlay.grid', icon: 'grid', command: 'GRID' },
  { id: 'mechanical.menu.clean', labelKey: 'status.clean_screen', icon: 'cleanScreen', action: SHELL_ACTIONS.cleanScreen },
  { id: 'mechanical.menu.tray', labelKey: 'domain.tray_toggle', icon: 'menu', action: SHELL_ACTIONS.domainTray },
]);

const VIEW_STANDARD = panel('mechanical.menu.view_standard', 'mechanical.panel.view_standard', standardViewItems());

const VIEW_ZOOM = panel('mechanical.menu.view_zoom', 'mechanical.section.navigate', [
  { id: 'mechanical.menu.fit', labelKey: 'toolbar.zoom_extents', icon: 'fit', command: 'FIT' },
  { id: 'mechanical.menu.zoomin', labelKey: 'toolbar.zoom_in', icon: 'zoomIn', command: 'ZOOMIN' },
  { id: 'mechanical.menu.zoomout', labelKey: 'toolbar.zoom_out', icon: 'zoomOut', command: 'ZOOMOUT' },
  { id: 'mechanical.menu.viewback', labelKey: 'toolbar.zoom_previous', icon: 'zoomPrevious', command: 'VIEWBACK' },
  { id: 'mechanical.menu.orbit', labelKey: 'view.orbit_label', icon: 'orbit', command: 'ORBIT' },
  { id: 'mechanical.menu.pan', labelKey: 'toolbar.pan', icon: 'pan', command: 'PAN' },
]);

const INSERT_SKETCH = panel('mechanical.menu.insert_sketch', 'mechanical.panel.sketch_draw', [
  { id: 'mechanical.menu.line', labelKey: 'draw.kind.line', icon: 'line', command: 'LINE' },
  { id: 'mechanical.menu.rectang', labelKey: 'draw.kind.rectang', icon: 'rectang', command: 'RECTANG' },
  { id: 'mechanical.menu.circle', labelKey: 'draw.kind.circle', icon: 'circle', command: 'CIRCLE' },
  { id: 'mechanical.menu.arc', labelKey: 'draw.kind.arc', icon: 'arc', command: 'ARC' },
  { id: 'mechanical.menu.spline', labelKey: 'draw.kind.spline', icon: 'spline', command: 'SPLINE' },
  pending('mechanical.menu.slot', 'mechanical.item.slot', 'rectang', NO_KERNEL),
  { id: 'mechanical.menu.smart_dimension', labelKey: 'mechanical.item.smart_dimension', icon: 'dimlinear', command: 'DIMCONSTRAINT' },
]);

const INSERT_FEATURE = panel('mechanical.menu.insert_feature', 'mechanical.panel.feature_base', [
  { id: 'mechanical.menu.extrude', labelKey: 'draw.kind.extrude', icon: 'pushPull', command: 'EXTRUDE' },
  { id: 'mechanical.menu.subtract', labelKey: 'draw.kind.subtract', icon: 'dot', command: 'SUBTRACT' },
  { id: 'mechanical.menu.union', labelKey: 'draw.kind.union', icon: 'dot', command: 'UNION' },
  { id: 'mechanical.menu.intersect', labelKey: 'draw.kind.intersect', icon: 'dot', command: 'INTERSECT' },
  { id: 'mechanical.menu.chamferedge', labelKey: 'draw.kind.chamferedge', icon: 'chamfer', command: 'CHAMFEREDGE' },
  { id: 'mechanical.menu.filletedge', labelKey: 'draw.kind.filletedge', icon: 'fillet', command: 'FILLETEDGE', hintKey: 'draw.kind.filletedge.hint' },
  { id: 'mechanical.menu.extrudecut', labelKey: 'draw.kind.extrudecut', icon: 'trim', command: 'EXTRUDECUT' },
  { id: 'mechanical.menu.shell', labelKey: 'draw.kind.shell', icon: 'offset', command: 'SHELLBOX' },
  { id: 'mechanical.menu.revolve', labelKey: 'draw.kind.revolve', icon: 'rotate', command: 'REVOLVE', hintKey: 'draw.kind.revolve.hint' },
  { id: 'mechanical.menu.sweep', labelKey: 'mechanical.item.sweep', icon: 'spline', command: 'SWEEP', hintKey: 'mechanical.item.sweep.hint' },
  { id: 'mechanical.menu.loft', labelKey: 'mechanical.item.loft', icon: 'polyline', command: 'LOFT', hintKey: 'mechanical.item.loft.hint' },
]);

const INSERT_REFERENCE = panel('mechanical.menu.insert_reference', 'mechanical.panel.feature_reference', [
  { id: 'mechanical.menu.datum_plane', labelKey: 'mechanical.item.datum_plane', icon: 'axes', command: 'DATUMPLANE', hintKey: 'mechanical.item.datum_plane.hint' },
  { id: 'mechanical.menu.datum_axis', labelKey: 'mechanical.item.datum_axis', icon: 'axes', command: 'DATUMAXIS', hintKey: 'mechanical.item.datum_axis.hint' },
  { id: 'mechanical.menu.block', labelKey: 'draw.kind.blockdefine', icon: 'copy', command: 'BLOCK' },
  { id: 'mechanical.menu.insert_block', labelKey: 'draw.kind.insertblock', icon: 'copy', command: 'INSERT' },
]);

const INSERT_ANNOTATE = panel('mechanical.menu.insert_annotate', 'mechanical.panel.drawing_annotate', [
  { id: 'mechanical.menu.dimlinear', labelKey: 'draw.kind.dimlinear', icon: 'dimlinear', command: 'DIMLINEAR' },
  { id: 'mechanical.menu.dimaligned', labelKey: 'draw.kind.dimaligned', icon: 'dimaligned', command: 'DIMALIGNED' },
  { id: 'mechanical.menu.dimradius', labelKey: 'draw.kind.dimradius', icon: 'dimradius', command: 'DIMRADIUS' },
  { id: 'mechanical.menu.text', labelKey: 'draw.kind.text', icon: 'text', command: 'TEXT' },
  { id: 'mechanical.menu.mtext', labelKey: 'draw.kind.mtext', icon: 'mtext', command: 'MTEXT' },
  { id: 'mechanical.menu.qleader', labelKey: 'draw.kind.qleader', icon: 'pencil', command: 'QLEADER' },
  pending('mechanical.menu.model_view', 'mechanical.item.model_view', 'view', NO_DRAWING),
]);

const TOOLS_EVALUATE = panel('mechanical.menu.tools_evaluate', 'mechanical.panel.evaluate_measure', [
  { id: 'mechanical.menu.massprop', labelKey: 'draw.kind.massprop', icon: 'properties', command: 'MASSPROP' },
  { id: 'mechanical.menu.dist', labelKey: 'measure.kind.distance', icon: 'distance', command: 'DIST' },
  { id: 'mechanical.menu.area', labelKey: 'measure.kind.area', icon: 'area', command: 'AREA' },
  { id: 'mechanical.menu.measuregeom', labelKey: 'measure.kind.measuregeom', icon: 'angle', command: 'MEASUREGEOM' },
  { id: 'mechanical.menu.section_props', labelKey: 'mechanical.item.section_props', icon: 'area', command: 'SECTIONPROPS', hintKey: 'mechanical.item.section_props.hint' },
]);

const TOOLS_MANAGE = panel('mechanical.menu.tools_manage', 'mechanical.section.manage', [
  { id: 'mechanical.menu.parameters', labelKey: 'parameters.open', icon: 'properties', action: SHELL_ACTIONS.parameters },
  { id: 'mechanical.menu.properties', labelKey: 'properties.panel', icon: 'properties', action: SHELL_ACTIONS.properties },
  { id: 'mechanical.menu.layer', labelKey: 'layers.panel', icon: 'layers', command: 'LAYER' },
  { id: 'mechanical.menu.dimstyle', labelKey: 'draw.kind.dimstyle', icon: 'dimlinear', command: 'DIMSTYLE' },
  { id: 'mechanical.menu.options', labelKey: 'file.options', icon: 'settings', action: SHELL_ACTIONS.options },
  { id: 'mechanical.menu.material', labelKey: 'mechanical.item.material', icon: 'palette', command: 'MATERIALS' },
  { id: 'mechanical.menu.appearance', labelKey: 'mechanical.item.appearance', icon: 'palette', command: 'MATERIALS' },
]);

const TOOLS_INQUIRY = panel('mechanical.menu.tools_inquiry', 'mechanical.panel.options_inquiry', [
  { id: 'mechanical.menu.status', labelKey: 'draw.kind.status', icon: 'info', command: 'STATUS' },
  { id: 'mechanical.menu.audit', labelKey: 'audit.title', icon: 'diagnostics', command: 'AUDIT' },
  { id: 'mechanical.menu.purge', labelKey: 'draw.kind.purge', icon: 'erase', command: 'PURGE' },
  { id: 'mechanical.menu.interference', labelKey: 'mechanical.item.interference', icon: 'check', command: 'INTERFERENCECHECK', hintKey: 'mechanical.item.interference.hint' },
]);

const WINDOW_DOCUMENT = panel('mechanical.menu.window_document', 'mechanical.section.window', [
  { id: 'mechanical.menu.window_close', labelKey: 'doctabs.close', icon: 'close', command: 'CLOSE' },
  { id: 'mechanical.menu.window_fileinfo', labelKey: 'fileinfo.title', icon: 'info', action: SHELL_ACTIONS.fileinfo },
  { id: 'mechanical.menu.window_properties', labelKey: 'properties.panel', icon: 'properties', action: SHELL_ACTIONS.properties },
  { id: 'mechanical.menu.window_tray', labelKey: 'domain.tray_toggle', icon: 'menu', action: SHELL_ACTIONS.domainTray },
]);

const HELP_APP = panel('mechanical.menu.help_app', 'mechanical.section.help', [
  { id: 'mechanical.menu.fileinfo', labelKey: 'fileinfo.title', icon: 'info', action: SHELL_ACTIONS.fileinfo },
  { id: 'mechanical.menu.diagnostics', labelKey: 'diagnostics.open', icon: 'diagnostics', action: SHELL_ACTIONS.diagnostics },
  { id: 'mechanical.menu.about', labelKey: 'file.about', icon: 'info', action: SHELL_ACTIONS.about },
]);

/** The seven top-level menus, in the reference order. */
export const MECHANICAL_MENU: readonly RibbonTab[] = Object.freeze([
  tab('mechanical.menu.file', 'mechanical.menu.file', [FILE]),
  tab('mechanical.menu.edit', 'mechanical.menu.edit', [EDIT_CLIPBOARD, EDIT_SELECTION]),
  tab('mechanical.menu.view', 'mechanical.menu.view', [VIEW_DISPLAY, VIEW_STANDARD, VIEW_ZOOM]),
  tab('mechanical.menu.insert', 'mechanical.menu.insert', [INSERT_SKETCH, INSERT_FEATURE, INSERT_REFERENCE, INSERT_ANNOTATE]),
  tab('mechanical.menu.tools', 'mechanical.menu.tools', [TOOLS_EVALUATE, TOOLS_MANAGE, TOOLS_INQUIRY]),
  tab('mechanical.menu.window', 'mechanical.menu.window', [WINDOW_DOCUMENT]),
  tab('mechanical.menu.help', 'mechanical.menu.help', [HELP_APP]),
]);
