// The shell's rendered chrome, split out of `App.tsx` so that file stays under
// the code-file ceiling: the one `<main>` column, the one bottom component per
// layout, the chrome-local surfaces, the compact sheets and the two overlays.
//
// It is rendered inside `ShellContext.Provider`, so it reads the shell value
// through the one context (the CAD shortcut menu runs its item through the same
// `runCommand` funnel as the ribbon and command line).
import React, { useSyncExternalStore } from 'react';
import type { ReactNode, RefObject } from 'react';
import { useI18n, useShell } from '../context.ts';
import { useHostTheme } from '../theme/theme.ts';
import { reportedSurfaceMode } from '../cad/surface.ts';
import { TitleBar } from '../components/TitleBar.tsx';
import { DomainCommandLine, DomainMobileCommandSurface, DomainOptionsBar, DomainRibbon } from '../domains/chrome.tsx';
import { DocTabs } from '../components/DocTabs.tsx';
import { Workspace } from '../components/Workspace.tsx';
import { LayoutTabs } from '../components/LayoutTabs.tsx';
import { ReferencesPanel } from '../components/ReferencesPanel.tsx';
import { FontsPanel } from '../components/FontsPanel.tsx';
import { StatusBarRegion } from '../components/StatusBarRegion.tsx';
import { PopupOverlay } from '../components/PopupOverlay.tsx';
import { ContextMenu } from '../components/ContextMenu.tsx';
import { MOBILE_DRAWER_ID, MobileRibbonDrawer } from '../components/MobileRibbonDrawer.tsx';
import { MobileMenuButton } from '../components/MobileMenuButton.tsx';
import { MobilePropertiesSheet } from '../components/MobilePropertiesSheet.tsx';
import { ChromeSurfaces } from '../components/ChromeSurfaces.tsx';
import { ConceptDialogs } from '../domains/concept/ConceptToolbarsDialog.tsx';
import { ConceptSceneTabs } from '../domains/concept/ConceptSceneTabs.tsx';
import { SelectionContextToolbar } from '../domains/mechanical/SelectionContextToolbar.tsx';
import {
  contextToolbarSnapshot,
  subscribeContextToolbar,
} from '../domains/mechanical/context-toolbar-store.ts';
import {
  mechanicalManagerSnapshot,
  subscribeMechanicalManager,
} from '../domains/mechanical/manager-store.ts';
import { selectionContextToolbarActive } from '../domains/mechanical/selection-toolbar-gate.ts';
import type { ChromeVisibility } from '../chrome/visibility.ts';
import type { ContextMenuState } from '../commands/context-menu.ts';
import type { MobileDrawerState } from '../layout/mobile-drawer.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import type { PopupPayload } from '../popup/popup.ts';

export interface ShellChromeProps {
  readonly mobile: boolean;
  readonly cleanScreen: boolean;
  readonly chromeVisibility: ChromeVisibility;
  readonly commandLineOpen: boolean;
  /** The compact ribbon drawer (its open flag and its tab selection). */
  readonly drawer: MobileDrawerState;
  readonly onMenu: () => void;
  readonly onCloseDrawer: () => void;
  readonly referencesOpen: boolean;
  readonly onCloseReferences: () => void;
  readonly fontsOpen: boolean;
  readonly onCloseFonts: () => void;
  readonly propertiesOpen: boolean;
  readonly contextMenu: ContextMenuState | null;
  readonly setContextMenu: (state: ContextMenuState | null) => void;
  /** The CAD partition node, for the keyboard back on a dismissed menu. */
  readonly surfaceNodeRef: RefObject<HTMLDivElement | null>;
  readonly popupOpen: boolean;
  readonly popupPayload: PopupPayload | null;
  readonly status: CadStatus | null;
  /** The pre-save (embed) question, owned by the command funnel's hook. */
  readonly saveGateDialog: ReactNode;
}

export function ShellChrome({
  mobile,
  cleanScreen,
  chromeVisibility,
  commandLineOpen,
  drawer,
  onMenu,
  onCloseDrawer,
  referencesOpen,
  onCloseReferences,
  fontsOpen,
  onCloseFonts,
  propertiesOpen,
  contextMenu,
  setContextMenu,
  surfaceNodeRef,
  popupOpen,
  popupPayload,
  status,
  saveGateDialog,
}: ShellChromeProps) {
  const { t } = useI18n();
  const shell = useShell();
  // The host theme applies at the shell root, not only inside ThemeToggle: the
  // compact start page hides both the title row and the navigation dock, so
  // mounting the sync inside a toggle would leave that page on the stale
  // first-paint cache. `ThemeToggle` keeps the same hook for its icon target.
  useHostTheme(shell.status?.theme, reportedSurfaceMode(shell));
  const viewer = shell.viewerMode;
  const contextToolbar = useSyncExternalStore(
    subscribeContextToolbar,
    contextToolbarSnapshot,
    contextToolbarSnapshot,
  );
  const manager = useSyncExternalStore(
    subscribeMechanicalManager,
    mechanicalManagerSnapshot,
    mechanicalManagerSnapshot,
  );
  // The shortcut-menu header reuses the selection toolbar under its own real
  // gate (`showInShortcutMenu`) and the same live-selection gate as the
  // breadcrumb toolbar (`!mobile`, `!viewer`, mechanical domain, one object).
  const shortcutToolbarActive = contextToolbar.showInShortcutMenu
    && selectionContextToolbarActive(shell, manager.active);
  return (
    <>
        <main className={['shell', cleanScreen ? 'is-clean' : ''].filter(Boolean).join(' ')}>
          {/* Compact layout: the floating menu button over the drawing's top-left
              corner, and the fixed drawer it opens — neither costs the drawing any
              height. The drawing's name and the tools live in the drawer; the start
              column and palette layer stay mounted (hidden by CSS), so a breakpoint
              crossing never remounts the CAD session. */}
          {mobile && !viewer ? <MobileMenuButton menuOpen={drawer.open} onMenu={onMenu} drawerId={MOBILE_DRAWER_ID} /> : null}
          {mobile && !viewer ? <MobileRibbonDrawer open={drawer.open} onClose={onCloseDrawer} /> : null}
          {cleanScreen || (mobile && !viewer) ? null : <TitleBar />}
          {mobile || cleanScreen || !chromeVisibility.ribbon ? null : <DomainRibbon />}
          {mobile || cleanScreen || !chromeVisibility.fileTabs ? null : <DocTabs />}
          <ConceptSceneTabs />
          <Workspace />
          {mobile || cleanScreen ? null : <LayoutTabs />}
          {/* One bottom component per layout: the docked command line below the
              status bar on desktop, the compact command surface (the bar and its
              floating trigger, which own the hidden-by-default rule) on mobile. */}
          {mobile ? <DomainMobileCommandSurface /> : commandLineOpen ? <DomainCommandLine /> : null}
          {/* The options bar pinned to the bottom sits directly above the status
              bar. The same component paints nothing while the session placement
              is below the ribbon, on the compact layout, on a clean screen, or
              on a profile without an `optionsBar` slot; the top mount lives in
              `DomainRibbon`. */}
          {mobile || cleanScreen || !chromeVisibility.ribbon ? null : <DomainOptionsBar mount="bottom" />}
          {mobile ? null : <StatusBarRegion />}
        </main>
        {/* The chrome-local surfaces: Quick View panels, QuickCalc, the workspace
            selector and the workspace settings dialog. One renderer for every
            entry point (typed word, ribbon, or a panel's own refresh). */}
        <ChromeSurfaces />
        <ConceptDialogs />
        {/* The compact References sheet: the same panel the desktop shows in its
            palette window, as a bottom sheet because the compact layout hides the
            palette layer. It reads the same `cad_status.references` rows and adds
            no second state. */}
        {mobile && referencesOpen ? (
          <div className="references-layer">
            <button type="button" className="references-layer__backdrop" aria-label={t('resources.close')} onClick={onCloseReferences} />
            <ReferencesPanel variant="floating" />
          </div>
        ) : null}
        {/* The compact Font Manager sheet: the same panel, as an in-DOM bottom sheet. */}
        {mobile && fontsOpen ? (
          <div className="fonts-layer">
            <button type="button" className="fonts-layer__backdrop" aria-label={t('fonts.close')} onClick={onCloseFonts} />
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
            leading={shortcutToolbarActive ? (
              <SelectionContextToolbar active surface="shortcut-menu" />
            ) : undefined}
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
    </>
  );
}
