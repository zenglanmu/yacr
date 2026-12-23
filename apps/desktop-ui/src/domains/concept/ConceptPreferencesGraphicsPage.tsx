// Preferences > Graphics: the real graphics-backend and multisample
// anti-aliasing choices plus the disabled reference rows.
//
// The backend binds the real root setting `wgpu_backend`. Both the
// `cad_settings` snapshot field and the write key use that same snake_case
// name, and the choices come from the Options table (`auto`, `vulkan`,
// `dx12`). The value stays in the window draft until OK writes the changed key
// and the host confirms the read-back; a missing or unknown value disables the
// select with the neutral reason instead of showing `auto`. The host applies
// the choice when it builds the next presenter, so the hint says the change
// takes effect on the next start.
//
// Anti-aliasing binds the real root setting `msaaMode` (the same camelCase
// name is the snapshot field and the write key). The Options table owns the
// closed token list (`off`, `2x`, `4x`); a missing or unknown value disables
// the select instead of showing a default, and the hint is the neutral Options
// help text, which never promises a carrier-specific timing.
import React from 'react';
import type { Translator } from '../../i18n.ts';
import type { ConceptPreferencesDraft } from './preferences-draft.ts';
import { MSAA_MODE_CHOICES, WGPU_BACKEND_CHOICES } from './preferences-draft.ts';
import { DisabledCheck, unavailable } from './ConceptPreferencesStaticPages.tsx';

export function ConceptPreferencesGraphicsPage({
  t,
  draft,
  busy,
  settingsReady,
  onWgpuBackend,
  onMsaaMode,
}: {
  readonly t: Translator;
  readonly draft: ConceptPreferencesDraft;
  readonly busy: boolean;
  readonly settingsReady: boolean;
  readonly onWgpuBackend: (value: string) => void;
  readonly onMsaaMode: (value: string) => void;
}) {
  const backendAvailable = settingsReady && draft.wgpuBackend !== null;
  const backendTitle = backendAvailable
    ? t('concept.preferences.graphics.backend_hint')
    : unavailable(t);
  const msaaAvailable = settingsReady && draft.msaaMode !== null;
  const msaaTitle = msaaAvailable ? t('options.help.msaaMode') : unavailable(t);
  return (
    <div>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.graphics.settings')}</h3>
        <div className="concept-preferences__row">
          <label
            htmlFor="concept-preferences-graphics-backend"
            className={`concept-preferences__label${backendAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={backendTitle}
          >
            {t('concept.preferences.graphics.backend')}
          </label>
          <select
            id="concept-preferences-graphics-backend"
            className="concept-preferences__select"
            aria-label={t('concept.preferences.graphics.backend')}
            value={draft.wgpuBackend ?? ''}
            disabled={!backendAvailable || busy}
            title={backendTitle}
            onChange={event => onWgpuBackend(event.target.value)}
          >
            {draft.wgpuBackend === null && (
              <option value="" disabled>{t('concept.preferences.unavailable')}</option>
            )}
            {WGPU_BACKEND_CHOICES.map(choice => (
              <option key={choice} value={choice}>{t(`options.wgpuBackend.${choice}`)}</option>
            ))}
          </select>
        </div>
        {backendAvailable && (
          <p className="concept-preferences__hint">{t('concept.preferences.graphics.backend_hint')}</p>
        )}
        <div className="concept-preferences__row">
          <label
            htmlFor="concept-preferences-graphics-msaa"
            className={`concept-preferences__label${msaaAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={msaaTitle}
          >
            {t('concept.preferences.graphics.multisample')}
          </label>
          <select
            id="concept-preferences-graphics-msaa"
            className="concept-preferences__select"
            aria-label={t('concept.preferences.graphics.multisample')}
            value={draft.msaaMode ?? ''}
            disabled={!msaaAvailable || busy}
            title={msaaTitle}
            onChange={event => onMsaaMode(event.target.value)}
          >
            {draft.msaaMode === null && (
              <option value="" disabled>{t('concept.preferences.unavailable')}</option>
            )}
            {MSAA_MODE_CHOICES.map(choice => (
              <option key={choice} value={choice}>{t(`options.msaaMode.${choice}`)}</option>
            ))}
          </select>
        </div>
        {msaaAvailable && (
          <p className="concept-preferences__hint">{t('options.help.msaaMode')}</p>
        )}
        <DisabledCheck t={t} id="concept-preferences-fast-feedback" labelKey="concept.preferences.graphics.fast_feedback" />
        <DisabledCheck t={t} id="concept-preferences-max-texture" labelKey="concept.preferences.graphics.max_texture" />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.graphics.capabilities')}</h3>
        <div className="concept-preferences__row">
          <button type="button" className="concept-preferences__button" title={unavailable(t)} disabled>
            {t('concept.preferences.graphics.engine_details')}
          </button>
          <button type="button" className="concept-preferences__button" title={unavailable(t)} disabled>
            {t('concept.preferences.graphics.show_log')}
          </button>
        </div>
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.graphics.engine')}</h3>
        <DisabledCheck t={t} type="radio" name="concept-preferences-engine" id="concept-preferences-engine-new" labelKey="concept.preferences.graphics.engine_new" />
        <DisabledCheck t={t} type="radio" name="concept-preferences-engine" id="concept-preferences-engine-classic" labelKey="concept.preferences.graphics.engine_classic" />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.graphics.gpu_selection')}</h3>
        <div
          className="concept-preferences__listbox"
          role="listbox"
          aria-label={t('concept.preferences.graphics.gpu_selection')}
          title={unavailable(t)}
        />
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.graphics.enhance')}</h3>
        <DisabledCheck t={t} id="concept-preferences-metalness" labelKey="concept.preferences.graphics.metalness" />
        <DisabledCheck t={t} id="concept-preferences-roughness" labelKey="concept.preferences.graphics.roughness" />
        <div className="concept-preferences__row">
          <input
            type="range"
            className="concept-preferences__slider"
            aria-label={t('concept.preferences.graphics.metalness')}
            title={unavailable(t)}
            disabled
          />
          <input
            type="range"
            className="concept-preferences__slider"
            aria-label={t('concept.preferences.graphics.roughness')}
            title={unavailable(t)}
            disabled
          />
        </div>
      </section>
    </div>
  );
}
