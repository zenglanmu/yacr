// The BIM panel's component table rows (and its first-read skeleton bars), split
// out of `BimPanel.tsx` so that file stays under the code-file ceiling. One row is
// a real button so `Tab` reaches every row and `Enter` selects; the field pairs and
// tags are pure projection of the host's row view.
import React from 'react';
import { Icon } from '../icons.tsx';
import { useI18n } from '../context.ts';
import { BIM_UNSET_KEY } from '../bim/bim-view.ts';
import type { BimRowView } from '../bim/bim-view.ts';

/** The skeleton's row bars. */
export const SKELETON_ROWS = [0, 1, 2, 3];

/** One labelled field pair in a row's context column. */
function RowField({ label, value }: { readonly label: string; readonly value: BimRowView['level'] }) {
  const { t } = useI18n();
  return (
    <span className="bim__pair">
      <span className="bim__pair-label">{label}</span>
      <span className={['bim__pair-value', value.unset ? 'is-unset' : ''].filter(Boolean).join(' ')}>
        {value.unset ? t(BIM_UNSET_KEY) : value.value}
      </span>
    </span>
  );
}

/** One component row: a real button, so Tab reaches every row and Enter selects. */
export function ComponentRow({
  row,
  view,
  onSelect,
}: {
  readonly row: { readonly entityIds: readonly number[] };
  readonly view: BimRowView;
  readonly onSelect: () => void;
}) {
  const { t } = useI18n();
  const unset = t(BIM_UNSET_KEY);
  const title = view.name.unset ? t('bim.row.select_hint') : `${view.name.value} — ${t('bim.row.select_hint')}`;
  const hasTags = view.evidence.raw !== null || row.entityIds.length > 1 || view.properties.length > 0;
  return (
    <li className="bim__item">
      <button
        type="button"
        className="bim__row"
        title={title}
        aria-disabled={view.selectable ? undefined : true}
        onClick={() => { if (view.selectable) onSelect(); }}
      >
        <span className="bim__row-main">
          <span className={['bim__category', view.category.unset ? 'is-unset' : ''].filter(Boolean).join(' ')}>
            {view.category.unset ? unset : view.category.value}
          </span>
          <span className={['bim__name', view.name.unset ? 'is-unset' : ''].filter(Boolean).join(' ')}>
            {view.name.unset ? unset : view.name.value}
          </span>
        </span>
        <span className="bim__row-context">
          <RowField label={t('bim.field.level')} value={view.level} />
          <RowField label={t('bim.field.type')} value={view.type} />
          <RowField label={t('bim.field.material')} value={view.material} />
        </span>
        {hasTags ? (
          <span className="bim__row-tags">
            {view.evidence.raw === null ? null : (
              <span className={['bim__tag', view.evidence.key ? 'is-evidence' : 'is-raw'].filter(Boolean).join(' ')}>
                {view.evidence.key ? t(view.evidence.key) : view.evidence.raw}
              </span>
            )}
            {row.entityIds.length > 1 ? (
              <span className="bim__tag is-parts" title={t('bim.row.parts_hint', { count: view.entityCount })}>
                {t('bim.row.parts', { count: view.entityCount })}
              </span>
            ) : null}
            {view.properties.length > 0 ? (
              <span className="bim__tag is-props" title={view.properties.join('\n')}>
                <Icon name="properties" size={11} />
                <span>{view.properties.join(' · ')}</span>
              </span>
            ) : null}
          </span>
        ) : null}
      </button>
    </li>
  );
}
