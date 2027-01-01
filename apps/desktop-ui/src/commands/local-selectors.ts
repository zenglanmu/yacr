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
import { LOCAL_SELECTOR_PANEL_KEYS, localSelectorFor, toolPalettesTabRefusalKey } from "./result-panel.ts";
import type { LocalSelectorResult } from "./result-panel.ts";
import type { LocalSelectorHost } from "./host.ts";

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
    copyCommandHistory,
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
    // `COPYHIST` keeps its document-scoped admission: with no drawing the line
    // falls through to the funnel's `admitCommandText` refusal (`plot.no_document`)
    // before any IPC, exactly as before. With a drawing open the chrome copies
    // the history text locally and never sends the word to the host.
    if (result.kind === 'copyHistory' && documentLabel === null) return false;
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
      case 'copyHistory': copyCommandHistory(); break;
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
    copyCommandHistory,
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
export { LOCAL_SELECTOR_PANEL_KEYS, localSelectorFor, toolPalettesTabRefusalKey } from "./result-panel.ts";
export type { LocalSelectorResult } from "./result-panel.ts";
export type { LocalSelectorHost } from "./host.ts";
