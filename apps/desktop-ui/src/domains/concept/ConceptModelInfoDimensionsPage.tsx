// The Model Info > Dimensions page: the drawing's real dimension-style rows
// listed read-only, followed by the font, leader and alignment controls that
// have no backing store (disabled with a neutral title).
import type { ReactNode } from 'react';
import { useShell } from '../../context.ts';
import type { Translator } from '../../i18n.ts';
import { modelInfoDimStyles } from './model-info-styles.ts';

function DimensionsGroup({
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

export function ConceptModelInfoDimensionsPage({ t }: { readonly t: Translator }) {
  const shell = useShell();
  const status = shell.status;
  const view = modelInfoDimStyles({
    documentLabel: status?.documentLabel ?? null,
    loading: status?.loading === true,
    dimStyles: status?.dimStyles,
  });
  const unavailable = t('concept.model_info.unavailable');
  const message =
    view.state === 'loading'
      ? t('concept.model_info.dimensions.loading')
      : view.state === 'no-document'
        ? t('concept.model_info.dimensions.no_document')
        : view.state === 'unavailable'
          ? t('concept.model_info.dimensions.unavailable')
          : view.state === 'empty'
            ? t('concept.model_info.dimensions.empty')
            : null;

  return (
    <>
      {message !== null ? <p className="concept-model-info__empty">{message}</p> : null}
      <DimensionsGroup titleKey="concept.model_info.dimensions.styles_group" t={t}>
        {view.state === 'rows' ? (
          <>
            <p className="concept-model-info__styles-total">
              {t('concept.model_info.dimensions.total', { count: view.total })}
            </p>
            <ul
              className="concept-model-info__styles-list"
              aria-label={t('concept.model_info.dimensions.list_label')}
            >
              {view.rows.map(row => (
                <li
                  key={row.id}
                  className="concept-model-info__styles-row"
                  title={t('concept.model_info.read_only')}
                >
                  <div className="concept-model-info__styles-head">
                    <span className="concept-model-info__styles-name">
                      {row.name ?? t('concept.model_info.dimensions.unnamed')}
                    </span>
                    <span className="concept-model-info__styles-badges">
                      {row.current ? (
                        <span className="concept-model-info__styles-badge">
                          {t('concept.model_info.dimensions.current')}
                        </span>
                      ) : null}
                      {row.inUse === null ? null : (
                        <span
                          className={`concept-model-info__styles-badge${row.inUse ? '' : ' is-muted'}`}
                        >
                          {t(
                            row.inUse
                              ? 'concept.model_info.dimensions.in_use'
                              : 'concept.model_info.dimensions.unused',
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
            <p className="concept-model-info__styles-note">
              {t('concept.model_info.dimensions.read_only')}
            </p>
          </>
        ) : null}
      </DimensionsGroup>
      <DimensionsGroup titleKey="concept.model_info.dimensions.font" t={t}>
        <div className="concept-model-info__button-row">
          <DisabledButton labelKey="concept.model_info.dimensions.fonts" t={t} />
          <DisabledButton labelKey="concept.model_info.dimensions.color" t={t} />
        </div>
      </DimensionsGroup>
      <DimensionsGroup titleKey="concept.model_info.dimensions.leader" t={t}>
        <div className="concept-model-info__field">
          <span className="concept-model-info__field-label">
            {t('concept.model_info.dimensions.leader')}
          </span>
          <input
            type="text"
            className="concept-model-info__input"
            value=""
            readOnly
            disabled
            title={unavailable}
            aria-label={t('concept.model_info.dimensions.leader')}
          />
        </div>
      </DimensionsGroup>
      <DimensionsGroup titleKey="concept.model_info.dimensions.alignment" t={t}>
        <fieldset className="concept-model-info__radio-group" disabled>
          <label className="concept-model-info__radio" title={unavailable}>
            <input type="radio" name="concept-model-info-dimension-alignment" disabled />
            <span>{t('concept.model_info.dimensions.align_screen')}</span>
          </label>
          <label className="concept-model-info__radio" title={unavailable}>
            <input type="radio" name="concept-model-info-dimension-alignment" disabled />
            <span>{t('concept.model_info.dimensions.align_dimension')}</span>
          </label>
        </fieldset>
      </DimensionsGroup>
    </>
  );
}
