// The Scenes panel header view, split out of `ConceptScenesPanel.tsx`: the
// error and problem alerts and the add-scene toolbar. It is display-only and
// receives every value and callback from the body, which owns all shared
// state, the read path and the command funnel.
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';

interface ScenesPanelHeaderProps {
  readonly errorReason: string | null;
  readonly problemText: string | null;
  readonly addDisabled: boolean;
  readonly unavailableTitle: string;
  readonly query: string;
  readonly onQueryChange: (query: string) => void;
  readonly onRetry: () => void;
  readonly onAdd: () => void;
}

/** The Scenes panel error/problem alerts and the add-scene toolbar. */
export function ScenesPanelHeader({
  errorReason,
  problemText,
  addDisabled,
  unavailableTitle,
  query,
  onQueryChange,
  onRetry,
  onAdd,
}: ScenesPanelHeaderProps) {
  const { t } = useI18n();
  return (
    <>
      {errorReason !== null ? (
        <div className="concept-scenespanel__message" role="alert">
          <span className="concept-scenespanel__message-text">
            {t('concept.scenes.error', { reason: errorReason })}
          </span>
          <button
            type="button"
            className="concept-scenespanel__retry"
            onClick={onRetry}
          >
            {t('concept.scenes.retry')}
          </button>
        </div>
      ) : null}
      {problemText !== null ? (
        <div className="concept-scenespanel__message" role="alert">
          <span className="concept-scenespanel__message-text">{problemText}</span>
        </div>
      ) : null}
      <div className="concept-scenespanel__toolbar">
        <button
          type="button"
          className="concept-scenespanel__tool"
          aria-label={t('concept.scenes.add')}
          title={addDisabled ? unavailableTitle : t('concept.scenes.add')}
          disabled={addDisabled}
          onClick={onAdd}
        >
          <Icon name="plus" size={14} />
        </button>
        <span
          className="concept-scenespanel__search"
          role="search"
          aria-label={t('concept.scenes.search')}
        >
          <Icon name="search" size={13} />
          <input
            type="search"
            className="concept-scenespanel__search-input"
            value={query}
            placeholder={t('concept.scenes.search')}
            aria-label={t('concept.scenes.search')}
            title={t('concept.scenes.search')}
            autoComplete="off"
            spellCheck={false}
            onChange={event => { onQueryChange(event.currentTarget.value); }}
            onKeyDown={event => {
              if (event.nativeEvent.isComposing || event.keyCode === 229) return;
              if (event.key === 'Escape' && query !== '') {
                event.preventDefault();
                event.stopPropagation();
                onQueryChange('');
              }
            }}
          />
          {query !== '' ? (
            <button
              type="button"
              className="concept-scenespanel__search-clear"
              title={t('concept.scenes.search_clear')}
              aria-label={t('concept.scenes.search_clear')}
              onClick={() => onQueryChange('')}
            >
              <Icon name="close" size={11} />
            </button>
          ) : null}
        </span>
      </div>
    </>
  );
}
