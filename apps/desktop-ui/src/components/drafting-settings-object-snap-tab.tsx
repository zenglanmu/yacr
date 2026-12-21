// Drafting Settings > Object Snap page.
//
// Official layout: Object Snap On (F3) on the left and Object Snap Tracking On
// (F11) on the right, then one "Object Snap modes" group box with the two
// columns of seven modes and the Select All / Clear All pair, followed by the
// tracking instruction block with its icon.
//
// Object Snap On stays a real OSNAP toggle and the six modelled rows (Endpoint,
// Midpoint, Center, Quadrant, Intersection, Perpendicular) read/write their
// OSMODE bits through the dialog's SETVAR OSMODE funnel. The eight unmodelled
// rows and Object Snap Tracking On (F11) are disabled controls that keep the
// official shape and carry a short neutral reason.
import { useI18n } from '../context.ts';
import { Icon } from '../icons.tsx';
import { Button } from './primitives.tsx';
import {
  OBJECT_SNAP_MODE_COLUMNS,
  OBJECT_SNAP_TRACKING_PLACEHOLDER,
} from './drafting-settings-fields.ts';
import { PendingField } from './drafting-settings-placeholders.tsx';
import { osnapModeAllows } from '../cad/cad-status-shape.ts';

export interface ObjectSnapTabProps {
  readonly hasDocument: boolean;
  readonly osnapKnown: boolean;
  readonly osnapOn: boolean;
  readonly osnapDisabled: boolean;
  readonly osnapMode: number | null;
  readonly osnapModeDisabled: boolean;
  readonly onToggleObjectSnap: (next: boolean) => void;
  readonly onToggleMode: (bit: number, next: boolean) => void;
  readonly onSetAllModes: (next: boolean) => void;
}

export function ObjectSnapTab({
  hasDocument,
  osnapKnown,
  osnapOn,
  osnapDisabled,
  osnapMode,
  osnapModeDisabled,
  onToggleObjectSnap,
  onToggleMode,
  onSetAllModes,
}: ObjectSnapTabProps) {
  const { t } = useI18n();
  const unavailable = t('drafting_settings.unavailable');
  if (!hasDocument) {
    return (
      <p className="drafting-settings__notice" role="status">
        {t('drafting_settings.no_document')}
      </p>
    );
  }
  return (
    <div className="drafting-settings__tab-body">
      <div className="drafting-settings__top-row">
        {!osnapKnown ? (
          <p className="drafting-settings__notice" role="status">
            {t('drafting_settings.osnap_unavailable')}
          </p>
        ) : (
          <label className="drafting-settings__check">
            <input
              id="drafting-settings-osnap-on"
              type="checkbox"
              checked={osnapOn}
              disabled={osnapDisabled}
              onChange={event => { onToggleObjectSnap(event.target.checked); }}
            />
            <span>{t('drafting_settings.object_snap_on')}</span>
          </label>
        )}
        <PendingField field={OBJECT_SNAP_TRACKING_PLACEHOLDER} />
      </div>
      <fieldset className="drafting-settings__group-box drafting-settings__osnap-modes">
        <legend>{t('drafting_settings.osnap.modes_title')}</legend>
        {osnapMode === null ? (
          <p className="drafting-settings__notice" role="status">
            {t('drafting_settings.osnap.mode_unavailable')}
          </p>
        ) : (
          <div className="drafting-settings__osnap-layout">
            {OBJECT_SNAP_MODE_COLUMNS.map((column, columnIndex) => (
              <div
                className="drafting-settings__osnap-column"
                key={`drafting-settings-osnap-col-${columnIndex}`}
              >
                {column.map(item => {
                  const checked = osnapModeAllows(osnapMode, item.bit);
                  const disabled = !item.modelled || osnapModeDisabled;
                  const reason = item.modelled ? undefined : unavailable;
                  return (
                    <label
                      key={item.id}
                      className="drafting-settings__check drafting-settings__osnap-mode"
                      data-pending={item.modelled ? undefined : 'true'}
                      title={reason}
                    >
                      <input
                        id={`drafting-settings-osnap-${item.id}`}
                        type="checkbox"
                        checked={checked}
                        disabled={disabled}
                        readOnly={!item.modelled}
                        data-pending={item.modelled ? undefined : 'true'}
                        title={reason}
                        onChange={item.modelled
                          ? event => { onToggleMode(item.bit, event.target.checked); }
                          : undefined}
                      />
                      <span>{t(item.labelKey)}</span>
                    </label>
                  );
                })}
              </div>
            ))}
            <div className="drafting-settings__osnap-actions">
              <Button
                size="xs"
                disabled={osnapModeDisabled}
                onClick={() => { onSetAllModes(true); }}
              >
                {t('drafting_settings.osnap.select_all')}
              </Button>
              <Button
                size="xs"
                disabled={osnapModeDisabled}
                onClick={() => { onSetAllModes(false); }}
              >
                {t('drafting_settings.osnap.clear_all')}
              </Button>
            </div>
          </div>
        )}
      </fieldset>
      <div className="drafting-settings__info" role="note">
        <Icon name="alert" size={16} className="drafting-settings__info-icon" />
        <p>{t('drafting_settings.osnap.tracking_help')}</p>
      </div>
    </div>
  );
}
