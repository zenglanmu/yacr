// The Materials Select tab's local search field, split out of the Select
// gallery so the panel keeps the query state while this module only draws the
// search box from explicit props. The query filters the painted
// tile grid by material name; it never changes the document, the selected
// material or a command. Escape clears a non-empty query without reaching the
// panel or the global shortcut layer, and an IME composition owns its keys.
import type { KeyboardEvent } from 'react';
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';

interface MaterialsSearchProps {
  readonly query: string;
  readonly onSearch: (text: string) => void;
}

/** An IME is composing (the key belongs to the input method, never to a clear). */
function composing(event: KeyboardEvent<Element>): boolean {
  return event.nativeEvent.isComposing || event.keyCode === 229;
}

/**
 * The local material search box. This module only renders the typed value and
 * forwards the user's intent; the query state and the filtering stay in the
 * panel.
 */
export function MaterialsSearch({ query, onSearch }: MaterialsSearchProps) {
  const { t } = useI18n();
  return (
    <div
      className="concept-materialsPanel__search"
      role="search"
      aria-label={t('concept.materials.search')}
    >
      <Icon name="search" size={13} />
      <input
        type="search"
        className="concept-materialsPanel__searchInput"
        value={query}
        placeholder={t('concept.materials.search')}
        aria-label={t('concept.materials.search')}
        autoComplete="off"
        spellCheck={false}
        onChange={event => onSearch(event.currentTarget.value)}
        onKeyDown={event => {
          if (composing(event)) return;
          if (event.defaultPrevented) return;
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
          className="concept-materialsPanel__searchClear"
          title={t('concept.materials.search_clear')}
          aria-label={t('concept.materials.search_clear')}
          onClick={() => onSearch('')}
        >
          <Icon name="close" size={11} />
        </button>
      ) : null}
    </div>
  );
}
