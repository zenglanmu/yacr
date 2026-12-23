// SketchUp Large Tool Set, grouped the way the official "Toolbars" page groups
// the same tools (Getting Started, Drawing, Edit, Construction, Camera, Views,
// Solid Tools, Standard). The column is icon-only like the reference; each cell
// carries the shared command item and its own refusal sentence.
//
// Tools with no kernel operation remain labelled `pending`: they are visible so
// the reference layout is honest, but they never claim to run.
import type { RibbonCommandItem, RibbonItem, RibbonPanel } from '../../ribbon/ribbon-model.ts';
import type { RibbonPendingItem } from '../../ribbon/ribbon-model.ts';
import type { CadTool } from '../../cad/cad-status.ts';
import { STANDARD_VIEWS } from '../../cad/view3d.ts';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';
import { VIEW_NAVIGATE_PANEL, VIEW_ZOOM_WINDOW_ITEM } from '../../ribbon/panel-items.ts';
import { SECTION_PLANE_ITEM } from './section-menu.ts';

/** The id of the Select tool, shared by the top bar and the left tool column. */
export const CONCEPT_SELECT_ID = 'concept.select';

/** The Select state's shared shell action (handled by `runItem`). */
export const CONCEPT_SELECT_ACTION = SHELL_ACTIONS.select;

/** Tool glyph size in CSS px, measured from the reference cells (31px cell). */
export const CONCEPT_TOOL_ICON_PX = 20;

/** The large-icon preference swaps the glyph box up one step. */
export const CONCEPT_TOOL_ICON_PX_LARGE = 24;

function group(id: string, titleKey: string, items: readonly RibbonItem[]): RibbonPanel {
  return Object.freeze({ id, titleKey, items: Object.freeze([...items]) });
}

function pending(id: string, labelKey: string, icon: string): RibbonPendingItem {
  return { id, labelKey, icon, pendingKey: 'concept.pending.kernel' };
}

const SELECT: RibbonItem = {
  id: CONCEPT_SELECT_ID,
  labelKey: 'concept.tool.select',
  icon: 'select',
  hintKey: 'concept.tool.select.hint',
  action: CONCEPT_SELECT_ACTION,
};

/**
 * The Getting Started top bar's Search button. Search is not a tool: this row
 * lives only in `CONCEPT_TOP_TOOLBAR` and focuses the existing title-bar
 * InfoCenter field through a chrome-local shell action, so it stays out of the
 * left tool column, the command catalog and the shortcut editor.
 */
export const CONCEPT_TOP_SEARCH_ID = 'concept.search';

const TOP_SEARCH: RibbonItem = {
  id: CONCEPT_TOP_SEARCH_ID,
  labelKey: 'infocenter.search_label',
  icon: 'search',
  action: SHELL_ACTIONS.conceptSearch,
};

/**
 * The Getting Started top bar's trailing Extension Manager button. Like
 * Search it is a top-bar-only action: it opens the shared Options dialog on
 * its Plugins page through the same chrome-local token the Extensions menu
 * uses, so it stays out of the left tool column, the command catalog and the
 * shortcut editor.
 */
export const CONCEPT_TOP_EXTENSIONS_ID = 'concept.extensions';

const TOP_EXTENSIONS: RibbonItem = {
  id: CONCEPT_TOP_EXTENSIONS_ID,
  labelKey: 'concept.tool.extension_manager',
  icon: 'plugins',
  action: SHELL_ACTIONS.conceptExtensionManager,
};

/**
 * The three service entries the reference Getting Started bar shows between
 * the navigation run and Extension Manager. None has a host seam in this
 * build, so all three are disabled `RibbonPendingItem` rows with the neutral
 * "unavailable in this version" sentence and no dispatch token. The two
 * warehouse rows are the exact items the Window services and Extensions menus
 * carry; the layout-delivery row is top-bar-only because the real `LAYOUT`
 * command is the drawing-sheet table, not an external page handoff. They stay
 * out of the left tool column, the command catalog, the shortcut table and
 * Help Center.
 */
export const CONCEPT_WAREHOUSE_3D_ID = 'WAREHOUSE3D';
export const CONCEPT_EXTENSION_WAREHOUSE_ID = 'EXTENSIONWAREHOUSE';
export const CONCEPT_LAYOUT_APP_ID = 'LAYOUT_APP';

export const CONCEPT_WAREHOUSE_3D_ITEM: RibbonPendingItem = Object.freeze({
  id: CONCEPT_WAREHOUSE_3D_ID,
  labelKey: 'concept.tool.warehouse_3d',
  icon: 'open',
  pendingKey: 'concept.pending.kernel',
});

export const CONCEPT_EXTENSION_WAREHOUSE_ITEM: RibbonPendingItem = Object.freeze({
  id: CONCEPT_EXTENSION_WAREHOUSE_ID,
  labelKey: 'concept.tool.extension_warehouse',
  icon: 'open',
  pendingKey: 'concept.pending.kernel',
});

export const CONCEPT_LAYOUT_APP_ITEM: RibbonPendingItem = Object.freeze({
  id: CONCEPT_LAYOUT_APP_ID,
  labelKey: 'concept.tool.layout_app',
  icon: 'drawing',
  pendingKey: 'concept.pending.kernel',
});

/**
 * The id of the one shared `ZOOM WINDOW` item (`VIEW_ZOOM_WINDOW_ITEM`). The
 * View navigate panel, the View menu, the Large Tool Set camera group and the
 * Getting Started top bar all reuse that exact item (label, icon, hint and
 * command) rather than defining a second row: `ZOOM WINDOW` is the typed
 * argument form of the existing `ZOOM` selector and travels as one full
 * command line through the shared admission and dispatch funnel.
 */
export const CONCEPT_TOP_ZOOM_WINDOW_ID = 'ZOOM WINDOW';

// Official 2026 Getting Started toolbar splits (Toolbars Help, "Getting
// Started"): Line carries Freehand, Arc carries the other arc construction
// modes, and Rectangle carries Rotated Rectangle. Every row is one of the real
// commands the host already admits — there is no Lasso row on Select because
// this build has no Lasso selection tool, and no polygon/circle split beyond
// the shared ribbon variants (CIRCLE_ITEM/POLYGON_ITEM).
const ERASE: RibbonItem = { id: 'ERASE', labelKey: 'concept.tool.eraser', icon: 'erase', command: 'ERASE' };

const LINE_BASE: RibbonCommandItem = {
  id: 'LINE',
  labelKey: 'draw.kind.line',
  icon: 'line',
  command: 'LINE',
};
const FREEHAND: RibbonCommandItem = {
  id: 'FREEHAND',
  labelKey: 'concept.tool.freehand',
  icon: 'spline',
  command: 'SKETCH',
  hintKey: 'concept.tool.freehand.hint',
};
const LINE: RibbonItem = {
  ...LINE_BASE,
  variants: Object.freeze([LINE_BASE, FREEHAND]),
};

const ARC_BASE: RibbonCommandItem = {
  id: 'ARC',
  labelKey: 'draw.kind.arc',
  icon: 'arc',
  command: 'ARC',
};
const ARC2POINT: RibbonCommandItem = {
  id: 'ARC2POINT',
  labelKey: 'concept.tool.arc_2point',
  icon: 'arc',
  command: 'ARC2POINT',
};
const ARC3POINT: RibbonCommandItem = {
  id: 'ARC3POINT',
  labelKey: 'concept.tool.arc_3point',
  icon: 'arc',
  command: 'ARC',
};
const PIE: RibbonCommandItem = {
  id: 'PIE',
  labelKey: 'concept.tool.pie',
  icon: 'circle',
  command: 'PIE',
  hintKey: 'draw.kind.pie.hint',
};
const ARC: RibbonItem = {
  ...ARC_BASE,
  variants: Object.freeze([ARC_BASE, ARC2POINT, ARC3POINT, PIE]),
};

const RECTANG_BASE: RibbonCommandItem = {
  id: 'RECTANG',
  labelKey: 'draw.kind.rectang',
  icon: 'rectang',
  command: 'RECTANG',
};
const RECTANGROTATED: RibbonCommandItem = {
  id: 'RECTANGROTATED',
  labelKey: 'concept.tool.rotated_rectangle',
  icon: 'rectang',
  command: 'RECTANGROTATED',
  hintKey: 'draw.kind.rectangrotated.hint',
};
const RECTANG: RibbonItem = {
  ...RECTANG_BASE,
  variants: Object.freeze([RECTANG_BASE, RECTANGROTATED]),
};

// Circle and Polygon are separate Drawing tools in this build. The shared
// AutoCAD split buttons (`CIRCLE_ITEM`/`POLYGON_ITEM`) carry 2P/3P/D and
// circumscribed construction modes that are not SketchUp toolbar variants; the
// concept column keeps the plain one-command tools so no non-SketchUp dropdown
// appears here.
const CIRCLE: RibbonItem = {
  id: 'CIRCLE',
  labelKey: 'draw.kind.circle',
  icon: 'circle',
  command: 'CIRCLE',
};
const POLYGON: RibbonItem = {
  id: 'POLYGON',
  labelKey: 'draw.kind.polygon',
  icon: 'polygon',
  command: 'POLYGON',
};

const GETTING_STARTED = group('concept.getting_started', 'concept.toolbar.getting_started', [
  SELECT,
  ERASE,
  LINE,
  ARC,
  RECTANG,
  { id: 'OFFSET', labelKey: 'draw.kind.offset', icon: 'offset', command: 'OFFSET' },
  { id: 'MOVE', labelKey: 'draw.kind.move', icon: 'move', command: 'MOVE' },
  { id: 'ROTATE', labelKey: 'draw.kind.rotate', icon: 'rotate', command: 'ROTATE' },
  { id: 'SCALE', labelKey: 'draw.kind.scale', icon: 'scale', command: 'SCALE' },
  { id: 'MIRROR', labelKey: 'draw.kind.mirror', icon: 'mirror', command: 'MIRROR' },
  { id: 'DIST', labelKey: 'concept.tool.tape_measure', icon: 'distance', command: 'DIST' },
  { id: 'MATERIALS', labelKey: 'concept.tool.paint_bucket', icon: 'palette', command: 'MATERIALS', hintKey: 'concept.tool.paint_bucket.hint' },
  { id: 'ORBIT', labelKey: 'concept.tool.orbit', icon: 'orbit', command: 'ORBIT' },
  { id: 'PAN', labelKey: 'toolbar.pan', icon: 'pan', command: 'PAN' },
  { id: 'FIT', labelKey: 'concept.tool.zoom_extents', icon: 'fit', command: 'FIT' },
]);

const DRAWING = group('concept.drawing', 'concept.toolbar.drawing', [
  LINE,
  FREEHAND,
  RECTANG,
  RECTANGROTATED,
  CIRCLE,
  POLYGON,
  ARC,
  ARC2POINT,
  ARC3POINT,
  PIE,
]);

const EDIT = group('concept.edit', 'concept.toolbar.edit', [
  { id: 'MOVE', labelKey: 'draw.kind.move', icon: 'move', command: 'MOVE' },
  { id: 'PRESSPULL', labelKey: 'concept.tool.push_pull', icon: 'pushPull', command: 'PRESSPULL', hintKey: 'concept.tool.push_pull.hint' },
  { id: 'ROTATE', labelKey: 'draw.kind.rotate', icon: 'rotate', command: 'ROTATE' },
  { id: 'FOLLOWME', labelKey: 'concept.tool.follow_me', icon: 'spline', command: 'FOLLOWME', hintKey: 'concept.tool.follow_me.hint' },
  { id: 'SCALE', labelKey: 'draw.kind.scale', icon: 'scale', command: 'SCALE' },
  { id: 'MIRROR', labelKey: 'draw.kind.mirror', icon: 'mirror', command: 'MIRROR' },
  { id: 'OFFSET', labelKey: 'draw.kind.offset', icon: 'offset', command: 'OFFSET' },
]);

const CONSTRUCTION = group('concept.construction', 'concept.toolbar.construction', [
  { id: 'DIST', labelKey: 'concept.tool.tape_measure', icon: 'distance', command: 'DIST' },
  { id: 'DIMLINEAR', labelKey: 'draw.kind.dimlinear', icon: 'dimlinear', command: 'DIMLINEAR' },
  { id: 'PROTRACTOR', labelKey: 'concept.tool.protractor', icon: 'angle', command: 'PROTRACTOR', hintKey: 'concept.tool.protractor.hint' },
  { id: 'TEXT', labelKey: 'draw.kind.text', icon: 'text', command: 'TEXT' },
  { id: 'UCS', labelKey: 'concept.tool.axes', icon: 'axes', command: 'UCS' },
  { id: 'TEXT3D', labelKey: 'concept.tool.text3d', icon: 'pushPull', command: 'TEXT3D', hintKey: 'concept.tool.text3d.hint' },
]);

const CAMERA = group('concept.camera', 'concept.toolbar.camera', [
  { id: 'ORBIT', labelKey: 'concept.tool.orbit', icon: 'orbit', command: 'ORBIT' },
  { id: 'PAN', labelKey: 'toolbar.pan', icon: 'pan', command: 'PAN' },
  { id: 'ZOOMIN', labelKey: 'concept.tool.zoom_in', icon: 'zoomIn', command: 'ZOOMIN' },
  { id: 'ZOOMOUT', labelKey: 'concept.tool.zoom_out', icon: 'zoomOut', command: 'ZOOMOUT' },
  VIEW_ZOOM_WINDOW_ITEM,
  { id: 'FIT', labelKey: 'concept.tool.zoom_extents', icon: 'fit', command: 'FIT' },
  { id: 'VIEWBACK', labelKey: 'toolbar.zoom_previous', icon: 'zoomPrevious', command: 'VIEWBACK' },
  { id: 'CAMERA', labelKey: 'concept.tool.position_camera', icon: 'view', command: 'CAMERA', hintKey: 'concept.tool.position_camera.hint' },
  { id: 'WALK', labelKey: 'concept.tool.walk', icon: 'pan', command: 'WALK', hintKey: 'concept.tool.walk.hint' },
  { id: 'LOOKAROUND', labelKey: 'concept.tool.look_around', icon: 'eye', command: 'LOOKAROUND', hintKey: 'concept.tool.look_around.hint' },
  // The official Large Tool Set ends its camera/view run with Section Plane; the
  // row is the same shared View > Display item (parent toggle plus variants).
  SECTION_PLANE_ITEM,
]);

const VIEWS = group('concept.views', 'concept.toolbar.views', STANDARD_VIEWS.map(entry => ({ ...entry })));

const SOLID = group('concept.solid', 'concept.toolbar.solid', [
  { id: 'UNION', labelKey: 'draw.kind.union', icon: 'dot', command: 'UNION' },
  { id: 'SUBTRACT', labelKey: 'draw.kind.subtract', icon: 'dot', command: 'SUBTRACT' },
  { id: 'INTERSECT', labelKey: 'draw.kind.intersect', icon: 'dot', command: 'INTERSECT' },
  { id: 'OUTERSHELL', labelKey: 'concept.tool.outer_shell', icon: 'dot', command: 'OUTERSHELL', hintKey: 'concept.tool.outer_shell.hint' },
  { id: 'TRIMSOLID', labelKey: 'concept.tool.trim_solid', icon: 'trim', command: 'TRIMSOLID', hintKey: 'concept.tool.trim_solid.hint' },
  { id: 'SPLITSOLID', labelKey: 'concept.tool.split_solid', icon: 'explode', command: 'SPLITSOLID', hintKey: 'concept.tool.split_solid.hint' },
]);

const STANDARD = group('concept.standard', 'concept.toolbar.standard', [
  { id: 'NEW', labelKey: 'qat.new', icon: 'new', command: 'NEW' },
  { id: 'OPEN', labelKey: 'file.open', icon: 'open', command: 'OPEN' },
  { id: 'SAVE', labelKey: 'qat.save', icon: 'save', command: 'SAVE' },
  { id: 'CUT', labelKey: 'menu.clipboard.cut', icon: 'cut', command: 'CUTCLIP' },
  { id: 'COPY', labelKey: 'menu.clipboard.copy', icon: 'copy', command: 'COPYCLIP' },
  { id: 'PASTE', labelKey: 'menu.clipboard.paste', icon: 'paste', command: 'PASTECLIP' },
  ERASE,
  { id: 'UNDO', labelKey: 'menu.edit.undo', icon: 'undo', command: 'UNDO' },
  { id: 'REDO', labelKey: 'menu.edit.redo', icon: 'redo', command: 'REDO' },
  { id: 'PLOT', labelKey: 'file.plot', icon: 'printer', command: 'PLOT' },
  { id: 'TOOLBAR', labelKey: 'draw.kind.toolbar', icon: 'menu', command: 'TOOLBAR' },
]);

/** The column, top to bottom: the official toolbar groups in documented order. */
export const CONCEPT_TOOLBAR: readonly RibbonPanel[] = Object.freeze([
  GETTING_STARTED,
  DRAWING,
  EDIT,
  CONSTRUCTION,
  CAMERA,
  VIEWS,
  SOLID,
  STANDARD,
]);

/**
 * One run of the Getting Started top bar. Separators live between the runs;
 * the runs themselves are presentation groups, not preference toggles.
 */
export interface ConceptTopToolbarGroup {
  readonly id: string;
  readonly items: readonly RibbonItem[];
}

function toolbarItem(groupId: string, itemId: string): RibbonItem {
  const group = CONCEPT_TOOLBAR.find(entry => entry.id === groupId);
  const item = group?.items.find(entry => entry.id === itemId);
  if (!item) throw new Error(`concept toolbar: missing ${groupId}/${itemId}`);
  return item;
}

function viewNavigateItem(itemId: string): RibbonItem {
  const item = VIEW_NAVIGATE_PANEL.items.find(entry => entry.id === itemId);
  if (!item) throw new Error(`concept toolbar: missing View navigate ${itemId}`);
  return item;
}

function topGroup(id: string, items: readonly RibbonItem[]): ConceptTopToolbarGroup {
  return Object.freeze({ id, items: Object.freeze([...items]) });
}

/**
 * The desktop Getting Started top bar: the official tool order and grouping,
 * resolved against the real toolbar items (never a second command table). The
 * leading Search and trailing Extension Manager rows are the two top-bar-only
 * actions: Search focuses the shared InfoCenter field and Extension Manager
 * opens the real Plugins page, neither runs a tool.
 *
 * Zoom Window is the shared View navigate item: the same row the View menu
 * and the Large Tool Set camera group use, so it rides the shared
 * `ZOOM WINDOW` admission and still stays out of the display catalog (the
 * command is an argument form of the `ZOOM` selector).
 *
 * The services run (3D Warehouse, Extension Warehouse, Layout delivery) sits
 * between the navigation run and the live Extension Manager row. All three
 * service rows are disabled pending items with the neutral unavailable
 * sentence: they are visible for layout parity and never run anything.
 *
 * Search | Select | Erase, Line, Arc, Rectangle | Push/Pull, Offset, Move,
 * Rotate, Scale, Mirror | Tape Measure, Paint Bucket | Orbit, Pan, Zoom In,
 * Zoom Out, Zoom Window, Zoom Extents | 3D Warehouse, Extension Warehouse,
 * Layout delivery | Extension Manager.
 */
export const CONCEPT_TOP_TOOLBAR: readonly ConceptTopToolbarGroup[] = Object.freeze([
  topGroup('search', [TOP_SEARCH]),
  topGroup('select', [
    toolbarItem('concept.getting_started', CONCEPT_SELECT_ID),
  ]),
  topGroup('draw', [
    toolbarItem('concept.getting_started', 'ERASE'),
    toolbarItem('concept.getting_started', 'LINE'),
    toolbarItem('concept.getting_started', 'ARC'),
    toolbarItem('concept.getting_started', 'RECTANG'),
  ]),
  topGroup('edit', [
    toolbarItem('concept.edit', 'PRESSPULL'),
    toolbarItem('concept.edit', 'OFFSET'),
    toolbarItem('concept.edit', 'MOVE'),
    toolbarItem('concept.edit', 'ROTATE'),
    toolbarItem('concept.edit', 'SCALE'),
    toolbarItem('concept.edit', 'MIRROR'),
  ]),
  topGroup('measure', [
    toolbarItem('concept.construction', 'DIST'),
    toolbarItem('concept.getting_started', 'MATERIALS'),
  ]),
  topGroup('navigate', [
    toolbarItem('concept.camera', 'ORBIT'),
    toolbarItem('concept.camera', 'PAN'),
    toolbarItem('concept.camera', 'ZOOMIN'),
    toolbarItem('concept.camera', 'ZOOMOUT'),
    viewNavigateItem(CONCEPT_TOP_ZOOM_WINDOW_ID),
    toolbarItem('concept.camera', 'FIT'),
  ]),
  topGroup('services', [
    CONCEPT_WAREHOUSE_3D_ITEM,
    CONCEPT_EXTENSION_WAREHOUSE_ITEM,
    CONCEPT_LAYOUT_APP_ITEM,
  ]),
  topGroup('extensions', [TOP_EXTENSIONS]),
]);

/**
 * The real `cad_status.tool.key` each concept toolbar command starts, keyed by
 * its canonical command token. Only commands the host routes to an interactive
 * capture appear here; instant commands (Erase, Paint, file/clipboard/view and
 * solid operators) and command-less rows stay absent. Keys mirror the host
 * routing table (`cad-ui-core/session/commands/routing.rs`) and the draw kind
 * key (`draw.<kind>` / `measure.<kind>`).
 */
export const CONCEPT_COMMAND_TOOL_KEYS: Readonly<Record<string, string>> = Object.freeze({
  ARC: 'draw.arc',
  ARC2POINT: 'draw.arc2point',
  CAMERA: 'draw.positioncamera',
  CIRCLE: 'draw.circle',
  DIMLINEAR: 'draw.dimlinear',
  DIST: 'measure.distance',
  FOLLOWME: 'draw.followme',
  LINE: 'draw.line',
  LOOKAROUND: 'draw.lookaround',
  MIRROR: 'draw.mirror',
  MOVE: 'draw.move',
  OFFSET: 'draw.offset',
  PASTECLIP: 'draw.pasteclip',
  PIE: 'draw.pie',
  POLYGON: 'draw.polygon',
  PRESSPULL: 'draw.presspull',
  PROTRACTOR: 'measure.protractor',
  RECTANG: 'draw.rectang',
  RECTANGROTATED: 'draw.rectangrotated',
  ROTATE: 'draw.rotate',
  SCALE: 'draw.scale',
  SKETCH: 'draw.freehand',
  TEXT: 'draw.text',
  WALK: 'draw.walk',
});

/** The real active-tool key for one toolbar command token, or `null`. */
export function conceptToolKeyForCommand(command: unknown): string | null {
  if (typeof command !== 'string') return null;
  const token = command.trim().toUpperCase();
  if (token.length === 0) return null;
  return CONCEPT_COMMAND_TOOL_KEYS[token] ?? null;
}

function itemCommandToken(item: RibbonItem): string | null {
  if (!('command' in item) || typeof item.command !== 'string') return null;
  const token = item.command.trim().toUpperCase();
  return token.length === 0 ? null : token;
}

/**
 * Whether a concept toolbar row is the tool the host reports active.
 *
 * Select is the idle pointer state: it is active exactly when no tool object
 * is reported (the existing chrome rule). Every other row lights up only when
 * its own real command token maps to the reported `cad_status.tool.key`; a
 * pending row, a variant parent whose command differs, a standard view and an
 * unknown or empty tool key stay dark.
 */
export function conceptItemActive(
  item: RibbonItem,
  tool: Pick<CadTool, 'key'> | null | undefined,
): boolean {
  if (item.id === CONCEPT_SELECT_ID) return tool === null || tool === undefined;
  const command = itemCommandToken(item);
  const toolKey = tool !== null && tool !== undefined && typeof tool.key === 'string'
    ? tool.key.trim()
    : '';
  if (command === null || toolKey.length === 0) return false;
  return conceptToolKeyForCommand(command) === toolKey;
}

/**
 * Tool-tooltip copy: `Line (L)` when the command has a live binding, with the
 * item's own hint after an em dash when one exists; without a binding the
 * existing hint-or-label title stays unchanged.
 */
export function conceptToolTooltip(
  label: string,
  shortcut: string | null,
  hint?: string,
): string {
  if (shortcut === null) return hint ?? label;
  const titled = `${label} (${shortcut})`;
  return hint ? `${titled} — ${hint}` : titled;
}

/**
 * Whether one registered left-column group is hidden by the toolbar
 * preferences. `concept.getting_started` follows the `gettingStarted`
 * top-bar toggle; every other group matches its own id.
 */
export function conceptToolbarGroupHidden(groupId: string, hidden: readonly string[]): boolean {
  if (groupId === 'concept.getting_started') return hidden.includes('gettingStarted');
  return hidden.includes(groupId);
}
