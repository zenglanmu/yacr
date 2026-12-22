// The chrome-local command line selectors, in one pure table plus one thin
// React hook.
//
// These words never reach the router: the shell answers them itself. Keeping the
// decision here means `App.tsx` owns no per-selector branch and a new selector
// cannot be added without also answering the layout question (a palette window on
// the compact layout is a refusal in the catalog's own words, never a flag that
// paints nothing).
//
// `FONTS` is deliberately **not** refused on mobile: the compact layout renders
// the same panel as a floating sheet, exactly like `RESOURCES`. `PROPERTIES` is
// the same case for the same reason: the compact layout mounts the properties
// inspector as its own bottom sheet, so the word opens a real surface there
// instead of being refused. `QUICKPROPERTIES` opens the compact desktop Quick
// Properties float and keeps that same properties sheet on the compact layout.
// `ABOUT` opens the same dialog the File tab's About action opens, so it needs
// no layout either.
// `INPUTSEARCHOPTIONS` opens the local Input Search Options dialog (the command
// line's right-click menu row opens the same surface); it is a machine-local
// preference dialog, so it needs neither a layout nor a document.
// `CLEANSCREENON` sets the existing clean-screen state, so it needs no layout;
// `CLEANSCREENOFF` clears that same state and needs no layout either.
// `PROPERTIESCLOSE` closes the properties surface (window or sheet), so it
// likewise needs no layout: closing a surface that is already closed is an
// idempotent success, not a refusal.
// `LAYER`/`CLASSICLAYER` are the remaining docked-palette selectors: the layers
// palette has **no** compact equivalent, so those two are still refused there in
// the catalog's words. `LAYERCLOSE` closes the palette for the same reason, and is
// resolved right after it: a second close on any layout is still a success.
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

/** What the hook does for each resolved selector. */
export interface LocalSelectorHost {
  readonly layout: LayoutMode;
  readonly translate: Translator;
  /** Whether a document owns the domain (`DOMAIN <id>` writes it vs. previews). */
  readonly documentLabel: string | null;
  readonly clearResult: () => void;
  readonly clearDraft: () => void;
  readonly requestOptions: (tab: string | null) => void;
  /** Open the Find and Replace Text dialog (bare `FIND`, Annotate Text entry). */
  readonly openFindReplace: () => void;
  /** Open the Named Views manager (bare `VIEW`). */
  readonly openNamedViews: () => void;
  /** Open the Quick Select dialog (bare `QSELECT`, Properties header, CAD menu). */
  readonly openQuickSelect: () => void;
  /** Open the Object Selection Filters dialog (bare `FILTER`; argument forms stay the host's). */
  readonly openSelectionFilter: () => void;
  /** Open the Purge dialog (bare `PURGE`; typed `PURGE <KIND>` stays the host's). */
  readonly openPurge: () => void;
  /** Open the Plot dialog (bare `PLOT` / `PRINT`; argument forms stay the host's). */
  readonly openPlot: () => void;
  /** Open the Export PDF path prompt (bare `EXPORTPDF`; argument forms stay the host's). */
  readonly openExportPdf: () => void;
  /**
   * Open the Publish Sheets dialog (bare `PUBLISH`; `PUBLISH PDF ...` and
   * `-PUBLISH` stay the host's).
   */
  readonly openPublish: () => void;
  /** Open the Input Search Options dialog (bare `INPUTSEARCHOPTIONS`; local preferences). */
  readonly openInputSearchOptions: () => void;
  /** Open the Drawing Properties dialog (bare `DWGPROPS`). */
  readonly openDrawingProperties: () => void;
  /** Open the Dimension Style Manager (bare `DIMSTYLE`). */
  readonly openDimensionStyle: () => void;
  /** Open the Multileader Style Manager (bare MLEADERSTYLE). */
  readonly openMultileaderStyle: () => void;
  /** Open the Text Style Manager (bare STYLE). */
  readonly openTextStyle: () => void;
  /** Open the Page Setup Manager (bare PAGESETUP; its Modify... opens the form). */
  readonly openPageSetup: () => void;
  /** Open the UCS Manager (bare UCSMAN). */
  readonly openUcsManager: () => void;
  /** Open the Edit Drawing Scales dialog (bare SCALELISTEDIT). */
  readonly openScaleListDialog: () => void;
  /** Open the Multiline Style dialog (bare MLSTYLE). */
  readonly openMultilineStyleDialog: () => void;
  /** Open the Drawing Units dialog (bare UNITS). */
  readonly openUnitsDialog: () => void;
  /** Open the Alias Editor dialog (bare ALIASEDIT). */
  readonly openAliasEditor: () => void;
  /** Open the System Variables dialog (bare SYSVDLG). */
  readonly openSystemVariablesDialog: () => void;
  /** Open the System Variable Monitor surface (bare SYSVARMONITOR). */
  readonly openSystemVariableMonitor: () => void;
  /** Open the Point Style dialog (bare PTYPE). */
  readonly openPointStyleDialog: () => void;
  /** Open the Table Style dialog (bare TABLESTYLE). */
  readonly openTableStyleDialog: () => void;
  /** Open the Insert Table dialog (bare TABLE; every argument form stays the host's). */
  readonly openInsertTable: () => void;
  /** Open the Block Attribute Manager dialog (bare `BATTMAN`). */
  readonly openBlockAttributeManager: () => void;
  /** Open the Enhanced Attribute Editor dialog (bare `EATTEDIT`). */
  readonly openEnhancedAttributeEditor: () => void;
  /** Open the Attribute Definition dialog (bare `ATTDEF`; argument forms stay the host's). */
  readonly openAttributeDefinition: () => void;
  /** Open the Drafting Settings dialog (bare DSETTINGS). */
  readonly openDraftingSettings: () => void;
  /** Open the Image Adjust dialog (bare `IMAGEADJUST`). */
  readonly openImageAdjust: () => void;
  /** Open the Hatch Edit dialog (bare `HATCHEDIT`; option forms stay the host's). */
  readonly openHatchEdit: () => void;
  /** Open the Field dialog (bare `FIELD`; typed creation lines stay the host's). */
  readonly openField: () => void;
  /** Open the Data Extraction dialog (bare `DATAEXTRACTION`; the path form stays the host's). */
  readonly openDataExtraction: () => void;
  /** Open the desktop Quick Properties palette (bare `QUICKPROPERTIES`). */
  readonly openQuickProperties: () => void;
  /** Open the Layer Walk dialog (bare `LAYWALK`). */
  readonly openLayerWalk: () => void;
  readonly openResources: () => void;
  /** Close the References panel (`EXTERNALREFERENCESCLOSE`; a no-op when already closed). */
  readonly closeResources: () => void;
  readonly openProperties: () => void;
  /** Open the layers palette and take the keyboard (a repeat `LAYER` re-reads). */
  readonly openLayers: () => void;
  readonly openFonts: () => void;
  /** Open the existing host-owned About dialog (`requestOpenPopup('about')`). */
  readonly openAbout: () => void;
  /** Set the chrome's clean-screen state (`CLEANSCREENON`/`CLEANSCREENOFF` set, never toggle). */
  readonly setCleanScreen: (value: boolean) => void;
  /** Toggle or set the chrome's near-cursor dynamic prompt (`DYNPROMPT`). */
  readonly setDynamicPrompt: (value: boolean | 'toggle') => void;
  /** Set the persisted dynamic-input mode (`DYNMODE <0..3>`). */
  readonly setDynMode: (mode: number) => void;
  /** Close the properties window (`PROPERTIESCLOSE`; a no-op when already closed). */
  readonly closeProperties: () => void;
  /** Close the layers palette (`LAYERCLOSE`; a no-op when already closed). */
  readonly closeLayers: () => void;
  /** Set the command line's visibility (`COMMANDLINE`/`COMMANDLINEHIDE`). */
  readonly setCommandLineOpen: (value: boolean) => void;
  /** Set the ribbon's visibility (`RIBBON`/`RIBBONCLOSE`; a set, never a toggle). */
  readonly setRibbonVisible: (value: boolean) => void;
  /** Set the drawing-tab strip's visibility (`FILETAB`/`FILETABCLOSE`). */
  readonly setFileTabsVisible: (value: boolean) => void;
  /** Set ribbon + palettes + drawing tabs together (`HIDEPALETTES`/`SHOWPALETTES`). */
  readonly setPaletteChrome: (value: boolean) => void;
  /** Flip that same palette-chrome state (`PMTOGGLE`). */
  readonly togglePaletteChrome: () => void;
  /** Open (or re-focus) the classic external-references panel (`CLASSICXREF`). */
  readonly openClassicXref: () => void;
  /** Open one classic block/group/image panel (a repeat open re-focuses it). */
  readonly openClassicPanel: (panel: ClassicPanelKind) => void;
  /** Open one Quick View panel (a repeat open re-focuses it). */
  readonly setQuickView: (panel: QuickViewKind) => void;
  /** Close one Quick View panel (`QVDRAWINGCLOSE`/`QVLAYOUTCLOSE`; idempotent). */
  readonly closeQuickView: (panel: QuickViewKind) => void;
  /** Recompute the Quick View preview cards now (`UPDATETHUMBSNOW`; no file writes). */
  readonly refreshQuickView: () => void;
  /** Open (`true`) or close (`false`) the QuickCalc dialog (`QUICKCALC`/`QCCLOSE`). */
  readonly setQuickCalc: (open: boolean) => void;
  /** Set the quick-access toolbar strip's visibility (`TOOLBAR`/`-TOOLBAR`). */
  readonly setToolbarVisible: (value: boolean) => void;
  /** Open the workspace selector. */
  readonly openWorkspace: () => void;
  /** Open the workspace settings dialog (`WSSETTINGS` lists, `WSSAVE` saves). */
  readonly openWorkspaceSettings: (mode: WorkspaceDialogMode) => void;
  /** Open (or re-focus) the Tool Palettes float (`TOOLPALETTES`, `TPNAVIGATE Blocks`). */
  readonly openSqlConsole: () => void;
  readonly openToolPalettes: () => void;
  /** Close the Tool Palettes float (`TOOLPALETTESCLOSE`; a no-op when already closed). */
  readonly closeToolPalettes: () => void;
  /** Open (`true`) or close (`false`) the Performance Analyzer float. */
  readonly setPerformanceAnalyzer: (open: boolean) => void;
  /** Open the chrome-local Materials Browser (`MATBROWSEROPEN`). */
  readonly openMaterialsBrowser: () => void;
  /** Open the chrome-local Materials Editor (`MATEDITOROPEN`). */
  readonly openMaterialsEditor: () => void;
  /** Open the read-only Plot Style Table inspector (`STYLESMANAGER`). */
  readonly openPlotStyleTable: () => void;
  /** Open the read-only Sheet Set (DST) inspector (`SHEETSET`). */
  readonly openSheetSet: () => void;
  /**
   * Open (or re-focus) the DesignCenter folder browser (`ADCENTER`), or load
   * the given folder when `ADCNAVIGATE <path>` asked for one.
   */
  readonly openDesignCenter: (path: string | null) => void;
  /** Close the DesignCenter float (`ADCCLOSE`; a no-op when already closed). */
  readonly closeDesignCenter: () => void;
  /** Put a refusal sentence on the chrome's one error line. */
  readonly reportError: (message: string) => void;
}

/**
 * Build the one submit-path interceptor.
 *
 * Returns `true` when the line was answered locally (the caller must then never
 * forward it to `cad_command`), and `false` for every router line. It clears the
 * previous result for any selector, and the draft only for input submissions —
 * the same contract the inline branch had.
 */
export function useLocalSelectors(host: LocalSelectorHost): (text: string, fromInput: boolean) => boolean {
  const {
    layout,
    translate,
    documentLabel,
    clearResult,
    clearDraft,
    requestOptions,
    openFindReplace,
    openNamedViews,
    openQuickSelect,
    openSelectionFilter,
    openPurge,
    openPlot,
    openPlotStyleTable,
    openSheetSet,
    openExportPdf,
    openPublish,
    openInputSearchOptions,
    openDrawingProperties,
    openDimensionStyle,
    openMultileaderStyle,
    openTextStyle,
    openPageSetup,
    openUcsManager,
    openScaleListDialog,
    openMultilineStyleDialog,
    openUnitsDialog,
    openAliasEditor,
    openSystemVariablesDialog,
    openSystemVariableMonitor,
    openPointStyleDialog,
    openTableStyleDialog,
    openInsertTable,
    openBlockAttributeManager,
    openEnhancedAttributeEditor,
    openAttributeDefinition,
    openDraftingSettings,
    openImageAdjust,
    openHatchEdit,
    openField,
    openDataExtraction,
    openQuickProperties,
    openLayerWalk,
    openResources,
    closeResources,
    openProperties,
    openLayers,
    openFonts,
    openAbout,
    setCleanScreen,
    setDynamicPrompt,
    setDynMode,
    closeProperties,
    closeLayers,
    setCommandLineOpen,
    setRibbonVisible,
    setFileTabsVisible,
    setPaletteChrome,
    togglePaletteChrome,
    openClassicXref,
    openClassicPanel,
    setQuickView,
    closeQuickView,
    refreshQuickView,
    setQuickCalc,
    setToolbarVisible,
    openWorkspace,
    openWorkspaceSettings,
    openSqlConsole,
    openToolPalettes,
    closeToolPalettes,
    setPerformanceAnalyzer,
    openMaterialsBrowser,
    openMaterialsEditor,
    reportError,
    openDesignCenter,
    closeDesignCenter,
  } = host;
  return useCallback((text: string, fromInput: boolean): boolean => {
    const result = localSelectorFor(text, layout);
    if (!result) return false;
    // A programmatic `TRAYSETTINGS` (the surface's own checkbox) is the router's
    // line: forwarding it is what toggles the session flag. Only the typed word
    // opens the surface.
    if (result.kind === 'traySettings' && !fromInput) return false;
    clearResult();
    if (result.kind === 'traySettingsUnavailable') {
      reportError(translate('traysettings.refusal.no_status_bar'));
      return true;
    }
    if (result.kind === 'refused') {
      reportError(translate(DOCKED_PANEL_REFUSAL_KEY, { panel: translate(result.panelKey) }));
      return true;
    }
    if (fromInput) clearDraft();
    switch (result.kind) {
      case 'options': requestOptions(result.tab); break;
      case 'findReplace': openFindReplace(); break;
      case 'namedViews': openNamedViews(); break;
      case 'quickSelect': openQuickSelect(); break;
      case 'selectionFilter': openSelectionFilter(); break;
      case 'purge': openPurge(); break;
      case 'plot': openPlot(); break;
      case 'plotStyleTable': openPlotStyleTable(); break;
      case 'sheetSet': openSheetSet(); break;
      case 'exportPdf': openExportPdf(); break;
      case 'publish': openPublish(); break;
      case 'inputSearchOptions': openInputSearchOptions(); break;
      case 'drawingProperties': openDrawingProperties(); break;
      case 'dimensionStyle': openDimensionStyle(); break;
      case 'multileaderStyle': openMultileaderStyle(); break;
      case 'textStyle': openTextStyle(); break;
      case 'pageSetup': openPageSetup(); break;
      case 'ucsManager': openUcsManager(); break;
      case 'scaleList': openScaleListDialog(); break;
      case 'multilineStyle': openMultilineStyleDialog(); break;
      case 'unitsDialog': openUnitsDialog(); break;
      case 'aliasEditor': openAliasEditor(); break;
      case 'systemVariables': openSystemVariablesDialog(); break;
      case 'systemVariableMonitor': openSystemVariableMonitor(); break;
      case 'pointStyle': openPointStyleDialog(); break;
      case 'tableStyle': openTableStyleDialog(); break;
      case 'insertTable': openInsertTable(); break;
      case 'blockAttributeManager': openBlockAttributeManager(); break;
      case 'enhancedAttributeEditor': openEnhancedAttributeEditor(); break;
      case 'attributeDefinition': openAttributeDefinition(); break;
      case 'draftingSettings': openDraftingSettings(); break;
      case 'imageAdjust': openImageAdjust(); break;
      case 'hatchEdit': openHatchEdit(); break;
      case 'field': openField(); break;
      case 'dataExtraction': openDataExtraction(); break;
      case 'quickProperties': openQuickProperties(); break;
      case 'layerWalk': openLayerWalk(); break;
      case 'domain': {
        // Bare `DOMAIN` opens the one switcher surface; a token writes the
        // document (when one is open) or previews the profile with no document.
        // The current profile never flips locally: the next status reports it.
        setSwitcherOpen(result.domain === null);
        if (result.domain === null) break;
        if (!documentLabel) { previewDomain(result.domain); break; }
        void writeDomain(invoke, result.domain).then(write => {
          if (write.kind === 'failed') {
            reportError(translate('domain.switch_failed', { reason: write.code }));
          }
        });
        break;
      }
      case 'domainUnknown':
        reportError(translate('domain.unknown', { token: result.token }));
        break;
      case 'resources': openResources(); break;
      case 'resourcesClose': closeResources(); break;
      case 'properties': openProperties(); break;
      case 'layers': openLayers(); break;
      case 'parameters': openParamsPanel(); break;
      case 'parametersClose': closeParamsPanel(); break;
      case 'recorder': openRecorderPanel(); break;
      case 'fonts': openFonts(); break;
      case 'about': openAbout(); break;
      case 'cleanScreen': setCleanScreen(result.value); break;
      case 'dynamicPrompt': setDynamicPrompt(result.value); break;
      case 'dynMode':
        if (result.value === 'missing') reportError(translate('command.dynmode.needs_value'));
        else setDynMode(result.value);
        break;
      case 'propertiesClose': closeProperties(); break;
      case 'layersClose': closeLayers(); break;
      case 'commandLine': setCommandLineOpen(result.value); break;
      case 'ribbon': setRibbonVisible(result.value); break;
      case 'fileTabs': setFileTabsVisible(result.value); break;
      case 'paletteChrome': setPaletteChrome(result.value); break;
      case 'paletteToggle': togglePaletteChrome(); break;
      case 'classicXref': openClassicXref(); break;
      case 'classicPanel': openClassicPanel(result.panel); break;
      case 'quickView': setQuickView(result.panel); break;
      case 'quickViewClose': closeQuickView(result.panel); break;
      case 'updateThumbs': refreshQuickView(); break;
      case 'quickCalc': setQuickCalc(result.value); break;
      case 'toolbar': setToolbarVisible(result.value); break;
      case 'workspace': openWorkspace(); break;
      case 'workspaceSettings': openWorkspaceSettings(result.mode); break;
      case 'traySettings': openTraySettings(); break;
      case 'toolPalettes': openToolPalettes(); break;
      case 'toolPalettesClose': closeToolPalettes(); break;
      case 'toolPalettesTab': {
        // Only the Blocks tab exists: that name opens (or re-focuses) the float,
        // and any other name is a refusal sentence — never a router line.
        const refusal = toolPalettesTabRefusalKey(result.tab);
        if (refusal === null) openToolPalettes();
        else reportError(translate(refusal, result.tab === '' ? {} : { tab: result.tab }));
        break;
      }
      case 'performanceAnalyzer': setPerformanceAnalyzer(result.value); break;
      case 'sqlConsole': host.openSqlConsole(); break;
      case 'materialsBrowser': openMaterialsBrowser(); break;
      case 'materialsEditor': openMaterialsEditor(); break;
      case 'designCenter': openDesignCenter(null); break;
      case 'designCenterClose': closeDesignCenter(); break;
      case 'designCenterNavigate':
        if (result.path === '') {
          // Bare `ADCNAVIGATE`: open the float and ask for a path. Never a
          // silent success, and never forwarded to the router.
          openDesignCenter(null);
          reportError(translate('design_center.refusal.no_path'));
        } else {
          openDesignCenter(result.path);
        }
        break;
    }
    return true;
  }, [
    layout,
    translate,
    documentLabel,
    clearResult,
    clearDraft,
    requestOptions,
    openPurge,
    openPlot,
    openPlotStyleTable,
    openSheetSet,
    openExportPdf,
    openPublish,
    openInputSearchOptions,
    openResources,
    closeResources,
    openProperties,
    openLayers,
    openFonts,
    openSelectionFilter,
    openAbout,
    setCleanScreen,
    setDynamicPrompt,
    setDynMode,
    closeProperties,
    closeLayers,
    setCommandLineOpen,
    setRibbonVisible,
    setFileTabsVisible,
    setPaletteChrome,
    togglePaletteChrome,
    openClassicXref,
    openClassicPanel,
    openDraftingSettings,
    openHatchEdit,
    openField,
    openDataExtraction,
    openBlockAttributeManager,
    openEnhancedAttributeEditor,
    openAttributeDefinition,
    setQuickView,
    closeQuickView,
    refreshQuickView,
    setQuickCalc,
    setToolbarVisible,
    openWorkspace,
    openWorkspaceSettings,
    openSqlConsole,
    openToolPalettes,
    closeToolPalettes,
    setPerformanceAnalyzer,
    openMaterialsBrowser,
    openMaterialsEditor,
    reportError,
    openDesignCenter,
    closeDesignCenter,
  ]);
}
