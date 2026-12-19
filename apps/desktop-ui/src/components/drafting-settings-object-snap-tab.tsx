// AutoCAD 2024 Drafting Settings > Object Snap page.
//
// Object Snap On (F3) stays a real OSNAP toggle and the 14 official rows keep
// their official order (6 modelled bits written through SETVAR OSMODE, 8 disabled
// placeholders whose bits are preserved). Object Snap Tracking On (F11) stays a
// disabled placeholder: AUTOSNAP bit 16 is stored by this host but nothing
// acquires a tracking point, so a live switch would claim a behaviour the app does
// not have (polar tracking, bit 8, is real and lives on the Polar page/F10).
import { useI18n } from '../context.ts';
import { Button } from './primitives.tsx';
import {
  OBJECT_SNAP_MODE_COLUMNS,
  OBJECT_SNAP_TRACKING_PLACEHOLDER,
} from './drafting-settings-fields.ts';
import {
  DraftingSettingsBoundary,
  PendingField,
} from './drafting-settings-placeholders.tsx';
import {
  osnapModeAllows,
} from '../cad/cad-status-shape.ts';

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
  return (
    <>
      {!hasDocument ? (
        <p className="drafting-settings__notice" role="status">{t('drafting_settings.no_document')}</p>
      ) : (
        <section className="drafting-settings__group">
          <div className="drafting-settings__osnap-top">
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
          <p className="drafting-settings__note">
            {t('drafting_settings.unmodelled.object_snap_tracking')}
          </p>
          {osnapMode === null ? (
            <p className="drafting-settings__notice" role="status">
              {t('drafting_settings.osnap.mode_unavailable')}
            </p>
          ) : (
            <div className="drafting-settings__osnap-modes">
              <h3 className="drafting-settings__section">
                {t('drafting_settings.osnap.modes_title')}
              </h3>
              <div className="drafting-settings__osnap-layout">
                {OBJECT_SNAP_MODE_COLUMNS.map((column, columnIndex) => (
                  <div
                    className="drafting-settings__osnap-column"
                    key={`drafting-settings-osnap-col-${columnIndex}`}
                  >
                    {column.map(item => {
                      const checked = osnapModeAllows(osnapMode, item.bit);
                      const disabled = !item.modelled || osnapModeDisabled;
                      return (
                        <label
                          key={item.id}
                          className="drafting-settings__check drafting-settings__osnap-mode"
                          data-pending={item.modelled ? undefined : 'true'}
                          title={item.modelled
                            ? undefined
                            : t('drafting_settings.osnap.not_modelled_hint')}
                        >
                          {item.modelled ? (
                            <input
                              id={`drafting-settings-osnap-${item.id}`}
                              type="checkbox"
                              checked={checked}
                              disabled={disabled}
                              onChange={event => {
                                onToggleMode(item.bit, event.target.checked);
                              }}
                            />
                          ) : (
                            <input
                              id={`drafting-settings-osnap-${item.id}`}
                              type="checkbox"
                              checked={checked}
                              disabled={disabled}
                              readOnly
                              data-pending="true"
                            />
                          )}
                          <span>{t(item.labelKey)}</span>
                          {item.modelled ? null : (
                            <span className="drafting-settings__mode-pending">
                              {t('drafting_settings.osnap.not_modelled')}
                            </span>
                          )}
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
              <p className="drafting-settings__note">
                {t('drafting_settings.osnap.modes_hint')}
              </p>
            </div>
          )}
          <p className="drafting-settings__note">{t('drafting_settings.object_snap_hint')}</p>
          <p className="drafting-settings__note">{t('drafting_settings.osnap.tracking_help')}</p>
        </section>
      )}
      <DraftingSettingsBoundary messageKey="drafting_settings.unmodelled.object_snap_modes" />
      <DraftingSettingsBoundary messageKey="drafting_settings.unmodelled.object_snap_tracking" />
    </>
  );
}
