// The 2026-11-12 interface wave: the chrome-owned UI selectors.
//
// The interface names are **chrome-local** (`LOCAL_CHROME_COMMANDS`): the
// command line answers them before `cad_command`, and the ribbon entries dispatch
// the same words through the same local selector table. None reaches the router
// and none needs a document. The first fourteen are the interface wave; `QCCLOSE`,
// `UPDATETHUMBSNOW`, `TOOLBAR` and `-TOOLBAR` are its amendment, and
// `TOOLPALETTES*`/`TPNAVIGATE`/`PERFANALYZER*` are the two floats it opens.
//
// They are appended last so no shipped catalog row moves. The rows reuse the
// existing glyphs: `menu`/`app` for the ribbon, toolbar and tab chrome,
// `eye`/`eyeOff` for the show/hide pair, `drawing`/`layers` for the two Quick
// View panels, `close` for their close words, `refresh` for the preview refresh,
// `settings`/`save` for the calculator and workspace run, `palette` for the Tool
// Palettes and `diagnostics` for the Performance Analyzer.
//
// The old Wave 8/10 rows for RIBBON, FILETAB, FILETABCLOSE, HIDEPALETTES,
// SHOWPALETTES and RIBBONCLOSE were removed from their batches and are
// re-declared here with the same ids, labels and glyphs: they are no longer
// named refusals, so their hints now describe the real chrome state.
import type { CommandCatalogEntry } from './catalog.ts';

/** The interface-wave catalog rows, in declaration order. */
export const INTERFACE_COMMAND_CATALOG: readonly CommandCatalogEntry[] = Object.freeze([
  // Ribbon visibility: RIBBON shows it, RIBBONCLOSE hides it. Both set the one
  // `ChromeVisibility.ribbon` flag; neither toggles.
  { id: 'RIBBON', labelKey: 'draw.kind.ribbon', icon: 'menu', group: 'view' },
  { id: 'RIBBONCLOSE', labelKey: 'draw.kind.ribbonclose', icon: 'menu', group: 'view' },
  // The quick-access toolbar strip: TOOLBAR shows it, `-TOOLBAR SHOW|HIDE`
  // spells the same set explicitly. It is the title row's QAT, not a palette.
  { id: 'TOOLBAR', labelKey: 'draw.kind.toolbar', icon: 'app', group: 'view' },
  { id: '-TOOLBAR', labelKey: 'draw.kind.dashtoolbar', icon: 'app', group: 'view' },
  // The palette/clean-screen-like pair: HIDEPALETTES hides ribbon + palettes +
  // drawing tabs as one explicit state; SHOWPALETTES restores all three.
  { id: 'HIDEPALETTES', labelKey: 'draw.kind.hidepalettes', icon: 'eyeOff', group: 'view' },
  { id: 'SHOWPALETTES', labelKey: 'draw.kind.showpalettes', icon: 'eye', group: 'view' },
  // PMTOGGLE flips the same value between the show and hide states; two calls
  // restore the original state, and hiding closes the open palette windows.
  { id: 'PMTOGGLE', labelKey: 'draw.kind.pmtoggle', icon: 'eye', group: 'view' },
  // Drawing-tab strip visibility. The single-document build still has the strip
  // (Start + the open drawing), so this is a real show/hide pair.
  { id: 'FILETAB', labelKey: 'draw.kind.filetab', icon: 'app', group: 'view' },
  { id: 'FILETABCLOSE', labelKey: 'draw.kind.filetabclose', icon: 'app', group: 'view' },
  // Quick View: two floating panels plus their idempotent close words.
  { id: 'QVDRAWING', labelKey: 'draw.kind.qvdrawing', icon: 'drawing', group: 'view' },
  { id: 'QVDRAWINGCLOSE', labelKey: 'draw.kind.qvdrawingclose', icon: 'close', group: 'view' },
  { id: 'QVLAYOUT', labelKey: 'draw.kind.qvlayout', icon: 'layers', group: 'view' },
  { id: 'QVLAYOUTCLOSE', labelKey: 'draw.kind.qvlayoutclose', icon: 'close', group: 'view' },
  // QuickCalc is a four-function calculator: no engineering/trigonometric
  // functions exist in this build, and the catalog hint says so.
  { id: 'QUICKCALC', labelKey: 'draw.kind.quickcalc', icon: 'settings', group: 'properties' },
  { id: 'QCCLOSE', labelKey: 'draw.kind.qcclose', icon: 'close', group: 'properties' },
  // Refresh the Quick View preview cards in place. Nothing is written to disk;
  // the vector previews are recomputed from the current session.
  { id: 'UPDATETHUMBSNOW', labelKey: 'draw.kind.updatethumbsnow', icon: 'refresh', group: 'view' },
  // Workspace presets: apply (`WORKSPACE`), save current (`WSSAVE`), manage
  // (`WSSETTINGS`). Session in-memory only; nothing is written to a file.
  { id: 'WORKSPACE', labelKey: 'draw.kind.workspace', icon: 'app', group: 'view' },
  { id: 'WSSAVE', labelKey: 'draw.kind.wssave', icon: 'save', group: 'view' },
  { id: 'WSSETTINGS', labelKey: 'draw.kind.wssettings', icon: 'settings', group: 'view' },
  // The Tool Palettes float (`TOOLPALETTES`, `TOOLPALETTESCLOSE`) and its tab
  // word (`TPNAVIGATE Blocks`). The panel has exactly one tab and lists the
  // drawing's own block definitions through the classic insert flow; the glyph is
  // the palette mark, and the close word reuses `close` like every other
  // idempotent close.
  { id: 'TOOLPALETTES', labelKey: 'draw.kind.toolpalettes', icon: 'palette', group: 'view' },
  { id: 'TOOLPALETTESCLOSE', labelKey: 'draw.kind.toolpalettesclose', icon: 'close', group: 'view' },
  { id: 'TPNAVIGATE', labelKey: 'draw.kind.tpnavigate', icon: 'palette', group: 'view' },
  // The Performance Analyzer float (`PERFANALYZER`, `PERFANALYZERCLOSE`): a
  // read-only view of `cad_status.performance` plus the real drawing/session
  // counts. It samples nothing and writes nothing; the `diagnostics` glyph is the
  // same report family the Diagnostics palette uses.
  { id: 'SQL', labelKey: 'draw.kind.sql', icon: 'properties', group: 'view' },
  { id: 'PERFANALYZER', labelKey: 'draw.kind.perfanalyzer', icon: 'diagnostics', group: 'view' },
  { id: 'PERFANALYZERCLOSE', labelKey: 'draw.kind.perfanalyzerclose', icon: 'close', group: 'view' },
  // The application-domain word (ADR-0053 stage 2): bare opens the switcher,
  // `DOMAIN <token>` writes the document (or previews with no document). It is
  // chrome-local like the rows above and never reaches the router.
  { id: 'DOMAIN', labelKey: 'draw.kind.domain', icon: 'app', group: 'view' },
  // The Parameters Manager (ADR-0043 D9): `PARAMETERS` opens the chrome-owned
  // panel, `PARAMETERSCLOSE` closes it (idempotent), and the dashed
  // `-PARAMETERS` is the command-line list/editor the panel itself drives. The
  // two bare words are chrome-local; the dashed one is a real router selector.
  { id: 'PARAMETERS', labelKey: 'draw.kind.parameters', icon: 'properties', group: 'properties' },
  { id: 'PARAMETERSCLOSE', labelKey: 'draw.kind.parametersclose', icon: 'close', group: 'properties' },
  { id: '-PARAMETERS', labelKey: 'draw.kind.dashparameters', icon: 'terminal', group: 'properties' },
  // The near-cursor prompt switch (`DYNPROMPT`). Bare toggles; the
  // system-variable forms `DYNPROMPT 0|OFF` / `1|ON` are the same state. It is
  // chrome-local (no drawing, no router) and the status-bar chip is its UI twin.
  { id: 'DYNPROMPT', labelKey: 'draw.kind.dynprompt', icon: 'snap', group: 'view' },
  // The dynamic-input mode system variable (`DYNMODE <0..3>`). Unlike
  // `DYNPROMPT` it has no bare toggle: AutoCAD's variable needs a value.
  { id: 'DYNMODE', labelKey: 'draw.kind.dynmode', icon: 'snap', group: 'view' },
  // DesignCenter's read-only folder browser: `ADCENTER` opens the float,
  // `ADCCLOSE` closes it (idempotent), `ADCNAVIGATE <path>` opens and loads a
  // local folder. The catalog hint names the real scope and the pending parts
  // (no content index/Insert/Redefine/Open Drawings/thumbnails/Search/Favorites).
  { id: 'ADCENTER', labelKey: 'draw.kind.adcenter', icon: 'palette', group: 'view' },
  { id: 'ADCCLOSE', labelKey: 'draw.kind.adcclose', icon: 'close', group: 'view' },
  { id: 'ADCNAVIGATE', labelKey: 'draw.kind.adcnavigate', icon: 'palette', group: 'view' },
]);
