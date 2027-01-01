import { CLOSED, LISTENERS, chromeSurfaceSnapshot, closeDataExtraction, closeDimensionStyle, closeDrawingProperties, closeField, closeHatchEdit, closeImageAdjust, closeMultileaderStyle, closeNamedViews, closePageSetup, closeQuickCalc, closeQuickSelect, closeQuickView, closeSelectionFilter, closeTextStyle, closeUcsManager, openDataExtraction, openDimensionStyle, openDrawingProperties, openField, openFindReplace, openHatchEdit, openImageAdjust, openMultileaderStyle, openNamedViews, openPageSetup, openQuickCalc, openQuickSelect, openQuickView, openScaleListDialog, openSelectionFilter, openTextStyle, openUcsManager, publish, refreshQuickView, state, subscribeChromeSurfaces } from "./quick-view-kind.ts";
import type { ChromeSurfaceState, ClassicPanelKind, MaterialsEditorRequest, QuickViewKind, WorkspaceDialogMode } from "./quick-view-kind.ts";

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

/**
 * Open the Publish Sheets dialog, closing other chrome floats.
 *
 * `preselected` is the layout-list row the dialog starts with checked (the
 * layout menu's "Publish Selected Layouts..." passes the clicked/active
 * paper layout); `null` keeps the bare-`PUBLISH` default (every paper layout).
 */
export function openPublish(preselected: readonly number[] | null = null): void {
  publish({
    ...CLOSED,
    publish: true,
    publishPreselected: preselected && preselected.length > 0 ? [...preselected] : null,
    quickViewRevision: state.quickViewRevision,
  });
}

/** Close the Publish Sheets dialog; already closed is a success. */
export function closePublish(): void {
  if (!state.publish) return;
  publish({ ...state, publish: false, publishPreselected: null });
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
export { chromeSurfaceSnapshot, closeDataExtraction, closeDimensionStyle, closeDrawingProperties, closeField, closeHatchEdit, closeImageAdjust, closeMultileaderStyle, closeNamedViews, closePageSetup, closeQuickCalc, closeQuickSelect, closeQuickView, closeSelectionFilter, closeTextStyle, closeUcsManager, openDataExtraction, openDimensionStyle, openDrawingProperties, openField, openFindReplace, openHatchEdit, openImageAdjust, openMultileaderStyle, openNamedViews, openPageSetup, openQuickCalc, openQuickSelect, openQuickView, openScaleListDialog, openSelectionFilter, openTextStyle, openUcsManager, refreshQuickView, subscribeChromeSurfaces } from "./quick-view-kind.ts";
export type { ChromeSurfaceState, ClassicPanelKind, MaterialsEditorRequest, QuickViewKind, WorkspaceDialogMode } from "./quick-view-kind.ts";
