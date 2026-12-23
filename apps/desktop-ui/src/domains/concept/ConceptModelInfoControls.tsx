// Shared Model Info display primitives: a titled group section and the
// neutral disabled controls used by pages without a backing store or command.
// They own no state and never reach the shell or a command funnel.
import type { ReactNode } from 'react';
import type { Translator } from '../../i18n.ts';

export function Group({
  titleKey,
  t,
  children,
}: {
  readonly titleKey: string;
  readonly t: Translator;
  readonly children: ReactNode;
}) {
  return (
    <section className="concept-model-info__group" aria-label={t(titleKey)}>
      <h3 className="concept-model-info__group-title">{t(titleKey)}</h3>
      {children}
    </section>
  );
}

export function DisabledCheck({
  labelKey,
  t,
  checked,
  valueKey,
  titleKey = 'concept.model_info.unavailable',
  unavailable,
}: {
  readonly labelKey: string;
  readonly t: Translator;
  readonly checked?: boolean;
  readonly valueKey?: string;
  readonly titleKey?: string;
  readonly unavailable?: boolean;
}) {
  const title = t(titleKey);
  return (
    <label className="concept-model-info__check is-disabled" title={title}>
      <input type="checkbox" checked={checked === true} readOnly disabled />
      <span>{t(labelKey)}</span>
      {valueKey !== undefined ? (
        <span
          className={`concept-model-info__value${unavailable === true ? ' is-unavailable' : ''}`}
        >
          {t(valueKey)}
        </span>
      ) : null}
    </label>
  );
}

export function DisabledSpinbox({
  labelKey,
  t,
}: {
  readonly labelKey: string;
  readonly t: Translator;
}) {
  const title = t('concept.model_info.unavailable');
  return (
    <span className="concept-model-info__spinbox" title={title}>
      <input
        type="text"
        className="concept-model-info__spin"
        value=""
        readOnly
        disabled
        aria-label={t(labelKey)}
      />
      <span className="concept-model-info__spin-buttons" aria-hidden="true">
        <span />
        <span />
      </span>
    </span>
  );
}

export function DisabledButton({
  labelKey,
  t,
  className,
}: {
  readonly labelKey: string;
  readonly t: Translator;
  readonly className?: string;
}) {
  return (
    <button
      type="button"
      className={className ?? 'concept-model-info__button'}
      title={t('concept.model_info.unavailable')}
      disabled
    >
      {t(labelKey)}
    </button>
  );
}
