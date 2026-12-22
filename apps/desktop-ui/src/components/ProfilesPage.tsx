// Options > Profiles page.
//
// Official shape: the available-profile list (a real `role="listbox"` of the
// host-reported entries, never an empty fabricated list), the read-only
// description box below it and the right-hand column of seven action buttons in
// the official order. The dialog header carries the current profile name.
//
// All real actions write one JSON-text host action through `cad_set_setting`
// and then wait for a re-read that confirms it; the dialog's settings/draft are
// refreshed through `onRefresh`. Export/Import are not implemented: the buttons
// stay disabled with a short neutral reason and never call the host. While the
// Options staged draft has unsaved edits the profile actions are disabled with
// a short hint to apply/discard first, so an action can never silently discard
// the draft.
import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useI18n } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import { Button } from './primitives.tsx';
import { PENDING_UNAVAILABLE_KEY } from '../options/options-pending.ts';
import {
  PROFILES_ACTIONS,
  PROFILES_ERROR,
  addProfileAction,
  applyProfilesAction,
  deleteProfileAction,
  normalizeProfileName,
  profileActionReason,
  profilesActionEnabled,
  profilesActionState,
  profilesErrorText,
  profilesViewFromSettings,
  renameProfileAction,
  resetProfileAction,
  setCurrentAction,
  validateProfileDescription,
} from '../options/profiles.ts';
import type {
  ProfilesAction,
  ProfilesActionId,
  ProfilesView,
  ProfilesWriteResult,
} from '../options/profiles.ts';
import type { SettingsSnapshot } from '../options/options-draft.ts';

interface ProfilesPageProps {
  readonly settings: SettingsSnapshot;
  /** Whether the Options staged draft currently has unsaved edits. */
  readonly dirty: boolean;
  /**
   * Whether the carrier exposes a directory picker. Export/Import stay
   * disabled regardless (no `.arg` import/export is implemented), so this is
   * informational only and never gates a live call.
   */
  readonly canPick?: boolean;
  /** Re-read `cad_settings` and adopt it into the dialog (updates settings and a clean draft). */
  readonly onRefresh: () => Promise<SettingsSnapshot | null>;
  /** Reads the host's latest `cad_status.error` at the moment of failure. */
  readonly readHostError: () => string | null;
}

interface ProfileError {
  readonly code: string;
  readonly text: string;
}

interface ProfileModal {
  readonly mode: 'add' | 'rename';
  readonly name: string;
  readonly description: string;
  readonly error: string | null;
}

function initialSelection(view: ProfilesView | null): string | null {
  if (view === null) return null;
  if (view.entries.some(entry => entry.name === view.current)) return view.current;
  return view.entries[0]?.name ?? null;
}

export function ProfilesPage({ settings, dirty, onRefresh, readHostError }: ProfilesPageProps) {
  const { t } = useI18n();
  const view = useMemo(() => profilesViewFromSettings(settings), [settings]);
  const [selectedName, setSelectedName] = useState<string | null>(() =>
    initialSelection(profilesViewFromSettings(settings)));
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<ProfileError | null>(null);
  const [modal, setModal] = useState<ProfileModal | null>(null);
  const alive = useRef(true);

  useEffect(() => {
    alive.current = true;
    return () => { alive.current = false; };
  }, []);

  // A host snapshot change (an action's read-back or the dialog's own refresh)
  // keeps the selected entry when it still exists, otherwise falls back to the
  // current profile (or the first reported entry).
  useEffect(() => {
    setSelectedName(previous => {
      if (view === null) return null;
      if (previous !== null && view.entries.some(entry => entry.name === previous)) return previous;
      return initialSelection(view);
    });
  }, [view]);

  const selectedEntry = view !== null && selectedName !== null
    ? view.entries.find(entry => entry.name === selectedName) ?? null
    : null;
  const state = profilesActionState(view, selectedName, dirty, busy);

  const perform = useCallback(async (
    action: ProfilesAction,
    reportPageError = true,
  ): Promise<ProfilesWriteResult | null> => {
    if (busy || dirty) return null;
    setBusy(true);
    if (reportPageError) setError(null);
    const result = await applyProfilesAction(invoke, action, onRefresh, { readHostError });
    if (!alive.current) return null;
    setBusy(false);
    if (result.kind === 'ok') {
      if (reportPageError) setError(null);
      setSelectedName(previous => {
        if (previous !== null && result.view.entries.some(entry => entry.name === previous)) {
          return previous;
        }
        return initialSelection(result.view);
      });
    } else if (reportPageError) {
      setError({ code: result.code, text: profilesErrorText(result.code, t) });
    }
    return result;
  }, [busy, dirty, onRefresh, readHostError, t]);

  const selectAt = useCallback((index: number) => {
    if (view === null) return;
    const entry = view.entries[index];
    if (!entry) return;
    setSelectedName(entry.name);
    document.getElementById(`options-profile-option-${index}`)?.focus();
  }, [view]);

  const onOptionKeyDown = useCallback((event: React.KeyboardEvent<HTMLButtonElement>, index: number) => {
    if (view === null) return;
    const last = view.entries.length - 1;
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      selectAt(index >= last ? 0 : index + 1);
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      selectAt(index === 0 ? last : index - 1);
    } else if (event.key === 'Home') {
      event.preventDefault();
      selectAt(0);
    } else if (event.key === 'End') {
      event.preventDefault();
      selectAt(last);
    }
  }, [selectAt, view]);

  const closeModal = useCallback(() => {
    if (!busy) setModal(null);
  }, [busy]);

  const submitModal = useCallback(() => {
    if (!modal || busy || dirty) return;
    const normalizedName = normalizeProfileName(modal.name);
    if (normalizedName === null) {
      setModal({ ...modal, error: PROFILES_ERROR.nameInvalid });
      return;
    }
    const descriptionError = validateProfileDescription(modal.description);
    if (descriptionError !== null) {
      setModal({ ...modal, error: descriptionError });
      return;
    }
    if (view === null) return;
    const description = modal.description;
    let action: ProfilesAction;
    if (modal.mode === 'add') {
      action = addProfileAction(normalizedName, description);
    } else {
      if (selectedEntry === null) return;
      action = renameProfileAction(selectedEntry.name, normalizedName, description);
    }
    void (async () => {
      const result = await perform(action, false);
      if (!alive.current || result === null) return;
      if (result.kind === 'ok') {
        setSelectedName(normalizedName);
        setModal(null);
      } else {
        setModal(previous => (previous ? { ...previous, error: result.code } : previous));
      }
    })();
  }, [busy, dirty, modal, perform, selectedEntry, view]);

  const onAction = useCallback((id: ProfilesActionId) => {
    if (busy || !profilesActionEnabled(id, state)) return;
    switch (id) {
      case 'set_current':
        if (selectedEntry !== null) void perform(setCurrentAction(selectedEntry.name));
        break;
      case 'add_to_list':
        setError(null);
        setModal({ mode: 'add', name: '', description: '', error: null });
        break;
      case 'rename':
        if (selectedEntry !== null) {
          setError(null);
          setModal({
            mode: 'rename',
            name: selectedEntry.name,
            description: selectedEntry.description,
            error: null,
          });
        }
        break;
      case 'delete':
        if (selectedEntry !== null) void perform(deleteProfileAction(selectedEntry.name));
        break;
      case 'reset':
        if (selectedEntry !== null) void perform(resetProfileAction(selectedEntry.name));
        break;
      case 'export':
      case 'import':
        break;
    }
  }, [busy, perform, selectedEntry, state]);

  const descriptionText = selectedEntry ? selectedEntry.description : '';

  return (
    <section
      className="options-profiles"
      aria-label={t('options.tab.profiles')}
      data-options-profiles="true"
    >
      <div className="options-profiles__layout">
        <div className="options-profiles__panel">
          <p className="options-profiles__label">{t('options.profiles.available_label')}</p>
          {view === null ? (
            <p className="options-profiles__unavailable" role="status">
              {t(PENDING_UNAVAILABLE_KEY)}
            </p>
          ) : (
            <>
              <div
                role="listbox"
                aria-label={t('options.profiles.list_label')}
                className="options-profiles__list"
                data-profiles-list="true"
              >
                {view.entries.map((entry, index) => {
                  const selected = entry.name === selectedName;
                  return (
                    <button
                      key={entry.name}
                      id={`options-profile-option-${index}`}
                      type="button"
                      role="option"
                      aria-selected={selected}
                      className={`options-profiles__option${selected ? ' is-selected' : ''}`}
                      title={entry.description || undefined}
                      onClick={() => {
                        setSelectedName(entry.name);
                        setError(null);
                      }}
                      onKeyDown={event => { onOptionKeyDown(event, index); }}
                    >
                      {entry.name}
                    </button>
                  );
                })}
              </div>
              <label className="options-profiles__label" htmlFor="options-profiles-description">
                {t('options.profiles.description_label')}
              </label>
              <textarea
                id="options-profiles-description"
                className="options-profiles__description"
                readOnly
                value={descriptionText}
                aria-label={t('options.profiles.description_label')}
                data-profiles-description="true"
              />
            </>
          )}
          {error ? (
            <p className="palette__error" role="alert" title={error.code}>
              {error.text}
            </p>
          ) : null}
          <p className="options-profiles__status" role="status" aria-live="polite">
            {busy ? t('dialog.options.saving') : ''}
          </p>
        </div>
        <div
          className="options-profiles__actions"
          role="group"
          aria-label={t('options.tab.profiles')}
          data-profiles-actions="right"
        >
          {PROFILES_ACTIONS.map(action => {
            const enabled = profilesActionEnabled(action.id, state);
            const reason = profileActionReason(action.id, view, selectedName, dirty, busy);
            const disabled = !enabled || reason !== null;
            return (
              <Button
                key={action.id}
                disabled={disabled}
                aria-disabled={disabled || undefined}
                title={disabled && reason !== null ? t(reason) : undefined}
                data-profiles-action={action.id}
                onClick={() => { onAction(action.id); }}
              >
                {t(action.labelKey)}
              </Button>
            );
          })}
        </div>
      </div>
      {modal ? (
        <div
          className="options-profiles__backdrop"
          role="presentation"
          onClick={event => {
            if (event.target === event.currentTarget) closeModal();
          }}
          onKeyDown={event => {
            if (event.key === 'Escape') {
              event.preventDefault();
              closeModal();
            }
          }}
        >
          <form
            className="options-profiles__modal"
            role="dialog"
            aria-modal="true"
            aria-labelledby="options-profiles-modal-title"
            onSubmit={event => {
              event.preventDefault();
              submitModal();
            }}
          >
            <h2 id="options-profiles-modal-title" className="options-profiles__modal-title">
              {t(modal.mode === 'add'
                ? 'options.profiles.dialog.add_title'
                : 'options.profiles.dialog.rename_title')}
            </h2>
            <label className="options-profiles__modal-label" htmlFor="options-profiles-modal-name">
              {t('options.profiles.dialog.name')}
            </label>
            <input
              id="options-profiles-modal-name"
              type="text"
              className="options-pending__input options-profiles__input"
              value={modal.name}
              maxLength={64}
              autoFocus
              disabled={busy}
              aria-invalid={modal.error === PROFILES_ERROR.nameInvalid ? true : undefined}
              onChange={event => { setModal({ ...modal, name: event.target.value, error: null }); }}
            />
            <label className="options-profiles__modal-label" htmlFor="options-profiles-modal-description">
              {t('options.profiles.dialog.description')}
            </label>
            <textarea
              id="options-profiles-modal-description"
              className="options-pending__input options-profiles__textarea"
              value={modal.description}
              maxLength={256}
              disabled={busy}
              aria-invalid={modal.error === PROFILES_ERROR.descriptionInvalid ? true : undefined}
              onChange={event => { setModal({ ...modal, description: event.target.value, error: null }); }}
            />
            {modal.error ? (
              <p className="palette__error" role="alert" title={modal.error}>
                {profilesErrorText(modal.error, t)}
              </p>
            ) : null}
            <div className="options-profiles__modal-actions">
              <Button variant="solid" disabled={busy} onClick={submitModal}>
                {t('dialog.options.ok')}
              </Button>
              <Button disabled={busy} onClick={closeModal}>
                {t('dialog.options.cancel')}
              </Button>
            </div>
          </form>
        </div>
      ) : null}
    </section>
  );
}
