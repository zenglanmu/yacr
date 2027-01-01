// The ribbon's dispatch vocabularies: shell actions and palette carriers.
//
// Split out of `ribbon-model.ts` so the panel catalog can name an action without
// importing the model back (which would make `ribbon-model` <-> `tabs` a runtime
// cycle). Values are unchanged; the model re-exports them for existing readers.

/** Shell actions that never touch the CAD protocol. */
export const SHELL_ACTIONS = Object.freeze({
  fileinfo: 'fileinfo',
  diagnostics: 'diagnostics',
  cleanScreen: 'cleanScreen',
  commandLine: 'commandLine',
  language: 'language',
  about: 'about',
  /**
   * Toggles the mechanical Help Center window (a searchable command
   * reference). Chrome-local like the palettes: the window reads the real
   * ribbon/menu catalog and runs rows through the shared shell, so there is no
   * router command and no host payload.
   */
  helpCenter: 'helpCenter',
  // Opens the Options dialog: a host-owned window like About, so it is an
  // `action` token and never a router command (`OPTIONS` has no Rust command;
  // the command line intercepts it locally).
  options: 'options',
  // Opens the Options dialog on its Plugins page. This is the direct entry a
  // user looks for in the File tab: the page exists, but a plain Options open
  // always starts on the first settings tab. Like Options it is a shell action
  // with no router command and no host payload; the tab handoff is chrome-local
  // (`options.ts`'s pending-tab slot).
  plugins: 'plugins',
  // Toggles the properties palette window. Like OPTIONS it is chrome-local:
  // `PROPERTIES` has no Rust command, so the ribbon must not send `cad_command`.
  properties: 'properties',
  // Opens the Parameters Manager panel (Parametric > Manage). Chrome-local like
  // the BIM panel: the surface reads `cad_param_list`, and the panel's edits use
  // the `-PARAMETERS` command-line form.
  parameters: 'parameters',
  // Opens the Action Recorder panel (ADR-0056). Chrome-local like Parameters:
  // the panel reads `cad_action_recorder` and sends `ACTRECORD`/`ACTSTOP`/
  // `ACTMANAGER` through `cad_command`; there is no payload-free panel command.
  actionRecorder: 'actionRecorder',
  // Opens the SQL console (iModel-style ECSQL). Chrome-local: the console sends
  // statements through the plugin-API submit lane, not `cad_command`.
  sqlConsole: 'sqlConsole',
  /**
   * The idle pointer (SketchUp's Select). It is not a router command: with a
   * tool active it sends the same `CANCEL` Escape sends, and with no tool it is
   * already the state. `runItem` handles it before the shell-action table so
   * every surface (band, menu, tray, compact drawer) shares one behaviour.
   */
  select: 'select',
  /**
   * Shows/hides the profile's `DomainTray` (the side is the profile's own
   * `traySide`). Chrome-local like the palettes: no router command, no host
   * payload. The reference apps both offer this (SketchUp: Window > Default Tray
   * > Hide Tray; Revit: View > User Interface), and the tray's own header button
   * runs the same action.
   */
  domainTray: 'domainTray',
  /**
   * Shows/hides the mechanical CommandManager band. Chrome-local session
   * state like the tray toggle: the View menu row must keep working after the
   * band disappears, so this is a shell action with no router command and no
   * host payload.
   */
  commandManager: 'commandManager',
  /**
   * Shows/hides the mechanical Task Pane. Chrome-local session state like the
   * CommandManager toggle: the View menu row flips the same store the dock
   * reads, with no router command and no host payload.
   */
  taskPane: 'taskPane',
  /**
   * Shows/hides the mechanical heads-up view toolbar (the official
   * `View (Heads-Up)` overall switch). Chrome-local session state like the
   * Task Pane toggle: the View menu row flips the same store the floating
   * toolbar reads, with no router command and no host payload.
   */
  headsupToolbar: 'headsupToolbar',
  /**
   * Toggles the mechanical Simplified Interface mode (the reference's
   * `View > Simplified Interface` / `View > Workspace > Simplified Interface`
   * row). Chrome-local session state like the heads-up toolbar toggle: the
   * View menu row flips the same store the heads-up toolbar and status bar
   * read, with no router command and no host payload.
   */
  simplifiedInterface: 'simplifiedInterface',
  /**
   * Opens the mechanical View Orientation dialog: a chrome-local modal that
   * lists the seven real standard views and dispatches each click through
   * `shell.runStandardView(view)`. Like the other mechanical View toggles this
   * is a shell action with no router command and no host payload.
   */
  viewOrientation: 'viewOrientation',
  /**
   * Opens the mechanical DisplayManager on its Scenes page: the heads-up
   * toolbar's Scenes entry. Chrome-local session state like the tray toggle:
   * the action shows the left tray, selects the DisplayManager and its `scenes`
   * tab, with no router command and no host payload.
   */
  sceneManager: 'sceneManager',
  /**
   * Opens the concept Make2D tray panel (direction, cut coordinate, hidden-line
   * toggle) instead of firing the bare command. A bare `MAKE2D` still works from
   * a command line, but the menu must present the options surface first.
   */
  make2d: 'make2d',
  /**
   * Opens the concept Toolbars window (toolbar visibility and icon/tooltip
   * options). Chrome-local like Make 2D: the store owns the preferences and
   * the router command keeps working from the command line.
   */
  conceptToolbars: 'conceptToolbars',
  /**
   * Opens the concept Manage Trays window. Chrome-local like Toolbars: the
   * checkbox list writes the live tray panel visibility store, so the row is a
   * shell action with no router command.
   */
  conceptManageTrays: 'conceptManageTrays',
  /**
   * Opens Manage Trays and focuses its inline New Tray name form (the Window >
   * New Tray row). The tray is created only after the name is confirmed.
   */
  conceptNewTray: 'conceptNewTray',
  /**
   * Opens the concept Preferences window. Chrome-local like the Toolbars
   * window: the dialog owns its draft and writes the real toolbar preferences
   * on OK, so the row is a shell action with no router command.
   */
  conceptPreferences: 'conceptPreferences',
  /**
   * Opens the concept Preferences window directly on its Shortcuts page (the
   * Help > Shortcuts row). Chrome-local like Preferences: the window edits the
   * shortcut store itself and has no router command.
   */
  conceptShortcuts: 'conceptShortcuts',
  /**
   * Opens the shared Options dialog on its Plugins page from the concept
   * Extensions menu. A concept-specific token keeps the cross-domain File
   * `plugins` action in its one File home while opening the same real manager.
   */
  conceptExtensionManager: 'conceptExtensionManager',
  /**
   * Opens the concept Help Center window. Chrome-local like the other concept
   * windows: the dialog reads the real toolbar/menu command catalog and the
   * live shortcut store, so the row is a shell action with no router command.
   */
  conceptHelp: 'conceptHelp',
  /**
   * Opens the concept Set Section Plane window. Chrome-local like Help Center:
   * the dialog owns the six numeric inputs and sends the assembled
   * `SECTIONPLANE SET` line through the shared command funnel.
   */
  conceptSectionPlane: 'conceptSectionPlane',
  /**
   * Opens the concept Model Info window. Chrome-local like Preferences: the
   * dialog reads the live document status and has no payload-free command.
   */
  conceptModelInfo: 'conceptModelInfo',
  /**
   * Focuses and selects the existing title-bar InfoCenter search field (the
   * Getting Started top bar's Search button). Chrome-local like the Shift+S
   * chord: it reuses the one search box, sends no command and adds no IPC.
   */
  conceptSearch: 'conceptSearch',
  /**
   * Opens the BIM tray's live component schedule. Chrome-local like Make 2D:
   * the panel reads the same `cad_bim_query` answer and has no router command.
   */
  schedule: 'schedule',
  /** Opens the BIM tray's System Browser panel (MEP hierarchy over `cad_bim_query`). */
  systemBrowser: 'systemBrowser',
  /** Opens the BIM tray's Add-Ins panel (the shell's plugin registry snapshot). */
  addins: 'addins',
  /** Opens the BIM tray's cover settings panel (`COVER <distance> [name]`). */
  cover: 'cover',
  /** Opens the BIM tray's phasing panel (`PHASING <name>`). */
  phasing: 'phasing',
  /** Opens the BIM tray's project information panel (`PROJECTINFO SET`/`CLEAR`). */
  projectInfo: 'projectInfo',
  /** Opens the BIM tray's color scheme panel (`COLORSCHEME <label> <min> <max> <color>`). */
  colorScheme: 'colorScheme',
  /**
   * Opens the BIM tray's load-family panel. Chrome-local: the panel owns the
   * family path and optional type name and sends `LOADFAMILY`/`LOADFAMILYTYPE`,
   * so the ribbon rows must not fire a value-less command.
   */
  loadFamily: 'loadFamily',
  /** Opens the BIM tray's link-model panel (`LINKIFC`/`LINKREVIT` lines). */
  linkModel: 'linkModel',
  /** Opens the BIM tray's worksets panel (`WORKSETS`/`SYNC`/`RELOADLATEST`). */
  worksets: 'worksets',
  /**
   * Opens the BIM tray's View range panel from the view control bar's crop
   * row. Chrome-local like the other BIM panels: the panel owns the four
   * view-range elevations and the crop rectangle and sends `VIEWRANGE SET ...`,
   * `VIEWRANGE CROP ...` and `VIEWRANGE CROP OFF`, so the bar must not fire a
   * value-less command.
   */
  viewRange: 'viewRange',
  /** Opens the BIM tray's view-templates panel (`VIEWTEMPLATE SAVE|APPLY|DELETE <name>`). */
  viewTemplates: 'viewTemplates',
  /** Opens the BIM tray's view-filters panel (`VIEWFILTER ADD|DELETE|APPLY|CLEAR|LIST`). */
  viewFilters: 'viewFilters',
  /** Opens the BIM tray's global-parameters panel (`GLOBALPARAM ADD|SET|DELETE|LIST`). */
  globalParameters: 'globalParameters',
  /** Opens the BIM tray's annotation-tools panel (`ROOMSEPARATOR`/`AREABOUNDARY`/`PROPERTYLINE`/`KEYNOTE` lines). */
  annotationTools: 'annotationTools',
  /** Opens the BIM tray's keynote-library panel (`KEYNOTEKEY ADD|DELETE`). */
  keynoteLibrary: 'keynoteLibrary',
  /** Opens the BIM tray's design-options panel (`DESIGNOPTIONS <name> [ASSIGN]`). */
  designOptions: 'designOptions',
  /** Opens the BIM tray's opening-tools panel (non-rectangular/slab/free openings). */
  openingTools: 'openingTools',
  /** Opens the BIM tray's mullion-tools panel (`MULLION <x> <y> <z> <height> <width> <depth> [name]`). */
  mullion: 'mullion',
  /** Opens the BIM tray's curtain-grid panel (`CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>`). */
  curtainGrid: 'curtainGrid',
  /**
   * Opens the BIM tray's curtain-by-face panel. Chrome-local: the panel owns
   * spacing, mullion width, depth, optional panel thickness and name and sends
   * `CURTAINBYFACE …`, so the ribbon row must not fire a value-less command.
   */
  curtainByFace: 'curtainByFace',
  /** Opens the BIM tray's datum-and-scope panel (base point, survey point, scope/section boxes, crop). */
  datumTools: 'datumTools',
  /** Opens the BIM tray's placement-tables panel (`SCHEDULE`/`LEGEND` lines). */
  placementTables: 'placementTables',
  /** Opens the BIM tray's shared sheet-management panel (`NEWSHEET`/`SHEETFORMAT`/`LAYOUT ...`). */
  sheets: 'sheets',
  /** Opens the BIM tray's shared title-block and dimension panel (`DRAWTITLE`/`DRAWDIM`). */
  titleFields: 'titleFields',
  /**
   * Opens the BIM tray's shared material browser/editor (Manage > Materials).
   * Chrome-local like the other BIM panels: the panel reads `cad_materials`
   * and paints/edits through the shared `PAINT`/`MATERIAL`/`MATERIALS` commands.
   */
  materials: 'materials',
  /**
   * Opens the concept Outliner tray panel (the document tree). Chrome-local like
   * Make 2D: the panel is a view over the document and has no router command.
   */
  outliner: 'outliner',
  /**
   * Opens the concept Match Photo tray panel. Chrome-local like Outliner: the
   * panel is a host-read capability report whose action button dispatches the
   * refusing `MATCHPHOTO` command, so the Camera menu row must not fire a bare
   * `MATCHPHOTO` or present the entry as pending.
   */
  matchPhoto: 'matchPhoto',
  /**
   * Opens the mechanical assembly-mates tray panel. Chrome-local like Make 2D:
   * the panel owns the mate list, so the ribbon must not fire a value-less
   * `MATE` (the panel selects the kind).
   */
  assemblyMates: 'assemblyMates',
  /**
   * Opens the assembly "Replace Component" tray panel. Chrome-local like the
   * mates list: the panel owns the block choice and sends the typed
   * `REPLACECOMPONENT <name>` line, so the ribbon must not fire a value-less
   * command.
   */
  replaceComponent: 'replaceComponent',
  /**
   * Opens the assembly "Insert Component" tray panel. Chrome-local like the
   * component-pattern panel: the panel lists the document's named block
   * definitions and sends the typed `INSERTCOMPONENT <name> <x> <y>` line, so
   * the ribbon rows must not fire a value-less command.
   */
  insertComponent: 'insertComponent',
  /**
   * Opens the mechanical Assembly Linear Component Pattern tray panel.
   * Chrome-local like the slot panel: the panel owns count/offset and sends
   * `COMPONENTPATTERN LINEAR …`, so the ribbon row must not fire a value-less
   * command.
   */
  componentPattern: 'componentPattern',
  /**
   * Opens the mechanical Assembly Mirror Components tray panel. Chrome-local
   * like the component-pattern panel: the panel owns the plane/offset choice and
   * sends `MIRRORCOMPONENT <X|Y|Z> [<offset>]`, so the ribbon row must not fire
   * a value-less command.
   */
  mirrorComponent: 'mirrorComponent',
  /**
   * Opens the mechanical Extruded Cut tray panel. Chrome-local: the panel
   * dispatches the bare, selection-based `EXTRUDECUT` command (through-all, no
   * payload), so the ribbon and menu rows open the panel instead of firing the
   * command directly.
   */
  extrudeCut: 'extrudeCut',
  /**
   * Opens the mechanical Sketch Slot tray panel. Chrome-local like the mates
   * list: the panel owns the five typed values and sends `SLOT …`, so the ribbon
   * must not fire a value-less command.
   */
  slot: 'slot',
  /**
   * Opens the mechanical Sketch Fillet tray panel. Chrome-local like the slot
   * panel: the panel owns the radius and sends `SKETCHFILLET <radius>`, so the
   * ribbon must not fire a value-less command.
   */
  sketchFillet: 'sketchFillet',
  /**
   * Opens the mechanical Sketch Chamfer tray panel. Chrome-local like the fillet
   * panel: the panel owns the distances and sends `SKETCHCHAMFER …`, so the
   * ribbon must not fire a value-less command.
   */
  sketchChamfer: 'sketchChamfer',
  /**
   * Opens the mechanical Hole tray panel. Chrome-local like the slot panel:
   * the panel owns the typed centre/diameter/depth and sends `HOLE …`, so the
   * ribbon must not fire a value-less command.
   */
  hole: 'hole',
  /**
   * Opens the mechanical Weldment tray panel. Chrome-local like the slot panel:
   * the panel owns the typed structural-member, end-cap, gusset, weld-bead,
   * end-trim and profile-catalog values and sends their lines, so the ribbon
   * must not fire a value-less command.
   */
  weldmentPanel: 'weldmentPanel',
  /**
   * Opens the mechanical 3D Transform tray panel. Chrome-local like the slot
   * panel: the panel owns the axis/angle choice and sends `MIRROR3D`/`ROTATE3D`,
   * so the ribbon rows must not fire a value-less command.
   */
  transform3d: 'transform3d',
  /**
   * Opens the mechanical Feature Ops tray panel. Chrome-local like the slot
   * panel: the panel owns the order/new-order choice and sends
   * `FEATUREDELETE`/`FEATUREREORDER`, so the ribbon rows must not fire a
   * value-less command.
   */
  featureOps: 'featureOps',
  /**
   * Opens the drawing Drawing Tables tray panel. Chrome-local like the Symbols
   * panel: the panel owns the coordinates and sends `WELDCUTLIST`/`SHEETLIST`/
   * `MATLIST`, so the ribbon rows must not fire a value-less command.
   */
  drawingTables: 'drawingTables',
  /**
   * Opens the drawing Symbols tray panel. Chrome-local like the Drawing Tables
   * panel: the panel owns the paper coordinates and text and sends the typed
   * `BALLOON`/`DATUMFEATURE`/`GEOMTOL`/`SURFACEFINISH`/`HOLECALLOUT` lines, so
   * the ribbon rows must not fire a value-less command.
   */
  drawingSymbols: 'drawingSymbols',
  /**
   * The Markup tab's seven symbol buttons. Each opens the same `drawing.symbols`
   * tray panel and asks it to show only that tool's section: balloon, stacked
   * balloons, datum feature, geometric tolerance, surface finish, hole callout
   * or weld symbol. The general `drawingSymbols` entry clears the filter and
   * shows all seven.
   */
  drawingBalloon: 'drawingBalloon',
  /** Stacked balloons: the same Symbols panel, filtered to the stack section. */
  drawingBalloonStack: 'drawingBalloonStack',
  drawingDatumFeature: 'drawingDatumFeature',
  drawingGeomTol: 'drawingGeomTol',
  drawingSurfaceFinish: 'drawingSurfaceFinish',
  drawingHoleCallout: 'drawingHoleCallout',
  drawingWeldSymbol: 'drawingWeldSymbol',
  /**
   * Opens the drawing Note tray panel. Chrome-local like the Symbols panel:
   * the panel owns the paper coordinates, text, border, alignment, padding and
   * style and sends the typed `DRAWNOTE …` line, so the ribbon rows must not
   * fire a value-less command.
   */
  drawingNote: 'drawingNote',
  /**
   * Opens the drawing Section View tray panel. Chrome-local like the Symbols
   * panel: the panel owns the cut-line coordinates, hatch angle/scale, view
   * scale and hatch pattern and sends the typed `SECTIONVIEW …` line, so the
   * ribbon row must not fire a value-less command.
   */
  drawingSection: 'drawingSection',
  /**
   * Opens the drawing Detail View tray panel. Chrome-local like the Symbols
   * panel: the panel owns the circular, rectangular, polygonal or elliptical
   * boundary and the optional scale and sends the typed `DETAILVIEW …` line,
   * so the ribbon row must not fire a value-less command.
   */
  drawingDetail: 'drawingDetail',
  /**
   * Open the drawing Model Views tray panel (Round 63). The panel owns the
   * direction/scale/coordinates/angle and sends the typed
   * `VIEWBASE`/`VIEWPROJ`/`VIEWUPDATE`/`VIEWDETAIL`/`VIEWSECTION` line, so
   * the ribbon rows must not fire a value-less command. Each action asks the
   * panel to show only its own tool section.
   */
  drawingViewBase: 'drawingViewBase',
  drawingViewProj: 'drawingViewProj',
  drawingViewUpdate: 'drawingViewUpdate',
  drawingViewDetail: 'drawingViewDetail',
  drawingViewSection: 'drawingViewSection',
  // Opens the drawing View Palette tray panel. Chrome-local like the mates list:
  // the panel inserts a view through the existing `DRAWVIEW` spellings, so there
  // is no panel command of its own and no router token.
  viewPalette: 'viewPalette',
  /**
   * Opens the application-domain switcher — the same popover the navigation
   * dock's app button and the typed `DOMAIN` command open. BIM and concept have
   * no command line, so without a menu/ribbon entry those profiles could not
   * reach the switcher at all except through the dock icon; this is the
   * in-profile path (BIM Manage > Settings, concept Window > Preferences).
   */
  domainSwitcher: 'domainSwitcher',
  /**
   * Opens the Find and Replace Text dialog (Annotate > Text). Chrome-local:
   * the dialog builds the FIND line and submits it through the shared funnel.
   */
  findReplace: 'findReplace',
  /**
   * Opens the Table Cell Format dialog for the picked table cell. Chrome-local
   * like Find and Replace: the dialog reads `cad_status.tableCell.format` and
   * submits the assembled `TABLEDIT FORMAT … DATATYPE … UNIT … FMT …` line
   * through the shared funnel, so there is no command id of its own.
   */
  tableCellFormat: 'tableCellFormat',
});

/**
 * The action-token prefix for the concept Default Tray submenu's panel rows.
 *
 * The token after the colon is one panel id from `CONCEPT_TRAY`. The shell
 * action table generates one live entry per panel from that same list, so a
 * menu row and its visibility transition cannot drift apart.
 */
export const CONCEPT_TRAY_PANEL_ACTION_PREFIX = 'conceptTrayPanel:';

/** The shell actions that toggle a desktop palette window. */
export const PALETTE_ACTIONS: readonly string[] = Object.freeze([
  SHELL_ACTIONS.fileinfo,
  SHELL_ACTIONS.diagnostics,
  SHELL_ACTIONS.properties,
]);

/**
 * The palette actions a compact layout can still render — as its own sheet.
 *
 * The properties inspector is the one desktop palette with a compact equivalent
 * (the layout mounts the same `PropertiesDock` as a bottom sheet), so its entry
 * survives the carrier filter below; `fileinfo`, `diagnostics` and the layer run
 * still have no compact surface and are dropped.
 */
export const SHEET_PALETTE_ACTIONS: readonly string[] = Object.freeze([SHELL_ACTIONS.properties]);

/**
 * Palette toggles that dispatch a **command name** instead of a shell action.
 *
 * `LAYER` opens the layers palette but rides the command funnel (it is a
 * chrome-local selector: the palette answers it, no Rust command exists), so its
 * dispatch token is `command` even though the affordance is a palette toggle. For
 * this carrier filter the two spellings mean the same thing.
 *
 * `LAYISO`/`LAYUNISO` are **router** commands, not palette toggles, and they are
 * listed here only for the carrier rule: layer isolation is a state the layers
 * palette is the only surface for, so on a carrier that never renders the palette
 * (`dom-canvas`) the isolate pair would hide geometry with nothing on screen to
 * explain or undo it — a dead affordance, exactly like the toggle itself. They
 * are therefore dropped with the palette rather than left behind as live buttons.
 *
 * The rule this list encodes is therefore not "is it a palette toggle" but
 * **"is its effect only observable in the layers palette"**. `LAYOFF`/`LAYON`
 * (2026-10-26) pass it for the same reason: turning the selection's layers off
 * hides geometry, and turning every layer back on restores it, and the palette is
 * the only place either state is named or reversed. Left behind on a palette-less
 * carrier they would hide geometry with no surface to explain it, so they are
 * dropped with the palette too.
 */
export const PALETTE_COMMANDS: readonly string[] = Object.freeze([
  'LAYER',
  'LAYISO',
  'LAYUNISO',
  // `LAYERP` (2026-10-27) restores the previous layer-override state: the result is
  // again a layer state that only the palette names or reverses, so it is dropped
  // with the palette for the same reason as the rest of the layer run.
  'LAYERP',
  'LAYOFF',
  'LAYON',
  // The AutoCAD 2026 layer-selection run (`LAYCUR`, `LAYMCUR`, `LAYFRZ`,
  // `LAYTHW`, `LAYLCK`, `LAYULK`, `SETBYLAYER`) lives in the Layers panel and
  // changes layer state that only the palette names or reverses, so the whole
  // run follows the same carrier rule as the rest of the panel.
  'LAYCUR',
  'LAYMCUR',
  'LAYFRZ',
  'LAYTHW',
  'LAYLCK',
  'LAYULK',
  'SETBYLAYER',
  // The 2026-11-07 layer batch lives in the same panel and changes layer state,
  // so it follows the same carrier rule.
  'LAYMCH',
  'LAYMRG',
  'LAYDEL',
  'LAYERSTATE',
  'LAYWALK',
  // `FONTS` opens the read-only Font Manager, which is a palette window on the
  // desktop (and a floating sheet on the compact layout). A carrier that never
  // renders the palette layer has no surface for that report, so the button is
  // dropped with it instead of opening a panel that is not mounted.
  'FONTS',
]);
