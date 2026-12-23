// The Model Info > Rendering page: the real host display fields listed
// read-only, including the read-only MSAA state and its real token. The dialog
// resolves the view from the host status and passes it down; this page owns no
// state and never reaches the shell or a command funnel.
import type { Translator } from '../../i18n.ts';
import type { ModelInfoRenderingView } from './model-info-rendering.ts';
import { DisabledCheck, Group } from './ConceptModelInfoControls.tsx';

export function ConceptModelInfoRenderingPage({
  t,
  view,
}: {
  readonly t: Translator;
  readonly view: ModelInfoRenderingView;
}) {
  const message =
    view.state === 'loading'
      ? t('concept.model_info.rendering.loading')
      : view.state === 'no-document'
        ? t('concept.model_info.rendering.no_document')
        : null;
  return (
    <>
      {message !== null ? <p className="concept-model-info__empty">{message}</p> : null}
      <Group titleKey="concept.model_info.rendering.current_group" t={t}>
        {view.rows.map(row => (
          <div
            key={row.id}
            className="concept-model-info__field concept-model-info__rendering-row"
            title={t(
              row.available
                ? 'concept.model_info.read_only'
                : 'concept.model_info.unavailable',
            )}
          >
            <span className="concept-model-info__field-label">{t(row.labelKey)}</span>
            <span
              className={`concept-model-info__value${row.available ? '' : ' is-unavailable'}`}
            >
              {row.swatch !== undefined ? (
                <span
                  className="concept-model-info__swatch"
                  style={{ background: row.swatch }}
                  aria-hidden="true"
                />
              ) : null}
              {row.available
                ? row.valueKey !== undefined
                  ? t(row.valueKey)
                  : row.value ?? ''
                : t('concept.model_info.unavailable')}
            </span>
          </div>
        ))}
      </Group>
      <Group titleKey="concept.model_info.rendering.group" t={t}>
        <DisabledCheck
          labelKey="concept.model_info.rendering.anti_aliased"
          checked={view.antiAliased.checked === true}
          valueKey={view.antiAliased.available
            ? view.antiAliased.valueKey
            : 'concept.model_info.unavailable'}
          titleKey={view.antiAliased.available
            ? 'options.help.msaaMode'
            : 'concept.model_info.unavailable'}
          unavailable={!view.antiAliased.available}
          t={t}
        />
      </Group>
    </>
  );
}
