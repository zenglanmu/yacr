// The Model Info sidebar: the fixed eleven-category tablist. It is display
// only; the window owns the tab refs, focus movement and category selection in
// the shared store and passes them down as props.
import type { KeyboardEvent } from 'react';
import type { Translator } from '../../i18n.ts';
import { CONCEPT_MODEL_INFO_CATEGORIES } from './model-info.ts';
import type { ConceptModelInfoCategoryId } from './model-info.ts';

export function ConceptModelInfoSidebar({
  t,
  active,
  registerTab,
  onSelect,
  onKeyDown,
}: {
  readonly t: Translator;
  readonly active: ConceptModelInfoCategoryId;
  readonly registerTab: (
    id: ConceptModelInfoCategoryId,
    node: HTMLButtonElement | null,
  ) => void;
  readonly onSelect: (id: ConceptModelInfoCategoryId) => void;
  readonly onKeyDown: (event: KeyboardEvent<HTMLButtonElement>, index: number) => void;
}) {
  return (
    <div
      className="concept-model-info__categories"
      role="tablist"
      aria-orientation="vertical"
      aria-label={t('concept.model_info.categories')}
    >
      {CONCEPT_MODEL_INFO_CATEGORIES.map((category, index) => {
        const selected = category.id === active;
        return (
          <button
            key={category.id}
            ref={node => registerTab(category.id, node)}
            type="button"
            role="tab"
            id={`concept-model-info-tab-${category.id}`}
            className={`concept-model-info__category${selected ? ' is-active' : ''}`}
            aria-selected={selected}
            aria-controls={`concept-model-info-panel-${category.id}`}
            tabIndex={selected ? 0 : -1}
            onClick={() => onSelect(category.id)}
            onKeyDown={event => onKeyDown(event, index)}
          >
            {t(category.labelKey)}
          </button>
        );
      })}
    </div>
  );
}
