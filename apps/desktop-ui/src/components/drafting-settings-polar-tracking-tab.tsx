// Drafting Settings > Polar Tracking page.
//
// The live host controls stay real: Polar Tracking On (F10, `AUTOSNAP` bit 8),
// the increment angle (`POLARANG`), Additional angles (the `POLARMODE` bit 4 gate
// plus the `POLARADDANG` list with New/Delete) and the two Polar Angle measurement
// radios (`POLARMODE` bit 1: absolute / relative to the last segment). Every write
// is one `SETVAR`; nothing mirrors a local value and the next `cad_status` echo
// decides what is checked.
//
// The Object Snap Tracking Settings radios stay disabled placeholders: they are
// `POLARMODE` bits 2/8, which belong to object snap tracking (OTRACK) — stored by
// this host but not implemented, so a live control would claim a behaviour the
// app does not have.
import { useState } from 'react';
import { useI18n } from '../context.ts';
import { Button } from './primitives.tsx';
import {
  MAX_POLAR_ADDITIONAL_ANGLES,
  parsePolarAngle,
  polarAdditionalText,
  polarIncrementOptions,
} from '../cad/polar-tracking.ts';
import type { CadPolarSettings } from '../cad/cad-status-shape.ts';
import {
  DraftingSettingsBoundary,
  PendingField,
} from './drafting-settings-placeholders.tsx';
import { OBJECT_SNAP_TRACKING_SETTINGS_PENDING } from './drafting-settings-fields.ts';

export interface PolarTrackingTabProps {
  readonly hasDocument: boolean;
  /** Whether the host reported the polar token block at all. */
  readonly polarKnown: boolean;
  readonly polar: CadPolarSettings;
  readonly incrementDisabled: boolean;
  readonly additionalDisabled: boolean;
  readonly measurementDisabled: boolean;
  readonly trackingDisabled: boolean;
  readonly busy: boolean;
  readonly onToggleTracking: (next: boolean) => void;
  readonly onSelectIncrement: (degrees: number) => void;
  readonly onToggleAdditional: (next: boolean) => void;
  readonly onSetAngles: (angles: readonly number[]) => void;
  readonly onSelectMeasurement: (relative: boolean) => void;
}

/** The `POLARMODE` bit 4 gate, mirrored for the checkbox. */
const ADDITIONAL_ANGLES_BIT = 4;
/** The `POLARMODE` bit 1 measurement mode. */
const RELATIVE_BIT = 1;

export function PolarTrackingTab({
  hasDocument,
  polarKnown,
  polar,
  incrementDisabled,
  additionalDisabled,
  measurementDisabled,
  trackingDisabled,
  busy,
  onToggleTracking,
  onSelectIncrement,
  onToggleAdditional,
  onSetAngles,
  onSelectMeasurement,
}: PolarTrackingTabProps) {
  const { t } = useI18n();
  const [angleInput, setAngleInput] = useState('');
  const [selectedAngle, setSelectedAngle] = useState<number | null>(null);
  const angles = polar.additionalAngles;
  const trackingOn = (polar.autosnap & 8) !== 0;
  const additionalOn = (polar.mode & ADDITIONAL_ANGLES_BIT) !== 0;
  const relative = (polar.mode & RELATIVE_BIT) !== 0;
  const incrementOptions = polarIncrementOptions(polar.incrementDegrees);

  const parsedAngle = parsePolarAngle(angleInput);
  const duplicate = parsedAngle !== null && angles.includes(parsedAngle);
  const full = angles.length >= MAX_POLAR_ADDITIONAL_ANGLES;
  const addDisabled = additionalDisabled || parsedAngle === null || duplicate || full;
  const deleteDisabled = additionalDisabled || selectedAngle === null
    || !angles.includes(selectedAngle);

  function addAngle() {
    if (addDisabled || parsedAngle === null) return;
    onSetAngles([...angles, parsedAngle]);
    setAngleInput('');
    setSelectedAngle(parsedAngle);
  }

  function deleteAngle() {
    if (deleteDisabled || selectedAngle === null) return;
    onSetAngles(angles.filter(angle => angle !== selectedAngle));
    setSelectedAngle(null);
  }

  return (
    <>
      {!hasDocument ? (
        <p className="drafting-settings__notice" role="status">
          {t('drafting_settings.no_document')}
        </p>
      ) : !polarKnown ? (
        <p className="drafting-settings__notice" role="status">
          {t('drafting_settings.polar.unavailable')}
        </p>
      ) : (
        <section className="drafting-settings__group">
          <label className="drafting-settings__check">
            <input
              id="drafting-settings-polar-on"
              type="checkbox"
              checked={trackingOn}
              disabled={trackingDisabled}
              onChange={event => { onToggleTracking(event.target.checked); }}
            />
            <span>{t('drafting_settings.polar.tracking_on')}</span>
          </label>
          <p className="drafting-settings__note">{t('drafting_settings.polar.tracking_note')}</p>

          <div className="drafting-settings__polar-columns">
            <div className="drafting-settings__polar-column">
              <h3 className="drafting-settings__section">
                {t('drafting_settings.polar.angle_settings')}
              </h3>
              <label className="drafting-settings__field" htmlFor="drafting-settings-polar-increment">
                <span>{t('drafting_settings.polar.increment_angle')}</span>
              </label>
              <select
                id="drafting-settings-polar-increment"
                value={String(polar.incrementDegrees)}
                disabled={incrementDisabled}
                onChange={event => { onSelectIncrement(Number(event.target.value)); }}
              >
                {incrementOptions.map(angle => (
                  <option key={`polar-increment-${angle}`} value={String(angle)}>
                    {String(angle)}
                  </option>
                ))}
              </select>
              <p className="drafting-settings__note">{t('drafting_settings.polar.increment_note')}</p>

              <label className="drafting-settings__check">
                <input
                  id="drafting-settings-polar-additional"
                  type="checkbox"
                  checked={additionalOn}
                  disabled={additionalDisabled}
                  onChange={event => { onToggleAdditional(event.target.checked); }}
                />
                <span>{t('drafting_settings.polar.additional_angles')}</span>
              </label>
              <select
                id="drafting-settings-polar-angle-list"
                className="drafting-settings__angle-list"
                size={5}
                aria-label={t('drafting_settings.polar.additional_angles_list')}
                value={selectedAngle === null ? '' : String(selectedAngle)}
                disabled={additionalDisabled || angles.length === 0}
                onChange={event => {
                  const value = event.target.value;
                  setSelectedAngle(value === '' ? null : Number(value));
                }}
              >
                {angles.length === 0
                  ? <option value="">{t('drafting_settings.polar.no_additional_angles')}</option>
                  : angles.map((angle, index) => (
                    <option key={`polar-angle-${index}-${angle}`} value={String(angle)}>
                      {String(angle)}
                    </option>
                  ))}
              </select>
              <div className="drafting-settings__spacing-row">
                <input
                  id="drafting-settings-polar-new-angle"
                  type="text"
                  inputMode="decimal"
                  value={angleInput}
                  autoComplete="off"
                  spellCheck={false}
                  aria-label={t('drafting_settings.polar.additional_angle_input')}
                  aria-invalid={angleInput.trim() !== '' && (parsedAngle === null || duplicate || full)
                    ? true
                    : undefined}
                  disabled={additionalDisabled || full}
                  onChange={event => setAngleInput(event.target.value)}
                  onKeyDown={event => {
                    if (event.key === 'Enter') { event.preventDefault(); addAngle(); }
                  }}
                />
                <Button
                  size="xs"
                  disabled={addDisabled}
                  onClick={addAngle}
                >
                  {t('drafting_settings.polar.new')}
                </Button>
                <Button
                  size="xs"
                  disabled={deleteDisabled}
                  onClick={deleteAngle}
                >
                  {t('drafting_settings.polar.delete')}
                </Button>
              </div>
              {angleInput.trim() !== '' && parsedAngle === null ? (
                <p className="drafting-settings__error" role="alert">
                  {t('drafting_settings.error.polar_angle_invalid')}
                </p>
              ) : null}
              {duplicate ? (
                <p className="drafting-settings__error" role="alert">
                  {t('drafting_settings.error.polar_angle_duplicate')}
                </p>
              ) : null}
              {full ? (
                <p className="drafting-settings__note">
                  {t('drafting_settings.error.polar_angle_full', {
                    max: MAX_POLAR_ADDITIONAL_ANGLES,
                  })}
                </p>
              ) : null}
              <p className="drafting-settings__note">
                {t('drafting_settings.polar.additional_hint')}
              </p>
              <p className="drafting-settings__note mono">
                {angles.length === 0
                  ? t('drafting_settings.polar.no_additional_angles')
                  : polarAdditionalText(angles)}
              </p>
            </div>

            <div className="drafting-settings__polar-column">
              <h3 className="drafting-settings__section">
                {t('drafting_settings.polar.tracking_settings')}
              </h3>
              <PendingField field={OBJECT_SNAP_TRACKING_SETTINGS_PENDING[0]} />
              <PendingField field={OBJECT_SNAP_TRACKING_SETTINGS_PENDING[1]} />
              <p className="drafting-settings__note">
                {t('drafting_settings.polar.tracking_pending')}
              </p>

              <h3 className="drafting-settings__section">
                {t('drafting_settings.polar.angle_measurement')}
              </h3>
              <label className="drafting-settings__radio-row">
                <input
                  id="drafting-settings-polar-absolute"
                  type="radio"
                  name="drafting-settings-polar-measure"
                  checked={!relative}
                  disabled={measurementDisabled}
                  onChange={() => { onSelectMeasurement(false); }}
                />
                <span>{t('drafting_settings.polar.absolute')}</span>
              </label>
              <label className="drafting-settings__radio-row">
                <input
                  id="drafting-settings-polar-relative"
                  type="radio"
                  name="drafting-settings-polar-measure"
                  checked={relative}
                  disabled={measurementDisabled}
                  onChange={() => { onSelectMeasurement(true); }}
                />
                <span>{t('drafting_settings.polar.relative_last_segment')}</span>
              </label>
              <p className="drafting-settings__note">
                {t('drafting_settings.polar.measurement_note')}
              </p>
            </div>
          </div>
          <p className="drafting-settings__note">{t('drafting_settings.polar.hint')}</p>
        </section>
      )}
      <DraftingSettingsBoundary messageKey="drafting_settings.unmodelled.polar_tracking" />
      <DraftingSettingsBoundary messageKey="drafting_settings.unmodelled.object_snap_tracking_settings" />
      {busy ? (
        <p className="drafting-settings__note" role="status">
          {t('drafting_settings.polar.busy')}
        </p>
      ) : null}
    </>
  );
}
