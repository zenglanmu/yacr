// The concept profile's Preferences window.
//
// The category sidebar follows the documented category order. General edits the
// real `recoveryInterval` seconds and `formatNoticeEnabled` switch,
// Compatibility edits the real boolean `zoomWheel`, Files edits the real
// `supportFileSearchPaths` list, and Workspace edits the local toolbar
// preferences plus the real root navigation/ViewCube switches and interface
// theme. The settings values are read from `cad_settings` on open into a local
// draft; OK writes each changed real key through `cad_set_setting` and only
// closes after the host confirms the read-back. A confirmed theme write is
// applied through the shared theme module. Cancel, the title-bar X
// and a backdrop click discard the draft. Reset Workspace is an action: it
// resets the real toolbar/tray stores immediately and keeps the staged settings
// fields. The Workspace Getting Started / Large Tool Set checkboxes write the
// shared toolbar store immediately, like the Toolbars window, and subscribe to
// it; OK/Cancel therefore do not revert those visibility changes. The Shortcuts
// page edits the chrome-local shortcut store immediately (custom bindings,
// clear, reset all); OK/Cancel therefore do not revert those edits either.
// Pages without a real backend keep disabled controls with a neutral title.
// The page switch and the Compatibility page live in the presentational
// ConceptPreferencesPageContent module. The shared state, the settings read
// and write plan, the read-back settle, the confirmed theme apply, the Reset
// Workspace action, the Escape and backdrop close, the focus refs, the
// shortcut-capture guard, the page order, the keyboard page navigation and the
// controls builder live in `useConceptPreferencesDialog.ts`. This module
// renders the layer, the title bar, the sidebar, the loading and error notices,
// the page content and the footer from that single state owner; the page
// modules never own dialog state, a command, a host call or storage.
import React, { useSyncExternalStore } from 'react';
import {
  closeConceptPreferencesDialog,
  conceptPreferencesDialogOpen,
  selectConceptPreferencesPage,
  subscribeConceptPreferencesDialog,
} from './preferences-dialog.ts';
import {
  ConceptPreferencesFooter,
  ConceptPreferencesSidebar,
  ConceptPreferencesTitleBar,
} from './ConceptPreferencesChrome.tsx';
import { ConceptPreferencesPageContent } from './ConceptPreferencesPageContent.tsx';
import { useConceptPreferencesDialog } from './useConceptPreferencesDialog.ts';
import './concept-preferences.css';

function PreferencesWindow() {
  const {
    t,
    page,
    pages,
    active,
    draft,
    busy,
    error,
    loadPhase,
    loadError,
    pageRefs,
    controls,
    onPageKeyDown,
    confirm,
  } = useConceptPreferencesDialog();

  return (
    <div
      className="concept-preferences-layer"
      onPointerDown={event => {
        if (event.target === event.currentTarget && !busy) closeConceptPreferencesDialog();
      }}
    >
      <section
        className={`concept-preferences${active.tall ? ' concept-preferences--tall' : ''}`}
        role="dialog"
        aria-modal="true"
        aria-labelledby="concept-preferences-title"
      >
        <ConceptPreferencesTitleBar t={t} busy={busy} onClose={closeConceptPreferencesDialog} />

        <div className="concept-preferences__body">
          <ConceptPreferencesSidebar
            t={t}
            pages={pages}
            page={page}
            onPageRef={(id, node) => { pageRefs.current[id] = node; }}
            onSelect={selectConceptPreferencesPage}
            onKeyDown={onPageKeyDown}
          />

          <div className="concept-preferences__content" role="region" aria-label={t(active.labelKey)}>
            {loadPhase === 'loading' && (
              <p className="concept-preferences__notice" role="status">
                {t('concept.preferences.loading')}
              </p>
            )}
            {loadError !== null && (
              <p className="concept-preferences__notice concept-preferences__notice--error" role="alert">
                {t('concept.preferences.error.load_failed', { reason: loadError })}
              </p>
            )}
            {error !== null && (
              <p className="concept-preferences__notice concept-preferences__notice--error" role="alert">
                {error}
              </p>
            )}
            <ConceptPreferencesPageContent page={page} t={t} draft={draft} controls={controls} />
          </div>
        </div>

        <ConceptPreferencesFooter
          t={t}
          busy={busy}
          onConfirm={() => { void confirm(); }}
          onCancel={closeConceptPreferencesDialog}
        />
      </section>
    </div>
  );
}

/** The concept profile's Preferences window; mounted by the dialog host. */
export function ConceptPreferencesDialog() {
  const open = useSyncExternalStore(
    subscribeConceptPreferencesDialog,
    conceptPreferencesDialogOpen,
    conceptPreferencesDialogOpen,
  );
  if (!open) return null;
  return <PreferencesWindow />;
}
