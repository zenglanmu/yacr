// The Model Info > Text page: the drawing's real text-style rows listed
// read-only, with a current badge only when the host's real session token
// (`currentProperties.textStyle`) names a row. A current token outside the
// list is shown as text, never as a fabricated row. The screen/leader font and
// color controls have no backing store (disabled with a neutral title).
import type { ReactNode } from 'react';
import { useShell } from '../../context.ts';
import type { Translator } from '../../i18n.ts';
import { modelInfoTextStyles } from './model-info-styles.ts';

function TextGroup({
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

function DisabledButton({
  labelKey,
  t,
}: {
  readonly labelKey: string;
  readonly t: Translator;
}) {
  return (
    <button
      type="button"
      className="concept-model-info__button"
      title={t('concept.model_info.unavailable')}
      disabled
    >
      {t(labelKey)}
    </button>
  );
}

export function ConceptModelInfoTextPage({ t }: { readonly t: Translator }) {
  const shell = useShell();
  const status = shell.status;
  const view = modelInfoTextStyles({
    documentLabel: status?.documentLabel ?? null,
    loading: status?.loading === true,
    textStyles: status?.textStyles,
    currentStyle: status?.currentProperties?.textStyle,
  });
  const unavailable = t('concept.model_info.unavailable');
  const message =
    view.state === 'loading'
      ? t('concept.model_info.text.loading')
      : view.state === 'no-document'
        ? t('concept.model_info.text.no_document')
        : view.state === 'unavailable'
          ? t('concept.model_info.text.unavailable')
          : view.state === 'empty'
            ? t('concept.model_info.text.empty')
            : null;

  return (
    <>
      {message !== null ? <p className="concept-model-info__empty">{message}</p> : null}
      <TextGroup titleKey="concept.model_info.text.styles_group" t={t}>
        {view.state === 'rows' ? (
          <>
            <p className="concept-model-info__styles-total">
              {t('concept.model_info.text.total', { count: view.total })}
            </p>
            <ul
              className="concept-model-info__styles-list"
              aria-label={t('concept.model_info.text.list_label')}
            >
              {view.rows.map(row => (
                <li
                  key={row.id}
                  className="concept-model-info__styles-row"
                  title={t('concept.model_info.read_only')}
                >
                  <div className="concept-model-info__styles-head">
                    <span className="concept-model-info__styles-name">
                      {row.name ?? t('concept.model_info.text.unnamed')}
                    </span>
                    <span className="concept-model-info__styles-badges">
                      {row.current ? (
                        <span className="concept-model-info__styles-badge is-current">
                          {t('concept.model_info.text.current')}
                        </span>
                      ) : null}
                      {row.inUse === null ? null : (
                        <span
                          className={`concept-model-info__styles-badge${row.inUse ? '' : ' is-muted'}`}
                        >
                          {t(
                            row.inUse
                              ? 'concept.model_info.text.in_use'
                              : 'concept.model_info.text.unused',
                          )}
                        </span>
                      )}
                    </span>
                  </div>
                  <dl className="concept-model-info__styles-fields">
                    {row.fields.map(field => (
                      <div
                        key={field.id}
                        className={`concept-model-info__styles-field${field.available ? '' : ' is-unavailable'}`}
                      >
                        <dt>{t(field.labelKey)}</dt>
                        <dd>
                          {field.available
                            ? field.valueKey !== undefined
                              ? t(field.valueKey)
                              : field.value ?? ''
                            : unavailable}
                        </dd>
                      </div>
                    ))}
                  </dl>
                </li>
              ))}
            </ul>
            {view.currentStyle !== null && !view.currentStyleListed ? (
              <p className="concept-model-info__styles-note">
                {t('concept.model_info.text.current_style', { name: view.currentStyle })}
              </p>
            ) : null}
            <p className="concept-model-info__styles-note">
              {t('concept.model_info.text.read_only')}
            </p>
          </>
        ) : null}
      </TextGroup>
      <TextGroup titleKey="concept.model_info.text.screen" t={t}>
        <div className="concept-model-info__button-row">
          <DisabledButton labelKey="concept.model_info.text.fonts" t={t} />
          <DisabledButton labelKey="concept.model_info.text.color" t={t} />
        </div>
      </TextGroup>
      <TextGroup titleKey="concept.model_info.text.leader" t={t}>
        <div className="concept-model-info__button-row">
          <DisabledButton labelKey="concept.model_info.text.fonts" t={t} />
          <DisabledButton labelKey="concept.model_info.text.color" t={t} />
        </div>
      </TextGroup>
    </>
  );
}
