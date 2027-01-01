// Split out of `local-selectors.ts` (piece 2) to keep both files within the 500-line gate.
import { useCallback } from 'react';
import { invoke } from '../host/invoke.ts';
import { domainCommand, writeDomain } from '../domains/domains.ts';
import type { DomainId } from '../domains/domains.ts';
import { previewDomain, setSwitcherOpen } from '../domains/store.ts';
import type { Translator } from '../i18n.ts';
import type { LayoutMode } from '../layout/layout-mode.ts';
import { DOCKED_PANEL_REFUSAL_KEY, dockedPaletteOpenable } from '../layout/layout-surfaces.ts';
import { isLayersCommand } from '../layers/layers.ts';
import { isParametersCloseCommand, isParametersCommand } from '../params/params.ts';
import { closeParamsPanel, openParamsPanel } from '../params/panel.ts';
import { openDraftingSettings, openTraySettings } from '../chrome/surfaces.ts';
import { designCenterNavigatePath } from '../tools/design-center.ts';
import { openRecorderPanel } from '../recorder/panel.ts';
import { isActionManagerOpenCommand } from '../recorder/recorder.ts';
import { isOptionsCommand } from '../options/options.ts';
import { isFindReplaceDialogCommand } from '../search/find-replace.ts';
import { isNamedViewsDialogCommand } from '../cad/named-views.ts';
import { isQuickSelectDialogCommand } from '../properties/quick-select.ts';
import { isSelectionFilterDialogCommand } from '../cad/selection-filter-dialog.ts';
import { isPurgeDialogCommand } from './purge-dialog.ts';
import { isInputSearchOptionsDialogCommand } from './input-search-options.ts';
import { isCopyHistCommand } from './history-copy.ts';
import { isPlotDialogCommand } from '../cad/plot-dialog.ts';
import { isPlotStyleTableDialogCommand } from '../cad/plot-style-table.ts';
import { isSheetSetDialogCommand } from '../cad/sheet-set.ts';
import { isExportPdfDialogCommand } from '../cad/exportpdf-dialog.ts';
import { isPublishDialogCommand } from '../cad/publish-dialog.ts';
import { isDrawingPropertiesDialogCommand } from '../properties/drawing-properties.ts';
import { isDimensionStyleDialogCommand } from '../properties/dimension-style.ts';
import { isMLeaderStyleDialogCommand } from '../properties/mleader-style.ts';
import { isTextStyleDialogCommand } from '../properties/text-style.ts';
import { isPageSetupDialogCommand } from '../cad/page-setup.ts';
import { isUcsManagerDialogCommand } from '../cad/ucs-manager.ts';
import { isScaleListDialogCommand } from '../cad/scale-list.ts';
import { isMultilineStyleDialogCommand } from '../cad/multiline-style.ts';
import { isUnitsDialogCommand } from '../cad/units-dialog.ts';
import { isAliasEditorDialogCommand } from '../cad/alias-editor.ts';
import { isSystemVariablesDialogCommand, isSystemVariableMonitorDialogCommand } from '../cad/system-variables.ts';
import { isPointStyleDialogCommand } from '../cad/point-style.ts';
import { isTableStyleDialogCommand } from '../cad/table-style.ts';
import { isInsertTableDialogCommand } from '../cad/insert-table-dialog.ts';
import {
  isBattmanDialogCommand,
  isEnhancedAttributeEditorDialogCommand,
} from '../cad/block-attribute-dialog.ts';
import { isAttributeDefinitionDialogCommand } from '../cad/attribute-definition.ts';
import { isImageAdjustDialogCommand } from '../properties/image-adjust.ts';
import { isHatchEditDialogCommand } from '../cad/hatch-edit.ts';
import { isFieldDialogCommand } from '../cad/field-dialog.ts';
import { isDataExtractionDialogCommand } from '../data-extraction/data-extraction.ts';
import { isLayerWalkDialogCommand } from '../layers/layer-walk.ts';
import { isPropertiesCommand } from '../properties/properties.ts';
import {
  isExternalReferencesCloseCommand,
  isResourcesCommand,
  isXrefPanelCommand,
} from '../references/references.ts';
import { isFontsCommand } from '../fonts/fonts.ts';
import {
  dashToolbarVisibility,
  dynModeValue,
  dynPromptValue,
  isAboutCommand,
  isClassicGroupCommand,
  isClassicImageCommand,
  isClassicInsertCommand,
  isClassicLayerCommand,
  isClassicXRefCommand,
  isCleanScreenOffCommand,
  isCleanScreenOnCommand,
  isCommandLineCommand,
  isCommandLineHideCommand,
  isDSettingsCommand,
  isFileTabCloseCommand,
  isFileTabCommand,
  isHidePalettesCommand,
  isLayerCloseCommand,
  isMaterialsBrowserOpenCommand,
  isMaterialsEditorOpenCommand,
  isPerfAnalyzerCloseCommand,
  isPerfAnalyzerCommand,
  isSqlCommand,
  isPmToggleCommand,
  isPropertiesCloseCommand,
  isQuickCalcCloseCommand,
  isQuickCalcCommand,
  isQuickPropertiesCommand,
  isQuickViewDrawingCloseCommand,
  isQuickViewDrawingCommand,
  isQuickViewLayoutCloseCommand,
  isQuickViewLayoutCommand,
  isRibbonCloseCommand,
  isRibbonCommand,
  isShowPalettesCommand,
  isToolbarCommand,
  isToolPalettesCloseCommand,
  isToolPalettesCommand,
  isTraySettingsCommand,
  isUpdateThumbsNowCommand,
  isWorkspaceCommand,
  isWorkspaceSaveCommand,
  isWorkspaceSettingsCommand,
  isDesignCenterCommand,
  isDesignCenterCloseCommand,
  TOOL_PALETTES_BLOCKS_TAB,
  toolPalettesTab,
} from './chrome-commands.ts';
import type { ClassicPanelKind, QuickViewKind, WorkspaceDialogMode } from '../chrome/surfaces.ts';


/** One selector's destination. `refused` names the panel the layout cannot show. */
export type LocalSelectorResult =
  | { readonly kind: 'options'; readonly tab: string | null }
  | { readonly kind: 'findReplace' }
  | { readonly kind: 'namedViews' }
  | { readonly kind: 'quickSelect' }
  /** Open the AutoCAD 2024-style Object Selection Filters dialog (bare `FILTER`). */
  | { readonly kind: 'selectionFilter' }
  /** Open the AutoCAD 2024-style Purge dialog (bare `PURGE`). */
  | { readonly kind: 'purge' }
  /** Open the AutoCAD 2024-style Plot dialog (bare `PLOT` or `PRINT`). */
  | { readonly kind: 'plot' }
  /** Open the read-only Plot Style Table inspector (bare `STYLESMANAGER`). */
  | { readonly kind: 'plotStyleTable' }
  /** Open the read-only Sheet Set inspector (bare `SHEETSET`). */
  | { readonly kind: 'sheetSet' }
  /** Open the Export PDF path prompt (bare `EXPORTPDF`; argument forms stay the host's). */
  | { readonly kind: 'exportPdf' }
  /** Open the Publish Sheets dialog (bare `PUBLISH`; argument forms stay the host's). */
  | { readonly kind: 'publish' }
  /**
   * Copy the F2 command history text to the system clipboard (bare `COPYHIST`).
   *
   * Document-scoped like its admission: with no drawing the submit path leaves
   * the line to `admitCommandText` (`plot.no_document`) instead of copying, so
   * the one admission gate is unchanged.
   */
  | { readonly kind: 'copyHistory' }
  /** Open the AutoCAD 2024-style Input Search Options dialog (bare `INPUTSEARCHOPTIONS`). */
  | { readonly kind: 'inputSearchOptions' }
  | { readonly kind: 'drawingProperties' }
  | { readonly kind: 'dimensionStyle' }
  | { readonly kind: 'multileaderStyle' }
  | { readonly kind: 'textStyle' }
  /** Open the Page Setup Manager (bare `PAGESETUP`). */
  | { readonly kind: 'pageSetup' }
  | { readonly kind: 'ucsManager' }
  | { readonly kind: 'scaleList' }
  | { readonly kind: 'multilineStyle' }
  | { readonly kind: 'unitsDialog' }
  | { readonly kind: 'aliasEditor' }
  | { readonly kind: 'systemVariables' }
  | { readonly kind: 'systemVariableMonitor' }
  | { readonly kind: 'pointStyle' }
  | { readonly kind: 'tableStyle' }
  /**
   * Open the Insert Table dialog (bare `TABLE`).
   *
   * The argument forms (`TABLE <rows> <cols> <col_width> <row_height> <x> <y>`
   * and `-TABLE …`) and the sibling table words (`TABLEDIT`, `TABLEEXPORT`,
   * `TABLESTYLE`) keep reaching the router, so only the bare token lands here.
   */
  | { readonly kind: 'insertTable' }
  /** Open the Block Attribute Manager dialog (bare `BATTMAN`). */
  | { readonly kind: 'blockAttributeManager' }
  /** Open the Enhanced Attribute Editor dialog (bare `EATTEDIT`). */
  | { readonly kind: 'enhancedAttributeEditor' }
  /**
   * Open the Attribute Definition dialog (bare `ATTDEF`).
   *
   * The argument forms (`ATTDEF <block> <tag> <default> …`, `-ATTDEF …`) and the
   * neighbouring attribute words keep reaching the router, so only the bare
   * token lands here.
   */
  | { readonly kind: 'attributeDefinition' }
  /** Open the AutoCAD 2024-style Drafting Settings dialog (`DSETTINGS`). */
  | { readonly kind: 'draftingSettings' }
  | { readonly kind: 'quickProperties' }
  | { readonly kind: 'imageAdjust' }
  /**
   * Open the Hatch Edit dialog (bare `HATCHEDIT`).
   *
   * Every argument form (`HATCHEDIT ANGLE 45`, `HATCHEDIT PATTERN ANSI31`,
   * `-HATCHEDIT …`) is the host's typed write and keeps reaching the router, so
   * only the bare token lands here. The dialog needs no layout of its own: the
   * compact layout renders the same modal.
   */
  | { readonly kind: 'hatchEdit' }
  /**
   * Open the Field dialog (bare `FIELD`).
   *
   * Every argument form (`FIELD DATE Date …`, `FIELD DOCUMENT Title …`) is the
   * host's typed creation line and keeps reaching the router, so only the bare
   * token lands here.
   */
  | { readonly kind: 'field' }
  /** Open the Data Extraction dialog (bare `DATAEXTRACTION`). */
  | { readonly kind: 'dataExtraction' }
  | { readonly kind: 'layerWalk' }
  /** Open the domain switcher (`domain: null`) or apply one domain. */
  | { readonly kind: 'domain'; readonly domain: DomainId | null }
  /** A typed `DOMAIN <token>` this build does not know; `token` is verbatim. */
  | { readonly kind: 'domainUnknown'; readonly token: string }
  | { readonly kind: 'resources' }
  /** Close the References panel (`EXTERNALREFERENCESCLOSE`; already closed is a success). */
  | { readonly kind: 'resourcesClose' }
  | { readonly kind: 'properties' }
  /** Open the Parameters Manager panel (`PARAMETERS`). */
  | { readonly kind: 'parameters' }
  /** Close the Parameters Manager panel; already closed is a success. */
  | { readonly kind: 'parametersClose' }
  /** Open the Action Recorder panel (`ACTMANAGER`). */
  | { readonly kind: 'recorder' }
  | { readonly kind: 'layers' }
  | { readonly kind: 'fonts' }
  | { readonly kind: 'about' }
  /** Set the chrome's clean-screen state to `value` (never a toggle). */
  | { readonly kind: 'cleanScreen'; readonly value: boolean }
  /**
   * The near-cursor dynamic prompt: `toggle` flips the chrome's own flag, a
   * boolean sets it (`DYNPROMPT 0|OFF` / `1|ON`). Never sent to the router.
   */
  | { readonly kind: 'dynamicPrompt'; readonly value: boolean | 'toggle' }
  /**
   * Set the persisted `DYNMODE` (`0..3`); `missing` is the bare word, answered
   * with the "needs a value" sentence and never sent to the router.
   */
  | { readonly kind: 'dynMode'; readonly value: number | 'missing' }
  /** Close the properties window; already closed is a success, not a refusal. */
  | { readonly kind: 'propertiesClose' }
  /** Close the layers palette; already closed is a success, not a refusal. */
  | { readonly kind: 'layersClose' }
  /** Set the command line's visibility (COMMANDLINE shows, COMMANDLINEHIDE hides). */
  | { readonly kind: 'commandLine'; readonly value: boolean }
  /** Set the ribbon's visibility (RIBBON shows, RIBBONCLOSE hides). */
  | { readonly kind: 'ribbon'; readonly value: boolean }
  /** Set ribbon + palettes + drawing tabs together (HIDEPALETTES/SHOWPALETTES). */
  | { readonly kind: 'paletteChrome'; readonly value: boolean }
  /** Flip that same palette-chrome state (`PMTOGGLE`; two calls restore it). */
  | { readonly kind: 'paletteToggle' }
  /** Open (or re-focus) the classic external-references panel (`CLASSICXREF`). */
  | { readonly kind: 'classicXref' }
  /** Open one classic block/group/image panel (`CLASSICINSERT`/`GROUP`/`IMAGE`). */
  | { readonly kind: 'classicPanel'; readonly panel: ClassicPanelKind }
  /** Set the drawing-tab strip's visibility (FILETAB shows, FILETABCLOSE hides). */
  | { readonly kind: 'fileTabs'; readonly value: boolean }
  /** Open one Quick View panel (a repeat open re-focuses it). */
  | { readonly kind: 'quickView'; readonly panel: QuickViewKind }
  /** Close one Quick View panel; already closed is a success, not a refusal. */
  | { readonly kind: 'quickViewClose'; readonly panel: QuickViewKind }
  /** Refresh the Quick View preview cards now (no file writes). */
  | { readonly kind: 'updateThumbs' }
  /** Open (`true`) or close (`false`) the QuickCalc dialog. */
  | { readonly kind: 'quickCalc'; readonly value: boolean }
  /** Set the quick-access toolbar strip's visibility (TOOLBAR shows, -TOOLBAR HIDE hides). */
  | { readonly kind: 'toolbar'; readonly value: boolean }
  /** Open the workspace selector. */
  | { readonly kind: 'workspace' }
  /** Open the workspace settings dialog in list or save-current mode. */
  | { readonly kind: 'workspaceSettings'; readonly mode: WorkspaceDialogMode }
  /** Open the Tray Settings surface (`TRAYSETTINGS`, typed form only). */
  | { readonly kind: 'traySettings' }
  /** `TRAYSETTINGS` on a carrier with no status bar/tray: refused in words. */
  | { readonly kind: 'traySettingsUnavailable' }
  /** Open (or re-focus) the Tool Palettes float (`TOOLPALETTES`). */
  | { readonly kind: 'toolPalettes' }
  /** Open the SQL console (`SQL`). */
  | { readonly kind: 'sqlConsole' }
  /** Close the Tool Palettes float; already closed is a success. */
  | { readonly kind: 'toolPalettesClose' }
  /** Show one Tool Palettes tab (`TPNAVIGATE <tab>`); the dispatch refuses any but Blocks. */
  | { readonly kind: 'toolPalettesTab'; readonly tab: string }
  /** Open (or re-focus) the DesignCenter folder browser (`ADCENTER`). */
  | { readonly kind: 'designCenter' }
  /** Close the DesignCenter float; already closed is a success (`ADCCLOSE`). */
  | { readonly kind: 'designCenterClose' }
  /**
   * Open the DesignCenter float and load one local folder (`ADCNAVIGATE [path]`).
   * An empty path opens the float and asks for a path instead of succeeding
   * silently; the host read decides whether the path exists.
   */
  | { readonly kind: 'designCenterNavigate'; readonly path: string }
  /** Open (`true`) or close (`false`) the Performance Analyzer float. */
  | { readonly kind: 'performanceAnalyzer'; readonly value: boolean }
  /** Open the chrome-local Materials Browser (`MATBROWSEROPEN`). */
  | { readonly kind: 'materialsBrowser' }
  /** Open the chrome-local Materials Editor (`MATEDITOROPEN`). */
  | { readonly kind: 'materialsEditor' }
  | { readonly kind: 'refused'; readonly panelKey: string };

/** The panel labels the layout refusal names (the docked palettes with no sheet). */
export const LOCAL_SELECTOR_PANEL_KEYS = Object.freeze({
  layers: 'layers.panel',
});

/**
 * The refusal sentence for a `TPNAVIGATE` tab, or `null` when it opens the panel.
 *
 * This build's Tool Palettes has exactly one tab, Blocks. Any other name (and
 * the bare word, which names no tab) is answered with a clear sentence instead
 * of a silent success or a router line.
 */
export function toolPalettesTabRefusalKey(tab: string): string | null {
  if (tab === TOOL_PALETTES_BLOCKS_TAB) return null;
  return tab === '' ? 'toolpalettes.refusal.no_tab' : 'toolpalettes.refusal.only_blocks';
}

/**
 * Resolve typed text to the chrome-local surface it opens, or `null` when the
 * line belongs to the router.
 *
 * The order mirrors the old inline branch: dialog selectors first, then the
 * desktop palette windows. `LAYER`/`CLASSICLAYER` are refused where the palette
 * layer is not rendered; `FONTS`/`RESOURCES`/`PROPERTIES`/`QUICKPROPERTIES` all
 * have a compact sheet and are never refused by layout. `ABOUT` opens the
 * existing host-owned dialog and is likewise layout-independent. `CLEANSCREENON`
 * only sets the chrome's own clean-screen state, so it too needs no layout;
 * `CLEANSCREENOFF` clears that same state and is resolved directly after it.
 * `PROPERTIESCLOSE` closes the properties surface and is resolved last: it is
 * layout-independent because closing an already-closed surface is a valid no-op
 * on every layout; `LAYERCLOSE` closes the layers palette right after it for the
 * same reason.
 *
 * The UI-visibility and window selectors (`RIBBON*`, `FILETAB*`,
 * `HIDEPALETTES`/`SHOWPALETTES`, `TOOLBAR`/`-TOOLBAR`, the two Quick View
 * pairs, `QUICKCALC`/`QCCLOSE`, `UPDATETHUMBSNOW`, `WORKSPACE*`) only set chrome
 * state or open a chrome-owned surface, so none of them depends on the layout or
 * on a document. `TOOLPALETTES*`, `TPNAVIGATE` and `PERFANALYZER*` are the same
 * kind of word: a chrome float and its idempotent close, and a tab name that is
 * answered (and, for any tab but Blocks, refused in words) locally.
 */
export function localSelectorFor(text: string, layout: LayoutMode): LocalSelectorResult | null {
  const domain = domainCommand(text);
  if (domain?.kind === 'open') return { kind: 'domain', domain: null };
  if (domain?.kind === 'set') return { kind: 'domain', domain: domain.domain };
  if (domain?.kind === 'unknown') return { kind: 'domainUnknown', token: domain.token };
  if (isOptionsCommand(text)) return { kind: 'options', tab: null };
  if (isFindReplaceDialogCommand(text)) return { kind: 'findReplace' };
  if (isNamedViewsDialogCommand(text)) return { kind: 'namedViews' };
  if (isQuickSelectDialogCommand(text)) return { kind: 'quickSelect' };
  if (isSelectionFilterDialogCommand(text)) return { kind: 'selectionFilter' };
  if (isPurgeDialogCommand(text)) return { kind: 'purge' };
  if (isPlotDialogCommand(text)) return { kind: 'plot' };
  if (isPlotStyleTableDialogCommand(text)) return { kind: 'plotStyleTable' };
  if (isSheetSetDialogCommand(text)) return { kind: 'sheetSet' };
  if (isExportPdfDialogCommand(text)) return { kind: 'exportPdf' };
  if (isPublishDialogCommand(text)) return { kind: 'publish' };
  if (isCopyHistCommand(text)) return { kind: 'copyHistory' };
  if (isInputSearchOptionsDialogCommand(text)) return { kind: 'inputSearchOptions' };
  if (isDrawingPropertiesDialogCommand(text)) return { kind: 'drawingProperties' };
  if (isDimensionStyleDialogCommand(text)) return { kind: 'dimensionStyle' };
  if (isMLeaderStyleDialogCommand(text)) return { kind: 'multileaderStyle' };
  if (isTextStyleDialogCommand(text)) return { kind: 'textStyle' };
  if (isPageSetupDialogCommand(text)) return { kind: 'pageSetup' };
  if (isUcsManagerDialogCommand(text)) return { kind: 'ucsManager' };
  if (isScaleListDialogCommand(text)) return { kind: 'scaleList' };
  if (isMultilineStyleDialogCommand(text)) return { kind: 'multilineStyle' };
  if (isUnitsDialogCommand(text)) return { kind: 'unitsDialog' };
  if (isAliasEditorDialogCommand(text)) return { kind: 'aliasEditor' };
  if (isSystemVariablesDialogCommand(text)) return { kind: 'systemVariables' };
  if (isSystemVariableMonitorDialogCommand(text)) return { kind: 'systemVariableMonitor' };
  if (isPointStyleDialogCommand(text)) return { kind: 'pointStyle' };
  if (isTableStyleDialogCommand(text)) return { kind: 'tableStyle' };
  if (isInsertTableDialogCommand(text)) return { kind: 'insertTable' };
  if (isBattmanDialogCommand(text)) return { kind: 'blockAttributeManager' };
  if (isEnhancedAttributeEditorDialogCommand(text)) return { kind: 'enhancedAttributeEditor' };
  // Bare `ATTDEF` is the dialog; the typed `ATTDEF <block> <tag> <default> …`
  // line is the host's write and is never intercepted.
  if (isAttributeDefinitionDialogCommand(text)) return { kind: 'attributeDefinition' };
  if (isDSettingsCommand(text)) return { kind: 'draftingSettings' };
  if (isImageAdjustDialogCommand(text)) return { kind: 'imageAdjust' };
  // Bare `HATCHEDIT` is the dialog; every option-bearing line is the host's.
  if (isHatchEditDialogCommand(text)) return { kind: 'hatchEdit' };
  // Bare `FIELD` is the dialog; the typed creation line is the host's.
  if (isFieldDialogCommand(text)) return { kind: 'field' };
  // Bare `DATAEXTRACTION` is the dialog; the typed path form is the host's
  // export and never intercepted here.
  if (isDataExtractionDialogCommand(text)) return { kind: 'dataExtraction' };
  if (isQuickPropertiesCommand(text)) {
    return layout === 'mobile' ? { kind: 'properties' } : { kind: 'quickProperties' };
  }
  if (isLayerWalkDialogCommand(text)) return { kind: 'layerWalk' };
  if (isCommandLineCommand(text)) return { kind: 'commandLine', value: true };
  if (isCommandLineHideCommand(text)) return { kind: 'commandLine', value: false };
  if (isRibbonCommand(text)) return { kind: 'ribbon', value: true };
  if (isRibbonCloseCommand(text)) return { kind: 'ribbon', value: false };
  if (isFileTabCommand(text)) return { kind: 'fileTabs', value: true };
  if (isFileTabCloseCommand(text)) return { kind: 'fileTabs', value: false };
  if (isHidePalettesCommand(text)) return { kind: 'paletteChrome', value: false };
  if (isShowPalettesCommand(text)) return { kind: 'paletteChrome', value: true };
  if (isPmToggleCommand(text)) return { kind: 'paletteToggle' };
  if (isClassicXRefCommand(text)) return { kind: 'classicXref' };
  if (isClassicInsertCommand(text)) return { kind: 'classicPanel', panel: 'insert' };
  if (isClassicGroupCommand(text)) return { kind: 'classicPanel', panel: 'group' };
  if (isClassicImageCommand(text)) return { kind: 'classicPanel', panel: 'image' };
  if (isQuickViewDrawingCommand(text)) return { kind: 'quickView', panel: 'drawings' };
  if (isQuickViewDrawingCloseCommand(text)) return { kind: 'quickViewClose', panel: 'drawings' };
  if (isQuickViewLayoutCommand(text)) return { kind: 'quickView', panel: 'layouts' };
  if (isQuickViewLayoutCloseCommand(text)) return { kind: 'quickViewClose', panel: 'layouts' };
  if (isQuickCalcCommand(text)) return { kind: 'quickCalc', value: true };
  if (isQuickCalcCloseCommand(text)) return { kind: 'quickCalc', value: false };
  if (isUpdateThumbsNowCommand(text)) return { kind: 'updateThumbs' };
  // `-TOOLBAR SHOW|HIDE` first: its bare form is a different word (`TOOLBAR`).
  const toolbar = dashToolbarVisibility(text);
  if (toolbar !== null) return { kind: 'toolbar', value: toolbar };
  if (isToolbarCommand(text)) return { kind: 'toolbar', value: true };
  if (isWorkspaceCommand(text)) return { kind: 'workspace' };
  if (isWorkspaceSaveCommand(text)) return { kind: 'workspaceSettings', mode: 'save' };
  if (isWorkspaceSettingsCommand(text)) return { kind: 'workspaceSettings', mode: 'settings' };
  // `RESOURCES`, `XREF` and `EXTERNALREFERENCES` open the one References panel on
  // the same `cad_status.references` rows (no second report is sent); the
  // close word closes that panel and is an idempotent success when already shut.
  if (isResourcesCommand(text) || isXrefPanelCommand(text)) return { kind: 'resources' };
  if (isExternalReferencesCloseCommand(text)) return { kind: 'resourcesClose' };
  if (isFontsCommand(text)) return { kind: 'fonts' };
  if (isPropertiesCommand(text)) return { kind: 'properties' };
  // The Parameters Manager is a document-wide panel with no router command of its
  // own: bare `PARAMETERS` opens it and `PARAMETERSCLOSE` closes it. The writes it
  // performs are the dashed `-PARAMETERS` router command, never these words.
  if (isParametersCommand(text)) return { kind: 'parameters' };
  if (isParametersCloseCommand(text)) return { kind: 'parametersClose' };
  // `ACTMANAGER` opens the recorder panel; its LIST/PLAY/DELETE/CONTINUE forms
  // are the host command line and fall through to the router.
  if (isActionManagerOpenCommand(text)) return { kind: 'recorder' };
  if (isLayersCommand(text)) {
    return dockedPaletteOpenable(layout)
      ? { kind: 'layers' }
      : { kind: 'refused', panelKey: LOCAL_SELECTOR_PANEL_KEYS.layers };
  }
  if (isClassicLayerCommand(text)) {
    return dockedPaletteOpenable(layout)
      ? { kind: 'layers' }
      : { kind: 'refused', panelKey: LOCAL_SELECTOR_PANEL_KEYS.layers };
  }
  if (isAboutCommand(text)) return { kind: 'about' };
  if (isCleanScreenOnCommand(text)) return { kind: 'cleanScreen', value: true };
  if (isCleanScreenOffCommand(text)) return { kind: 'cleanScreen', value: false };
  const dynamicPrompt = dynPromptValue(text);
  if (dynamicPrompt !== null) return { kind: 'dynamicPrompt', value: dynamicPrompt };
  const dynMode = dynModeValue(text);
  if (dynMode !== null) return { kind: 'dynMode', value: dynMode };
  if (isPropertiesCloseCommand(text)) return { kind: 'propertiesClose' };
  if (isLayerCloseCommand(text)) return { kind: 'layersClose' };
  // The two chrome floats own no shell state and need no document, so they are
  // layout-independent like the closes above; a close on any layout is a
  // success. `TPNAVIGATE` keeps every tab name local (the dispatch refuses the
  // ones this build does not have), so no `TPNAVIGATE …` line reaches the router.
  // `TRAYSETTINGS` typed opens the tray surface; the surface's checkbox sends the
  // same word programmatically (which falls through to the router and toggles the
  // session flag). The compact layout has no status bar/tray, so it refuses the
  // typed word by name instead of opening a surface with nothing to configure.
  if (isTraySettingsCommand(text)) {
    return layout === 'mobile' ? { kind: 'traySettingsUnavailable' } : { kind: 'traySettings' };
  }
  if (isToolPalettesCommand(text)) return { kind: 'toolPalettes' };
  if (isToolPalettesCloseCommand(text)) return { kind: 'toolPalettesClose' };
  const tab = toolPalettesTab(text);
  if (tab !== null) return { kind: 'toolPalettesTab', tab };
  if (isSqlCommand(text)) return { kind: 'sqlConsole' };
  // Materials Browser/Editor entry words: chrome-local dialogs that read
  // `cad_materials`/`cad_textures` and dispatch typed MATERIAL/PAINT lines, so
  // they never reach the router.
  if (isMaterialsBrowserOpenCommand(text)) return { kind: 'materialsBrowser' };
  if (isMaterialsEditorOpenCommand(text)) return { kind: 'materialsEditor' };
  // DesignCenter's read-only folder browser: open, idempotent close, and the
  // path-taking navigation word. The path keeps its case; existence is the
  // host read's decision, not a local guess.
  if (isDesignCenterCommand(text)) return { kind: 'designCenter' };
  if (isDesignCenterCloseCommand(text)) return { kind: 'designCenterClose' };
  const designCenterPath = designCenterNavigatePath(text);
  if (designCenterPath !== null) return { kind: 'designCenterNavigate', path: designCenterPath };
  if (isPerfAnalyzerCommand(text)) return { kind: 'performanceAnalyzer', value: true };
  if (isPerfAnalyzerCloseCommand(text)) return { kind: 'performanceAnalyzer', value: false };
  return null;
}
