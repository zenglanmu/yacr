// Split out of `local-selectors.ts` (piece 3) to keep both files within the 500-line gate.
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

import { LOCAL_SELECTOR_PANEL_KEYS, localSelectorFor, toolPalettesTabRefusalKey } from "./result-panel.ts";
import type { LocalSelectorResult } from "./result-panel.ts";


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
  /**
   * Copy the F2 command history window's text to the system clipboard
   * (bare `COPYHIST`). The shell reads the same typed record + host echo fold
   * the window renders and reports the outcome itself; this returns nothing,
   * and it is only called when a drawing is open (the submit path keeps the
   * document-scoped admission otherwise).
   */
  readonly copyCommandHistory: () => void;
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
