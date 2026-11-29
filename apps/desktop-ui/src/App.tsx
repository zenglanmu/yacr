// App: region composition plus the shell state every region reads. It owns the
// behaviour contracts (the input lane, CAD status polling, the `cad_command`
// funnel and the keyboard shortcuts); visual work lives in the region components.
import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { invoke } from './host/invoke.ts';
import { CATALOGS } from './catalogs.ts';
import { createTranslator, initialLocale, LOCALE_STORAGE_KEY, LOCALES, localeTag, storedLocale, storeLocale, type Locale } from './i18n.ts';
import { bindProbeInput, createInputLane, createSuspendGate, type InputLane, type ProbeInputBinding, type SuspendGate } from './cad/input.ts';
import { rectFromElement } from './cad/metrics.ts';
import type { FrameLoop } from './cad/frame-loop.ts';
import { canvasSessionFromShell, palettesOffered, SURFACE_MODE_DOM_CANVAS, surfaceModeFromShell } from './cad/surface.ts';
import { useCanvasTransport } from './cad/use-canvas-transport.ts';
import { queueCadCommand, type CadCommandResult } from './cad/cad-command.ts';
import { useSaveGate } from './components/use-save-gate.tsx';
import { useCadEvents } from './cad/use-cad-events.ts';
import { pluginCommand, requestProperties, showPluginNotice } from './plugins/host.ts';
import { pluginCommandFor, runPluginCommand } from './plugin-api/commands.ts';
import { volatileStatusStore } from './cad/status-cadence.ts';
import { reconcileToolParameterPending, setToolParameterFlag, setToolParameterNumber, stepToolParameterPending, type ToolParameterPending } from './tools/tool-parameters.ts';
import { requestImportCancel, type CadStatus } from './cad/cad-status.ts';
import { draftingAcceleratorCommand } from './cad/cad.ts';
import { awaitingToolText, setToolText } from './tools/text.ts';
import { setSelectedText } from './tools/textedit.ts';
import { submitStandardView } from './cad/view3d.ts';
import { submitSetView } from './cad/set-view.ts';
import { submitOrbit } from './cad/orbit.ts';
import { isErrorReportVisible } from './errors/error-report.ts';
import { bindBrowserDefaults, cadContextMenuState, isTextEntryTarget } from './defaults.ts';
import { admitCommandText, toolCommandForKey } from './commands/commands.ts';
import { commandMessageFor, type CommandMessage } from './commands/command-message.ts';
import { useCommandHistory } from './commands/use-command-history.ts';
import { acceleratorDispatch } from './commands/accelerators.ts';
import { useHostVocabulary } from './commands/use-host-vocabulary.ts';
import type { ContextMenuState } from './commands/context-menu.ts';
import { openPopup, type PopupKind, type PopupPayload } from './popup/popup.ts';
import { I18nContext, ShellContext, type I18nValue, type ShellValue } from './context.ts';
import { TitleBar } from './components/TitleBar.tsx';
import { DomainCommandLine, DomainMobileCommandSurface, DomainRibbon } from './domains/chrome.tsx';
import { DocTabs } from './components/DocTabs.tsx';
import { Workspace } from './components/Workspace.tsx';
import { LayoutTabs } from './components/LayoutTabs.tsx';
import { ReferencesPanel } from './components/ReferencesPanel.tsx';
import { FontsPanel } from './components/FontsPanel.tsx';

import { StatusBar } from './components/StatusBar.tsx';
import { PopupOverlay } from './components/PopupOverlay.tsx';
import { ContextMenu } from './components/ContextMenu.tsx';
import { MOBILE_DRAWER_ID, MobileRibbonDrawer } from './components/MobileRibbonDrawer.tsx';
import { MobileMenuButton } from './components/MobileMenuButton.tsx';
import { MobilePropertiesSheet } from './components/MobilePropertiesSheet.tsx';
import { MOBILE_DRAWER_CLOSED, mobileDrawerNext } from './layout/mobile-drawer.ts';
import { useLayoutMode } from './layout/use-layout-mode.ts';
import { createShortcutRunner } from './layout/shell-shortcuts.ts';
import { openOptionsDialog } from './options/open-options.ts';
import { useLocalSelectors } from './commands/local-selectors.ts';
import { setSelectedProperty } from './properties/properties.ts';
import { textEditOpenError } from './popup/popup-textedit.ts';
import { PANEL_ACTIONS } from './chrome/panel-actions.ts';
import { useWorkspaceSnapshot, useChromeSurfaceState } from './chrome/use-chrome-store.ts';
import { appliedWorkspace } from './chrome/workspaces.ts';
import { DEFAULT_CHROME_VISIBILITY, paletteChrome, withFileTabs, withRibbon } from './chrome/visibility.ts';
import {
  closePerformanceAnalyzer,
  closeQuickCalc,
  closeQuickView, openClassicPanel,
  openClassicXref,
  openPerformanceAnalyzer,
  openQuickCalc,
  openQuickView,
  openToolPalettes,
  closeToolPalettes,
  openWorkspaceSelector,
  openWorkspaceSettings,
  refreshQuickView,
} from './chrome/surfaces.ts';
import { ChromeSurfaces } from './components/ChromeSurfaces.tsx';
import { applyPaletteWidthPreset } from './components/PaletteWindow.tsx';

/** The options `submitCommand` accepts from a region (`fromInput` keeps a draft). */
interface SubmitOptions { readonly fromInput?: boolean; }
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
  // Whether the host has reported a carrier at all. Before the first `cad_status`
  // answer `surfaceModeFromShell` returns the `native-below` default, which is a
  // compatibility fallback for *older hosts* - not a fact the chrome may act on.
  const carrierKnown = status !== null;
  // Whether the page's own CAD session has answered at least one call. It is set
  // by the transport effect below (the first successful `start`/`resize`), and it
  // is what lets the pointer lane wait for a **live** session instead of sending a
  // `probe_input` the wasm carrier would refuse with "no live CAD session".
  const [canvasLive, setCanvasLive] = useState(false);
  // The one decision about the `probe_input` lane: it exists on **every** known
  // carrier. `native-below` forwards it to the host's input gate; `dom-canvas`
  // forwards the very same `ProbeInput` events to the wasm session's own
  // `probe_input` (one lane, one event vocabulary, two transports). On the page
  // carrier it also waits for the session to be live (`canvasLive`), because a
  // lane that starts before `start` resolves would paint a permanent error banner
  // out of the carrier's honest "no live CAD session" refusal.
  const inputLaneReady = carrierKnown && (surfaceMode !== SURFACE_MODE_DOM_CANVAS || canvasLive);
  // The validated payload of the **fresh** open (`cad_open_popup`'s additive
  // field). It is local UI state on purpose: the wire only carries the content
  // once, so an `existing: true` answer can never overwrite a rendered dialog.
  const [popupPayload, setPopupPayload] = useState<PopupPayload | null>(null);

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
    if (!preset.visibility.palettes) closeAllPalettes();
  }, [workspaceState.applyRevision, closeAllPalettes]);

  const submitting = useRef(false);
  // The text-step submit has its own in-flight guard: it must not block a
  // command (or be blocked by one), and a second Enter while the first is still
  // queued must not send the same text twice.
  const submittingText = useRef(false);
  // The inspector's text edit has its own guard for the same reason: the field
  // must stay focused and editable while one edit is queued.
  const submittingSelectedText = useRef(false);
  const laneRef = useRef<InputLane | null>(null);
  const bindingRef = useRef<ProbeInputBinding | null>(null);
  // The page carrier's frame pump (`cad/frame-loop.ts`), `null` on every other
  // carrier: `frame()` is a `dom-canvas` export and there is nothing to drive on
  // `native-below` (that host's own loop is already running).
  const framesRef = useRef<FrameLoop | null>(null);
  // The CAD pointer lane has two *independent* suspension reasons (N5): the
  // command line owns the keyboard, or a host dialog is open. The lane is
  // suspended while either holds, and each owner may only clear its own reason
  // — the command line's unconditional `onBlur` (any outside press triggers it)
  // must never resume the lane underneath a modal popup.
  const suspendGate = useRef<SuspendGate | null>(null);
  if (!suspendGate.current) {
    suspendGate.current = createSuspendGate(value => bindingRef.current?.suspend(value));
  }
  // Latest host status and command-line history for the CAD shortcut-menu hook,
  // so the webview-default guards are installed once and never re-bound by a
  // status poll or a new history entry. The menu's "repeat" item reads the same
  // history the command line keeps — there is no second command log.
  const statusRef = useRef<CadStatus | null>(null);
  const historyRef = useRef<readonly string[]>([]);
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
  const displayError = status?.error || error || pollError || '';
  // A refused attempt's sentence, built once by `commands/command-message.ts`.
  // The history log is its **only** reader now: the line under the command field
  // that used to repeat it is gone, so the record is not a duplicate of anything.
  const commandMessage = useMemo<CommandMessage | null>(() => commandMessageFor(commandResult, t), [commandResult, t]);
  // Written once per result. A re-render recomputes the memo but not the sentence,
  // and `appendError` drops an adjacent repeat, so one submit is one row.
  const recordHistoryError = commandHistory.recordError;
  useEffect(() => {
    if (commandMessage) recordHistoryError(commandMessage.text);
  }, [commandMessage, recordHistoryError]);

  useEffect(() => {
    document.documentElement.lang = localeTag(locale);
    document.title = t('app.title');
    // Behaviour change: the chosen language is persisted (same origin as a
    // popup window) and now survives a restart. A blocked storage is a no-op.
    storeLocale(locale);
  }, [locale, t]);
  // Live language propagation. The Options dialog is rendered in this same tree
  // (an in-DOM overlay), so its `setLocale` is this provider's setter and the
  // change is immediate. The stored-value subscription is kept as a defensive
  // same-origin fallback (a reload, or a second document in a test harness):
  // only a supported stored value is adopted — an absent entry never overrides
  // the host-resolved locale.
  useEffect(() => {
    const readStored = () => {
      const next = storedLocale();
      if (next) setLocale(current => (next === current ? current : next));
    };
    const onStorage = (event: StorageEvent) => {
      if (event.key === LOCALE_STORAGE_KEY || event.key === null) readStored();
    };
    window.addEventListener('storage', onStorage);
    window.addEventListener('focus', readStored);
    return () => {
      window.removeEventListener('storage', onStorage);
      window.removeEventListener('focus', readStored);
    };
  }, []);

  // One ordered input lane for the whole session: sequence stays monotonic even
  // when the canvas element is remounted.
  //
  // **One lane, two transports.** `native-below` forwards every event to the host
  // input gate (`probe_input` over IPC); `dom-canvas` forwards the very same
  // `ProbeInput` object to the wasm session's own `probe_input` export (the web
  // adapter's `invoke`). Nothing is forked: the same `bindProbeInput` binding, the
  // same `QueueInput` events, the same suspension gate, the same sequence. That is
  // what makes a wheel notch, a middle-drag pan or a tool click mean the same thing
  // on the page carrier as on the desktop.
  //
  // The lane waits for the carrier to be **known** and, on the page carrier, for
  // the session to be **live** (`inputLaneReady`): the pre-answer default is a
  // compatibility guess, and a lane born before `start` resolved would paint a
  // permanent error banner out of the carrier's honest "no live CAD session"
  // refusal. `native-below` therefore starts its lane one status poll later and
  // runs exactly the code it always did.
  useEffect(() => {
    if (!inputLaneReady) return undefined;
    const lane = createInputLane(input => {
      const sent = invoke('probe_input', { input });
      // Every forwarded input is repainted by the page carrier's own frame loop (a
      // no-op on `native-below`, whose host loop already runs). The extra consumer
      // never swallows the lane's own failure report below.
      void sent.then(() => framesRef.current?.pump(), () => {});
      return sent;
    }, setError);
    laneRef.current = lane;
    return () => { lane.dispose(); laneRef.current = null; };
  }, [inputLaneReady]);

  // The `dom-canvas` transport (ADR 0024 D1/D2/D3), in its own hook so this
  // composition file stays inside the code gate. It creates exactly one wasm
  // transport per page-carrier mount and disposes it on unmount; every other
  // carrier is a no-op.
  useCanvasTransport({ surfaceMode, surfaceNode, framesRef, setCanvasLive, setError });

  // Bind (and re-bind) the input lane to the CAD partition element. The binding
  // reports the partition rect immediately, and re-reports it on every resize,
  // DPR change and layout shift; `useGeometryReconcile` covers a lost report.
  //
  // `inputLaneReady` is a dependency, not just `surfaceNode`: the lane is created a
  // commit *after* the carrier is known (and, on `dom-canvas`, after the session is
  // live), so without it there would be a lane and no binding. Effects run in
  // declaration order, so the lane exists by the time this one re-runs; a carrier
  // switch disposes both in the same commit.
  useEffect(() => {
    const lane = laneRef.current;
    if (!surfaceNode || !lane) return undefined;
    const binding = bindProbeInput(surfaceNode, lane);
    bindingRef.current = binding;
    // A fresh binding starts accepting: re-assert the reasons that still hold
    // (a remount must not silently resume while text focus or a popup does).
    suspendGate.current!.sync();
    return () => { binding.dispose(); if (bindingRef.current === binding) bindingRef.current = null; };
  }, [surfaceNode, inputLaneReady]);

  // The host's typed push stream (`cad/use-cad-events.ts`): one subscription is
  // the only status producer. It owns the carrier bootstrap (native first, the
  // wasm adapter after a `dom-canvas` answer), gap recovery and the FPS sampler;
  // frames are pumped only on semantic events, never on a status frame.
  useCadEvents({
    setStatus,
    setPollError,
    // Per-frame volatile fields go to their leaf stores, not React state.
    setCursor: volatileStatusStore.setCursor,
    setFps: volatileStatusStore.setFrameRate,
    // `CadStatus['view']` is optional; normalize "not reported" to the store's null.
    setView: view => volatileStatusStore.setView(view ?? null),
    pump: () => framesRef.current?.pump(),
  });

  // The host's command vocabulary + alias table (`commands/use-host-vocabulary.ts`):
  // loaded once, reloaded when the carrier flips to `dom-canvas`, and the in-flight
  // promise is what admission awaits so an early command is not refused.
  const { catalogNames, aliasPairs, vocabulary: vocabularyRef } = useHostVocabulary(setError);

  // Reconcile the numeric stepper's pending delta against every fresh status: it
  // resets the moment the host has caught up (the value changed), the tool
  // switches/cancels, the parameter leaves the active tool's map, or the value
  // becomes absent/`null`/invalid. An unchanged poll returns the same reference,
  // so `setState` bails out without a re-render.
  useEffect(() => {
    setToolParameterPending(prev => reconcileToolParameterPending(prev, status));
  }, [status]);

  // Mirror an open host dialog as the lane's second suspension reason (N5). The
  // gate dedupes, so an unchanged poll re-applies nothing; closing the dialog
  // clears only this reason (text focus, if held, keeps the lane suspended).
  useEffect(() => {
    suspendGate.current!.set('popupOpen', popupOpen);
  }, [popupOpen]);

  // A closed popup drops its payload: the next open must seed from its own ack,
  // never from stale content.
  useEffect(() => {
    if (!popupOpen) setPopupPayload(null);
  }, [popupOpen]);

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
    requestProperties(status?.selection ?? null);
    setPropertiesOpen(true);
  }, [status]);

  // Chrome-local selectors are answered here; a router line falls through.
  const runLocalSelector = useLocalSelectors({
    layout,
    translate: t,
    documentLabel,
    clearResult: () => setCommandResult(null), clearDraft: () => setCommand(''),
    requestOptions: () => openOptionsDialog(requestOpenPopup),
    openResources: () => setReferencesOpen(true),
    openProperties,
    openLayers: () => { setLayersOpen(true); setLayersFocus(value => value + 1); },
    openFonts: () => setFontsOpen(true),
    openAbout: () => requestOpenPopup('about'),
    setCleanScreen,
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
    openToolPalettes, closeToolPalettes,
    setPerformanceAnalyzer: (open: boolean) => { if (open) openPerformanceAnalyzer(); else closePerformanceAnalyzer(); },
    reportError: setError,
  });

  const { beforeDispatch: beforeSave, dialog: saveGateDialog, isPending: saveGatePending } = useSaveGate();
  const submitCommand = useCallback(async (text: string, options: SubmitOptions = {}) => {
    // Chrome-local selectors are answered before the in-flight guard; a router
    // line falls through unchanged (`commands/local-selectors.ts`).
    if (runLocalSelector(text, options.fromInput === true)) return;
    // A plugin command is additive: answered before admission, failures reported.
    const pluginRun = pluginCommandFor(text);
    if (pluginRun) {
      commandHistory.appendCommand(text);
      await runPluginCommand(pluginRun.run, pluginRun.name);
      return;
    }
    if (submitting.current) return;
    submitting.current = true;
    setPending(true);
    // A new attempt owns the chrome banner: the previous attempt's sentence is not
    // news any more, and it used to survive a later successful command (a sticky
    // `unsupported-runtime: cad_standard_view` line stayed up through a working
    // `FIT` until the app restarted). `status.error`/`pollError` are untouched.
    setError('');
    try {
      // The host's vocabulary may still be in flight (a cold `dom-canvas` load
      // resolves it only after the wasm module exists). Awaiting it here is what
      // makes the *first* typed command work: admission reads the catalog, so
      // without this an early `FIT` was refused as "not supported" and the user
      // had to retype it. A failed load resolves here too — the command is then
      // genuinely unsupported, which is what the loader's `catch` reported.
      if (vocabularyRef.current) {
        try { await vocabularyRef.current; } catch { /* reported by the loader */ }
      }
      // The one pre-save gate: the optional embed question. SAVE itself always
      // writes the native archive, and the hook re-enters this funnel when the
      // user answers, so nothing is sent before that.
      if (await beforeSave(text, status, () => { void submitCommand(text, options); })) return;
      const result = await queueCadCommand(invoke, text, status, false,
        command => pluginCommand(command, status?.selection ?? null),
      );
      setCommandResult(result);
      if (result.kind === 'blocked') {
        // A veto is explained in its own modal; the history row keeps the attempt.
        showPluginNotice(result.messageKey, { command: result.command });
      } else if (result.kind === 'accepted') {
        // An admitted command is the strongest evidence the attempt went through:
        // no chrome-side failure line may stay on screen after it.
        setError('');
        commandHistory.appendCommand(result.command);
        // A command changes the model: ask the page carrier for frames now instead
        // of waiting for the next status poll to notice (a no-op on `native-below`).
        framesRef.current?.pump();
        if (result.kind === 'accepted' && options.fromInput) setCommand('');
      }
    } finally {
      submitting.current = false;
      setPending(false);
    }
  }, [runLocalSelector, status, commandHistory.appendCommand, beforeSave]);

  // The terminal text step (ADR 0019 A.1): one `cad_set_tool_text`, never a
  // `cad_command`. The result is returned to the command line so the draft can
  // stay visible with its refusal message. `pending` is deliberately not set:
  // it disables the field, and losing focus mid-edit would break the two-step
  // Escape and the user's text. A re-entrant submit reports `busy` — an explicit
  // non-answer, never a fabricated acceptance.
  const submitToolText = useCallback(async (text: string) => {
    // `as const` keeps the literal: the shell's `ToolTextAnswerResult` union is
    // what the command line and the prompt answer both narrow on.
    if (submittingText.current) return { kind: 'busy' } as const;
    submittingText.current = true;
    try {
      return await setToolText(invoke, text);
    } finally {
      submittingText.current = false;
    }
  }, []);

  // The inspector's text edit (ADR 0020 addendum B): one
  // `cad_set_selected_text`, which targets whatever single text entity the host
  // has selected — the payload carries no id, and this app never changes the
  // selection to make an edit fit. Same admission rules as the text step, and no
  // `pending`: a disabled field would drop focus mid-edit.
  const applySelectedText = useCallback(async (text: string) => {
    if (submittingSelectedText.current) return { kind: 'busy' };
    submittingSelectedText.current = true;
    try {
      return await setSelectedText(invoke, text);
    } finally {
      submittingSelectedText.current = false;
    }
  }, []);

  // Admission recomputes when the loaded host vocabulary changes, so the chrome
  // enables exactly the tools the router really accepts. Declared above the
  // shortcut effect because the document accelerators are gated on it: they must
  // run only where the same command is admitted from the ribbon or the command
  // line, and an unadmitted chord is left to the webview untouched.
  const canCommand = useCallback(
    (id: string) => admitCommandText(id, { status, pending }).kind === 'admitted',
    [status, pending, catalogNames],
  );

  // Global shortcuts: Ctrl+0 clean screen, Ctrl+1 properties palette, Ctrl+9
  // command line, F2 history, Esc, plus the document accelerators from
  // `commands/accelerators.ts` (Ctrl+A/C/X/V/Z/Y/Home/O/N/S/Shift+S/P).
  // While a CAD tool is active (and the keyboard is not in a field) Enter/Escape
  // are the tool's confirm/cancel instead.
  useEffect(() => {
    const isTyping = (target: unknown): target is HTMLElement => target instanceof HTMLElement
      && ['INPUT', 'SELECT', 'TEXTAREA'].includes(target.tagName);
    // One dispatch for the four chrome shortcuts: `layout-surfaces.ts` decides
    // what each one means in the running layout, so this handler can never flip
    // a flag whose surface is not rendered. `false` means "the shell takes no
    // action" — it does not promise the platform acts either: WebKit's Ctrl+0
    // zoom reset is separately suppressed in every layout (`defaults.ts`), so
    // the compact layout's Ctrl+0 is deliberately inert rather than half-handled.
    const runShortcut = createShortcutRunner(layout, textStep, {
      setCleanScreen, setPropertiesOpen, setCommandLineOpen, setHistoryOpen,
    });
    const onKeyDown = (event: KeyboardEvent) => {
      // A popup owns its own Escape, and the global error dialog is portalled
      // from its own root (it survives an App crash), so it is not part of
      // `popupOpen`; both gate the shell's shortcuts the same way.
      if (popupOpen || isErrorReportVisible()) return;
      // A modal chrome dialog owns every key; a floating panel owns only Escape.
      if (chromeSurfaces.quickCalc || chromeSurfaces.workspaceSettings !== null) return;
      if (event.key === 'Escape'
        && (chromeSurfaces.quickView !== null || chromeSurfaces.workspaceSelector
          || chromeSurfaces.toolPalettes || chromeSurfaces.performanceAnalyzer)) return;
      if (saveGatePending()) return; // the embed question owns Escape while it is open
      // Ctrl+0 is both the app's clean-screen toggle and WebKit's zoom reset.
      // Handle it before the `defaultPrevented` check: the webview-default guard
      // also prevents the browser action, and listener order must not decide
      // whether clean screen works. The compact layout has no clean screen, so
      // the shell does not claim clean-screen there; the browser zoom reset is
      // suppressed separately in every layout (`defaults.ts`) because page zoom
      // desyncs the host composite rect.
      if (event.ctrlKey && !event.metaKey && !event.altKey && event.key === '0') {
        if (runShortcut('cleanScreen')) event.preventDefault();
        return;
      }
      // The document accelerators resolve through the one pure table, and they
      // run the same command every other affordance runs (`submitCommand`) only
      // when `canCommand` admits it — the same admission the ribbon, the QAT and
      // the command line use, including the host's own `canOpen`/`canNew`/
      // `canSave`/`canPlot` booleans. `acceleratorDispatch` is that gate, so a
      // refused chord is neither dispatched nor prevented: the webview keeps its
      // key and the explicit path (ribbon/command line) stays the authority.
      //
      // They sit before the `defaultPrevented` check for the same reason Ctrl+0
      // does: `bindBrowserDefaults` below claims Ctrl+P for the webview's print
      // action and is installed *after* this effect, so listener order between
      // the two must not decide whether PLOT works. That guard only ever
      // prevents the six WebKit commands (reload/print/zoom), and no other
      // listener here prevents a Ctrl chord on a non-text target, so this
      // exception does not widen what the app intercepts.
      //
      // `typing` is the union of the two text-entry predicates the app already
      // has: `isTyping` (input/select/textarea) and the shared
      // `isTextEntryTarget` (which adds `contentEditable`). Native editing — the
      // webview's copy/paste/undo/select-all and every IME — keeps working in the
      // command line, the property fields, the text dialogs and the layer panels.
      const accelerator = acceleratorDispatch(event, {
        typing: isTyping(event.target) || isTextEntryTarget(event.target),
        popupOpen,
        toolActive,
        textStep,
        gripDragActive,
      }, canCommand);
      if (accelerator) { event.preventDefault(); void submitCommand(accelerator); return; }
      if (event.defaultPrevented || event.metaKey || event.altKey) return;
      // An active tool owns Enter/Escape: Enter confirms, Escape cancels, and
      // that Escape does not also close a panel. An armed grip drag is not a
      // tool, but it owns the pointer too, so Escape reaches the host as `CANCEL`
      // there as well (Enter stays tool-only). With neither, the branches below
      // are exactly as before.
      const toolCommand = toolCommandForKey(event.key, {
        toolActive,
        gripDragActive,
        promptPending: pluginPromptPending,
        typing: isTyping(event.target),
        composing: event.isComposing,
        repeat: event.repeat,
      });
      if (toolCommand) {
        event.preventDefault();
        void submitCommand(toolCommand);
        return;
      }
      if (event.ctrlKey && event.key === '9') { if (runShortcut('commandLine')) event.preventDefault(); return; }
      // Ctrl+1 is AutoCAD's properties-palette toggle. It sits with Ctrl+9,
      // after the `defaultPrevented`/modifier guard, so a webview default that
      // already claimed the chord wins and no plain key is hijacked.
      if (event.ctrlKey && event.key === '1') { if (runShortcut('properties')) event.preventDefault(); return; }
      if (event.key === 'F2') { if (runShortcut('history')) event.preventDefault(); return; }
      // The drafting function keys (F3 object snap, F7 grid, F8 ortho) flip
      // session switches through the same command funnel every other affordance
      // uses; the mapping table lives in `cad.ts` so the status-bar chips and
      // these accelerators can never disagree. `preventDefault` keeps the webview
      // from consuming the key itself. Like F2 these are global accelerators that
      // a focused text field does not swallow, and they never collide with a
      // tool's Enter/Escape (handled above only for those two keys).
      const draftingCommand = draftingAcceleratorCommand(event.key);
      if (draftingCommand) { event.preventDefault(); void submitCommand(draftingCommand); return; }
      if (event.key === 'Escape') {
        setHistoryOpen(false);
        if (isTyping(event.target)) event.target.blur();
        else {
          setFileInfoOpen(false); setDiagnosticsOpen(false);
          setReferencesOpen(false);
          setFontsOpen(false);
        }
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [popupOpen, submitCommand, toolActive, gripDragActive, pluginPromptPending, textStep, canCommand, layout, t, chromeSurfaces]);

  // Feed the CAD shortcut-menu hook the state slices the chrome already has. It
  // is a ref, not a dependency, so polling never re-installs the guards below.
  useEffect(() => { statusRef.current = status; }, [status]);
  useEffect(() => { historyRef.current = commandHistory.commands; }, [commandHistory.commands]);

  // Keep WebKitGTK's own commands out of the session. The native CAD surface is
  // input-transparent, so right-clicks and accelerators reach this DOM; the
  // webview menu's Reload would remount the UI while Rust and the native surface
  // keep running, and page zoom would desync the rect the host composites at.
  // Declared after the shortcut handler above (both listen on `window` in the
  // bubble phase). Ctrl+0 is the only overlap, and the shortcut handler owns it
  // before its `defaultPrevented` check, so clean screen keeps working whichever
  // listener runs first while the browser zoom reset is still suppressed. The
  // guard suppresses every browser command even in a focused text field; the
  // native menu stays in text fields, and a CAD right-click opens the shortcut
  // menu — the press itself is still forwarded to the host exactly as before.
  useEffect(() => {
    const guard = bindBrowserDefaults(window, {
      context: () => {
        const current = statusRef.current;
        return { selection: current?.selection ?? null, tool: current?.tool ?? null };
      },
      // The hook reports the point relative to the partition; the overlay is
      // viewport-fixed, so the partition rect is what converts it, and `repeat`
      // reads the command line's own newest history entry. The conversion itself
      // lives in `defaults.ts` beside the menu model it wraps.
      onContextMenu: detail => {
        setContextMenu(cadContextMenuState(detail, {
          status: statusRef.current, history: historyRef.current, node: surfaceNodeRef.current,
        }));
      },
    });
    return () => guard.dispose();
  }, []);

  const shell: ShellValue = {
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
    surfaceRef,
    canCommand,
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
    // One coalesced `cad_orbit` per animation frame; only a refusal reaches the banner.
    runOrbit: (yaw, pitch) => submitOrbit({ invoke, yaw, pitch, t, report: setError }),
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
        }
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
      // Dialogs are in-DOM overlays (ADR 0021 D1/D2). The host still owns the
      // modal gate and admission; `existing: true` means the same dialog is
      // already open, so there is nothing to do here and it is never a failure.
      else if (action === 'about') requestOpenPopup('about');
      // File > Plugins is the same dialog with one page selected.
      else if (action === 'options') openOptionsDialog(requestOpenPopup);
      else if (action === 'plugins') openOptionsDialog(requestOpenPopup, 'plugins');
    },
    // Suspend the CAD pointer lane while chrome (command line) owns the keyboard.
    // This is the **textFocus** reason only: a blur clears it and leaves a
    // popup's suspension intact (N5).
    suspendPointer: value => suspendGate.current!.set('textFocus', value),
  };
  const i18n: I18nValue = useMemo(() => ({ t, locale, setLocale, locales: LOCALES }), [t, locale]);

  return (
    <I18nContext.Provider value={i18n}>
      <ShellContext.Provider value={shell}>
        <main className={['shell', cleanScreen ? 'is-clean' : ''].filter(Boolean).join(' ')}>
          {/* Compact layout: the floating menu button over the drawing's top-left
              corner, and the fixed drawer it opens — neither costs the drawing any
              height. The drawing's name and the tools live in the drawer; the start
              column and palette layer stay mounted (hidden by CSS), so a breakpoint
              crossing never remounts the CAD session. */}
          {mobile ? <MobileMenuButton menuOpen={mobileDrawer.open} onMenu={toggleMobileDrawer} drawerId={MOBILE_DRAWER_ID} /> : null}
          {mobile ? <MobileRibbonDrawer open={mobileDrawer.open} onClose={closeMobileDrawer} /> : null}
          {mobile || cleanScreen ? null : <TitleBar />}
          {mobile || cleanScreen || !chromeVisibility.ribbon ? null : <DomainRibbon />}
          {mobile || cleanScreen || !chromeVisibility.fileTabs ? null : <DocTabs />}
          <Workspace />
          {mobile || cleanScreen ? null : <LayoutTabs />}
          {/* One bottom component per layout: the docked command line below the
              status bar on desktop, the compact command surface (the bar and its
              floating trigger, which own the hidden-by-default rule) on mobile. */}
          {mobile ? <DomainMobileCommandSurface /> : commandLineOpen ? <DomainCommandLine /> : null}
          {mobile ? null : <StatusBar />}
        </main>
        {/* The chrome-local surfaces: Quick View panels, QuickCalc, the workspace
            selector and the workspace settings dialog. One renderer for every
            entry point (typed word, ribbon, or a panel's own refresh). */}
        <ChromeSurfaces />
        {/* The compact References sheet: the same panel the desktop shows in its
            palette window, as a bottom sheet because the compact layout hides the
            palette layer. It reads the same `cad_status.references` rows and adds
            no second state. */}
        {mobile && referencesOpen ? (
          <div className="references-layer">
            <button type="button" className="references-layer__backdrop" aria-label={t('resources.close')} onClick={() => setReferencesOpen(false)} />
            <ReferencesPanel variant="floating" />
          </div>
        ) : null}
        {/* The compact Font Manager sheet: the same panel, as an in-DOM bottom sheet. */}
        {mobile && fontsOpen ? (
          <div className="fonts-layer">
            <button type="button" className="fonts-layer__backdrop" aria-label={t('fonts.close')} onClick={() => setFontsOpen(false)} />
            <FontsPanel variant="floating" />
          </div>
        ) : null}
        {mobile && propertiesOpen ? <MobilePropertiesSheet /> : null}
        {/* The CAD shortcut menu: one in-DOM overlay above the workspace. It has
            no backdrop, so the press that dismisses it still reaches whatever is
            underneath — the CAD partition keeps forwarding every press to the
            host. Running an item uses the same funnel as the ribbon and the
            command line (`runCommand`), which is what also resolves the
            chrome-local `PROPERTIES` selector to the floating palette. */}
        {contextMenu ? (
          <ContextMenu
            menu={contextMenu.menu}
            anchor={contextMenu.point}
            onRun={item => {
              setContextMenu(null);
              if (item.command) shell.runCommand(item.command);
            }}
            onDismiss={({ restoreFocus } = {}) => {
              setContextMenu(null);
              // Escape/Tab hand the keyboard back to the drawing area; a press
              // outside must not steal focus from what that press just focused.
              if (restoreFocus) surfaceNodeRef.current?.focus?.({ preventScroll: true });
            }}
          />
        ) : null}
        {popupOpen ? <PopupOverlay popup={status?.popup} payload={popupPayload} /> : null}
        {saveGateDialog}
      </ShellContext.Provider>
    </I18nContext.Provider>
  );
}
