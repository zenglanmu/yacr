// AutoCAD 2024 Drafting Settings > Snap and Grid page.
//
// The live host controls stay real: Snap On (F9), Grid On (F7) and the SNAPUNIT
// spacing form. Every other official field on the 2024 page (Snap X/Y spacing,
// Equal X and Y spacing, Polar spacing, Snap type, Grid style, Grid X/Y spacing,
// Major line every, Grid behavior) is a disabled placeholder rendered from
// `SNAP_GRID_PLACEHOLDERS`.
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
  readonly onSpacingChange: (value: string) => void;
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
  onSpacingChange,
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
        </>
      )}
      <PendingLayout layout={SNAP_GRID_PLACEHOLDERS} />
      <DraftingSettingsBoundary messageKey="drafting_settings.unmodelled.grid_spacing" />
    </>
  );
}
