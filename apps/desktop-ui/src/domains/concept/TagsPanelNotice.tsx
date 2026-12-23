// The Concept Tags notice, list-state and current-line views, split out of
// `ConceptTagsPanel.tsx`.
//
// The panel keeps the store state, the message selection and every state
// transition; these views only draw the refusal line, the honest list states
// and the current-tag footer from explicit props. They never touch the store,
// the shell, a form transition or a command.
import { useI18n } from '../../context.ts';
import type { ConceptTagsEmpty } from './tags.ts';

interface TagsPanelNoticeProps {
  readonly message: string | null;
  readonly reason: string | null;
}

/** The one refusal line above the list; nothing is drawn without a message. */
export function TagsPanelNotice({ message, reason }: TagsPanelNoticeProps) {
  if (message === null) return null;
  return (
    <p className="concept-tags__message" role="alert" title={reason ?? undefined}>
      {message}
    </p>
  );
}

interface TagsPanelEmptyStatesProps {
  readonly empty: ConceptTagsEmpty;
  readonly noMatches: boolean;
  readonly trimmedQuery: string;
}

/** The honest list states: first read, waiting, empty and no search matches. */
export function TagsPanelEmptyStates({ empty, noMatches, trimmedQuery }: TagsPanelEmptyStatesProps) {
  const { t } = useI18n();
  return (
    <>
      {empty === 'loading' ? (
        <p className="concept-tags__state">{t('concept.tags.loading')}</p>
      ) : null}
      {empty === 'waiting' ? (
        <p className="concept-tags__state">{t('host.poll_not_ready')}</p>
      ) : null}
      {empty === 'empty' ? (
        <p className="concept-tags__state">{t('concept.tags.empty')}</p>
      ) : null}
      {noMatches ? (
        <p className="concept-tags__state" role="status">
          {t('concept.tags.search_empty', { query: trimmedQuery })}
        </p>
      ) : null}
    </>
  );
}

interface TagsPanelCurrentLineProps {
  readonly current: string | null;
}

/** The footer line naming the host's current tag. */
export function TagsPanelCurrentLine({ current }: TagsPanelCurrentLineProps) {
  const { t } = useI18n();
  return (
    <p className="concept-tags__current-line">
      {t('concept.tags.current_line', { name: current ?? t('concept.tags.no_current') })}
    </p>
  );
}
