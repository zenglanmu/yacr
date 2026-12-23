// The Concept Tags list column header, split out of `ConceptTagsPanel.tsx`.
//
// The panel keeps the table, the rows and the list state; this module only
// draws the four column headers from the shared catalog copy. It never touches
// the store, the shell, a form transition or a command.
import { useI18n } from '../../context.ts';

/** The list column header: eye, name, dashes and actions. */
export function TagsPanelTableHead() {
  const { t } = useI18n();
  return (
    <div className="concept-tags__head" role="row">
      <span role="columnheader" className="concept-tags__head-eye" aria-label={t('concept.tags.col_visible')} />
      <span role="columnheader" className="concept-tags__head-name">{t('concept.tags.col_name')}</span>
      <span role="columnheader" className="concept-tags__head-dashes">{t('concept.tags.col_dashes')}</span>
      <span role="columnheader" className="concept-tags__head-actions" aria-label={t('concept.tags.col_actions')} />
    </div>
  );
}
