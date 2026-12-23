// The Outliner search and bulk expand/collapse toolbar, split out of
// `outliner-body.tsx` so the body keeps the row state and handlers. This module
// only renders the controlled search field and the two bulk buttons; every
// value and callback comes from the body and no state, command, IPC or storage
// lives here.
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';

export interface OutlinerToolbarProps {
  readonly query: string;
  readonly onQueryChange: (value: string) => void;
  readonly canExpandOrCollapse: boolean;
  readonly expandAllTitle: string;
  readonly collapseAllTitle: string;
  readonly expandAll: () => void;
  readonly collapseAll: () => void;
}

/**
 * The search field and the real expand-all/collapse-all controls.
 *
 * The field is a local view over the real rows: Escape clears a non-empty
 * query through the same callback as typing. The bulk buttons change only the
 * body's local collapse set and never touch selection, visibility or the
 * command channel.
 */
export function OutlinerToolbar({
  query,
  onQueryChange,
  canExpandOrCollapse,
  expandAllTitle,
  collapseAllTitle,
  expandAll,
  collapseAll,
}: OutlinerToolbarProps) {
  const { t } = useI18n();
  return (
    <div className="concept-outlinerpanel__toolbar">
      <div className="concept-outlinerpanel__search">
        <Icon name="search" size={14} className="concept-outlinerpanel__search-icon" />
        <input
          type="search"
          className="concept-outlinerpanel__search-input"
          value={query}
          placeholder={t('concept.outliner.search_placeholder')}
          aria-label={t('concept.outliner.search_label')}
          onChange={event => onQueryChange(event.currentTarget.value)}
          onKeyDown={event => {
            if (event.key === 'Escape' && query !== '') {
              event.preventDefault();
              onQueryChange('');
            }
          }}
        />
      </div>
      <button
        type="button"
        className="concept-outlinerpanel__viewbtn"
        aria-label={t('concept.outliner.expand_all')}
        title={expandAllTitle}
        disabled={!canExpandOrCollapse}
        onClick={expandAll}
      >
        <Icon name="plus" size={12} />
      </button>
      <button
        type="button"
        className="concept-outlinerpanel__viewbtn"
        aria-label={t('concept.outliner.collapse_all')}
        title={collapseAllTitle}
        disabled={!canExpandOrCollapse}
        onClick={collapseAll}
      >
        <Icon name="minus" size={12} />
      </button>
    </div>
  );
}
