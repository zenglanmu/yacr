// The one `ShellValue` the region components read, split out of `App.tsx` so
// that file stays under the code-file ceiling. It is a value builder, not a hook:
// every field is the shell's own state or its one funnel, gathered in one place so
// the wire contract (`context.ts`) has exactly one producer. The comments that
// explain a field's contract travel with it.
import { invoke } from '../host/invoke.ts';
import { setSelectedProperty } from '../properties/properties.ts';
import { textEditOpenError } from '../popup/popup-textedit.ts';
import { openPopup } from '../popup/popup.ts';
import { openOptionsDialog } from '../options/open-options.ts';
import { PANEL_ACTIONS } from '../chrome/panel-actions.ts';
import { toggleCommandManager } from '../domains/ui/ribbon-display-store.ts';
import { toggleCollapsed } from '../domains/mechanical/taskpane-ui-store.ts';
import { toggleHeadsUpVisible } from '../domains/mechanical/headsup-visible-store.ts';
import { toggleSimplifiedInterface } from '../domains/mechanical/simplified-interface-store.ts';
import { toggleViewOrientation } from '../domains/mechanical/view-orientation-store.ts';
import { setTrayHidden } from '../domains/store.ts';
import { setMechanicalManager } from '../domains/mechanical/manager-store.ts';
import { setDisplayManagerTab } from '../domains/mechanical/display-manager-store.ts';
import { focusInfoCenterSearch } from '../components/InfoCenter.tsx';
import { toggleHelpCenter } from '../domains/mechanical/help-center-store.ts';
import { requestImportCancel } from '../cad/cad-status.ts';
import { submitStandardView } from '../cad/view3d.ts';
import { submitSetView } from '../cad/set-view.ts';
import { submitOrbit } from '../cad/orbit.ts';
import {
  setToolParameterFlag,
  setToolParameterNumber,
  stepToolParameterPending,
} from '../tools/tool-parameters.ts';
import type { ToolParameterPending } from '../tools/tool-parameters.ts';
import {
  INTERFERE_CREATE_PARAMETER,
  recordInterfereCreateWrite,
} from '../tools/interference-create.ts';
import type { Locale, Translator } from '../i18n.ts';
import type { ShellValue } from '../context.ts';
import type { SuspendGate } from '../cad/input.ts';
import type { CadCommandResult } from '../cad/cad-command.ts';
import type { PopupKind, PopupPayload } from '../popup/popup.ts';
import { useCommandHistory } from '../commands/use-command-history.ts';
import type { Dispatch, RefObject, SetStateAction } from 'react';

export interface ShellValueInput {
  readonly status: ShellValue['status'];
  readonly pending: ShellValue['pending'];
  readonly loading: ShellValue['loading'];
  readonly importProgress: ShellValue['importProgress'];
  readonly openProgress: ShellValue['openProgress'];
  readonly cadReady: ShellValue['cadReady'];
  readonly documentLabel: ShellValue['documentLabel'];
  readonly documentOpen: ShellValue['documentOpen'];
  readonly mobile: ShellValue['mobile'];
  readonly documentVisible: ShellValue['documentVisible'];
  readonly palettesAvailable: ShellValue['palettesAvailable'];
  readonly viewerMode: ShellValue['viewerMode'];
  readonly popupOpen: ShellValue['popupOpen'];
  /** The banner's one sentence (host error, chrome error or poll error). */
  readonly displayError: string;
  readonly error: string;
  readonly pollError: string;
  readonly command: string;
  readonly setCommand: Dispatch<SetStateAction<string>>;
  readonly commandResult: CadCommandResult | null;
  readonly aliasPairs: ShellValue['commandAliases'];
  readonly commandHistory: ReturnType<typeof useCommandHistory>;
  /** The one command funnel (`App`'s `submitCommand`, before the draft rule). */
  readonly submitCommand: (text: string, options?: { readonly fromInput?: boolean }) => Promise<void>;
  readonly submitToolText: ShellValue['submitToolText'];
  readonly applySelectedText: ShellValue['applySelectedText'];
  readonly historyOpen: ShellValue['historyOpen'];
  readonly setHistoryOpen: Dispatch<SetStateAction<boolean>>;
  readonly commandHistoryOpen: ShellValue['commandHistoryOpen'];
  readonly setCommandHistoryOpen: Dispatch<SetStateAction<boolean>>;
  readonly ribbonTab: ShellValue['ribbonTab'];
  readonly setRibbonTab: Dispatch<SetStateAction<string>>;
  readonly ribbonCollapsed: ShellValue['ribbonCollapsed'];
  readonly setRibbonCollapsed: Dispatch<SetStateAction<boolean>>;
  readonly cleanScreen: ShellValue['cleanScreen'];
  readonly setCleanScreen: Dispatch<SetStateAction<boolean>>;
  readonly chromeVisibility: ShellValue['chromeVisibility'];
  readonly toolbarVisible: ShellValue['toolbarVisible'];
  readonly fileInfoOpen: ShellValue['fileInfoOpen'];
  readonly setFileInfoOpen: Dispatch<SetStateAction<boolean>>;
  readonly diagnosticsOpen: ShellValue['diagnosticsOpen'];
  readonly setDiagnosticsOpen: Dispatch<SetStateAction<boolean>>;
  readonly referencesOpen: ShellValue['referencesOpen'];
  readonly setReferencesOpen: Dispatch<SetStateAction<boolean>>;
  readonly propertiesOpen: ShellValue['propertiesOpen'];
  readonly setPropertiesOpen: Dispatch<SetStateAction<boolean>>;
  readonly layersOpen: ShellValue['layersOpen'];
  readonly setLayersOpen: Dispatch<SetStateAction<boolean>>;
  readonly layersFocus: ShellValue['layersFocus'];
  readonly fontsOpen: ShellValue['fontsOpen'];
  readonly setFontsOpen: Dispatch<SetStateAction<boolean>>;
  readonly commandLineOpen: ShellValue['commandLineOpen'];
  readonly setCommandLineOpen: Dispatch<SetStateAction<boolean>>;
  readonly setDynamicPrompt: ShellValue['setDynamicPrompt'];
  readonly surfaceRef: ShellValue['surfaceRef'];
  readonly canCommand: ShellValue['canCommand'];
  readonly cycleSelection: ShellValue['cycleSelection'];
  readonly toolParameterPending: ShellValue['toolParameterPending'];
  readonly setToolParameterPending: Dispatch<SetStateAction<ToolParameterPending | null>>;
  readonly setError: Dispatch<SetStateAction<string>>;
  readonly dismissError: () => void;
  readonly t: Translator;
  readonly setLocale: Dispatch<SetStateAction<Locale>>;
  /** The one popup-open path (`App`'s fresh-payload request). */
  readonly requestOpenPopup: (kind: PopupKind) => void;
  readonly openProperties: () => void;
  /** The pointer lane's gate, so a text focus can suspend CAD input (N5). */
  readonly suspendGate: RefObject<SuspendGate | null>;
  /** The validated payload of a fresh host dialog (the overlay's seed). */
  readonly setPopupPayload: Dispatch<SetStateAction<PopupPayload | null>>;
}

export function buildShellValue({
  status,
  pending,
  loading,
  importProgress,
  openProgress,
  cadReady,
  documentLabel,
  documentOpen,
  mobile,
  documentVisible,
  palettesAvailable,
  viewerMode,
  popupOpen,
  displayError,
  error,
  pollError,
  command,
  setCommand,
  commandResult,
  aliasPairs,
  commandHistory,
  submitCommand,
  submitToolText,
  applySelectedText,
  historyOpen,
  setHistoryOpen,
  commandHistoryOpen,
  setCommandHistoryOpen,
  ribbonTab,
  setRibbonTab,
  ribbonCollapsed,
  setRibbonCollapsed,
  cleanScreen,
  setCleanScreen,
  chromeVisibility,
  toolbarVisible,
  fileInfoOpen,
  setFileInfoOpen,
  diagnosticsOpen,
  setDiagnosticsOpen,
  referencesOpen,
  setReferencesOpen,
  propertiesOpen,
  setPropertiesOpen,
  layersOpen,
  setLayersOpen,
  layersFocus,
  fontsOpen,
  setFontsOpen,
  commandLineOpen,
  setCommandLineOpen,
  setDynamicPrompt,
  surfaceRef,
  canCommand,
  cycleSelection,
  toolParameterPending,
  setToolParameterPending,
  setError,
  dismissError,
  t,
  setLocale,
  requestOpenPopup,
  openProperties,
  suspendGate,
  setPopupPayload,
}: ShellValueInput): ShellValue {
  return {
    status,
    pending,
    loading,
    importProgress,
    openProgress,
    cadReady,
    documentLabel,
    documentOpen,
    mobile,
    // Whether a drawing is actually on screen (the layout fact). Equal to
    // `documentOpen` on every `native-below` host; on `dom-canvas` the live session
    // supplies it, and it only drives layout and the status-bar state word.
    documentVisible,
    // Whether the floating properties/diagnostics palettes exist on this carrier.
    // `false` only on a reported `dom-canvas` host, which holds no host-side
    // document state for them to project.
    palettesAvailable,
    // The deployed Web carrier is a read-only viewer: the shared chrome keeps
    // navigation, file open and the property inspector and hides editing chrome.
    viewerMode,
    // True while the host reports a live dialog (`cad_status.popup`). The main
    // window keeps working — the host refuses CAD input itself — but the About
    // affordance reads as pressed, and clicking it again asks the host to focus
    // the open window rather than create a duplicate.
    popupOpen,
    // The pending plugin prompt: while non-null the typed line is answer data.
    pluginPrompt: status?.pendingPrompt ?? null,
    displayedError: displayError,
    errorText: displayError,
    error,
    pollError,
    // `context.ts` declares `history` mutable; the derived list is `readonly`
    // because `commandOnly` never mutates the log.
    history: commandHistory.commands as string[],
    // The typed log itself (commands and refusal sentences). The panels render
    // this; `history` above is its command-only projection.
    historyEntries: commandHistory.entries,
    recordHistoryError: commandHistory.recordError, reportError: setError,
    dismissError,
    command,
    setCommand,
    commandResult,
    // The host's alias table (`cad_command_aliases`). It is suggestion metadata
    // only: the command line offers these rows, admission still goes through
    // `cad_command`, and an empty table just means "no aliases known".
    commandAliases: aliasPairs,
    submitCommand: (text, options) => submitCommand(text, { fromInput: true, ...options }),
    // The text step of a text-carrying tool; resolves with the admission result
    // (`accepted` / `refused` / `failed` / `busy`) so the command line can keep
    // the draft and show the honest outcome.
    submitToolText,
    // The inspector's text edit; same result shape as `submitToolText`.
    applySelectedText,
    // One property write for the current selection. `{kind:'accepted'}` is
    // queue admission; the host's next `selection.rows` (or a `property.*`
    // error) is the real outcome, which the palette reconciles itself. The
    // payload is always two strings and never carries an entity id.
    applySelectedProperty: (key, value) => setSelectedProperty(invoke, key, value),
    // The slow path of the same edit: a host-opened dialog that shows the raw
    // string. The host derives the payload from the current single selection and
    // refuses a non-text selection with `popup.no_text_selection` **without
    // opening a window**, so that refusal is translated into the error banner
    // here rather than left as a machine name. `existing: true` (the dialog is
    // already open) is a success: the host focuses that window.
    openTextEditPopup: () => {
      void openPopup(invoke, 'textEdit').then(result => {
        const failure = textEditOpenError(result, t);
        if (failure) {
          setError(failure);
          return;
        }
        if (result.kind === 'accepted' && !result.existing && result.payload) setPopupPayload(result.payload);
      });
    },
    // The Options dialog (the same in-DOM overlay layer). One instance: a second
    // request is answered as `existing: true`, which is not a failure.
    openOptionsPopup: () => openOptionsDialog(requestOpenPopup),
    historyOpen,
    setHistoryOpen,
    commandHistoryOpen,
    setCommandHistoryOpen,
    clearHistory: commandHistory.clear,
    ribbonTab,
    setRibbonTab,
    ribbonCollapsed,
    setRibbonCollapsed,
    cleanScreen,
    setCleanScreen,
    chromeVisibility,
    toolbarVisible,
    fileInfoOpen, setFileInfoOpen, diagnosticsOpen, setDiagnosticsOpen,
    referencesOpen,
    setReferencesOpen,
    propertiesOpen,
    setPropertiesOpen,
    // The layers palette: the same open/close plumbing as its two neighbours. The
    // palette itself reads the host; this side only owns whether its window is open.
    layersOpen,
    setLayersOpen,
    toggleLayers: () => setLayersOpen(value => !value),
    // Bumped by every `LAYER` (open + focus + re-read); the palette watches it.
    layersFocus,
    // The read-only Font Manager. Its panel reads `cad_fonts`; this side only owns
    // whether it is a desktop palette window or a floating sheet (compact layout).
    fontsOpen,
    setFontsOpen,
    commandLineOpen,
    setCommandLineOpen,
    setDynamicPrompt,
    surfaceRef,
    canCommand,
    cycleSelection,
    runCommand: id => { void submitCommand(id); },
    // A standard view carries a payload, so it is one `cad_standard_view {view}`
    // — never a `cad_command`. The host answers admission (queued), not
    // completion: the real camera transition, and any refusal of it, arrives in
    // `cad_status`. A request that was not admitted is translated into the error
    // banner here, so a refused view is never silent.
    //
    // The banner is cleared first, exactly like a command attempt: a refused view
    // used to leave its line up for the rest of the session (a later `FIT` could
    // not clear it), which is the same sticky-error defect from the other side.
    runStandardView: view => { setError(''); void submitStandardView({ invoke, view, t, report: setError }); },
    runSetView: preset => { setError(''); void submitSetView({ invoke, preset, t, report: setError }); },
    // One coalesced `cad_orbit` per animation frame (with its drag phase); only a
    // refusal reaches the banner.
    runOrbit: (yaw, pitch, phase) => submitOrbit({ invoke, yaw, pitch, phase, t, report: setError }),
    cancelImport: () => { void requestImportCancel(invoke, status); },
    // The active-tool numeric stepper's bounded pending delta (see the reconcile
    // effect above). The view reads it; the stepper's action updates it.
    toolParameterPending,
    // One numeric parameter step. The pending delta is folded in first so the
    // *next* step composes, then the one IPC is queued. The displayed number is
    // never touched here: it still comes from the next real `cad_status`. A
    // refusal drops the pending delta and reaches the error banner — no fake
    // success and no invented value.
    stepToolParameter: (key, target) => {
      setToolParameterPending(prev => stepToolParameterPending(prev, status, key, target));
      void setToolParameterNumber(invoke, key, target).then(result => {
        if (result.kind !== 'accepted') {
          setToolParameterPending(null);
          setError(t('status.tool_parameter.failed', { error: result.error }));
        }
      });
    },
    // One flag parameter toggle. There is no pending delta for a flag (toggling
    // twice is a no-op, not a composed target), so only the failure reaches the
    // banner — the same honest surface as a refused numeric step.
    toggleToolParameter: (key, next) => {
      void setToolParameterFlag(invoke, key, next).then(result => {
        if (result.kind !== 'accepted') {
          setError(t('status.tool_parameter.failed', { error: result.error }));
          return;
        }
        // INTERFERE's create switch is a command-scoped session flag: the host
        // has no interactive capture for INTERFERE, so it never echoes it in
        // `cad_status.tool.params`. Its authoritative echo is now the host's
        // `cad_status.toolParameters` projection (published on the next status),
        // so this record is only the fallback for a host that does not publish
        // that block yet — exactly like the pending echo every other toggle
        // has until its status arrives. A refused or failed write returned above
        // and leaves the shown value untouched.
        if (key === INTERFERE_CREATE_PARAMETER) recordInterfereCreateWrite(next);
      });
    },
    runAction: action => {
      if (action === 'fileinfo') setFileInfoOpen(value => !value);
      else if (action === 'diagnostics') setDiagnosticsOpen(value => !value);
      else if (action === 'cleanScreen') setCleanScreen(value => !value);
      else if (action === 'commandLine') setCommandLineOpen(value => !value);
      else if (action === 'properties') openProperties();
      else if (PANEL_ACTIONS[action]) PANEL_ACTIONS[action]();
      else if (action === 'language') setLocale(value => (value === 'zh-CN' ? 'en' : 'zh-CN'));
      // The mechanical View menu shows/hides the CommandManager even after the
      // band itself is gone; the session store owns the transition and no CAD
      // command is sent.
      else if (action === 'commandManager') toggleCommandManager();
      // The mechanical View menu shows/hides the Task Pane through the same
      // chrome-local session store the dock reads; no CAD command is sent.
      else if (action === 'taskPane') toggleCollapsed();
      // The mechanical View menu shows/hides the heads-up view toolbar through
      // the same chrome-local session store the floating toolbar reads; no CAD
      // command is sent.
      else if (action === 'headsupToolbar') toggleHeadsUpVisible();
      // The mechanical heads-up Scenes row opens the left DisplayManager on its
      // Scenes page: select the manager, make the left tray visible and select
      // the Scenes page. Chrome-local session state only; no CAD command is sent.
      else if (action === 'sceneManager') {
        setMechanicalManager('mechanical.display');
        setTrayHidden(false);
        setDisplayManagerTab('scenes');
      }
      // The mechanical View menu's Simplified Interface row flips the
      // chrome-local preference the heads-up toolbar and status bar read; no
      // CAD command is sent.
      else if (action === 'simplifiedInterface') toggleSimplifiedInterface();
      // The mechanical View menu's View Orientation row opens the chrome-local
      // dialog; the dialog itself dispatches the real standard views.
      else if (action === 'viewOrientation') toggleViewOrientation();
      // Dialogs are in-DOM overlays (ADR 0021 D1/D2). The host still owns the
      // modal gate and admission; `existing: true` means the same dialog is
      // already open, so there is nothing to do here and it is never a failure.
      else if (action === 'about') requestOpenPopup('about');
      // The mechanical Help menu's Help Center window: a chrome-local session
      // store, so the action flips it and sends no CAD command.
      else if (action === 'helpCenter') toggleHelpCenter();
      // File > Plugins is the same dialog with one page selected.
      else if (action === 'options') openOptionsDialog(requestOpenPopup);
      else if (action === 'plugins') openOptionsDialog(requestOpenPopup, 'plugins');
      // The concept Extensions menu opens the same Plugins page through its own
      // action token, so the shared File action stays in its one File home.
      else if (action === 'conceptExtensionManager') openOptionsDialog(requestOpenPopup, 'plugins');
      // The Getting Started top bar's Search button reuses the title-bar
      // InfoCenter field: focus and select it, or no-op when it is absent.
      else if (action === 'conceptSearch') {
        focusInfoCenterSearch();
        // RibbonMenuBar's activateRow closes the menu after runAction with
        // closeAll(true), which returns focus to the menu trigger. Focus the
        // InfoCenter field again once that close has run, in the next task.
        setTimeout(() => { focusInfoCenterSearch(); }, 0);
      }
    },
    // Suspend the CAD pointer lane while chrome (command line) owns the keyboard.
    // This is the **textFocus** reason only: a blur clears it and leaves a
    // popup's suspension intact (N5).
    suspendPointer: value => suspendGate.current!.set('textFocus', value),
  };
}
