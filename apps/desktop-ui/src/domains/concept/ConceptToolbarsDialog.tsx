// Toolbars window: the two-tab page (toolbar list + options) opened from
// View > Toolbars. The checkbox list toggles the real toolbar surfaces through
// `toolbar-prefs.ts`; the reset and display controls write the same store
// immediately, so closing the window never discards a choice.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../../icons.tsx';
import { useI18n } from '../../context.ts';
import {
  CONCEPT_TOOLBAR_CHOICES,
  conceptToolbarPrefsSnapshot,
  conceptToolbarVisible,
  resetConceptToolbarVisibility,
  setConceptToolbarLargeIcons,
  setConceptToolbarTooltips,
  setConceptToolbarVisible,
  subscribeConceptToolbarPrefs,
} from './toolbar-prefs.ts';
import type { ConceptToolbarId } from './toolbar-prefs.ts';
import {
  closeConceptToolbarsDialog,
  conceptToolbarsDialogOpen,
  subscribeConceptToolbarsDialog,
} from './dialogs.ts';
import { ConceptPreferencesDialog } from './ConceptPreferencesDialog.tsx';
import { ConceptModelInfoDialog } from './ConceptModelInfoDialog.tsx';
import { ManageTraysDialog } from './ManageTraysDialog.tsx';
import { ConceptFloatingTrays } from './ConceptFloatingTrays.tsx';
import './toolbars-dialog.css';

type TabId = 'toolbars' | 'options';

const TABS: readonly TabId[] = ['toolbars', 'options'];
const TAB_LABEL_KEYS: Readonly<Record<TabId, string>> = {
  toolbars: 'concept.toolbars.tab_toolbars',
  options: 'concept.toolbars.tab_options',
};

function tabId(tab: TabId): string {
  return `concept-toolbars-tab-${tab}`;
}

function panelId(tab: TabId): string {
  return `concept-toolbars-panel-${tab}`;
}

export function ConceptToolbarsDialog() {
  const { t } = useI18n();
  const prefs = useSyncExternalStore(
    subscribeConceptToolbarPrefs,
    conceptToolbarPrefsSnapshot,
    conceptToolbarPrefsSnapshot,
  );
  const [tab, setTab] = useState<TabId>('toolbars');
  const [selected, setSelected] = useState<ConceptToolbarId | null>(null);
  const tabRefs = useRef<Record<TabId, HTMLButtonElement | null>>({ toolbars: null, options: null });
  const dialogRef = useRef<HTMLElement | null>(null);

  // Escape closes only this window; capture phase keeps the shell's own Escape
  // handler from firing a second time for the same press.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      closeConceptToolbarsDialog();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, []);

  // Move focus into the window on open; hand it back to the opener on close.
  useEffect(() => {
    const previous = document.activeElement;
    tabRefs.current.toolbars?.focus();
    return () => {
      if (previous instanceof HTMLElement && previous.isConnected) previous.focus();
    };
  }, []);

  const selectedHidden = selected !== null && !conceptToolbarVisible(selected);

  function selectTab(next: TabId, moveFocus: boolean): void {
    setTab(next);
    if (moveFocus) tabRefs.current[next]?.focus();
  }

  function onTabKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, current: TabId): void {
    if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
      event.preventDefault();
      selectTab(current === 'toolbars' ? 'options' : 'toolbars', true);
    } else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
      event.preventDefault();
      selectTab(current === 'toolbars' ? 'options' : 'toolbars', true);
    } else if (event.key === 'Home') {
      event.preventDefault();
      selectTab(TABS[0], true);
    } else if (event.key === 'End') {
      event.preventDefault();
      selectTab(TABS[TABS.length - 1], true);
    }
  }

  function resetSelected(): void {
    if (selected === null || !selectedHidden) return;
    setConceptToolbarVisible(selected, true);
  }

  return (
    <div
      className="concept-toolbars-layer"
      onPointerDown={event => {
        if (event.target === event.currentTarget) closeConceptToolbarsDialog();
      }}
    >
      <section
        ref={dialogRef}
        className="concept-toolbars"
        role="dialog"
        aria-modal="true"
        aria-labelledby="concept-toolbars-title"
      >
        <header className="concept-toolbars__titlebar">
          <span className="concept-toolbars__title-icon" aria-hidden="true">
            <Icon name="menu" size={16} />
          </span>
          <h2 id="concept-toolbars-title" className="concept-toolbars__title">
            {t('concept.toolbars.title')}
          </h2>
          <button
            type="button"
            className="concept-toolbars__close-x"
            aria-label={t('concept.toolbars.close')}
            title={t('concept.toolbars.close')}
            onClick={closeConceptToolbarsDialog}
          >
            <Icon name="close" size={14} />
          </button>
        </header>

        <div className="concept-toolbars__tabs-shell">
          <div
            className="concept-toolbars__tablist"
            role="tablist"
            aria-label={t('concept.toolbars.title')}
          >
            {TABS.map(entry => (
              <button
                key={entry}
                ref={node => { tabRefs.current[entry] = node; }}
                type="button"
                role="tab"
                id={tabId(entry)}
                className={`concept-toolbars__tab${tab === entry ? ' is-active' : ''}`}
                aria-selected={tab === entry}
                aria-controls={panelId(entry)}
                tabIndex={tab === entry ? 0 : -1}
                onClick={() => selectTab(entry, false)}
                onKeyDown={event => onTabKeyDown(event, entry)}
              >
                {t(TAB_LABEL_KEYS[entry])}
              </button>
            ))}
          </div>

          <div
            className="concept-toolbars__tabpanel"
            role="tabpanel"
            id={panelId('toolbars')}
            aria-labelledby={tabId('toolbars')}
            hidden={tab !== 'toolbars'}
          >
            <ul className="concept-toolbars__list" aria-label={t('concept.toolbars.list_label')}>
              {CONCEPT_TOOLBAR_CHOICES.map(choice => {
                const checkboxId = `concept-toolbars-check-${choice.id}`;
                return (
                  <li
                    key={choice.id}
                    className={`concept-toolbars__row${selected === choice.id ? ' is-selected' : ''}`}
                    onPointerDown={() => setSelected(choice.id)}
                  >
                    <input
                      id={checkboxId}
                      type="checkbox"
                      className="concept-toolbars__check"
                      checked={conceptToolbarVisible(choice.id)}
                      onFocus={() => setSelected(choice.id)}
                      onChange={event => {
                        setSelected(choice.id);
                        setConceptToolbarVisible(choice.id, event.target.checked);
                      }}
                    />
                    <label htmlFor={checkboxId} className="concept-toolbars__check-label">
                      {t(choice.labelKey)}
                    </label>
                  </li>
                );
              })}
            </ul>

            <div className="concept-toolbars__actions">
              <button
                type="button"
                className="concept-toolbars__button concept-toolbars__button--reset"
                title={t('concept.toolbars.reset_hint')}
                disabled={!selectedHidden}
                onClick={resetSelected}
              >
                {t('concept.toolbars.reset')}
              </button>
              <button
                type="button"
                className="concept-toolbars__button"
                onClick={() => resetConceptToolbarVisibility()}
              >
                {t('concept.toolbars.reset_all')}
              </button>
              <button
                type="button"
                className="concept-toolbars__button"
                title={t('concept.toolbars.unavailable')}
                aria-describedby="concept-toolbars-unavailable"
                disabled
              >
                {t('concept.toolbars.new')}
              </button>
              <button
                type="button"
                className="concept-toolbars__button"
                title={t('concept.toolbars.unavailable')}
                aria-describedby="concept-toolbars-unavailable"
                disabled
              >
                {t('concept.toolbars.rename')}
              </button>
              <button
                type="button"
                className="concept-toolbars__button"
                title={t('concept.toolbars.unavailable')}
                aria-describedby="concept-toolbars-unavailable"
                disabled
              >
                {t('concept.toolbars.delete')}
              </button>
              <span id="concept-toolbars-unavailable" className="sr-only">
                {t('concept.toolbars.unavailable')}
              </span>
            </div>
          </div>

          <div
            className="concept-toolbars__tabpanel"
            role="tabpanel"
            id={panelId('options')}
            aria-labelledby={tabId('options')}
            hidden={tab !== 'options'}
          >
            <div className="concept-toolbars__options">
              <fieldset className="concept-toolbars__group">
                <legend>{t('concept.toolbars.options.icons')}</legend>
                <label className="concept-toolbars__option">
                  <input
                    type="radio"
                    name="concept-toolbars-icon-size"
                    value="small"
                    checked={!prefs.largeIcons}
                    onChange={() => setConceptToolbarLargeIcons(false)}
                  />
                  {t('concept.toolbars.options.small_icons')}
                </label>
                <label className="concept-toolbars__option">
                  <input
                    type="radio"
                    name="concept-toolbars-icon-size"
                    value="large"
                    checked={prefs.largeIcons}
                    onChange={() => setConceptToolbarLargeIcons(true)}
                  />
                  {t('concept.toolbars.options.large_icons')}
                </label>
              </fieldset>

              <label className="concept-toolbars__option">
                <input
                  type="checkbox"
                  checked={prefs.tooltips}
                  onChange={event => setConceptToolbarTooltips(event.target.checked)}
                />
                {t('concept.toolbars.options.tooltips')}
              </label>
            </div>
          </div>
        </div>

        <footer className="concept-toolbars__footer">
          <button
            type="button"
            className="concept-toolbars__button"
            onClick={closeConceptToolbarsDialog}
          >
            {t('concept.toolbars.close')}
          </button>
        </footer>
      </section>
    </div>
  );
}

/** The concept profile's chrome-local dialog host, mounted once by the shell. */
export function ConceptDialogs() {
  const open = useSyncExternalStore(
    subscribeConceptToolbarsDialog,
    conceptToolbarsDialogOpen,
    conceptToolbarsDialogOpen,
  );
  // One portal for all four windows: Toolbars is gated here, while Preferences,
  // Model Info and Manage Trays subscribe to their own open flags and self-gate.
  // Keeping the portal unconditional means each window can open independently
  // and switching between them never remounts the host.
  return createPortal(
    <>
      {open ? <ConceptToolbarsDialog /> : null}
      <ConceptPreferencesDialog />
      <ConceptModelInfoDialog />
      <ManageTraysDialog />
      <ConceptFloatingTrays />
    </>,
    document.body,
  );
}
