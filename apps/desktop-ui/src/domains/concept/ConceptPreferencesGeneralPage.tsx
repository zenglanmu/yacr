// Preferences > General: the real auto-save interval and format notice switch
// beside the disabled reference rows.
//
// The page is presentational: the window owns the staged draft, the busy flag
// and every handler, and passes only those values and callbacks down.
import React from 'react';
import type { Translator } from '../../i18n.ts';
import { conceptPreferencesAutoSaveEnabled } from './preferences-draft.ts';
import type { ConceptPreferencesDraft } from './preferences-draft.ts';
import { DisabledCheck, unavailable } from './ConceptPreferencesStaticPages.tsx';

export function ConceptPreferencesGeneralPage({
  t,
  draft,
  busy,
  settingsReady,
  onRecoverySecondsText,
  onAutoSave,
  onFormatNotice,
}: {
  readonly t: Translator;
  readonly draft: ConceptPreferencesDraft;
  readonly busy: boolean;
  readonly settingsReady: boolean;
  readonly onRecoverySecondsText: (value: string) => void;
  readonly onAutoSave: (enabled: boolean) => void;
  readonly onFormatNotice: (enabled: boolean) => void;
}) {
  const secondsText = draft.recoverySecondsText;
  const available = settingsReady && secondsText !== null;
  const title = available ? t('concept.preferences.general.auto_save_hint') : unavailable(t);
  const noticeAvailable = settingsReady && draft.formatNoticeEnabled !== null;
  const noticeTitle = noticeAvailable
    ? t('concept.preferences.general.format_notice_hint')
    : unavailable(t);
  return (
    <div>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.saving')}</h3>
        <DisabledCheck t={t} id="concept-preferences-create-backup" labelKey="concept.preferences.general.create_backup" checked />
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-auto-save"
            type="checkbox"
            className="concept-preferences__check"
            checked={conceptPreferencesAutoSaveEnabled(draft)}
            disabled={!available || busy}
            title={title}
            onChange={event => onAutoSave(event.target.checked)}
          />
          <label
            htmlFor="concept-preferences-auto-save"
            className={`concept-preferences__label${available ? '' : ' concept-preferences__label--disabled'}`}
            title={title}
          >
            {t('concept.preferences.general.auto_save')}
          </label>
          <span className="concept-preferences__inline">
            <input
              id="concept-preferences-auto-save-seconds"
              type="number"
              className="concept-preferences__input concept-preferences__input--short"
              aria-label={t('concept.preferences.general.auto_save_interval')}
              min={0}
              max={3600}
              step={1}
              value={secondsText ?? ''}
              disabled={!available || busy}
              title={title}
              onChange={event => onRecoverySecondsText(event.target.value)}
            />
            <label htmlFor="concept-preferences-auto-save-seconds" title={title}>
              {t('concept.preferences.general.auto_save_interval')}
            </label>
          </span>
        </div>
        {available && (
          <p className="concept-preferences__hint">{t('concept.preferences.general.auto_save_hint')}</p>
        )}
        <DisabledCheck t={t} id="concept-preferences-purge" labelKey="concept.preferences.general.ask_purge" checked />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.check_problems')}</h3>
        <DisabledCheck t={t} id="concept-preferences-auto-fix" labelKey="concept.preferences.general.auto_fix" checked />
        <DisabledCheck t={t} id="concept-preferences-notify-fixed" labelKey="concept.preferences.general.notify_fixed" />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.messages')}</h3>
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-format-notice"
            type="checkbox"
            className="concept-preferences__check"
            checked={draft.formatNoticeEnabled === true}
            disabled={!noticeAvailable || busy}
            title={noticeTitle}
            onChange={event => onFormatNotice(event.target.checked)}
          />
          <label
            htmlFor="concept-preferences-format-notice"
            className={`concept-preferences__label${noticeAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={noticeTitle}
          >
            {t('concept.preferences.general.format_notice')}
          </label>
        </div>
        {noticeAvailable && (
          <p className="concept-preferences__hint">{t('concept.preferences.general.format_notice_hint')}</p>
        )}
        <div className="concept-preferences__row">
          <button type="button" className="concept-preferences__button" title={unavailable(t)} disabled>
            {t('concept.preferences.general.reset_warnings')}
          </button>
        </div>
        <DisabledCheck t={t} id="concept-preferences-urgent-only" labelKey="concept.preferences.general.urgent_only" />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.software_updates')}</h3>
        <DisabledCheck t={t} id="concept-preferences-check-updates" labelKey="concept.preferences.general.check_updates" checked />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.welcome_window')}</h3>
        <DisabledCheck t={t} id="concept-preferences-show-welcome" labelKey="concept.preferences.general.show_welcome" checked />
        <DisabledCheck t={t} id="concept-preferences-show-last-closed" labelKey="concept.preferences.general.show_last_model_closed" checked />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.thumbnails')}</h3>
        <DisabledCheck t={t} id="concept-preferences-show-preview" labelKey="concept.preferences.general.show_preview" checked />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.general.library')}</h3>
        <DisabledCheck t={t} id="concept-preferences-close-library" labelKey="concept.preferences.general.close_library" />
      </section>
    </div>
  );
}
