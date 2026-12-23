// The Materials tray footer actions, split out of `MaterialsPanel.tsx` so the
// panel keeps the command gate and the command dispatch while this module only
// draws the browser and report buttons from explicit props.
import { useI18n } from '../../context.ts';

interface MaterialsPanelActionsProps {
  readonly canReadReport: boolean;
  readonly onOpenBrowser: () => void;
  readonly onReport: () => void;
}

/**
 * The shared browser/report actions below the Select/Edit tab body. Each click
 * forwards to the body, which opens the browser or dispatches `MATERIALS`.
 */
export function MaterialsPanelActions({
  canReadReport,
  onOpenBrowser,
  onReport,
}: MaterialsPanelActionsProps) {
  const { t } = useI18n();
  return (
    <div className="concept-materialsPanel__actions">
      <button
        type="button"
        className="concept-panel__action"
        onClick={() => onOpenBrowser()}
      >
        {t('concept.materials.browser')}
      </button>
      <button
        type="button"
        className="concept-panel__action"
        disabled={!canReadReport}
        onClick={() => onReport()}
      >
        {t('concept.materials.report')}
      </button>
    </div>
  );
}
