// The chrome-local surfaces the typed words open, as one external store.
//
// These are the non-CAD windows and panels that have no router command:
// Quick View Drawings, Quick View Layouts, QuickCalc, the workspace selector and
// the workspace settings dialog. Keeping them in one store means
// `components/ChromeSurfaces.tsx` is the only renderer, the shell never grows a
// dozen `useState` pairs, and `local-selectors.ts` stays a pure dispatch table.
//
// Opening one of these surfaces closes the others: only one chrome float is
// ever open (two Quick View panels would cover the same drawing area, and
// QuickCalc opens where they sit). Closing is idempotent: closing an
// already-closed surface is a success, exactly like
// `PROPERTIESCLOSE`/`LAYERCLOSE`.
//
// No CAD state is read or written here; `ChromeSurfaces` reads `cad_status` from
// the shell context for its own data.

/** The two Quick View panels. */
export type QuickViewKind = 'drawings' | 'layouts';

/** The three classic block/group/image panels. */
export type ClassicPanelKind = 'insert' | 'group' | 'image';

/** Which workspace dialog `WSSAVE`/`WSSETTINGS` opened. */
export type WorkspaceDialogMode = 'settings' | 'save';

/**
 * What the Materials Editor should edit when it opens.
 *
 * `create` starts a blank `MATERIAL NEW`; `copy` duplicates `material` with a
 * fresh target name; `edit` edits the document row named `material`; `auto`
 * (the bare `MATEDITOROPEN` word) edits the first document row, or opens the
 * create form when the document has none. `fromBrowser` makes Cancel/close
 * return to the Browser instead of closing both surfaces.
 */
export interface MaterialsEditorRequest {
  readonly mode: 'create' | 'copy' | 'edit' | 'auto';
  readonly material: string | null;
  readonly fromBrowser: boolean;
}

/** The surfaces' state. */
export interface ChromeSurfaceState {
  readonly quickView: QuickViewKind | null;
  /** Bumped by every `UPDATETHUMBSNOW`, so an open panel recomputes its cards. */
  readonly quickViewRevision: number;
  readonly quickCalc: boolean;
  /** The Find and Replace Text dialog (`FIND` / the Annotate Text entry). */
  readonly findReplace: boolean;
  /** The Named Views manager (bare `VIEW`). */
  readonly namedViews: boolean;
  /** The Quick Select dialog (bare `QSELECT` / Properties header / CAD menu). */
  readonly quickSelect: boolean;
  /** The Object Selection Filters dialog (bare `FILTER`). */
  readonly selectionFilter: boolean;
  /** The Drawing Properties dialog (bare `DWGPROPS`). */
  readonly drawingProperties: boolean;
  /** The Image Adjust dialog (bare `IMAGEADJUST`). */
  readonly imageAdjust: boolean;
  /**
   * The Hatch Edit dialog (bare `HATCHEDIT`).
   *
   * Every argument form (`HATCHEDIT ANGLE 45`, `HATCHEDIT PATTERN ANSI31`,
   * `-HATCHEDIT …`) stays the host's typed write and keeps reaching the router,
   * so only the bare token opens this surface; the dialog itself assembles real
   * `HATCHEDIT <option>` lines.
   */
  readonly hatchEdit: boolean;
  /**
   * The Data Extraction dialog (bare `DATAEXTRACTION`).
   *
   * The typed `DATAEXTRACTION <path.csv>` form stays the host's export; only
   * the bare token opens this surface. The dialog assembles the typed line.
   */
  readonly dataExtraction: boolean;
  /**
   * The Field dialog (bare `FIELD`).
   *
   * Every argument form (`FIELD DATE Date …`, `FIELD DOCUMENT Title …`) stays
   * the host's typed creation line, so only the bare token opens this surface.
   */
  readonly field: boolean;
  /** The Dimension Style Manager dialog (bare `DIMSTYLE`). */
  readonly dimensionStyle: boolean;
  /** The Multileader Style Manager dialog (bare MLEADERSTYLE). */
  readonly multileaderStyle: boolean;
  /** The Text Style Manager dialog (bare STYLE). */
  readonly textStyle: boolean;
  /** The Page Setup Manager (bare PAGESETUP; its Modify... opens the form). */
  readonly pageSetup: boolean;
  /** The UCS Manager dialog (bare UCSMAN). */
  readonly ucsManager: boolean;
  /** The Edit Drawing Scales dialog (bare SCALELISTEDIT). */
  readonly scaleList: boolean;
  /** The Multiline Style dialog (bare MLSTYLE). */
  readonly multilineStyle: boolean;
  /** The Drawing Units dialog (bare UNITS). */
  readonly unitsDialog: boolean;
  /** The Alias Editor dialog (bare ALIASEDIT). */
  readonly aliasEditor: boolean;
  /** The System Variables dialog (bare SYSVDLG). */
  readonly systemVariables: boolean;
  /** The Point Style dialog (bare PTYPE). */
  readonly pointStyle: boolean;
  /** The System Variable Monitor surface (bare SYSVARMONITOR). */
  readonly systemVariableMonitor: boolean;
  /** The Table Style dialog (bare TABLESTYLE for one selected table). */
  readonly tableStyle: boolean;
  /**
   * The Table Cell Format dialog (contextual Table > Cell Format > Data Format
   * with a picked cell whose format the host reports). It reads the real
   * `cad_status.tableCell.format` and writes through `TABLEDIT FORMAT`.
   */
  readonly tableCellFormat: boolean;
  /**
   * The Insert Table dialog (bare `TABLE`).
   *
   * Every argument form (`TABLE <rows> …`, `-TABLE …`) and the neighbouring
   * `TABLEDIT` / `TABLEEXPORT` / `TABLESTYLE` words stay the host's, so this
   * surface is opened by the single bare token only.
   */
  readonly insertTable: boolean;
  /**
   * The Block Attribute Manager dialog (bare `BATTMAN`).
   *
   * Every argument form and the neighbouring attribute words (`ATTDEF`,
   * `ATTSYNC`, `ATTEDIT`, `EATTEDIT <block> …`, …) keep reaching the router, so
   * only the bare token opens this surface.
   */
  readonly blockAttributeManager: boolean;
  /**
   * The Enhanced Attribute Editor dialog (bare `EATTEDIT`).
   *
   * The typed `EATTEDIT <block> <TAG>=<value>` form stays the host's command;
   * only the bare token opens the editor.
   */
  readonly enhancedAttributeEditor: boolean;
  /**
   * The Attribute Definition dialog (bare `ATTDEF`).
   *
   * Every argument form (`ATTDEF <block> <tag> <default> …`, `-ATTDEF …`) is the
   * host's typed write and keeps reaching the router, so only the bare token
   * opens this surface; the dialog assembles one of those lines itself.
   */
  readonly attributeDefinition: boolean;
  /** The Drafting Settings dialog (bare `DSETTINGS`). */
  readonly draftingSettings: boolean;
  /** The Layer Walk dialog (bare `LAYWALK`). */
  readonly layerWalk: boolean;
  /** The Purge dialog (bare `PURGE`; typed `PURGE <KIND>` stays the host's). */
  readonly purge: boolean;
  /** The Plot dialog (bare `PLOT` / `PRINT`; argument forms stay the host's). */
  readonly plot: boolean;
  /**
   * The read-only Plot Style Table inspector (bare `STYLESMANAGER`, or the
   * Plot dialog's pencil). `null` = closed; a string (possibly empty) is the
   * prefilled path. It never applies or edits a table.
   */
  readonly plotStyleTable: string | null;
  /**
   * The read-only Sheet Set (DST) inspector (bare `SHEETSET`). It never
   * writes the DST, opens a referenced drawing or publishes anything.
   */
  readonly sheetSet: boolean;
  /**
   * The Export PDF path prompt (bare `EXPORTPDF`; `EXPORTPDF <path.pdf>` stays
   * the host's typed export command).
   */
  readonly exportPdf: boolean;
  /**
   * The Publish Sheets dialog (bare `PUBLISH`; `PUBLISH PDF <path.pdf>
   * [layout...]` and `-PUBLISH` stay the host's typed/router commands).
   */
  readonly publish: boolean;
  /**
   * The Input Search Options dialog (bare `INPUTSEARCHOPTIONS` or the command
   * line's right-click menu). A local-preference dialog: no document needed.
   */
  readonly inputSearchOptions: boolean;
  /** The classic external-references panel (`CLASSICXREF`); non-modal. */
  readonly classicXref: boolean;
  /** The open classic insert/group/image panel, or `null`; non-modal. */
  readonly classicPanel: ClassicPanelKind | null;
  readonly workspaceSelector: boolean;
  readonly workspaceSettings: WorkspaceDialogMode | null;
  /** The Tool Palettes float (`TOOLPALETTES`/`TPNAVIGATE Blocks`); non-modal. */
  readonly toolPalettes: boolean;
  /**
   * Bumped by every open request (`TOOLPALETTES`, `TPNAVIGATE Blocks`), so an
   * already-open panel takes the keyboard on the second request too instead of
   * silently staying where it is.
   */
  readonly toolPalettesFocus: number;
  /** The DesignCenter float (`ADCENTER`/`ADCNAVIGATE`); non-modal. */
  readonly designCenter: boolean;
  /**
   * Bumped by every open/navigation request (`ADCENTER`, `ADCNAVIGATE <path>`),
   * so an already-open float takes the keyboard and loads the requested folder.
   */
  readonly designCenterFocus: number;
  /**
   * The folder a navigation request asked to load (`ADCNAVIGATE <path>`), or
   * `null` for the bare `ADCENTER` (keep the current folder, or the idle
   * prompt). The panel reads it once per `designCenterFocus` revision.
   */
  readonly designCenterPath: string | null;
  /** The Performance Analyzer float (`PERFANALYZER`); non-modal. */
  readonly performanceAnalyzer: boolean;
  /** The SQL console (`SQL`); non-modal. */
  readonly sqlConsole: boolean;
  /** The chrome-local Materials Browser dialog (`MATBROWSEROPEN`). */
  readonly materialsBrowser: boolean;
  /** The chrome-local Materials Editor dialog (`MATEDITOROPEN` or Browser Create/Duplicate/Edit). */
  readonly materialsEditor: MaterialsEditorRequest | null;
  /**
   * The Tray Settings surface (`TRAYSETTINGS`); non-modal.
   *
   * Its one checkbox is the session tray flag, so the surface is opened by the
   * typed word / status-bar entry but resized by no local state of its own.
   */
  readonly traySettings: boolean;
}

const CLOSED: ChromeSurfaceState = Object.freeze({
  quickView: null,
  quickViewRevision: 0,
  quickCalc: false,
  findReplace: false,
  namedViews: false,
  quickSelect: false,
  selectionFilter: false,
  drawingProperties: false,
  imageAdjust: false,
  hatchEdit: false,
  dataExtraction: false,
  field: false,
  dimensionStyle: false,
  multileaderStyle: false,
  textStyle: false,
  pageSetup: false,
  ucsManager: false,
  scaleList: false,
  multilineStyle: false,
  unitsDialog: false,
  aliasEditor: false,
  systemVariables: false,
  pointStyle: false,
  systemVariableMonitor: false,
  tableStyle: false,
  tableCellFormat: false,
  insertTable: false,
  blockAttributeManager: false,
  enhancedAttributeEditor: false,
  attributeDefinition: false,
  draftingSettings: false,
  layerWalk: false,
  purge: false,
  plot: false,
  plotStyleTable: null,
  sheetSet: false,
  exportPdf: false,
  publish: false,
  inputSearchOptions: false,
  classicXref: false,
  classicPanel: null,
  workspaceSelector: false,
  workspaceSettings: null,
  toolPalettes: false,
  toolPalettesFocus: 0,
  designCenter: false,
  designCenterFocus: 0,
  designCenterPath: null,
  performanceAnalyzer: false,
  sqlConsole: false,
  traySettings: false,
  materialsBrowser: false,
  materialsEditor: null,
});

let state: ChromeSurfaceState = CLOSED;
const LISTENERS = new Set<() => void>();

function publish(next: ChromeSurfaceState): void {
  state = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/** The current surface state (referentially stable until something changes). */
export function chromeSurfaceSnapshot(): ChromeSurfaceState {
  return state;
}

/** Subscribe to surface changes. */
export function subscribeChromeSurfaces(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** Open one Quick View panel, closing the other floating chrome. */
export function openQuickView(kind: QuickViewKind): void {
  publish({ ...CLOSED, quickView: kind, quickViewRevision: state.quickViewRevision });
}

/**
 * Recompute the Quick View preview cards now (`UPDATETHUMBSNOW`).
 *
 * The previews are vector diagrams drawn from the current session, so "refresh"
 * is a revision bump, not a file write: an open panel re-renders its cards and
 * shows a transient "updated" line. With no panel open, the drawings panel opens
 * so the refresh is visible instead of silent.
 */
export function refreshQuickView(): void {
  publish({
    ...state,
    quickView: state.quickView ?? 'drawings',
    quickViewRevision: state.quickViewRevision + 1,
    workspaceSelector: false,
  });
}

/** Close one Quick View panel; already closed (or the other panel) is a success. */
export function closeQuickView(kind?: QuickViewKind): void {
  if (state.quickView === null) return;
  if (kind !== undefined && state.quickView !== kind) return;
  publish({ ...state, quickView: null });
}

/** Open the QuickCalc float; non-modal, draggable, one at a time. */
export function openQuickCalc(): void {
  publish({ ...CLOSED, quickCalc: true, quickViewRevision: state.quickViewRevision });
}

/** Close QuickCalc; already closed is a success. */
export function closeQuickCalc(): void {
  if (!state.quickCalc) return;
  publish({ ...state, quickCalc: false });
}

/** Open the Find and Replace Text dialog, closing other chrome floats. */
export function openFindReplace(): void {
  publish({ ...CLOSED, findReplace: true, quickViewRevision: state.quickViewRevision });
}

/** Open the Named Views manager, closing other chrome floats. */
export function openNamedViews(): void {
  publish({ ...CLOSED, namedViews: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Named Views manager; already closed is a success. */
export function closeNamedViews(): void {
  if (!state.namedViews) return;
  publish({ ...state, namedViews: false });
}

/** Open the Quick Select dialog, closing other chrome floats. */
export function openQuickSelect(): void {
  publish({ ...CLOSED, quickSelect: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Quick Select dialog; already closed is a success. */
export function closeQuickSelect(): void {
  if (!state.quickSelect) return;
  publish({ ...state, quickSelect: false });
}

/** Open the Object Selection Filters dialog, closing other chrome floats. */
export function openSelectionFilter(): void {
  publish({ ...CLOSED, selectionFilter: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Object Selection Filters dialog; already closed is a success. */
export function closeSelectionFilter(): void {
  if (!state.selectionFilter) return;
  publish({ ...state, selectionFilter: false });
}

/** Open the Drawing Properties dialog, closing other chrome floats. */
export function openDrawingProperties(): void {
  publish({ ...CLOSED, drawingProperties: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Drawing Properties dialog; already closed is a success. */
export function closeDrawingProperties(): void {
  if (!state.drawingProperties) return;
  publish({ ...state, drawingProperties: false });
}

/** Open the Image Adjust dialog, closing other chrome floats. */
export function openImageAdjust(): void {
  publish({ ...CLOSED, imageAdjust: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Image Adjust dialog; already closed is a success. */
export function closeImageAdjust(): void {
  if (!state.imageAdjust) return;
  publish({ ...state, imageAdjust: false });
}

/** Open the Hatch Edit dialog, closing other chrome floats. */
export function openHatchEdit(): void {
  publish({ ...CLOSED, hatchEdit: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Hatch Edit dialog; already closed is a success. */
export function closeHatchEdit(): void {
  if (!state.hatchEdit) return;
  publish({ ...state, hatchEdit: false });
}

/** Open the Data Extraction dialog, closing other chrome floats. */
export function openDataExtraction(): void {
  publish({ ...CLOSED, dataExtraction: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Data Extraction dialog; already closed is a success. */
export function closeDataExtraction(): void {
  if (!state.dataExtraction) return;
  publish({ ...state, dataExtraction: false });
}

/** Open the Field dialog, closing other chrome floats. */
export function openField(): void {
  publish({ ...CLOSED, field: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Field dialog; already closed is a success. */
export function closeField(): void {
  if (!state.field) return;
  publish({ ...state, field: false });
}

/** Open the Dimension Style Manager, closing other chrome floats. */
export function openDimensionStyle(): void {
  publish({ ...CLOSED, dimensionStyle: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Dimension Style Manager; already closed is a success. */
export function closeDimensionStyle(): void {
  if (!state.dimensionStyle) return;
  publish({ ...state, dimensionStyle: false });
}

/** Open the Multileader Style Manager, closing other chrome floats. */
export function openMultileaderStyle(): void {
  publish({ ...CLOSED, multileaderStyle: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Multileader Style Manager; already closed is a success. */
export function closeMultileaderStyle(): void {
  if (!state.multileaderStyle) return;
  publish({ ...state, multileaderStyle: false });
}

/** Open the Text Style Manager, closing other chrome floats. */
export function openTextStyle(): void {
  publish({ ...CLOSED, textStyle: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Text Style Manager; already closed is a success. */
export function closeTextStyle(): void {
  if (!state.textStyle) return;
  publish({ ...state, textStyle: false });
}

/** Open the Page Setup Manager, closing other chrome floats. */
export function openPageSetup(): void {
  publish({ ...CLOSED, pageSetup: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Page Setup Manager; already closed is a success. */
export function closePageSetup(): void {
  if (!state.pageSetup) return;
  publish({ ...state, pageSetup: false });
}

/** Open the UCS Manager, closing other chrome floats. */
export function openUcsManager(): void {
  publish({ ...CLOSED, ucsManager: true, quickViewRevision: state.quickViewRevision });
}

/** Close the UCS Manager; already closed is a success. */
export function closeUcsManager(): void {
  if (!state.ucsManager) return;
  publish({ ...state, ucsManager: false });
}

/** Open the Edit Drawing Scales dialog, closing other chrome floats. */
export function openScaleListDialog(): void {
  publish({ ...CLOSED, scaleList: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Edit Drawing Scales dialog; already closed is a success. */
export function closeScaleListDialog(): void {
  if (!state.scaleList) return;
  publish({ ...state, scaleList: false });
}

/** Open the Multiline Style dialog, closing other chrome floats. */
export function openMultilineStyleDialog(): void {
  publish({ ...CLOSED, multilineStyle: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Multiline Style dialog; already closed is a success. */
export function closeMultilineStyleDialog(): void {
  if (!state.multilineStyle) return;
  publish({ ...state, multilineStyle: false });
}

/** Open the Drawing Units dialog, closing other chrome floats. */
export function openUnitsDialog(): void {
  publish({ ...CLOSED, unitsDialog: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Drawing Units dialog; already closed is a success. */
export function closeUnitsDialog(): void {
  if (!state.unitsDialog) return;
  publish({ ...state, unitsDialog: false });
}

/** Open the Alias Editor dialog, closing other chrome floats. */
export function openAliasEditor(): void {
  publish({ ...CLOSED, aliasEditor: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Alias Editor dialog; already closed is a success. */
export function closeAliasEditor(): void {
  if (!state.aliasEditor) return;
  publish({ ...state, aliasEditor: false });
}

/** Open the System Variables dialog, closing other chrome floats. */
export function openSystemVariablesDialog(): void {
  publish({ ...CLOSED, systemVariables: true, quickViewRevision: state.quickViewRevision });
}

/** Close the System Variables dialog; already closed is a success. */
export function closeSystemVariablesDialog(): void {
  if (!state.systemVariables) return;
  publish({ ...state, systemVariables: false });
}

/** Open the Point Style dialog, closing other chrome floats. */
export function openPointStyleDialog(): void {
  publish({ ...CLOSED, pointStyle: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Point Style dialog; already closed is a success. */
export function closePointStyleDialog(): void {
  if (!state.pointStyle) return;
  publish({ ...state, pointStyle: false });
}

/** Open the System Variable Monitor surface, closing other chrome floats. */
export function openSystemVariableMonitor(): void {
  publish({ ...CLOSED, systemVariableMonitor: true, quickViewRevision: state.quickViewRevision });
}

/** Close the System Variable Monitor surface; already closed is a success. */
export function closeSystemVariableMonitor(): void {
  if (!state.systemVariableMonitor) return;
  publish({ ...state, systemVariableMonitor: false });
}

/** Open the Table Style dialog, closing other chrome floats. */
export function openTableStyleDialog(): void {
  publish({ ...CLOSED, tableStyle: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Table Style dialog; already closed is a success. */
export function closeTableStyleDialog(): void {
  if (!state.tableStyle) return;
  publish({ ...state, tableStyle: false });
}

/** Open the Table Cell Format dialog, closing other chrome floats. */
export function openTableCellFormatDialog(): void {
  publish({ ...CLOSED, tableCellFormat: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Table Cell Format dialog; already closed is a success. */
export function closeTableCellFormatDialog(): void {
  if (!state.tableCellFormat) return;
  publish({ ...state, tableCellFormat: false });
}

/** Open the Insert Table dialog, closing other chrome floats. */
export function openInsertTable(): void {
  publish({ ...CLOSED, insertTable: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Insert Table dialog; already closed is a success. */
export function closeInsertTable(): void {
  if (!state.insertTable) return;
  publish({ ...state, insertTable: false });
}

/** Open the Block Attribute Manager dialog, closing other chrome floats. */
export function openBlockAttributeManager(): void {
  publish({ ...CLOSED, blockAttributeManager: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Block Attribute Manager dialog; already closed is a success. */
export function closeBlockAttributeManager(): void {
  if (!state.blockAttributeManager) return;
  publish({ ...state, blockAttributeManager: false });
}

/** Open the Enhanced Attribute Editor dialog, closing other chrome floats. */
export function openEnhancedAttributeEditor(): void {
  publish({ ...CLOSED, enhancedAttributeEditor: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Enhanced Attribute Editor dialog; already closed is a success. */
export function closeEnhancedAttributeEditor(): void {
  if (!state.enhancedAttributeEditor) return;
  publish({ ...state, enhancedAttributeEditor: false });
}

/** Open the Attribute Definition dialog, closing other chrome floats. */
export function openAttributeDefinition(): void {
  publish({ ...CLOSED, attributeDefinition: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Attribute Definition dialog; already closed is a success. */
export function closeAttributeDefinition(): void {
  if (!state.attributeDefinition) return;
  publish({ ...state, attributeDefinition: false });
}

/** Open the Drafting Settings dialog, closing other chrome floats. */
export function openDraftingSettings(): void {
  publish({ ...CLOSED, draftingSettings: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Drafting Settings dialog; already closed is a success. */
export function closeDraftingSettings(): void {
  if (!state.draftingSettings) return;
  publish({ ...state, draftingSettings: false });
}

/** Open the Layer Walk dialog, closing other chrome floats. */
export function openLayerWalk(): void {
  publish({ ...CLOSED, layerWalk: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Layer Walk dialog; already closed is a success. */
export function closeLayerWalk(): void {
  if (!state.layerWalk) return;
  publish({ ...state, layerWalk: false });
}

/** Open the Purge dialog, closing other chrome floats. */
export function openPurge(): void {
  publish({ ...CLOSED, purge: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Purge dialog; already closed is a success. */
export function closePurge(): void {
  if (!state.purge) return;
  publish({ ...state, purge: false });
}

/** Open the Plot dialog, closing other chrome floats. */
export function openPlot(): void {
  publish({ ...CLOSED, plot: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Plot dialog; already closed is a success. */
export function closePlot(): void {
  if (!state.plot) return;
  publish({ ...state, plot: false });
}

/** Open the read-only Plot Style Table inspector, closing other chrome floats. */
export function openPlotStyleTable(initialPath = ''): void {
  publish({ ...CLOSED, plotStyleTable: initialPath, quickViewRevision: state.quickViewRevision });
}

/**
 * Open the inspector over the open Plot dialog, keeping Plot mounted behind
 * it (the Plot style table row's pencil path). The stored table name prefills
 * the path field; nothing is applied to the plot.
 */
export function openPlotStyleTableFromPlot(initialPath: string): void {
  publish({ ...state, plotStyleTable: initialPath });
}

/** Close the Plot Style Table inspector; already closed (or the Plot dialog) is a success. */
export function closePlotStyleTable(): void {
  if (state.plotStyleTable === null) return;
  publish({ ...state, plotStyleTable: null });
}

/** Open the read-only Sheet Set (DST) inspector, closing other chrome floats. */
export function openSheetSet(): void {
  publish({ ...CLOSED, sheetSet: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Sheet Set inspector; already closed is a success. */
export function closeSheetSet(): void {
  if (!state.sheetSet) return;
  publish({ ...state, sheetSet: false });
}

/** Open the Export PDF path prompt, closing other chrome floats. */
export function openExportPdf(): void {
  publish({ ...CLOSED, exportPdf: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Export PDF path prompt; already closed is a success. */
export function closeExportPdf(): void {
  if (!state.exportPdf) return;
  publish({ ...state, exportPdf: false });
}

/** Open the Publish Sheets dialog, closing other chrome floats. */
export function openPublish(): void {
  publish({ ...CLOSED, publish: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Publish Sheets dialog; already closed is a success. */
export function closePublish(): void {
  if (!state.publish) return;
  publish({ ...state, publish: false });
}

/** Open the Input Search Options dialog, closing other chrome floats. */
export function openInputSearchOptions(): void {
  publish({ ...CLOSED, inputSearchOptions: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Input Search Options dialog; already closed is a success. */
export function closeInputSearchOptions(): void {
  if (!state.inputSearchOptions) return;
  publish({ ...state, inputSearchOptions: false });
}

/** Close the Find and Replace Text dialog; already closed is a success. */
export function closeFindReplace(): void {
  if (!state.findReplace) return;
  publish({ ...state, findReplace: false });
}

/** Open the classic external-references panel; a repeat open re-focuses it. */
export function openClassicXref(): void {
  publish({ ...CLOSED, classicXref: true, quickViewRevision: state.quickViewRevision });
}

/** Close the classic xref panel; already closed is a success. */
export function closeClassicXref(): void {
  if (!state.classicXref) return;
  publish({ ...state, classicXref: false });
}

/** Open one classic panel; a repeat open re-focuses it and closes the others. */
export function openClassicPanel(panel: ClassicPanelKind): void {
  publish({ ...CLOSED, classicPanel: panel, quickViewRevision: state.quickViewRevision });
}

/** Close the open classic panel; already closed is a success. */
export function closeClassicPanel(): void {
  if (state.classicPanel === null) return;
  publish({ ...state, classicPanel: null });
}

/** Open the workspace selector (a floating panel). */
export function openWorkspaceSelector(): void {
  publish({ ...CLOSED, workspaceSelector: true, quickViewRevision: state.quickViewRevision });
}

/** Close the workspace selector; already closed is a success. */
export function closeWorkspaceSelector(): void {
  if (!state.workspaceSelector) return;
  publish({ ...state, workspaceSelector: false });
}

/** Open the workspace settings dialog in list mode or in save-current mode. */
export function openWorkspaceSettings(mode: WorkspaceDialogMode = 'settings'): void {
  publish({ ...CLOSED, workspaceSettings: mode, quickViewRevision: state.quickViewRevision });
}

/** Close the workspace settings dialog; already closed is a success. */
export function closeWorkspaceSettings(): void {
  if (state.workspaceSettings === null) return;
  publish({ ...state, workspaceSettings: null });
}

/**
 * Open (or re-focus) the Tool Palettes float, closing the other floats.
 *
 * `TOOLPALETTES` and `TPNAVIGATE Blocks` are the same request: this build has
 * exactly one tab (Blocks), so "open on Blocks" and "switch to Blocks" are one
 * state — the panel is already on its only tab, and a repeat word is never a
 * silent nothing.
 */
export function openToolPalettes(): void {
  publish({
    ...CLOSED,
    toolPalettes: true,
    toolPalettesFocus: state.toolPalettesFocus + 1,
    quickViewRevision: state.quickViewRevision,
  });
}

/** Close the Tool Palettes float; already closed is a success. */
export function closeToolPalettes(): void {
  if (!state.toolPalettes) return;
  publish({ ...state, toolPalettes: false });
}

/**
 * Open (or re-focus) the DesignCenter float, closing the other floats.
 *
 * `path` is the folder `ADCNAVIGATE <path>` asked to load; `null` (bare
 * `ADCENTER`) keeps whatever folder the panel already shows and, on a fresh
 * open, shows the idle prompt. Every call bumps the focus revision so a repeat
 * request takes the keyboard instead of silently doing nothing.
 */
export function openDesignCenter(path: string | null = null): void {
  publish({
    ...CLOSED,
    designCenter: true,
    designCenterFocus: state.designCenterFocus + 1,
    designCenterPath: path,
    quickViewRevision: state.quickViewRevision,
  });
}

/** Close the DesignCenter float; already closed is a success. */
export function closeDesignCenter(): void {
  if (!state.designCenter) return;
  publish({ ...state, designCenter: false, designCenterPath: null });
}

/** Open the SQL console. */
export function openSqlConsole(): void {
  publish({ ...CLOSED, sqlConsole: true, quickViewRevision: state.quickViewRevision });
}

/** Close the SQL console; already closed is a success. */
export function closeSqlConsole(): void {
  if (!state.sqlConsole) return;
  publish({ ...state, sqlConsole: false });
}

/** Open the Performance Analyzer float, closing the other floats. */
export function openPerformanceAnalyzer(): void {
  publish({ ...CLOSED, performanceAnalyzer: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Performance Analyzer float; already closed is a success. */
export function closePerformanceAnalyzer(): void {
  if (!state.performanceAnalyzer) return;
  publish({ ...state, performanceAnalyzer: false });
}

/** Open the chrome-local Materials Browser dialog, closing other floats. */
export function openMaterialsBrowser(): void {
  publish({ ...CLOSED, materialsBrowser: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Materials Browser; already closed is a success. */
export function closeMaterialsBrowser(): void {
  if (!state.materialsBrowser) return;
  publish({ ...state, materialsBrowser: false });
}

/**
 * Open the chrome-local Materials Editor directly (`MATEDITOROPEN` or the
 * Browser's Create/Duplicate/Edit), closing other floats. The Browser is not
 * kept behind it: `fromBrowser` lets the Editor's close return to the Browser.
 */
export function openMaterialsEditor(request: MaterialsEditorRequest): void {
  publish({
    ...CLOSED,
    materialsEditor: request,
    quickViewRevision: state.quickViewRevision,
  });
}

/**
 * Hand off from an open Materials Browser to the Editor, keeping the return
 * path. `request` is the Create/Duplicate/Edit intent; the Browser closes so
 * only one modal is mounted.
 */
export function openMaterialsEditorFromBrowser(
  request: Pick<MaterialsEditorRequest, 'mode' | 'material'>,
): void {
  publish({
    ...state,
    materialsBrowser: false,
    materialsEditor: { ...request, fromBrowser: true },
  });
}

/** Close the Materials Editor; already closed is a success. */
export function closeMaterialsEditor(): void {
  if (state.materialsEditor === null) return;
  publish({ ...state, materialsEditor: null });
}

/**
 * Open the Tray Settings surface.
 *
 * It floats over the drawing (no backdrop) and owns exactly one control — the
 * session `TRAYSETTINGS` flag — so opening it never changes anything.
 */
export function openTraySettings(): void {
  publish({ ...CLOSED, traySettings: true, quickViewRevision: state.quickViewRevision });
}

/** Close the Tray Settings surface; already closed is a success. */
export function closeTraySettings(): void {
  if (!state.traySettings) return;
  publish({ ...state, traySettings: false });
}

/** Reset the store. Contract tests call this between cases. */
export function resetChromeSurfaces(): void {
  publish(CLOSED);
}
