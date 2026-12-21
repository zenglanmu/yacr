// Selectors the chrome answers itself, before the router.
import {
  ABOUT_COMMAND,
  CLEANSCREENOFF_COMMAND,
  CLEANSCREENON_COMMAND,
  DYNMODE_COMMAND,
  DYNPROMPT_COMMAND,
  LAYERCLOSE_COMMAND,
  MATBROWSEROPEN_COMMAND,
  MATEDITOROPEN_COMMAND,
  PROPERTIESCLOSE_COMMAND,
  SQL_COMMAND,
} from './chrome-commands.ts';
import { DOMAIN_COMMAND } from '../domains/domains.ts';
import { PARAMETERS_CLOSE_COMMAND, PARAMETERS_COMMAND } from '../params/params.ts';

/**
 * Selectors the **chrome** answers itself, before the router. They have a real
 * command-line entry (typing the word works) but no reason to reach a router
 * selector: `PROPERTIES` opens the properties window, `LAYER` opens the layers
 * palette, `FONTS` opens the read-only Font Manager, `RESOURCES` opens
 * the References panel, `ABOUT` opens the existing About dialog (the same
 * `requestOpenPopup('about')` path as the File tab's action) and
 * `CLEANSCREENON` sets the chrome's existing clean-screen state (the same state
 * the File tab's `cleanScreen` toggle flips; it sets, never toggles).
 * `CLEANSCREENOFF` clears that same state and is likewise an explicit set, never
 * a toggle. `XREF` and `EXTERNALREFERENCES` open the same References panel as
 * `RESOURCES` (the one `cad_status.references` row source), and
 * `EXTERNALREFERENCESCLOSE` closes it (an idempotent success when already
 * closed); none sends a router report. `DYNPROMPT` is the near-cursor prompt switch (bare toggles; the
 * `0|OFF` / `1|ON` forms set), entirely chrome-local like the two clean-screen
 * words. `PROPERTIESCLOSE` closes the properties window (an idempotent
 * success when it is already closed), so it is not gated by layout either.
 * `LAYERCLOSE` does the same for the layers palette: the palette's own close
 * control and the typed word close the one window, and a second close is still
 * a success, so no layout gate applies.
 *
 * They are deliberately admitted regardless of the loaded host vocabulary (and
 * of whether a drawing is open): they touch no CAD state, exactly like the
 * `OPTIONS` dialog the command line already intercepts locally. `LAYER` is not a
 * router name at all — the router knows the layer *operations*
 * (`TOGGLELAYER`/`SETLAYERS`/`RESTORELAYERS`/`SETACTIVELAYER`), which the palette
 * drives through its own dedicated commands (`cad_layers` and friends).
 * `RESOURCES` is a router name (it builds a host-side report), but the References
 * panel reads the references the status already carries, so the UI selector
 * opens that panel and sends nothing: no second source and no fabricated load.
 * `XREF`, `EXTERNALREFERENCES` and `EXTERNALREFERENCESCLOSE` are the same
 * chrome-local open/close words for that one panel (the host keeps its read-only
 * report selectors for direct callers).
 * `FONTS` owns its own report command (`cad_fonts`), which the panel reads
 * directly; the selector only opens the panel. `ABOUT` sends nothing at all: the
 * host-owned dialog already exists, and the selector only opens it.
 * `CLEANSCREENON` likewise sends nothing: it only sets the chrome's own
 * clean-screen state. `CLEANSCREENOFF` sends nothing either: it only clears that
 * same state. `PROPERTIESCLOSE` sends nothing: it only closes the chrome's own
 * properties window. `LAYERCLOSE` sends nothing either: it only closes the
 * chrome's own layers palette.
 */
export const LOCAL_CHROME_COMMANDS: readonly string[] = Object.freeze([
  'OPTIONS',
  'PROPERTIES', 'LAYER', 'FONTS', 'RESOURCES', 'XREF', 'EXTERNALREFERENCES',
  'EXTERNALREFERENCESCLOSE', ABOUT_COMMAND, CLEANSCREENON_COMMAND,
  CLEANSCREENOFF_COMMAND, PROPERTIESCLOSE_COMMAND, LAYERCLOSE_COMMAND,
  'DSETTINGS',
  // `DDPTYPE` is the reference spelling of the Point Style dialog (Format ▸
  // Point Style). The dialog is chrome-owned — its writes ride the typed
  // `PTYPE <code> [<size>]` line — so the bare word is answered before the
  // router, exactly like `DSETTINGS`. The value form is deliberately not a
  // second grammar: `DDPTYPE 35` stays unadmitted instead of guessing.
  'DDPTYPE',
  'QUICKPROPERTIES',
  'CLASSICLAYER',
  'COMMANDLINE',
  'COMMANDLINEHIDE',
  // The 2026-11-12 interface wave: every name is chrome-owned and reaches no
  // router selector. `RIBBON`/`RIBBONCLOSE`, `FILETAB`/`FILETABCLOSE` and
  // `HIDEPALETTES`/`SHOWPALETTES` set the chrome's own visibility value (an
  // explicit set, never a toggle); the Quick View pairs open/close a floating
  // panel (a repeat close is a success); `QUICKCALC` opens the calculator; and
  // `WORKSPACE`/`WSSAVE`/`WSSETTINGS` drive the in-memory workspace presets.
  'RIBBON', 'RIBBONCLOSE', 'HIDEPALETTES', 'SHOWPALETTES',
  'PMTOGGLE', 'CLASSICXREF',
  // The classic block/group/image panels: each reads the status projection the
  // host already publishes and arms or lists only authoritative data.
  'CLASSICINSERT', 'CLASSICGROUP', 'CLASSICIMAGE',
  'FILETAB', 'FILETABCLOSE',
  'QVDRAWING', 'QVDRAWINGCLOSE', 'QVLAYOUT', 'QVLAYOUTCLOSE',
  'QUICKCALC',
  // `QCCLOSE` is the calculator's idempotent close word;
  // `UPDATETHUMBSNOW` recomputes the Quick View preview cards in place (no file
  // writes); `TOOLBAR`/`-TOOLBAR` set the quick-access strip's visibility.
  'QCCLOSE', 'UPDATETHUMBSNOW', 'TOOLBAR', '-TOOLBAR',
  'WORKSPACE', 'WSSAVE', 'WSSETTINGS',
  // The 2026-11-12 floats: `TOOLPALETTES`/`TOOLPALETTESCLOSE` and
  // `PERFANALYZER`/`PERFANALYZERCLOSE` open/close one chrome-owned panel each (a
  // repeat close is a success), and `TPNAVIGATE` names a Tool Palettes tab. Every
  // name is answered before `cad_command`; a tab this build does not have is
  // refused in words, never forwarded as a command.
  'TOOLPALETTES', 'TOOLPALETTESCLOSE', 'TPNAVIGATE', 'PERFANALYZER', 'PERFANALYZERCLOSE',
  // `DOMAIN` is chrome-owned: bare opens the switcher, `DOMAIN <token>` writes
  // `cad_set_application_domain` (or previews with no document). No router word
  // is involved, so it is admitted without the host vocabulary.
  DOMAIN_COMMAND,
  // `PARAMETERS` opens the chrome-owned Parameters Manager panel and
  // `PARAMETERSCLOSE` closes it (idempotent). Neither is a router word; the
  // panel's writes are the dashed `-PARAMETERS` command, which *is* a router
  // selector and is admitted through the loaded host vocabulary like any other.
  PARAMETERS_COMMAND, PARAMETERS_CLOSE_COMMAND,
  // `DYNPROMPT` switches this chrome's near-cursor prompt (bare toggles; the
  // `0|OFF` / `1|ON` system-variable forms set). It touches no CAD state and
  // needs no document, so it is admitted like the other chrome-local words.
  DYNPROMPT_COMMAND,
  // `DYNMODE <0..3>` sets the same dynamic-input preference; the bare word is
  // not this selector (a system variable needs a value).
  DYNMODE_COMMAND,
  // `SQL` opens the SQL console; the console sends its statements through the
  // plugin-API submit lane, never through `cad_command`.
  SQL_COMMAND,
  // `MATBROWSEROPEN`/`MATEDITOROPEN` open the chrome-local Materials
  // Browser/Editor dialogs. They touch no CAD state directly: the dialogs read
  // `cad_materials`/`cad_textures` and dispatch typed `MATERIAL`/`PAINT` lines,
  // so the two words are admitted like the other dialog selectors.
  MATBROWSEROPEN_COMMAND,
  MATEDITOROPEN_COMMAND,
  // `STYLESMANAGER` opens the read-only Plot Style Table inspector. It needs
  // no drawing and no router selector: the dialog's read is the host's
  // `cad_plot_style_table` row and it never applies or edits a table.
  'STYLESMANAGER',
  // `SHEETSET` opens the read-only Sheet Set (DST) inspector. It needs no
  // drawing and no router selector: the dialog's read is the host's
  // `cad_sheet_set` row and it never writes the DST, opens a referenced
  // drawing or publishes anything. Typed `SHEETSET x`/`OPENSHEETSET`/
  // `NEWSHEETSET`/`SHEETSETHIDE` stay router lines (stable refusals).
  'SHEETSET',
  // DesignCenter's read-only folder browser: `ADCENTER` opens the chrome-local
  // float, `ADCCLOSE` closes it (idempotent), `ADCNAVIGATE <path>` opens it and
  // loads one local folder through the host's `cad_designcenter_folder` read.
  // None of the three reaches the router; the host keeps its own named refusal
  // for non-UI callers, and no drawing is needed to browse folders.
  'ADCENTER', 'ADCCLOSE', 'ADCNAVIGATE',
]);
