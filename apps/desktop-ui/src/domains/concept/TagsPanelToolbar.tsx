// The Concept Tags toolbar, split out of `ConceptTagsPanel.tsx`.
//
// The panel keeps the create/query state and the real store actions; this
// module only draws the add-tag button, the new-name field and the local
// search box from explicit props and forwards the user's intent through the
// supplied callbacks. It never touches the store, the shell or a command.
import type { KeyboardEvent } from 'react';
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';

interface TagsPanelToolbarProps {
  readonly busy: boolean;
  readonly createText: string;
  readonly query: string;
  readonly onCreateText: (text: string) => void;
  readonly onCreate: () => void;
  readonly onClearCreate: () => void;
  readonly onSearch: (text: string) => void;
}

/** An IME is composing (the key belongs to the input method, never to a commit). */
function composing(event: KeyboardEvent<Element>): boolean {
  return event.nativeEvent.isComposing || event.keyCode === 229;
}

/** The Tags toolbar: add button, new-name field and local search box. */
export function TagsPanelToolbar({
  busy,
  createText,
  query,
  onCreateText,
  onCreate,
  onClearCreate,
  onSearch,
}: TagsPanelToolbarProps) {
  const { t } = useI18n();
  return (
    <div className="concept-tags__toolbar" role="toolbar" aria-label={t('concept.tags.toolbar')}>
      <button
        type="button"
        className="concept-tags__add"
        aria-label={t('concept.tags.add')}
        title={t('concept.tags.add')}
        disabled={busy}
        onClick={onCreate}
      >
        <Icon name="plus" size={14} />
      </button>
      <input
        className="concept-tags__new"
        type="text"
        value={createText}
        placeholder={t('concept.tags.new_name')}
        aria-label={t('concept.tags.new_name')}
        readOnly={busy}
        onChange={event => { onCreateText(event.currentTarget.value); }}
        onKeyDown={event => {
          if (composing(event)) return;
          if (event.key === 'Enter') {
            event.preventDefault();
            onCreate();
          } else if (event.key === 'Escape') {
            event.stopPropagation();
            onClearCreate();
          }
        }}
      />
      <span className="concept-tags__search">
        <Icon name="search" size={13} />
        <input
          type="search"
          className="concept-tags__search-input"
          value={query}
          placeholder={t('concept.tags.search')}
          aria-label={t('concept.tags.search')}
          autoComplete="off"
          spellCheck={false}
          onChange={event => onSearch(event.currentTarget.value)}
          onKeyDown={event => {
            if (composing(event)) return;
            if (event.key === 'Escape' && query !== '') {
              event.preventDefault();
              event.stopPropagation();
              onSearch('');
            }
          }}
        />
        {query !== '' ? (
          <button
            type="button"
            className="concept-tags__search-clear"
            title={t('concept.tags.search_clear')}
            aria-label={t('concept.tags.search_clear')}
            onClick={() => onSearch('')}
          >
            <Icon name="close" size={11} />
          </button>
        ) : null}
      </span>
    </div>
  );
}
