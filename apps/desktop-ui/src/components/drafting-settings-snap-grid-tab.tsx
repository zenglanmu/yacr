// Drafting Settings > Snap and Grid page.
//
// Two-column layout matching the official page: the top row holds Snap On (F9)
// on the left and Grid On (F7) on the right; the left column holds Snap
// spacing, Polar spacing and Snap type; the right column holds Grid style, Grid
// spacing and Grid behavior. Snap On, Grid On, the SNAPUNIT spacing, SNAPTYPE
// and POLARDIST are real controls; the remaining grid groups stay disabled with
// a short neutral reason. The dialog's OK button commits the spacing and polar
// distance drafts through the existing command funnel.
import { useI18n } from '../context.ts';
import { SNAP_GRID_PLACEHOLDERS } from './drafting-settings-fields.ts';
import { PendingGroupBox } from './drafting-settings-placeholders.tsx';

export interface SnapGridTabProps {
  readonly hasDocument: boolean;
  readonly snapOn: boolean;
  readonly gridOn: boolean;
  readonly snapDisabled: boolean;
  readonly gridDisabled: boolean;
  readonly spacingText: string;
  readonly spacingDisabled: boolean;
  readonly spacingErrorKey: string | null;
  /** The reported snap type (`SNAPTYPE`): `0` grid snap, `1` PolarSnap. */
  readonly snapType: number;
  readonly snapTypeDisabled: boolean;
  /** The reported polar distance (`POLARDIST`) as the field shows it. */
  readonly polarDistanceText: string;
  readonly polarDistanceDisabled: boolean;
  /** Grid snap greys out Polar distance while the polar settings are known. */
  readonly polarDistanceGridSnapLocked: boolean;
  readonly polarDistanceErrorKey: string | null;
  readonly onSpacingChange: (value: string) => void;
  readonly onSelectSnapType: (snapType: number) => void;
  readonly onPolarDistanceChange: (value: string) => void;
  readonly onToggleSnap: (next: boolean) => void;
  readonly onToggleGrid: (next: boolean) => void;
}

export function SnapGridTab({
  hasDocument,
  snapOn,
  gridOn,
  snapDisabled,
  gridDisabled,
  spacingText,
  spacingDisabled,
  spacingErrorKey,
  snapType,
  snapTypeDisabled,
  polarDistanceText,
  polarDistanceDisabled,
  polarDistanceGridSnapLocked,
  polarDistanceErrorKey,
  onSpacingChange,
  onSelectSnapType,
  onPolarDistanceChange,
  onToggleSnap,
  onToggleGrid,
}: SnapGridTabProps) {
  const { t } = useI18n();
  if (!hasDocument) {
    return (
      <p className="drafting-settings__notice" role="status">{t('drafting_settings.no_document')}</p>
    );
  }
  return (
    <div className="drafting-settings__snap-grid">
      <label className="drafting-settings__check">
        <input
          id="drafting-settings-snap-on"
          type="checkbox"
          checked={snapOn}
          disabled={snapDisabled}
          onChange={event => { onToggleSnap(event.target.checked); }}
        />
        <span>{t('drafting_settings.snap_on')}</span>
      </label>
      <label className="drafting-settings__check">
        <input
          id="drafting-settings-grid-on"
          type="checkbox"
          checked={gridOn}
          disabled={gridDisabled}
          onChange={event => { onToggleGrid(event.target.checked); }}
        />
        <span>{t('drafting_settings.grid_on')}</span>
      </label>
      <div className="drafting-settings__snap-grid-column">
        <fieldset className="drafting-settings__group-box">
          <legend>{t('drafting_settings.snap_grid.snap_spacing_group')}</legend>
          <div className="drafting-settings__spacing-row">
            <label className="drafting-settings__field" htmlFor="drafting-settings-snap-x-spacing">
              {t('drafting_settings.snap_grid.snap_x_spacing')}
            </label>
            <input
              id="drafting-settings-snap-x-spacing"
              type="text"
              inputMode="decimal"
              value={spacingText}
              autoComplete="off"
              spellCheck={false}
              disabled={spacingDisabled}
              aria-invalid={spacingErrorKey !== null ? true : undefined}
              onChange={event => onSpacingChange(event.target.value)}
            />
          </div>
          <div className="drafting-settings__spacing-row">
            <label className="drafting-settings__field" htmlFor="drafting-settings-snap-y-spacing">
              {t('drafting_settings.snap_grid.snap_y_spacing')}
            </label>
            <input
              id="drafting-settings-snap-y-spacing"
              type="text"
              value={spacingText}
              readOnly
              disabled
              title={t('drafting_settings.snap_grid.snap_xy_same')}
              data-pending="true"
            />
          </div>
          <label className="drafting-settings__check"
            title={t('drafting_settings.snap_grid.snap_xy_same')}>
            <input
              id="drafting-settings-equal-xy-spacing"
              type="checkbox"
              checked
              readOnly
              disabled
              data-pending="true"
            />
            <span>{t('drafting_settings.snap_grid.equal_xy_spacing')}</span>
          </label>
          <p className="drafting-settings__note">
            {t('drafting_settings.snap_grid.snap_xy_same')}
          </p>
          {spacingErrorKey !== null ? (
            <p className="drafting-settings__error" role="alert">{t(spacingErrorKey)}</p>
          ) : null}
        </fieldset>
        <fieldset className="drafting-settings__group-box">
          <legend>{t('drafting_settings.snap_grid.polar_spacing')}</legend>
          <div className="drafting-settings__spacing-row">
            <label className="drafting-settings__field" htmlFor="drafting-settings-polar-distance">
              {t('drafting_settings.snap_grid.polar_distance')}
            </label>
            <input
              id="drafting-settings-polar-distance"
              type="text"
              inputMode="decimal"
              value={polarDistanceText}
              autoComplete="off"
              spellCheck={false}
              disabled={polarDistanceDisabled || polarDistanceGridSnapLocked}
              title={polarDistanceGridSnapLocked
                ? t('drafting_settings.snap_grid.polar_distance_grid_snap')
                : polarDistanceDisabled ? t('drafting_settings.unavailable') : undefined}
              aria-invalid={polarDistanceErrorKey !== null ? true : undefined}
              onChange={event => onPolarDistanceChange(event.target.value)}
            />
          </div>
          {polarDistanceErrorKey !== null ? (
            <p className="drafting-settings__error" role="alert">{t(polarDistanceErrorKey)}</p>
          ) : null}
        </fieldset>
        <fieldset className="drafting-settings__group-box">
          <legend>{t('drafting_settings.snap_grid.snap_type')}</legend>
          <label className="drafting-settings__radio-row">
            <input
              id="drafting-settings-snap-type-grid"
              type="radio"
              name="drafting-settings-snap-type"
              checked={snapType === 0}
              disabled={snapTypeDisabled}
              onChange={() => { onSelectSnapType(0); }}
            />
            <span>{t('drafting_settings.snap_grid.grid_snap')}</span>
          </label>
          <label
            className="drafting-settings__radio-row drafting-settings__radio-row--nested"
            title={t('drafting_settings.unavailable')}
          >
            <input
              id="drafting-settings-snap-style-rectangular"
              type="radio"
              name="drafting-settings-snap-style"
              checked
              readOnly
              disabled
              data-pending="true"
            />
            <span>{t('drafting_settings.snap_grid.rectangular_snap')}</span>
          </label>
          <label
            className="drafting-settings__radio-row drafting-settings__radio-row--nested"
            title={t('drafting_settings.unavailable')}
          >
            <input
              id="drafting-settings-snap-style-isometric"
              type="radio"
              name="drafting-settings-snap-style"
              checked={false}
              readOnly
              disabled
              data-pending="true"
            />
            <span>{t('drafting_settings.snap_grid.isometric_snap')}</span>
          </label>
          <label className="drafting-settings__radio-row">
            <input
              id="drafting-settings-snap-type-polar"
              type="radio"
              name="drafting-settings-snap-type"
              checked={snapType === 1}
              disabled={snapTypeDisabled}
              onChange={() => { onSelectSnapType(1); }}
            />
            <span>{t('drafting_settings.snap_grid.polar_snap')}</span>
          </label>
        </fieldset>
      </div>
      <div className="drafting-settings__snap-grid-column">
        {SNAP_GRID_PLACEHOLDERS.columns.map(column =>
          column.groups.map(group => (
            <PendingGroupBox key={`${column.id}-${group.id}`} group={group} />
          )),
        )}
      </div>
    </div>
  );
}
