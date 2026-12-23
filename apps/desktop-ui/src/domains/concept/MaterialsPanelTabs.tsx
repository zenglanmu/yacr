// The Materials tray Select/Edit tabs, split out of `MaterialsPanel.tsx` so
// the panel keeps the active tab, the draft reset and every handler while this
// module only draws the two tabs from explicit props.
import { useI18n } from '../../context.ts';

interface MaterialsPanelTabsProps {
  readonly tab: 'select' | 'edit';
  readonly onSwitchTab: (tab: 'select' | 'edit') => void;
}

/**
 * The Select/Edit tab strip. A click forwards the requested tab to the body,
 * which updates the active tab and drops any Edit draft when it changes.
 */
export function MaterialsPanelTabs({ tab, onSwitchTab }: MaterialsPanelTabsProps) {
  const { t } = useI18n();
  return (
    <div className="concept-materialsPanel__tabs" role="tablist" aria-label={t('concept.panel.materials')}>
      <button
        type="button"
        role="tab"
        aria-selected={tab === 'select'}
        className="concept-materialsPanel__tab"
        onClick={() => onSwitchTab('select')}
      >
        {t('concept.materials.select')}
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={tab === 'edit'}
        className="concept-materialsPanel__tab"
        onClick={() => onSwitchTab('edit')}
      >
        {t('concept.materials.edit')}
      </button>
    </div>
  );
}
