// Read-only Model Info pages without a backing store: Animation,
// Classifications and Geo-location. Every control stays disabled with a
// neutral title until the host exposes a real store and command.
import { Icon } from '../../icons.tsx';
import type { Translator } from '../../i18n.ts';
import {
  DisabledButton,
  DisabledCheck,
  DisabledSpinbox,
  Group,
} from './ConceptModelInfoControls.tsx';

export function AnimationPage({ t }: { readonly t: Translator }) {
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
          <DisabledSpinbox labelKey="concept.model_info.animation.scene_delay" t={t} />
          <span className="concept-model-info__unit">{t('concept.model_info.animation.seconds')}</span>
        </div>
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
