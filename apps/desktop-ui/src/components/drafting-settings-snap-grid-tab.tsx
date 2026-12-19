// Drafting Settings > Snap and Grid page.
//
// The live host controls stay real: Snap On (F9), Grid On (F7), the SNAPUNIT
// spacing form, the snap style (`SNAPTYPE`: grid snap / PolarSnap) and the polar
// distance (`POLARDIST`, `0` = use the SNAPUNIT spacing). The remaining official
// fields (Snap X/Y spacing, Equal X and Y spacing, snap style rectangle/isometric,
// Grid style, Grid X/Y spacing, Major line every, Grid behavior) are disabled
// placeholders rendered from `SNAP_GRID_PLACEHOLDERS`.
import type { FormEvent } from 'react';
import { useI18n } from '../context.ts';
import { Button } from './primitives.tsx';
import { SNAP_GRID_PLACEHOLDERS } from './drafting-settings-fields.ts';
import {
  DraftingSettingsBoundary,
  PendingLayout,
} from './drafting-settings-placeholders.tsx';

export interface SnapGridTabProps {
  readonly hasDocument: boolean;
  readonly snapOn: boolean;
  readonly gridOn: boolean;
  readonly snapDisabled: boolean;
  readonly gridDisabled: boolean;
  readonly spacingText: string;
  readonly spacingDisabled: boolean;
  readonly spacingApplyDisabled: boolean;
  readonly spacingErrorKey: string | null;
  readonly busy: boolean;
  /** The reported snap style (`SNAPTYPE`): `0` grid snap, `1` PolarSnap. */
  readonly snapType: number;
  readonly snapTypeDisabled: boolean;
  /** The reported polar distance (`POLARDIST`) as the field shows it. */
  readonly polarDistanceText: string;
  readonly polarDistanceDisabled: boolean;
  readonly polarDistanceApplyDisabled: boolean;
  readonly polarDistanceErrorKey: string | null;
  readonly onSpacingChange: (value: string) => void;
  readonly onSelectSnapType: (snapType: number) => void;
  readonly onPolarDistanceChange: (value: string) => void;
  readonly onApplyPolarDistance: (event: FormEvent<HTMLFormElement>) => void;
  readonly onToggleSnap: (next: boolean) => void;
  readonly onToggleGrid: (next: boolean) => void;
  readonly onApplySpacing: (event: FormEvent<HTMLFormElement>) => void;
}

export function SnapGridTab({
  hasDocument,
  snapOn,
  gridOn,
  snapDisabled,
  gridDisabled,
  spacingText,
  spacingDisabled,
  spacingApplyDisabled,
  spacingErrorKey,
  busy,
  snapType,
  snapTypeDisabled,
  polarDistanceText,
  polarDistanceDisabled,
  polarDistanceApplyDisabled,
  polarDistanceErrorKey,
  onSpacingChange,
  onSelectSnapType,
  onPolarDistanceChange,
  onApplyPolarDistance,
  onToggleSnap,
  onToggleGrid,
  onApplySpacing,
}: SnapGridTabProps) {
  const { t } = useI18n();
  return (
    <>
      {!hasDocument ? (
        <p className="drafting-settings__notice" role="status">{t('drafting_settings.no_document')}</p>
      ) : (
        <>
          <section className="drafting-settings__group">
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
          </section>
          <form
            className="drafting-settings__spacing"
            onSubmit={event => { onApplySpacing(event); }}
          >
            <label className="drafting-settings__field" htmlFor="drafting-settings-snap-spacing">
              <span>{t('drafting_settings.snap_spacing')}</span>
            </label>
            <div className="drafting-settings__spacing-row">
              <input
                id="drafting-settings-snap-spacing"
                type="text"
                inputMode="decimal"
                value={spacingText}
                autoComplete="off"
                spellCheck={false}
                disabled={spacingDisabled}
                aria-invalid={spacingErrorKey !== null ? true : undefined}
                onChange={event => onSpacingChange(event.target.value)}
              />
              <span className="drafting-settings__unit">
                {t('drafting_settings.snap_spacing_unit')}
              </span>
              <Button
                type="submit"
                variant="solid"
                size="xs"
                icon="check"
                iconSize={13}
                disabled={spacingApplyDisabled}
                aria-busy={busy || undefined}
              >
                {t('drafting_settings.snap_spacing_apply')}
              </Button>
            </div>
            {spacingErrorKey !== null ? (
              <p className="drafting-settings__error" role="alert">{t(spacingErrorKey)}</p>
            ) : null}
          </form>
          <section className="drafting-settings__group">
            <h3 className="drafting-settings__section">
              {t('drafting_settings.snap_grid.snap_type')}
            </h3>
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
            <p className="drafting-settings__note">
              {t('drafting_settings.snap_grid.polar_snap_note')}
            </p>
          </section>
          <form
            className="drafting-settings__spacing"
            onSubmit={event => { onApplyPolarDistance(event); }}
          >
            <label className="drafting-settings__field" htmlFor="drafting-settings-polar-distance">
              <span>{t('drafting_settings.snap_grid.polar_distance')}</span>
            </label>
            <div className="drafting-settings__spacing-row">
              <input
                id="drafting-settings-polar-distance"
                type="text"
                inputMode="decimal"
                value={polarDistanceText}
                autoComplete="off"
                spellCheck={false}
                disabled={polarDistanceDisabled}
                aria-invalid={polarDistanceErrorKey !== null ? true : undefined}
                onChange={event => onPolarDistanceChange(event.target.value)}
              />
              <span className="drafting-settings__unit">
                {t('drafting_settings.snap_spacing_unit')}
              </span>
              <Button
                type="submit"
                variant="solid"
                size="xs"
                icon="check"
                iconSize={13}
                disabled={polarDistanceApplyDisabled}
                aria-busy={busy || undefined}
              >
                {t('drafting_settings.snap_spacing_apply')}
              </Button>
            </div>
            {polarDistanceErrorKey !== null ? (
              <p className="drafting-settings__error" role="alert">{t(polarDistanceErrorKey)}</p>
            ) : null}
            <p className="drafting-settings__note">
              {t('drafting_settings.snap_grid.polar_distance_note')}
            </p>
          </form>
        </>
      )}
      <PendingLayout layout={SNAP_GRID_PLACEHOLDERS} />
      <DraftingSettingsBoundary messageKey="drafting_settings.unmodelled.grid_spacing" />
    </>
  );
}
