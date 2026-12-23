// The Manage Trays dock controls, split out of `ManageTraysDialog.tsx`: the
// selected named tray's window-visibility checkbox and its dock radiogroup,
// or the Default Tray's own dock radiogroup. The window keeps the selected
// tray, the live Default Tray dock getter and every store write; this view
// only renders the values and callbacks it is handed.
import { useI18n } from '../../context.ts';
import type {
  ConceptDefaultTrayDock,
  ConceptTray,
  ConceptTrayDock,
} from './tray-layout.ts';

interface ManageTraysDockProps {
  readonly selectedCustom: ConceptTray | undefined;
  readonly defaultDock: ConceptDefaultTrayDock;
  readonly onSetVisible: (visible: boolean) => void;
  readonly onSetDock: (dock: ConceptTrayDock) => void;
  readonly onSetDefaultDock: (dock: ConceptDefaultTrayDock) => void;
}

/** The visibility and dock controls of the selected tray. */
export function ManageTraysDock({
  selectedCustom,
  defaultDock,
  onSetVisible,
  onSetDock,
  onSetDefaultDock,
}: ManageTraysDockProps) {
  const { t } = useI18n();
  return selectedCustom !== undefined ? (
    <>
      <label className="concept-manage-trays__row concept-manage-trays__window-row">
        <input
          type="checkbox"
          className="concept-manage-trays__check"
          checked={selectedCustom.visible}
          onChange={event => onSetVisible(event.target.checked)}
        />
        <span className="concept-manage-trays__row-label">
          {t('concept.trays.show_tray')}
        </span>
      </label>
      <div
        className="concept-manage-trays__dock"
        role="radiogroup"
        aria-label={t('concept.trays.dock_label')}
      >
        <span className="concept-manage-trays__label">
          {t('concept.trays.dock_label')}
        </span>
        <div className="concept-manage-trays__dock-options">
          {([
            { dock: 'left', labelKey: 'concept.trays.dock_left' },
            { dock: 'right', labelKey: 'concept.trays.dock_right' },
            { dock: null, labelKey: 'concept.trays.dock_float' },
          ] as const).map(entry => (
            <button
              key={entry.dock ?? 'float'}
              type="button"
              role="radio"
              aria-checked={selectedCustom.dock === entry.dock}
              className="concept-manage-trays__dock-option"
              onClick={() => onSetDock(entry.dock)}
            >
              {t(entry.labelKey)}
            </button>
          ))}
        </div>
      </div>
    </>
  ) : (
    <div
      className="concept-manage-trays__dock concept-manage-trays__dock--default"
      role="radiogroup"
      aria-label={t('concept.trays.dock_label')}
      data-manage-trays-dock="default"
    >
      <span className="concept-manage-trays__label">
        {t('concept.trays.dock_label')}
      </span>
      <div className="concept-manage-trays__dock-options">
        {([
          { dock: 'left', labelKey: 'concept.trays.dock_left' },
          { dock: 'right', labelKey: 'concept.trays.dock_right' },
          { dock: 'floating', labelKey: 'concept.trays.dock_float' },
        ] as const).map(entry => (
          <button
            key={entry.dock}
            type="button"
            role="radio"
            aria-checked={defaultDock === entry.dock}
            className="concept-manage-trays__dock-option"
            onClick={() => onSetDefaultDock(entry.dock)}
          >
            {t(entry.labelKey)}
          </button>
        ))}
      </div>
    </div>
  );
}
