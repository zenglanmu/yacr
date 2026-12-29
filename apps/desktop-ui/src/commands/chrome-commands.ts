// The Parameters Manager's two words are owned by its own pure module (they are
// also the panel store's contract); this table reuses them rather than keeping a
// second spelling that could drift.
import {
  isParametersCloseCommand,
  isParametersCommand,
  PARAMETERS_CLOSE_COMMAND,
  PARAMETERS_COMMAND,
} from '../params/params.ts';
import {
  ADCENTER_COMMAND,
  ADCCLOSE_COMMAND,
  ADCNAVIGATE_COMMAND,
  designCenterNavigatePath,
} from '../tools/design-center.ts';
import { ABOUT_COMMAND, CLASSICGROUP_COMMAND, CLASSICIMAGE_COMMAND, CLASSICINSERT_COMMAND, CLASSICLAYER_COMMAND, CLASSICXREF_COMMAND, CLEANSCREENOFF_COMMAND, CLEANSCREENON_COMMAND, COMMANDLINEHIDE_COMMAND, COMMANDLINE_COMMAND, DASH_TOOLBAR_COMMAND, DSETTINGS_COMMAND, DYNMODE_COMMAND, DYNPROMPT_COMMAND, FILETABCLOSE_COMMAND, FILETAB_COMMAND, HIDEPALETTES_COMMAND, LAYERCLOSE_COMMAND, MATBROWSEROPEN_COMMAND, MATEDITOROPEN_COMMAND, PERFANALYZERCLOSE_COMMAND, PERFANALYZER_COMMAND, PMTOGGLE_COMMAND, PROPERTIESCLOSE_COMMAND, QCCLOSE_COMMAND, QUICKCALC_COMMAND, QUICKPROPERTIES_COMMAND, QVDRAWINGCLOSE_COMMAND, QVDRAWING_COMMAND, QVLAYOUTCLOSE_COMMAND, QVLAYOUT_COMMAND, RIBBONCLOSE_COMMAND, RIBBON_COMMAND, SHOWPALETTES_COMMAND, SQL_COMMAND, TOOLBAR_COMMAND, TOOLPALETTESCLOSE_COMMAND, TOOLPALETTES_COMMAND, TOOL_PALETTES_BLOCKS_TAB, TPNAVIGATE_COMMAND, TRAYSETTINGS_COMMAND, UPDATETHUMBSNOW_COMMAND, WORKSPACE_COMMAND, WSSAVE_COMMAND, WSSETTINGS_COMMAND, dynModeValue, dynPromptValue, isAboutCommand, isClassicGroupCommand, isClassicImageCommand, isClassicInsertCommand, isClassicLayerCommand, isClassicXRefCommand, isCleanScreenOffCommand, isCleanScreenOnCommand, isCommandLineCommand, isCommandLineHideCommand, isDSettingsCommand, isDesignCenterCloseCommand, isDesignCenterCommand, isDynModeCommand, isDynPromptCommand, isFileTabCloseCommand, isFileTabCommand, isHidePalettesCommand, isLayerCloseCommand, isMaterialsBrowserOpenCommand, isMaterialsEditorOpenCommand, isPerfAnalyzerCloseCommand, isPerfAnalyzerCommand, isPmToggleCommand, isPropertiesCloseCommand, isQuickCalcCloseCommand, isQuickCalcCommand, isQuickPropertiesCommand, isQuickViewDrawingCloseCommand, isQuickViewDrawingCommand, isQuickViewLayoutCloseCommand, isQuickViewLayoutCommand, isRibbonCloseCommand, isRibbonCommand, isShowPalettesCommand, isSqlCommand, isToolPalettesCloseCommand, isToolPalettesCommand, isToolPalettesNavigateCommand, isToolbarCommand, isTraySettingsCommand, isUpdateThumbsNowCommand, isWorkspaceCommand, isWorkspaceSaveCommand, isWorkspaceSettingsCommand, normalized, toolPalettesTab } from "./about-cleanscreenon.ts";
import type { ChromeCommandSelector } from "./about-cleanscreenon.ts";

/**
 * Whether typed text is an `ADCNAVIGATE [path]` line.
 *
 * Both the bare word (an empty path: the chrome opens the float and asks for a
 * path) and any path are this selector; a path keeps its original case.
 */
export function isDesignCenterNavigateCommand(text: unknown): boolean {
  return designCenterNavigatePath(text) !== null;
}

/**
 * The visibility `-TOOLBAR` asks for, or `null` when the line is not that form.
 *
 * `-TOOLBAR SHOW` shows the quick-access strip, `-TOOLBAR HIDE` hides it, and
 * the **bare** word shows it (the same idempotent "show" as `TOOLBAR`). Any
 * other argument is not this selector, so it falls through to the router line
 * rather than being read as a silent toggle.
 */
export function dashToolbarVisibility(text: unknown): boolean | null {
  const line = normalized(text).replace(/\s+/g, ' ');
  if (line === DASH_TOOLBAR_COMMAND || line === `${DASH_TOOLBAR_COMMAND} SHOW`) return true;
  if (line === `${DASH_TOOLBAR_COMMAND} HIDE`) return false;
  return null;
}

/** Whether typed text is a `-TOOLBAR` show/hide form. */
export function isDashToolbarCommand(text: unknown): boolean {
  return dashToolbarVisibility(text) !== null;
}

/**
 * Every chrome-local selector this module owns, in append order.
 *
 * A row is a name plus its exact-match predicate; adding a selector appends one
 * row (and, if the dispatch needs it, one `LocalSelectorResult` kind). The list
 * is the single source for [`CHROME_COMMAND_NAMES`], so a name and its matcher
 * can never drift apart.
 */
export const CHROME_COMMANDS: readonly ChromeCommandSelector[] = Object.freeze([
  { name: ABOUT_COMMAND, matches: isAboutCommand },
  { name: CLEANSCREENON_COMMAND, matches: isCleanScreenOnCommand },
  { name: CLEANSCREENOFF_COMMAND, matches: isCleanScreenOffCommand },
  { name: PROPERTIESCLOSE_COMMAND, matches: isPropertiesCloseCommand },
  { name: LAYERCLOSE_COMMAND, matches: isLayerCloseCommand },
  { name: DSETTINGS_COMMAND, matches: isDSettingsCommand },
  { name: QUICKPROPERTIES_COMMAND, matches: isQuickPropertiesCommand },
  { name: CLASSICLAYER_COMMAND, matches: isClassicLayerCommand },
  { name: COMMANDLINE_COMMAND, matches: isCommandLineCommand },
  { name: COMMANDLINEHIDE_COMMAND, matches: isCommandLineHideCommand },
  { name: RIBBON_COMMAND, matches: isRibbonCommand },
  { name: RIBBONCLOSE_COMMAND, matches: isRibbonCloseCommand },
  { name: HIDEPALETTES_COMMAND, matches: isHidePalettesCommand },
  { name: SHOWPALETTES_COMMAND, matches: isShowPalettesCommand },
  { name: PMTOGGLE_COMMAND, matches: isPmToggleCommand },
  { name: CLASSICXREF_COMMAND, matches: isClassicXRefCommand },
  { name: CLASSICINSERT_COMMAND, matches: isClassicInsertCommand },
  { name: CLASSICGROUP_COMMAND, matches: isClassicGroupCommand },
  { name: CLASSICIMAGE_COMMAND, matches: isClassicImageCommand },
  { name: FILETAB_COMMAND, matches: isFileTabCommand },
  { name: FILETABCLOSE_COMMAND, matches: isFileTabCloseCommand },
  { name: QVDRAWING_COMMAND, matches: isQuickViewDrawingCommand },
  { name: QVDRAWINGCLOSE_COMMAND, matches: isQuickViewDrawingCloseCommand },
  { name: QVLAYOUT_COMMAND, matches: isQuickViewLayoutCommand },
  { name: QVLAYOUTCLOSE_COMMAND, matches: isQuickViewLayoutCloseCommand },
  { name: QUICKCALC_COMMAND, matches: isQuickCalcCommand },
  { name: WORKSPACE_COMMAND, matches: isWorkspaceCommand },
  { name: WSSAVE_COMMAND, matches: isWorkspaceSaveCommand },
  { name: WSSETTINGS_COMMAND, matches: isWorkspaceSettingsCommand },
  { name: QCCLOSE_COMMAND, matches: isQuickCalcCloseCommand },
  { name: UPDATETHUMBSNOW_COMMAND, matches: isUpdateThumbsNowCommand },
  { name: TOOLBAR_COMMAND, matches: isToolbarCommand },
  { name: DASH_TOOLBAR_COMMAND, matches: isDashToolbarCommand },
  // The two chrome floats and their idempotent close words, then the
  // argument-taking tab navigator. Appended last: no shipped row moves.
  { name: TOOLPALETTES_COMMAND, matches: isToolPalettesCommand },
  { name: TOOLPALETTESCLOSE_COMMAND, matches: isToolPalettesCloseCommand },
  { name: TPNAVIGATE_COMMAND, matches: isToolPalettesNavigateCommand },
  { name: SQL_COMMAND, matches: isSqlCommand },
  { name: PERFANALYZER_COMMAND, matches: isPerfAnalyzerCommand },
  { name: PERFANALYZERCLOSE_COMMAND, matches: isPerfAnalyzerCloseCommand },
  // The Parameters Manager panel and its idempotent close word. Appended last:
  // no shipped row moves.
  { name: PARAMETERS_COMMAND, matches: isParametersCommand },
  { name: PARAMETERS_CLOSE_COMMAND, matches: isParametersCloseCommand },
  // The near-cursor dynamic prompt switch. Bare toggles; `1|ON` / `0|OFF` set.
  { name: DYNPROMPT_COMMAND, matches: isDynPromptCommand },
  // The dynamic-input mode system variable: only `DYNMODE <0..3>` is a selector.
  { name: DYNMODE_COMMAND, matches: isDynModeCommand },
  // Materials Browser/Editor entry words: bare chrome-local dialog selectors,
  // never forwarded to the router (the host answers the same read-only report
  // as MATERIALS if a caller invokes them over IPC). Appended last so no
  // shipped row moves.
  { name: MATBROWSEROPEN_COMMAND, matches: isMaterialsBrowserOpenCommand },
  { name: MATEDITOROPEN_COMMAND, matches: isMaterialsEditorOpenCommand },
  // DesignCenter Folder browser: open, idempotent close and the path-taking
  // navigation word. Appended last so no shipped row moves.
  { name: ADCENTER_COMMAND, matches: isDesignCenterCommand },
  { name: ADCCLOSE_COMMAND, matches: isDesignCenterCloseCommand },
  { name: ADCNAVIGATE_COMMAND, matches: isDesignCenterNavigateCommand },
]);

/** The bare names of [`CHROME_COMMANDS`], for exhaustive admission tests. */
export const CHROME_COMMAND_NAMES: readonly string[] = Object.freeze(
  CHROME_COMMANDS.map(selector => selector.name),
);
export { ABOUT_COMMAND, CLASSICGROUP_COMMAND, CLASSICIMAGE_COMMAND, CLASSICINSERT_COMMAND, CLASSICLAYER_COMMAND, CLASSICXREF_COMMAND, CLEANSCREENOFF_COMMAND, CLEANSCREENON_COMMAND, COMMANDLINEHIDE_COMMAND, COMMANDLINE_COMMAND, DASH_TOOLBAR_COMMAND, DSETTINGS_COMMAND, DYNMODE_COMMAND, DYNPROMPT_COMMAND, FILETABCLOSE_COMMAND, FILETAB_COMMAND, HIDEPALETTES_COMMAND, LAYERCLOSE_COMMAND, MATBROWSEROPEN_COMMAND, MATEDITOROPEN_COMMAND, PERFANALYZERCLOSE_COMMAND, PERFANALYZER_COMMAND, PMTOGGLE_COMMAND, PROPERTIESCLOSE_COMMAND, QCCLOSE_COMMAND, QUICKCALC_COMMAND, QUICKPROPERTIES_COMMAND, QVDRAWINGCLOSE_COMMAND, QVDRAWING_COMMAND, QVLAYOUTCLOSE_COMMAND, QVLAYOUT_COMMAND, RIBBONCLOSE_COMMAND, RIBBON_COMMAND, SHOWPALETTES_COMMAND, SQL_COMMAND, TOOLBAR_COMMAND, TOOLPALETTESCLOSE_COMMAND, TOOLPALETTES_COMMAND, TOOL_PALETTES_BLOCKS_TAB, TPNAVIGATE_COMMAND, TRAYSETTINGS_COMMAND, UPDATETHUMBSNOW_COMMAND, WORKSPACE_COMMAND, WSSAVE_COMMAND, WSSETTINGS_COMMAND, dynModeValue, dynPromptValue, isAboutCommand, isClassicGroupCommand, isClassicImageCommand, isClassicInsertCommand, isClassicLayerCommand, isClassicXRefCommand, isCleanScreenOffCommand, isCleanScreenOnCommand, isCommandLineCommand, isCommandLineHideCommand, isDSettingsCommand, isDesignCenterCloseCommand, isDesignCenterCommand, isDynModeCommand, isDynPromptCommand, isFileTabCloseCommand, isFileTabCommand, isHidePalettesCommand, isLayerCloseCommand, isMaterialsBrowserOpenCommand, isMaterialsEditorOpenCommand, isPerfAnalyzerCloseCommand, isPerfAnalyzerCommand, isPmToggleCommand, isPropertiesCloseCommand, isQuickCalcCloseCommand, isQuickCalcCommand, isQuickPropertiesCommand, isQuickViewDrawingCloseCommand, isQuickViewDrawingCommand, isQuickViewLayoutCloseCommand, isQuickViewLayoutCommand, isRibbonCloseCommand, isRibbonCommand, isShowPalettesCommand, isSqlCommand, isToolPalettesCloseCommand, isToolPalettesCommand, isToolPalettesNavigateCommand, isToolbarCommand, isTraySettingsCommand, isUpdateThumbsNowCommand, isWorkspaceCommand, isWorkspaceSaveCommand, isWorkspaceSettingsCommand, toolPalettesTab } from "./about-cleanscreenon.ts";
export type { ChromeCommandSelector } from "./about-cleanscreenon.ts";
