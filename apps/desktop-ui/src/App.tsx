// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// App: the composition root. It owns the shell state (locale, host status, the
// chrome toggles, the document slot) and wires the seams that are split into
// `shell/` so this file stays readable:
//
//   * `shell-value.ts` — the one `ShellValue` the region components read;
//   * `use-shell-session.ts` — the `probe_input` lane, the `dom-canvas` transport,
//     the partition binding, the host's push stream and its vocabulary;
//   * `use-command-funnel.ts` — the command and text submits (one `cad_command`);
//   * `use-shell-shortcuts.ts` — the keydown handler;
//   * `shell-effects.ts` — locale, the history record and each poll's reactions;
//   * `use-context-menu.ts` — the CAD shortcut menu's guards and model;
//   * `ShellChrome.tsx` — the rendered chrome.
import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { invoke } from './host/invoke.ts';
import { CATALOGS } from './catalogs.ts';
import { createTranslator, initialLocale, LOCALES } from './i18n.ts';
import { canvasSessionFromShell, palettesOffered, readOnlyViewer, surfaceModeFromShell } from './cad/surface.ts';
import { polarTrackingCommand, statusPolarTrackingOn } from './cad/polar-tracking.ts';
import { selectionCyclingToggleCommand } from './cad/cad-status-shape.ts';
import { gripSessionOf } from './cad/grip-session.ts';
import type { CadStatus } from './cad/cad-status.ts';
import type { CadCommandResult } from './cad/cad-command.ts';
import { awaitingToolText } from './tools/text.ts';
import type { ToolParameterPending } from './tools/tool-parameters.ts';
import { requestProperties } from './plugins/host.ts';
import { ensureBundledUiPlugins } from './plugins/ui-plugins.ts';
import { openPopup, type PopupKind, type PopupPayload } from './popup/popup.ts';
import { I18nContext, ShellContext, type I18nValue, type ShellValue } from './context.ts';
import type { ContextMenuState } from './commands/context-menu.ts';
import { useCommandHistory } from './commands/use-command-history.ts';
import { useLocalSelectors } from './commands/local-selectors.ts';
import { commandWindowSnapshotText } from './commands/history-copy.ts';
import { writeClipboardText } from './clipboard.ts';
import { COPY_HISTORY_COPIED_TOKEN, COPY_HISTORY_EMPTY_TOKEN } from './host/notice.ts';
import { useLayoutMode } from './layout/use-layout-mode.ts';
import { MOBILE_DRAWER_CLOSED, mobileDrawerNext } from './layout/mobile-drawer.ts';
import { useWorkspaceSnapshot, useChromeSurfaceState } from './chrome/use-chrome-store.ts';
import { appliedWorkspace } from './chrome/workspaces.ts';
import { DEFAULT_CHROME_VISIBILITY, paletteChrome, withFileTabs, withRibbon } from './chrome/visibility.ts';
import { applyStatusBarItems } from './chrome/statusbar-items.ts';
import {
  closeDesignCenter,
  closePerformanceAnalyzer,
  closeQuickCalc,
  closeQuickView,
  closeToolPalettes,
  openClassicPanel,
  openClassicXref,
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
  openDesignCenter,
  openLayerWalk,
  openMaterialsBrowser,
  openMaterialsEditor,
  openPerformanceAnalyzer,
  openQuickCalc,
  openQuickView,
  openSqlConsole,
  openToolPalettes,
  openWorkspaceSelector,
  openWorkspaceSettings,
  refreshQuickView,
} from './chrome/surfaces.ts';
import { applyPaletteWidthPreset } from './components/PaletteWindow.tsx';
import { openOptionsDialog } from './options/open-options.ts';
import { closeQuickPropertiesPanel, openQuickPropertiesPanel } from './properties/quick-properties-panel.ts';
import { writeSetting } from './options/options.ts';
import { useShellShortcuts } from './shell/use-shell-shortcuts.ts';
import { buildShellValue } from './shell/shell-value.ts';
import { useCommandFunnel } from './shell/use-command-funnel.ts';
import { useShellSession } from './shell/use-shell-session.ts';
import { ShellChrome } from './shell/ShellChrome.tsx';
import { useContextMenuWiring } from './shell/use-context-menu.ts';
import { useCommandMessageLog, useLocaleSync, useStatusReactions } from './shell/shell-effects.ts';

/** How long the COPYHIST "Copied" status-bar line stays before clearing itself. */
const COPY_HISTORY_NOTICE_MS = 1500;

/** The single UI document: one in-DOM overlay tree; the host owns the modal gate. */
export function App() {
  return <Shell />;
}

/** The main window: the full chrome plus the one CAD session it drives. */
function Shell() {
  const [locale, setLocale] = useState(initialLocale);
  const [status, setStatus] = useState<CadStatus | null>(null);
  const [pollError, setPollError] = useState('');
  const [error, setError] = useState('');
  // A dismissed banner stays out of the way until its sentence changes (or
  // clears). It never suppresses the host's own `status.error` fact.
  const [dismissedError, setDismissedError] = useState('');
  const [command, setCommand] = useState('');
  const [commandResult, setCommandResult] = useState<CadCommandResult | null>(null);
  // Admitted commands and refusal sentences; `commands` is its derived command-only list.
  const commandHistory = useCommandHistory();
  const [pending, setPending] = useState(false);
  const [ribbonTab, setRibbonTab] = useState('home');
  const [ribbonCollapsed, setRibbonCollapsed] = useState(false);
  const [cleanScreen, setCleanScreen] = useState(false);
  // The finer-grained chrome visibility (ribbon / palette layer / drawing tabs)
  // and the quick-access toolbar strip. `CLEANSCREENON/OFF` keep their own state;
  // these are the explicit show/hide words (`RIBBON`, `HIDEPALETTES`, `FILETAB`,
  // `TOOLBAR`), and a workspace preset stores an immutable snapshot of the first
  // value.
  const [chromeVisibility, setChromeVisibility] = useState(DEFAULT_CHROME_VISIBILITY);
  const [toolbarVisible, setToolbarVisible] = useState(true);
  // The workspace presets are an external session store, not React state: the
  // selector and the settings dialog read the same source.
  const workspaceState = useWorkspaceSnapshot();
  // The open chrome-local surfaces. While one is open it owns Escape (its own
  // listener closes it), so the shell's global handler stands down.
  const chromeSurfaces = useChromeSurfaceState();

  // Close every palette window. `HIDEPALETTES` and a workspace preset with
  // palettes hidden both mean "no palette is open behind the layer".
  const closeAllPalettes = useCallback(() => {
    setPropertiesOpen(false); setLayersOpen(false); setFileInfoOpen(false);
    setDiagnosticsOpen(false); setReferencesOpen(false); setFontsOpen(false);
  }, []);
  const [fileInfoOpen, setFileInfoOpen] = useState(false);
  const [diagnosticsOpen, setDiagnosticsOpen] = useState(false);
  const [referencesOpen, setReferencesOpen] = useState(false);
  const [propertiesOpen, setPropertiesOpen] = useState(false);
  // The layers palette. Closed on the start page (the left column keeps the start
  // panel), opened by `LAYER` / the ribbon / the toggle. `layersFocus` is bumped by every
  // `LAYER` submission so an already-open palette still takes the keyboard and
  // re-reads the host — a no-op otherwise.
  const [layersOpen, setLayersOpen] = useState(false);
  const [layersFocus, setLayersFocus] = useState(0);
  // The read-only Font Manager: opened by `FONTS`, the ribbon or the compact drawer.
  const [fontsOpen, setFontsOpen] = useState(false);
  const [commandLineOpen, setCommandLineOpen] = useState(true);
  const [historyOpen, setHistoryOpen] = useState(false);
  // The F2 read-only command history text window (chrome-local; no host wire).
  const [commandHistoryOpen, setCommandHistoryOpen] = useState(false);
  const [surfaceNode, setSurfaceNode] = useState<HTMLDivElement | null>(null);
  // The CAD shortcut menu: `{ point, rect, menu }` while it is open, `null`
  // otherwise. `point` is the press in viewport CSS px (the hook reports it
  // relative to the partition, so the app converts it with `rect`), `menu` is the
  // pure model `cadContextMenuRequest` builds. One menu, one overlay — never a
  // second window.
  const [contextMenu, setContextMenu] = useState<ContextMenuState | null>(null);
  // The active-tool numeric stepper's bounded pending delta (`{key, base, delta}
  // | null`): the steps the host has queued but not yet echoed. It composes rapid
  // clicks without ever touching the displayed number.
  const [toolParameterPending, setToolParameterPending] = useState<ToolParameterPending | null>(null);
  // The host's live dialog (`cad_status.popup`, ADR 0021 D1/D2): non-null while
  // one exists. The host applies the modal input gate; the chrome mirrors it as
  // one of the pointer lane's suspension reasons plus the pressed About button.
  const popupOpen = status?.popup != null;
  // The host-reported pixel carrier (ADR 0024 D1). One data flag, read by the one
  // helper that owns the decision; everything else in this component branches on
  // the result, never on a platform hint. An older host that reports nothing is
  // `native-below`: the mode every shipped host has, with today's exact behaviour.
  const surfaceMode = surfaceModeFromShell({ status });
  // The `dom-canvas` session's own report of the drawing it carries (ADR 0024
  // D1/D2). The native shell deliberately holds no document state (iron rule 8),
  // so the relayed `status.canvasSession` is the only honest identity: it fills the
  // document slot the host fills on a `native-below` carrier, and when it is
  // absent, unreadable or label-less the chrome keeps the start state it has today.
  const canvasSession = useMemo(() => canvasSessionFromShell({ status }), [status]);
  // The left-column palettes project the carrier's own document state (selection rows,
  // layer table, settings, diagnostics). That is a **capability the carrier
  // reports**, not a property of the carrier's name: since the `dom-canvas` session
  // became the real desktop session it has all of them, and the X11/Web hosts
  // (and any Android host reporting that carrier) therefore report
  // `palettesAvailable: true`. One reading site
  // (`palettesOffered`), and an **absent** flag means "as today" (available).
  const palettesAvailable = palettesOffered(status);
  // The browser build is a read-only viewer: the host profile says so, and the
  // shared chrome keeps only open/navigation/properties for it.
  const viewerMode = readOnlyViewer(status);

  // Load bundled UI plugins (AI agent) only after the host has reported a
  // non-viewer carrier. The read-only Web viewer never evaluates them.
  useEffect(() => {
    if (status === null || viewerMode) return;
    void ensureBundledUiPlugins();
  }, [status, viewerMode]);

  // The validated payload of the **fresh** open (`cad_open_popup`'s additive
  // field). It is local UI state on purpose: the wire only carries the content
  // once, so an `existing: true` answer can never overwrite a rendered dialog.
  const [popupPayload, setPopupPayload] = useState<PopupPayload | null>(null);

  // The CAD session wiring (the one `probe_input` lane, the `dom-canvas` transport,
  // the binding to the partition and the host's push stream) lives in
  // `shell/use-shell-session.ts`.
  const { framesRef, suspendGate, aliasPairs, catalogNames, vocabularyRef, pushInput } = useShellSession({
    status,
    surfaceMode,
    surfaceNode,
    setStatus,
    setPollError,
    setError,
  });

  // The one width-based layout switch (CSS px, `matchMedia`, live on resize). The
  // resolved value is written on the document element by the hook — its single
  // writer — so the stylesheet, the portalled overlays and the contract tests all
  // read the one attribute; `.shell` deliberately carries no second copy.
  const layout = useLayoutMode();
  const mobile = layout === 'mobile';
  // The mobile ribbon drawer (compact layout only): one boolean, three named
  // transitions (`layout/mobile-drawer.ts`). The selected tab is `ribbonTab`, so
  // the drawer and the desktop band always agree about where the user is.
  const [mobileDrawer, setMobileDrawer] = useState(MOBILE_DRAWER_CLOSED);
  const toggleMobileDrawer = useCallback(() => setMobileDrawer(state => mobileDrawerNext(state, 'toggle')), []);
  const closeMobileDrawer = useCallback(() => setMobileDrawer(state => mobileDrawerNext(state, 'close')), []);
  // Leaving the compact layout closes the drawer: there is no drawer on the
  // desktop band, and a resize back to mobile must not resurrect it open. (The
  // command bar needs no reset here: its region owns the flag and unmounts.)
  useEffect(() => {
    if (mobile) return;
    setMobileDrawer(state => mobileDrawerNext(state, 'close'));
  }, [mobile]);

  // A workspace apply is the one event that rewrites the chrome's visibility and
  // panel widths. It is driven by `applyRevision`, not by `currentId`: saving or
  // renaming a preset must not repaint the running chrome, and re-applying the
  // current preset must.
  useEffect(() => {
    if (workspaceState.applyRevision === 0) return;
    const preset = appliedWorkspace();
    if (!preset) return;
    setChromeVisibility(preset.visibility);
    applyPaletteWidthPreset(preset.panelWidth);
    applyStatusBarItems(preset.statusBarItems);
    if (!preset.visibility.palettes) closeAllPalettes();
  }, [workspaceState.applyRevision, closeAllPalettes]);

  // The partition element itself, for two things the DOM event cannot carry: the
  // rect that turns the hook's partition-relative point into viewport px, and the
  // node that takes the keyboard back when the menu closes on Escape/Tab.
  const surfaceNodeRef = useRef<HTMLDivElement | null>(null);
  const surfaceRef = useCallback((node: HTMLDivElement | null) => {
    surfaceNodeRef.current = node;
    setSurfaceNode(node);
  }, []);

  const t = useMemo(() => createTranslator(CATALOGS, locale), [locale]);
  // The banner's precedence is fixed and **host-first**: a host-reported
  // `status.error` and a failed poll always win, because the host is the authority
  // on its own failures. The middle slot — `error` — is the chrome's own transient
  // line (a refused command attempt, a forwarded lane failure, a popup refusal),
  // and it is cleared at the start of every new attempt so a stale sentence cannot
  // outlive the action that produced it (see `submitCommand`/`runStandardView`).
  const rawDisplayError = status?.error || error || pollError || '';
  const displayError = rawDisplayError === dismissedError ? '' : rawDisplayError;
  const dismissError = useCallback(() => setDismissedError(rawDisplayError), [rawDisplayError]);
  useEffect(() => {
    if (rawDisplayError === '') setDismissedError('');
  }, [rawDisplayError]);
  // A refused attempt's sentence, recorded once in the one history log.
  useCommandMessageLog(commandResult, t, commandHistory);

  // The document language, the persisted choice and the stored-value fallback.
  useLocaleSync(locale, t, setLocale);

  // Every poll's small reactions: the stepper's pending delta, the pointer lane's
  // dialog suspension reason and the closed popup's dropped payload.
  useStatusReactions({ status, popupOpen, suspendGate, setToolParameterPending, setPopupPayload });

  // One document slot, two honest sources, never a guess: the host's own label on
  // `native-below`, or the live session's label on `dom-canvas`. A carrier that
  // reports neither keeps the start state, exactly as before.
  const hostDocumentLabel = status?.documentLabel ?? null;
  const documentLabel = hostDocumentLabel ?? canvasSession?.label ?? null;
  // Two different facts, deliberately not merged into one flag:
  //
  // * `documentOpen` is the **host document** fact (unchanged): the host holds a
  //   drawing it can act on, which is what admits document-scoped commands and the
  //   standard views. A `dom-canvas` shell holds none of that by design.
  // * `documentVisible` is the **layout** fact: something is actually drawn in the
  //   CAD partition. That is what replaces the start panel and what the status bar
  //   reports, and on a `dom-canvas` host the live session is the only evidence.
  //
  // Keeping them apart is what lets the partition look honest without enabling
  // data this carrier does not have.
  const documentOpen = hostDocumentLabel !== null;
  const documentVisible = documentOpen || canvasSession !== null;
  const viewerPropertiesOpened = useRef(false);
  useEffect(() => {
    if (!viewerMode || !documentVisible || viewerPropertiesOpened.current) return;
    viewerPropertiesOpened.current = true;
    setPropertiesOpen(true);
  }, [viewerMode, documentVisible]);
  const loading = Boolean(status?.loading);
  const importProgress = status?.importProgress ?? null;
  const openProgress = status?.openProgress ?? null;
  const cadReady = Boolean(status) && !loading;
  const toolActive = Boolean(status?.tool?.key);
  // The active tool's terminal text step (ADR 0019 A.1). It is a step of a tool,
  // so `toolActive` already holds it, but the additive accelerator gate reads the
  // host's own `awaiting_text` flag rather than inferring it from the tool key: a
  // text step owns the keyboard even when focus has left the command line.
  const textStep = awaitingToolText(status);
  // An armed grip drag is **not** a tool (`tool` stays `null`), but it does own
  // the pointer: the host writes nothing until release, so Escape has to reach it
  // as `CANCEL` to drop the drag. Only the Escape gate reads this; nothing else
  // may treat a drag as an active tool.
  const gripDragActive = Boolean(status?.gripDrag);
  // A **hot grip** (a clicked handle whose session is open) is not a tool either,
  // but the host reads `Space`/`Enter` as its mode cycle and the first `Escape` as
  // "end the session". The chrome only routes the keys; the host owns the state
  // (`cad_status.gripSession` is its projection, never a chrome copy).
  const gripSessionActive = gripSessionOf(status) !== null;
  // A pending plugin prompt owns Enter/Escape like a tool does (Enter = its
  // default or `None`, Escape = cancel), but the tool block stays as it was.
  const pluginPromptPending = status?.pendingPrompt != null;
  // The one open path for every dialog. The host owns admission and the gate;
  // this only keeps the fresh payload for the overlay. `existing: true` means
  // the same dialog is already open, so the success is a no-op here and no
  // second instance (or replacement payload) is created.
  const requestOpenPopup = useCallback((kind: PopupKind) => {
    void openPopup(invoke, kind).then(result => {
      if (result.kind !== 'accepted') {
        setError(result.error);
        return;
      }
      if (!result.existing && result.payload) setPopupPayload(result.payload);
    });
  }, []);

  // The one properties-open path: ask plugin providers, then open the palette window.
  const openProperties = useCallback(() => {
    closeQuickPropertiesPanel();
    requestProperties(status?.selection ?? null);
    setPropertiesOpen(true);
  }, [status]);

  // `DYNPROMPT` / `DYNMODE` are persisted options, not local mirrors: the write
  // goes through `cad_set_setting`, and the next status poll is what changes the
  // painted dynamic input. A refused write reaches the host banner rather than
  // silently leaving the chip in a state the file does not have.
  const setDynamicPromptPreference = useCallback((value: boolean | 'toggle') => {
    const current = status?.dynamicPrompt !== false;
    const next = value === 'toggle' ? !current : value;
    void writeSetting(invoke, 'dynamicPrompt', next).then(result => {
      if (result.kind !== 'accepted') {
        setError(`${t('options.error.generic')} (${result.code})`);
      }
    });
  }, [status, t]);
  const setDynModePreference = useCallback((mode: number) => {
    void writeSetting(invoke, 'dynMode', mode).then(result => {
      if (result.kind !== 'accepted') {
        setError(`${t('options.error.generic')} (${result.code})`);
      }
    });
  }, [t]);

  // `COPYHIST`: the clipboard gets exactly the text the F2 window shows (one
  // fold of the typed record + host echo through the shared serializer). The
  // write goes through the one clipboard helper; the outcome is the status
  // bar's own line, never an invented "Copied". An empty history leaves the
  // clipboard untouched and says so.
  const copyNoticeTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  useEffect(() => () => {
    if (copyNoticeTimer.current !== null) clearTimeout(copyNoticeTimer.current);
  }, []);
  const copyCommandHistory = useCallback(() => {
    const text = commandWindowSnapshotText(
      commandHistory.entries,
      status?.commandLog ?? [],
      t,
      status?.units ?? null,
    );
    if (copyNoticeTimer.current !== null) {
      clearTimeout(copyNoticeTimer.current);
      copyNoticeTimer.current = null;
    }
    if (text === '') {
      setError(COPY_HISTORY_EMPTY_TOKEN);
      return;
    }
    void writeClipboardText(text).catch(() => false).then(copied => {
      if (copyNoticeTimer.current !== null) {
        clearTimeout(copyNoticeTimer.current);
        copyNoticeTimer.current = null;
      }
      if (!copied) {
        setError(t('command.history.copy_failed'));
        return;
      }
      setError(COPY_HISTORY_COPIED_TOKEN);
      copyNoticeTimer.current = setTimeout(() => {
        copyNoticeTimer.current = null;
        setError(current => (current === COPY_HISTORY_COPIED_TOKEN ? '' : current));
      }, COPY_HISTORY_NOTICE_MS);
    });
  }, [commandHistory.entries, status, t]);

  // Chrome-local selectors are answered here; a router line falls through.
  const runLocalSelector = useLocalSelectors({
    layout,
    translate: t,
    documentLabel,
    clearResult: () => setCommandResult(null), clearDraft: () => setCommand(''),
    requestOptions: tab => openOptionsDialog(requestOpenPopup, tab),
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
    openQuickProperties: openQuickPropertiesPanel,
    openLayerWalk,
    openResources: () => setReferencesOpen(true),
    closeResources: () => setReferencesOpen(false),
    openProperties,
    openLayers: () => { setLayersOpen(true); setLayersFocus(value => value + 1); },
    openFonts: () => setFontsOpen(true),
    openAbout: () => requestOpenPopup('about'),
    setCleanScreen,
    setDynamicPrompt: setDynamicPromptPreference,
    setDynMode: setDynModePreference,
    closeProperties: () => setPropertiesOpen(false),
    closeLayers: () => setLayersOpen(false),
    setCommandLineOpen: (value: boolean) => setCommandLineOpen(value),
    setRibbonVisible: (value: boolean) => setChromeVisibility(current => withRibbon(current, value)),
    setFileTabsVisible: (value: boolean) => setChromeVisibility(current => withFileTabs(current, value)),
    setPaletteChrome: (value: boolean) => {
      setChromeVisibility(paletteChrome(value));
      // A hidden palette layer must not keep windows "open" behind it: closing
      // them makes SHOWPALETTES restore the chrome, never a stale stack of
      // invisible windows.
      if (!value) closeAllPalettes();
    },
    togglePaletteChrome: () => { if (chromeVisibility.palettes) closeAllPalettes(); setChromeVisibility(paletteChrome(!chromeVisibility.palettes)); },
    openClassicPanel, openClassicXref,
    setQuickView: (panel) => openQuickView(panel),
    closeQuickView: (panel) => closeQuickView(panel),
    refreshQuickView,
    setQuickCalc: (open: boolean) => {
      if (open) openQuickCalc();
      else closeQuickCalc();
    },
    setToolbarVisible: (value: boolean) => setToolbarVisible(value),
    openWorkspace: openWorkspaceSelector,
    openWorkspaceSettings,
    openSqlConsole,
    openToolPalettes, closeToolPalettes,
    openDesignCenter, closeDesignCenter,
    setPerformanceAnalyzer: (open: boolean) => { if (open) openPerformanceAnalyzer(); else closePerformanceAnalyzer(); },
    openMaterialsBrowser,
    openMaterialsEditor: () => openMaterialsEditor({ mode: 'auto', material: null, fromBrowser: false }),
    reportError: setError,
  });

  // The one command funnel: selectors, plugin commands, the pre-save gate, the
  // router and the two text submits (`shell/use-command-funnel.ts`).
  const {
    submitCommand,
    submitToolText,
    applySelectedText,
    canCommand,
    saveGateDialog,
    saveGatePending,
  } = useCommandFunnel({
    runLocalSelector,
    commandHistory,
    status,
    pending,
    catalogNames,
    framesRef,
    vocabularyRef,
    setPending,
    setError,
    setCommandResult,
    setCommand,
  });

  // The global keydown handler (tool Enter/Escape, the chrome chords and the
  // document accelerators) lives in `shell/use-shell-shortcuts.ts`.
  // `Shift+Space` and the status-bar/list-box clicks share this one callback:
  // it queues the same `cycle_selection` host input and returns whether the
  // session lane accepted it (a `false` lets the click surfaces report
  // read-only instead of pretending a cycle happened).
  const cycleSelection: (() => boolean) | null = status?.selectionCycling === undefined
    ? null
    : () => {
      const accepted = pushInput({ kind: 'cycle_selection' });
      if (!accepted) setError(t('status.selection_cycling.read_only'));
      return accepted;
    };
  useShellShortcuts({
    popupOpen,
    layout,
    textStep,
    toolActive,
    gripDragActive,
    gripSessionActive,
    pluginPromptPending,
    canCommand,
    // F10 carries the live `AUTOSNAP` mask; the closure reads the same status the
    // POLAR chip does, so the key and the chip can never disagree.
    polarCommand: () => (status === null || status.polar === undefined
      ? null
      : polarTrackingCommand(status, !statusPolarTrackingOn(status))),
    // Ctrl+W and the status-bar `SC` chip share one `SETVAR SELECTIONCYCLING`
    // write computed from the host-reported value (the documented
    // `1 -> -1 -> 1` / `0 -> 1` toggle), so the key and the chip cannot disagree.
    selectionCyclingCommand: () => selectionCyclingToggleCommand(status),
    // Shift+Space steps the real overlap stack. Absent when the host does not
    // project `selectionCycling` (e.g. the read-only Web viewer), so the key
    // keeps its browser meaning there instead of sending an unknown wire kind.
    cycleSelection,
    submitCommand,
    saveGatePending,
    chromeSurfaces,
    propertiesOpen,
    openProperties,
    setCleanScreen,
    setPropertiesOpen,
    setCommandLineOpen,
    setHistoryOpen,
    setCommandHistoryOpen,
    setFileInfoOpen,
    setDiagnosticsOpen,
    setReferencesOpen,
    setFontsOpen,
  });

  // The CAD shortcut menu's guards and the one right-click menu model
  // (`shell/use-context-menu.ts`).
  useContextMenuWiring({
    status,
    commands: commandHistory.commands,
    surfaceNodeRef,
    setContextMenu,
  });

  const shell: ShellValue = buildShellValue({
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
    dismissError,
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
    setDynamicPrompt: setDynamicPromptPreference,
    surfaceRef,
    canCommand,
    cycleSelection,
    toolParameterPending,
    setToolParameterPending,
    setError,
    t,
    setLocale,
    requestOpenPopup,
    openProperties,
    suspendGate,
    setPopupPayload,
  });
  const i18n: I18nValue = useMemo(() => ({ t, locale, setLocale, locales: LOCALES }), [t, locale]);

  return (
    <I18nContext.Provider value={i18n}>
      <ShellContext.Provider value={shell}>
        <ShellChrome
          mobile={mobile}
          cleanScreen={cleanScreen}
          chromeVisibility={chromeVisibility}
          commandLineOpen={commandLineOpen}
          drawer={mobileDrawer}
          onMenu={toggleMobileDrawer}
          onCloseDrawer={closeMobileDrawer}
          referencesOpen={referencesOpen}
          onCloseReferences={() => setReferencesOpen(false)}
          fontsOpen={fontsOpen}
          onCloseFonts={() => setFontsOpen(false)}
          propertiesOpen={propertiesOpen}
          contextMenu={contextMenu}
          setContextMenu={setContextMenu}
          surfaceNodeRef={surfaceNodeRef}
          popupOpen={popupOpen}
          popupPayload={popupPayload}
          status={status}
          saveGateDialog={saveGateDialog}
        />
      </ShellContext.Provider>
    </I18nContext.Provider>
  );
}
