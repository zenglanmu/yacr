// The Manage Trays panel checklist, split out of `ManageTraysDialog.tsx`:
// one checkbox row per panel of the selected tray, in the tray's session
// order. The window keeps the derived rows, the first-checkbox focus ref and
// the store write; this view only renders the rows and forwards each toggle.
import type { RefObject } from 'react';
import { useI18n } from '../../context.ts';
import type { ManageTraysPanelRow } from './manage-trays-dialog.ts';

interface ManageTraysPanelsProps {
  readonly rows: readonly ManageTraysPanelRow[];
  readonly firstCheckRef: RefObject<HTMLInputElement | null>;
  readonly onTogglePanel: (panelId: string, visible: boolean) => void;
}

/** The panel checkbox list of the selected tray. */
export function ManageTraysPanels({
  rows,
  firstCheckRef,
  onTogglePanel,
}: ManageTraysPanelsProps) {
  const { t } = useI18n();
  return (
    <div
      className="concept-manage-trays__list"
      role="group"
      aria-labelledby="concept-manage-trays-dialogs-label"
    >
      {rows.map((row, index) => (
        <label key={row.id} className="concept-manage-trays__row">
          <input
            ref={index === 0 ? firstCheckRef : undefined}
            type="checkbox"
            className="concept-manage-trays__check"
            checked={row.visible}
            onChange={event => onTogglePanel(row.id, event.target.checked)}
          />
          <span className="concept-manage-trays__row-label">
            {row.title ?? t(row.titleKey)}
          </span>
        </label>
      ))}
    </div>
  );
}
