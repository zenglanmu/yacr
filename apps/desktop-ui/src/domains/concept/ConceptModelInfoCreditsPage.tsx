// The Model Info > Credits page: the document's real stored author string,
// rendered verbatim and read-only. The claim action has no backing store and
// stays disabled with a neutral title. The dialog resolves the view from the
// host status and passes it down; this page owns no state or shell access.
import type { Translator } from '../../i18n.ts';
import type { ModelInfoCreditsView } from './model-info-credits.ts';
import { DisabledButton, Group } from './ConceptModelInfoControls.tsx';

export function ConceptModelInfoCreditsPage({
  t,
  view,
}: {
  readonly t: Translator;
  readonly view: ModelInfoCreditsView;
}) {
  const message =
    view.state === 'loading'
      ? t('concept.model_info.credits.loading')
      : view.state === 'no-document'
        ? t('concept.model_info.credits.no_document')
        : view.state === 'empty'
          ? t('concept.model_info.credits.empty')
          : null;
  return (
    <>
      <Group titleKey="concept.model_info.credits.model_credit" t={t}>
        <div className="concept-model-info__button-row">
          <DisabledButton labelKey="concept.model_info.credits.claim" t={t} />
        </div>
      </Group>
      <Group titleKey="concept.model_info.credits.authors" t={t}>
        {view.state === 'author' && view.author !== null ? (
          <ul
            className="concept-model-info__list concept-model-info__credits-list"
            aria-label={t('concept.model_info.credits.authors')}
          >
            <li
              className="concept-model-info__credits-author"
              title={t('concept.model_info.read_only')}
            >
              {view.author}
            </li>
          </ul>
        ) : message !== null ? (
          <p className="concept-model-info__empty">{message}</p>
        ) : null}
      </Group>
    </>
  );
}
