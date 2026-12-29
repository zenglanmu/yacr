// Workspace: the central CAD partition plus the DOM chrome around it.
//
// The native CAD surface is composited by the host at exactly the rect this
// element reports, so `.native-input` holds **no** DOM children; overlays are
// siblings that paint above it without moving it. The left column only holds the
// start panel; every palette floats *above* the partition in `.palette-layer`
// (an absolute overlay that takes no layout space). Opening, closing, dragging
// or resizing a palette therefore never changes the `.native-input` rect, so the
// host gets no resize report and never re-presents/re-renders the CAD surface.
// The navigation dock (its head and the icon rail) is docked at the right edge
// as an absolute overlay: it sits inside this row but takes no flex space, so
// `.workspace__canvas` owns the full row and the 56px column of chrome
// (`--navrail-w`) is simply painted over the CAD surface. It stays after
// `.workspace__canvas` in DOM order, so keyboard focus still reaches the CAD
// input first.
//
// The orientation ball is its own floating overlay inside `.workspace__canvas`
// (`<ViewCube />` in `.viewball-layer`): it is offset left of the rail at the
// desktop top-right and never widens the dock. The layer is pointer-transparent,
// paints at `z-index: 6` (above the dock's `5`, below the palette layer's `10`),
// and keeps its Home button inside the control's own bounds.
//
// A `dom-canvas` host (ADR 0024 D3) carries its pixels inside this tree instead:
// an empty, input-transparent `<canvas>` fills the same rect and paints under
// `.native-input` by DOM order. It is a pixel surface only - no listeners, no
// document state - so `.native-input` stays the single input funnel.
import React, { useSyncExternalStore } from 'react';
import { NavigationDock } from './NavigationDock.tsx';
import { DomainSurface } from './DomainSurface.tsx';
import { ViewCube } from './ViewCube.tsx';
import { DynamicInput } from './DynamicInput.tsx';
import { StartPanel } from './StartPanel.tsx';
import { PaletteWindow } from './PaletteWindow.tsx';
import { LayersPalette } from './LayersPalette.tsx';
import { PropertiesDock } from './PropertiesDock.tsx';
import { BimPanel } from './BimPanel.tsx';
import { ParamsPanel } from './ParamsPanel.tsx';
import { ToolOptionsPanel } from './ToolOptionsPanel.tsx';
import { ActionRecorderPanel } from './ActionRecorderPanel.tsx';
import { PluginNoticeHost } from './PluginNoticeHost.tsx';
import { HostNoticeHost } from './HostNoticeHost.tsx';
import { UpdateNoticeHost } from './UpdateNoticeHost.tsx';
import { FormatProvenanceNoticeHost } from './FormatProvenanceNoticeHost.tsx';
import { FileInfoPalette } from './FileInfoPalette.tsx';
import { DiagnosticsPalette } from './DiagnosticsPalette.tsx';
import { ReferencesPanel } from './ReferencesPanel.tsx';
import { FontsPanel } from './FontsPanel.tsx';
import { useI18n, useShell } from '../context.ts';
import { palettesOffered, SURFACE_MODE_DOM_CANVAS, surfaceModeFromShell } from '../cad/surface.ts';
import { closeBimPanel } from '../bim/panel.ts';
import { useBimPanelOpen } from '../bim/use-bim-panel.ts';
import { closeParamsPanel } from '../params/panel.ts';
import { useParamsPanelOpen } from '../params/use-params-panel.ts';
import { useQuickPropertiesOpen } from '../properties/use-quick-properties-panel.ts';
import { useQuickPropertiesAuto } from '../properties/use-quick-properties-auto.ts';
import { QuickPropertiesWindow } from './QuickPropertiesWindow.tsx';
import { toolOptionsActive } from '../tools/tool-options.ts';
import { closeRecorderPanel } from '../recorder/panel.ts';
import { useRecorderPanelOpen } from '../recorder/use-recorder-panel.ts';
import { DomainToolbar } from '../domains/ui/DomainToolbar.tsx';
import { DomainTray } from '../domains/ui/DomainTray.tsx';
import { MechanicalHeadsUpToolbar } from '../domains/mechanical/HeadsUpToolbar.tsx';
import { SelectionBreadcrumbs } from '../domains/mechanical/SelectionBreadcrumbs.tsx';
import { ContextToolbarStorageSync } from '../domains/mechanical/ContextToolbarStorageSync.tsx';
import { QatLocationStorageSync } from '../domains/ui/QatLocationStorageSync.tsx';
import { MechanicalTaskPane } from '../domains/mechanical/MechanicalTaskPane.tsx';
import { MechanicalHelpCenter } from '../domains/mechanical/MechanicalHelpCenter.tsx';
import { ViewOrientationDialog } from '../domains/mechanical/ViewOrientationDialog.tsx';
import { ViewControlBar } from '../domains/bim/ViewControlBar.tsx';
import { SelectionCycleList } from './SelectionCycleList.tsx';
import { ConstraintGlyphs } from './ConstraintGlyphs.tsx';
import { UcsIcon } from './UcsIcon.tsx';
import { WorkPlaneOverlay } from './WorkPlaneOverlay.tsx';
import { DOMAIN_PROFILES } from '../domains/domains.ts';
import { useRenderedDomain } from '../domains/ui/use-domain.ts';
import { ConceptShortcuts } from '../domains/concept/ConceptShortcuts.tsx';
import { ConceptDockedTrays } from '../domains/concept/ConceptDockedTrays.tsx';
import {
  conceptTrayLayoutSnapshot,
  subscribeConceptTrayLayout,
} from '../domains/concept/tray-layout.ts';
import { PluginSidebar } from './PluginSidebar.tsx';
import { useActiveSidebarId } from '../plugins/ui-plugins.ts';

export function Workspace() {
  const { t } = useI18n();
  const shell = useShell();
  // Fold cad_status.qpMode and the real selection into the Quick Properties
  // store so QPMODE > 0 automatically shows the palette on a non-empty
  // selection and hides it when the selection clears (keyed dismissal keeps a
  // manual close closed while the selection is unchanged).
  useQuickPropertiesAuto(shell.status);
  const viewer = shell.viewerMode;
  const showStart = !shell.documentVisible;
  // The BIM browse panel is a module-store flag (`bim/panel.ts`) so the ribbon
  // action, the palette window and the compact sheet all read one owner.
  const bimOpen = useBimPanelOpen();
  // The Parameters Manager is the same kind of module-store flag.
  const paramsOpen = useParamsPanelOpen();
  const quickPropertiesOpen = useQuickPropertiesOpen();
  const recorderOpen = useRecorderPanelOpen();
  // Whether the desktop palettes exist on the reported carrier. A `dom-canvas`
  // host holds no host-side document state, so it has none of the projections they
  // read: they are not rendered at all rather than as empty panels. The carrier
  // rule is `palettesOffered`, the same helper the nav rail and the status bar
  // ask, so the panels and their toggles can never disagree. An absent flag (older
  // chrome state) keeps them, as today.
  //
  // `HIDEPALETTES` hides the layer, but an explicitly opened palette is a request
  // to see it: a window flag that is set is never allowed to paint nothing.
  const palettesRequested = Boolean(shell.propertiesOpen || shell.layersOpen
    || shell.fileInfoOpen || shell.diagnosticsOpen || shell.referencesOpen || shell.fontsOpen
    || bimOpen || paramsOpen || quickPropertiesOpen);
  const palettesAvailable = palettesOffered(shell)
    && (shell.chromeVisibility.palettes || palettesRequested);
  // The inspector is only meaningful with a drawing open; on the start screen the
  // start panel owns the left column. Off by default so the startup partition
  // geometry is unchanged until the user opens it. The compact layout mounts the
  // same dock as its own bottom sheet (`MobilePropertiesSheet`), so this window is
  // desktop-only here: `propertiesOpen` is one flag and one panel, never two.
  const showProperties = palettesAvailable && shell.propertiesOpen && !showStart;
  // Quick Properties is a desktop-only compact float; the compact layout keeps
  // the full properties sheet for QUICKPROPERTIES.
  const showQuickProperties = palettesAvailable && quickPropertiesOpen && !showStart && !shell.mobile;
  // The static File info panel and the live diagnostics panel are independent
  // windows behind the same carrier flag; either can be open without the other.
  const showFileInfo = palettesAvailable && Boolean(shell.fileInfoOpen);
  const showDiagnostics = palettesAvailable && Boolean(shell.diagnosticsOpen);
  // The references panel is a document-wide list like the layers palette: it
  // reads the host's `cad_status.references` rows and floats in the layer.
  const showReferences = palettesAvailable && Boolean(shell.referencesOpen);
  // The Font Manager is a document-wide read-only report like the references
  // panel, so it floats in the same layer and is gated by the same carrier flag.
  const showFonts = palettesAvailable && Boolean(shell.fontsOpen);
  // The layers palette is a document-wide list, not a selection projection, so it
  // is offered on the start page too: with no session the host answers the empty
  // list and the panel says "no layers" rather than disappearing after `LAYER`.
  // Closed by default, so the startup partition geometry is unchanged.
  const showLayers = palettesAvailable && Boolean(shell.layersOpen);
  // The BIM browse panel reads the document (not a selection), so it is offered
  // on the start page too: with no session the query refuses `cad_waiting` or
  // `unsupported-runtime: bimQuery` and the panel says so instead of vanishing.
  // It renders on exactly one band at a time: the desktop palette window, or the
  // compact bottom sheet below (never both, so one panel store is not duplicated).
  const showBim = palettesAvailable && bimOpen;
  // The Parameters Manager reads the document (not a selection), so it is the
  // same kind of document-wide surface as the BIM panel and follows its carrier
  // rule: one band at a time, never both.
  const showParams = palettesAvailable && paramsOpen;
  // The left column is now the start screen's alone. Palettes live in the
  // floating layer below, so no palette flag may widen the partition.
  const leftOpen = showStart;
  // The host hides the system cursor over the CAD partition only while it is
  // drawing its own crosshair (a 2D view with a pointer on the surface). A 3D
  // view reports `false`, so the system arrow stays and the pointer is never
  // invisible. Missing field (older host): the arrow stays, never a guess.
  const crosshair = shell.status?.crosshair === true;
  // The host-reported pixel carrier (ADR 0024 D1/D3). Only an explicit
  // `dom-canvas` report mounts the in-DOM carrier; a missing field (older host)
  // and every other value stay `native-below`, i.e. the compositing this tree has
  // always used, with no extra node in the partition.
  const domCanvas = surfaceModeFromShell(shell) === SURFACE_MODE_DOM_CANVAS;
  // Slots are the profile's authority, not a hard-coded domain check: a domain
  // that registers a `toolbar`/`tray` slot gets the column, and a profile that
  // registers none (drafting, the placeholders) renders nothing. The compact
  // layout keeps the one-drawer model for now (`MobileRibbonDrawer` folds the
  // concept tool groups); the desktop columns are the reference carrier.
  // The tray side is the profile's own fact, not a component guess: `bim`
  // follows Revit, which docks Properties and the Project Browser on the left;
  // `concept` keeps SketchUp's right-hand default tray. A profile with no tray
  // slot renders `null` either way, so the value is inert for drafting/the
  // placeholder.
  const renderedDomainId = useRenderedDomain(shell.status);
  // The concept Default Tray can dock left/right or float. A floating tray is
  // rendered by `ConceptFloatingTrays`, so no flex column is reserved here.
  const conceptTrayLayout = useSyncExternalStore(
    subscribeConceptTrayLayout,
    conceptTrayLayoutSnapshot,
    conceptTrayLayoutSnapshot,
  );
  const conceptTrayFloating = renderedDomainId === 'concept'
    && conceptTrayLayout.defaultDock === 'floating';
  const activeSidebar = useActiveSidebarId();
  // The floating desktop agent window takes no flex space; only the compact
  // overlay keeps reserving the sidebar-open class for its tray rule.
  const mobileSidebarOpen = !viewer && shell.mobile && activeSidebar !== null;
  // A tool whose parameter set no longer fits the 26px status strip (three or
  // more rows: HATCH's ten fill settings, ARRAYRECT's four, MOVE's three, …) uses
  // this contextual panel instead. It exists exactly while that capture is
  // active, so no stale option surface is left behind. The concept profile keeps
  // its Measurements box: that box is the profile's own numeric entry, not the
  // cramped status strip, so it is not replaced here.
  const toolOptions = !viewer && renderedDomainId !== 'concept' && toolOptionsActive(shell.status?.tool);
  const traySide = renderedDomainId === 'concept' && conceptTrayLayout.defaultDock === 'left'
    ? 'left'
    : DOMAIN_PROFILES[renderedDomainId].traySide;
  const slotsDesktop = !shell.mobile;
  return (
    <div className={['region region--workspace workspace app-region', mobileSidebarOpen ? 'workspace--plugin-sidebar-open' : ''].filter(Boolean).join(' ')}>
      <div className={['workspace__left', leftOpen ? 'is-open' : ''].filter(Boolean).join(' ')}>
        {showStart ? <StartPanel /> : null}
      </div>
      {slotsDesktop && !viewer && !showStart ? <DomainToolbar /> : null}
      {/* Docked concept named trays are real flex columns: the left rail sits
          between the tool column and the canvas, so the canvas keeps its own
          width instead of being overlapped. An empty side renders nothing. */}
      {slotsDesktop && !viewer && !showStart && renderedDomainId === 'concept'
        ? <ConceptDockedTrays side="left" /> : null}
      {/* The profile owns which edge the tray takes: `bim` renders it before the
          canvas (Revit's left dock), `concept` after it (SketchUp's right default
          tray). One component either way — only the flex order and the border
          edge differ. */}
      {slotsDesktop && !viewer && !showStart && traySide === 'left' && !conceptTrayFloating
        ? <DomainTray side="left" /> : null}
      <div className="workspace__canvas">
        {/* dom-canvas only: the in-DOM pixel carrier. It fills exactly the rect
            the host reports for `.native-input`, paints underneath it (later
            sibling wins) and takes no input, so the crosshair and pointer
            handling are unchanged. The wasm renderer paints its own clear
            colour, so the node deliberately carries no fill. */}
        {domCanvas ? (
          <canvas id="cad-canvas" className="cad-canvas" aria-hidden="true" />
        ) : null}
        {/* The native CAD partition. Keep this node childless. `tabIndex={-1}`
            makes it programmatically focusable only — the shortcut menu hands the
            keyboard back here on Escape/Tab — without adding it to the tab order. */}
        <div
          ref={shell.surfaceRef}
          tabIndex={-1}
          className={['native-input', crosshair ? 'is-crosshair' : ''].filter(Boolean).join(' ')}
          aria-label={t('a11y.canvas_label')}
        />
        <DynamicInput />
        {/* `WORKPLANESHOW`: the display-only work-plane grid projected from
            `cad_status.ucs` and the live camera; pointer-transparent and gated
            on `ucs.workPlaneVisible`. Painted under the UCS icon and palettes. */}
        {viewer ? null : <WorkPlaneOverlay />}
        {/* The live UCS axes indicator at the drawing's bottom-left. It is a
            display-only sibling of `.native-input`, pointer-transparent, and
            gates itself on `status.ucs.iconVisible`. */}
        {viewer ? null : <UcsIcon />}
        {/* The orientation ball: a floating overlay after the native input (so it
            paints above the CAD surface) and before the palettes (so a palette
            still covers it). The layer takes no layout space and is
            pointer-transparent; the ball re-enables input only on its own
            canvas and Home button. */}
        {viewer ? null : (
          <div className="viewball-layer">
            <ViewCube />
          </div>
        )}
        {/* The placeholder domain card: a note over the partition, not a second
            UI. It disappears for the drafting profile. */}
        {viewer ? null : <DomainSurface />}
        {viewer ? null : <ConstraintGlyphs />}
        {/* SolidWorks floats its view toolbar over the graphics area. The
            component gates itself on the rendered profile and a visible
            document, so no other domain carries the row. */}
        {viewer ? null : <MechanicalHeadsUpToolbar />}
        {/* The mechanical selection breadcrumbs: a real selection path over
            the graphics area's top-left. The component gates itself on the
            rendered profile, a desktop visible document and one selection; it
            takes no layout space and is pointer-transparent outside its own
            buttons, so the native partition keeps every other press. */}
        {viewer ? null : <SelectionBreadcrumbs />}
        {/* Revit's View Control Bar: a lower-left overlay inside the drawing
            area. It is absolute (no layout space, so the native partition rect
            is unchanged), gates itself on the BIM profile and a desktop carrier,
            and re-enables pointer input only on its own bounds. */}
        {viewer ? null : <ViewControlBar />}
        {/* The selection-cycling list box: real candidate labels from the host
            stack, floating inside the drawing area (never over the command
            line). It renders nothing unless the host reports a real overlap
            stack with labels. */}
        {viewer ? null : <SelectionCycleList />}
        {/* Floating palettes: an overlay sibling *after* `.native-input`, so it
            paints above the CAD surface and takes no layout space. The layer
            itself is pointer-transparent; each window re-enables input. DOM order
            is the open order below; z-index (owned by `PaletteWindow`) decides
            stacking after a press, with properties starting on top. */}
        <div className="palette-layer">
          {showProperties && !shell.mobile ? (
            <PaletteWindow windowKey="properties" initialIndex={0}>
              <PropertiesDock />
            </PaletteWindow>
          ) : null}
          {showLayers ? (
            <PaletteWindow windowKey="layers" initialIndex={1} defaultWidth={640}>
              <LayersPalette />
            </PaletteWindow>
          ) : null}
          {showFileInfo ? (
            <PaletteWindow windowKey="fileinfo" initialIndex={2}>
              <FileInfoPalette />
            </PaletteWindow>
          ) : null}
          {showDiagnostics ? (
            <PaletteWindow windowKey="diagnostics" initialIndex={3}>
              <DiagnosticsPalette />
            </PaletteWindow>
          ) : null}
          {showReferences ? (
            <PaletteWindow windowKey="references" initialIndex={4}>
              <ReferencesPanel />
            </PaletteWindow>
          ) : null}
          {showFonts ? (
            <PaletteWindow windowKey="fonts" initialIndex={5}>
              <FontsPanel />
            </PaletteWindow>
          ) : null}
          {showBim && !shell.mobile ? (
            <PaletteWindow windowKey="bim" initialIndex={6}>
              <BimPanel />
            </PaletteWindow>
          ) : null}
          {showParams && !shell.mobile ? (
            <PaletteWindow windowKey="params" initialIndex={7}>
              <ParamsPanel />
            </PaletteWindow>
          ) : null}
          {!viewer && recorderOpen && !shell.mobile ? (
            <PaletteWindow windowKey="recorder" initialIndex={8}>
              <ActionRecorderPanel />
            </PaletteWindow>
          ) : null}
          {toolOptions && !shell.mobile ? (
            <PaletteWindow windowKey="tool-options" initialIndex={9}>
              <ToolOptionsPanel />
            </PaletteWindow>
          ) : null}
        </div>
        {showQuickProperties ? <QuickPropertiesWindow /> : null}
      </div>
      {/* The mechanical Task Pane is a real right-hand dock column (icon rail
          then content drawer) and a flex sibling of the drawing area, so an
          open drawer narrows `.workspace__canvas` and the ViewCube follows it.
          It gates itself on the rendered mechanical profile, a desktop visible
          document and a non-viewer carrier; other domains render nothing, and
          the right trays below still come after it. */}
      {viewer ? null : <MechanicalTaskPane />}
      {/* Cross-window sync for the persisted Context Toolbar preferences. It
          renders nothing and owns one mounted-only window storage listener;
          it sits outside every selection/expanded/simplified/domain/viewer
          gate so another window's write reaches the store in any domain. */}
      <ContextToolbarStorageSync />
      {/* Cross-window sync for the persisted Quick Access Toolbar location.
          Like the sync above it renders nothing and owns one mounted-only
          window storage listener; it sits outside every QAT visibility,
          placement, domain and viewer gate so another window's write still
          reaches the store while the QAT is hidden or hosted by either row. */}
      <QatLocationStorageSync />
      {/* The mechanical Help Center: one portal-mounted window for the whole
          tree. The component itself gates on the rendered mechanical profile,
          the desktop layout, a non-viewer carrier and the session open flag,
          so it takes no layout space and never changes the partition. */}
      <MechanicalHelpCenter />
      {/* The mechanical View Orientation dialog: one portal-mounted modal for
          the whole tree. The component gates itself on the rendered mechanical
          profile, the desktop layout, a non-viewer carrier and a visible
          document, so it takes no layout space and never changes the
          partition. */}
      <ViewOrientationDialog />
      {slotsDesktop && !viewer && !showStart && renderedDomainId === 'concept'
        ? <ConceptDockedTrays side="right" /> : null}
      {slotsDesktop && !viewer && !showStart && traySide === 'right' && !conceptTrayFloating
        ? <DomainTray side="right" /> : null}
      {!viewer && activeSidebar !== null ? <PluginSidebar /> : null}
      {/* The compact BIM sheet: the same panel as a bottom sheet, because the
          compact layout hides `.palette-layer`. Its backdrop is a real button
          (a press closes the sheet) and the panel owns Escape while focused. */}
      {showBim && shell.mobile ? (
        <div className="bim-layer">
          <button type="button" className="bim-layer__backdrop" aria-label={t('bim.close')} onClick={closeBimPanel} />
          <BimPanel variant="floating" />
        </div>
      ) : null}
      {/* The compact Parameters sheet: the same panel as a bottom sheet. */}
      {showParams && shell.mobile ? (
        <div className="params-layer">
          <button type="button" className="params-layer__backdrop" aria-label={t('parameters.close')} onClick={closeParamsPanel} />
          <ParamsPanel variant="floating" />
        </div>
      ) : null}
      {/* The compact Action Recorder sheet: the same panel as a bottom sheet. */}
      {!viewer && recorderOpen && shell.mobile ? (
        <div className="params-layer">
          <button type="button" className="params-layer__backdrop" aria-label={t('recorder.close')} onClick={closeRecorderPanel} />
          <ActionRecorderPanel variant="floating" />
        </div>
      ) : null}
      {/* The compact tool-options sheet: the same contextual parameter set. */}
      {toolOptions && shell.mobile ? (
        <div className="tool-options-layer">
          <ToolOptionsPanel variant="floating" />
        </div>
      ) : null}
      {viewer ? null : <ConceptShortcuts />}
      {showStart ? null : <NavigationDock />}
      <PluginNoticeHost />
      <HostNoticeHost />
      <UpdateNoticeHost />
      <FormatProvenanceNoticeHost />
    </div>
  );
}
