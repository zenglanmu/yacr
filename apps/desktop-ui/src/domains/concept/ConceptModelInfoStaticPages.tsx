// Model Info pages: Animation's Scene Delay edits the same local playback
// interval as the Scenes panel, while Scene Transitions, Classifications and
// Geo-location stay disabled with a neutral title until a real store and
// command exist for them.
import { Icon } from '../../icons.tsx';
import type { Translator } from '../../i18n.ts';
import {
  DisabledButton,
  DisabledCheck,
  DisabledSpinbox,
  Group,
} from './ConceptModelInfoControls.tsx';
import { useScenePlayInterval } from './ScenePlayInterval.tsx';
import {
  MAX_SCENE_PLAY_DELAY_MS,
  MIN_SCENE_PLAY_DELAY_MS,
  SCENE_PLAY_DELAY_STEP_MS,
} from './scene-play-delay.ts';

export function AnimationPage({ t }: { readonly t: Translator }) {
  const {
    draft,
    error,
    onChange,
    onBlur,
    onKeyDown,
    onReset,
  } = useScenePlayInterval();
  return (
    <>
      <Group titleKey="concept.model_info.animation.scene_transitions" t={t}>
        <DisabledCheck labelKey="concept.model_info.animation.enable_scene_transitions" t={t} />
        <div className="concept-model-info__row">
          <DisabledSpinbox labelKey="concept.model_info.animation.scene_transitions" t={t} />
          <span className="concept-model-info__unit">{t('concept.model_info.animation.seconds')}</span>
        </div>
      </Group>
      <Group titleKey="concept.model_info.animation.scene_delay" t={t}>
        <div className="concept-model-info__row">
          <input
            id="concept-model-info-animation-scene-delay"
            type="number"
            className="concept-model-info__input concept-model-info__scene-delay-input"
            min={MIN_SCENE_PLAY_DELAY_MS / 1000}
            max={MAX_SCENE_PLAY_DELAY_MS / 1000}
            step={SCENE_PLAY_DELAY_STEP_MS / 1000}
            value={draft}
            aria-label={t('concept.model_info.animation.scene_delay')}
            aria-describedby="concept-model-info-animation-scene-delay-hint"
            aria-invalid={error ? true : undefined}
            title={t('concept.model_info.animation.scene_delay_hint')}
            onChange={event => { onChange(event.currentTarget.value); }}
            onBlur={onBlur}
            onKeyDown={onKeyDown}
          />
          <span className="concept-model-info__unit">{t('concept.model_info.animation.seconds')}</span>
          <button
            type="button"
            className="concept-model-info__button concept-model-info__button--compact"
            title={t('concept.model_info.animation.scene_delay_reset_hint')}
            onClick={onReset}
          >
            {t('concept.model_info.animation.scene_delay_reset')}
          </button>
        </div>
        <p
          id="concept-model-info-animation-scene-delay-hint"
          className="concept-model-info__hint concept-model-info__scene-delay-hint"
        >
          {t('concept.model_info.animation.scene_delay_hint')}
        </p>
        {error ? (
          <p
            className="concept-model-info__error concept-model-info__scene-delay-error"
            role="alert"
          >
            {t('concept.model_info.animation.scene_delay_invalid')}
          </p>
        ) : null}
      </Group>
    </>
  );
}

export function ClassificationsPage({ t }: { readonly t: Translator }) {
  return (
    <Group titleKey="concept.model_info.classifications.group" t={t}>
      <div className="concept-model-info__row concept-model-info__row--stacked">
        <ul
          className="concept-model-info__list"
          aria-label={t('concept.model_info.classifications.list_label')}
          title={t('concept.model_info.unavailable')}
        >
          <li className="concept-model-info__list-item is-disabled">
            {t('concept.model_info.unavailable')}
          </li>
        </ul>
      </div>
      <div className="concept-model-info__button-row">
        <DisabledButton labelKey="concept.model_info.classifications.import" t={t} />
      </div>
    </Group>
  );
}

export function GeoPage({ t }: { readonly t: Translator }) {
  return (
    <>
      <Group titleKey="concept.model_info.geo.group" t={t}>
        <div className="concept-model-info__geo">
          <span className="concept-model-info__geo-icon" aria-hidden="true">
            <Icon name="pin" size={18} />
          </span>
          <span>{t('concept.model_info.geo.unavailable')}</span>
        </div>
        <div className="concept-model-info__button-row">
          <DisabledButton labelKey="concept.model_info.geo.add_location" t={t} />
        </div>
      </Group>
      <div className="concept-model-info__advanced">
        <h3 className="concept-model-info__advanced-title">
          {t('concept.model_info.geo.advanced')}
        </h3>
        <DisabledButton labelKey="concept.model_info.geo.set_manual" t={t} />
      </div>
    </>
  );
}
