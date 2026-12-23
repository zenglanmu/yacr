// The Outliner actions, hints, alerts and group-name row, split out of
// `outliner-body.tsx` so the body keeps the row state and handlers. This
// module only renders the values and copy the body hands it: Zoom/Erase
// buttons, the neutral hint lines, the failure alerts, the search filter
// summary, the group-name field and the selection/read errors. No state,
// command, IPC, storage or stylesheet lives here.
import { useI18n } from '../../context.ts';

export interface OutlinerBodyHeaderProps {
  readonly zoomTitle: string;
  readonly zoomDisabled: boolean;
  readonly zoomToSelection: () => void;
  readonly eraseTitle: string;
  readonly eraseDisabled: boolean;
  readonly eraseSelection: () => void;
  readonly zoomError: string;
  readonly eraseError: string;
  readonly filtering: boolean;
  readonly showFilterSummary: boolean;
  readonly filterCount: number;
  readonly groupName: string;
  readonly onGroupNameChange: (value: string) => void;
  readonly groupDisabled: boolean;
  readonly groupSelected: () => void;
  readonly phase: 'ready' | 'loading' | 'error';
  readonly reason: string;
  readonly selectionError: string;
}

/**
 * The Outliner actions, hints, alerts and group-name row.
 *
 * The Zoom Selection and Erase buttons keep their real title/disabled/click
 * bindings; failures render the real failure sentence. The group field is
 * controlled by the body and the create button is enabled only when the body
 * reports a real selected id set, a command-ready name and GROUP admission.
 */
export function OutlinerBodyHeader({
  zoomTitle,
  zoomDisabled,
  zoomToSelection,
  eraseTitle,
  eraseDisabled,
  eraseSelection,
  zoomError,
  eraseError,
  filtering,
  showFilterSummary,
  filterCount,
  groupName,
  onGroupNameChange,
  groupDisabled,
  groupSelected,
  phase,
  reason,
  selectionError,
}: OutlinerBodyHeaderProps) {
  const { t } = useI18n();
  return (
    <>
      <div className="concept-outlinerpanel__actions">
        <button
          type="button"
          className="concept-panel__action"
          title={zoomTitle}
          disabled={zoomDisabled}
          onClick={zoomToSelection}
        >
          {t('concept.outliner.zoom_selection')}
        </button>
        <button
          type="button"
          className="concept-panel__action"
          title={eraseTitle}
          disabled={eraseDisabled}
          onClick={eraseSelection}
        >
          {t('concept.outliner.erase_selection')}
        </button>
      </div>
      <p className="concept-panel__hint">{t('concept.outliner.zoom_hint')}</p>
      <p className="concept-panel__hint">{t('concept.outliner.erase_hint')}</p>
      {zoomError !== '' ? (
        <p className="concept-panel__hint" role="alert">
          {t('concept.outliner.zoom_failed', { reason: zoomError })}
        </p>
      ) : null}
      {eraseError !== '' ? (
        <p className="concept-panel__hint" role="alert">
          {t('concept.outliner.erase_failed', { reason: eraseError })}
        </p>
      ) : null}
      <p className="concept-panel__hint">{t('concept.outliner.hint')}</p>
      <p className="concept-panel__hint">{t('concept.outliner.rename_f2_hint')}</p>
      <p className="concept-panel__hint">{t('concept.outliner.delete_hint')}</p>
      {filtering ? (
        <p className="concept-panel__hint">{t('concept.outliner.filter_paused')}</p>
      ) : (
        <p className="concept-panel__hint">{t('concept.outliner.regroup_hint')}</p>
      )}
      {showFilterSummary ? (
        <p className="concept-outlinerpanel__summary" role="status">
          {t('concept.outliner.filter_summary', { count: filterCount })}
        </p>
      ) : null}
      <div className="concept-scenes__save">
        <input
          type="text"
          className="concept-scenes__name"
          value={groupName}
          placeholder={t('concept.outliner.group_name')}
          aria-label={t('concept.outliner.group_name')}
          onChange={event => onGroupNameChange(event.currentTarget.value)}
        />
        <button
          type="button"
          className="concept-panel__action"
          disabled={groupDisabled}
          onClick={groupSelected}
        >
          {t('concept.outliner.group_selected')}
        </button>
      </div>
      {phase === 'error' ? (
        <p className="concept-panel__hint" role="alert">
          {t('concept.outliner.error', { reason })}
        </p>
      ) : null}
      {selectionError !== '' ? (
        <p className="concept-panel__hint" role="alert">
          {t('concept.outliner.selection_failed', { reason: selectionError })}
        </p>
      ) : null}
    </>
  );
}
