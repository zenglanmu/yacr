// Drafting Settings > Quick Properties page.
//
// Official layout: the palette display switch on top, then three group boxes:
// Palette Display (All objects / Only objects with specified properties),
// Palette Location (Cursor-dependent with the indented Quadrant and Distance in
// pixels rows, then Static) and Palette behavior (Collapse palette automatically
// with the indented Minimum number of rows row).
//
// Every control is a real host read/write: QPMODE goes through `SETVAR QPMODE`
// and QPLOCATION through `SETVAR QPLOCATION`; the four palette preferences write
// through `cad_set_setting`. The dialog owns every write and the next status
// echo decides the checked state.
import { useI18n } from '../context.ts';
import { QUICK_PROPERTIES_QUADRANT_OPTIONS } from './drafting-settings-fields.ts';

export interface QuickPropertiesTabProps {
  readonly hasDocument: boolean;
  readonly qpMode: number | null;
  readonly qpOn: boolean;
  readonly qpLocation: number | null;
  readonly qpCustomizationKnown: boolean;
  readonly qpConfigKnown: boolean;
  readonly qpDisabled: boolean;
  readonly qpSpecifiedDisabled: boolean;
  readonly qpLocationDisabled: boolean;
  readonly qpPrefsDisabled: boolean;
  readonly qpPlacementDisabled: boolean;
  readonly qpQuadrant: string;
  readonly qpAutoCollapse: boolean;
  readonly qpDistanceText: string;
  readonly qpDistanceErrorKey: string | null;
  readonly qpMinRowsText: string;
  readonly qpMinRowsErrorKey: string | null;
  readonly onToggleQuickProperties: (next: boolean) => void;
  readonly onSelectAllObjects: () => void;
  readonly onSelectSpecifiedObjects: () => void;
  readonly onSelectLocation: (location: 0 | 1) => void;
  readonly onSelectQuadrant: (token: string) => void;
  readonly onDistanceChange: (value: string) => void;
  readonly onDistanceCommit: () => void;
  readonly onDistanceCancel: () => void;
  readonly onMinRowsChange: (value: string) => void;
  readonly onMinRowsCommit: () => void;
  readonly onMinRowsCancel: () => void;
  readonly onToggleCollapse: (next: boolean) => void;
}

export function QuickPropertiesTab({
  hasDocument,
  qpMode,
  qpOn,
  qpLocation,
  qpCustomizationKnown,
  qpConfigKnown,
  qpDisabled,
  qpSpecifiedDisabled,
  qpLocationDisabled,
  qpPrefsDisabled,
  qpPlacementDisabled,
  qpQuadrant,
  qpAutoCollapse,
  qpDistanceText,
  qpDistanceErrorKey,
  qpMinRowsText,
  qpMinRowsErrorKey,
  onToggleQuickProperties,
  onSelectAllObjects,
  onSelectSpecifiedObjects,
  onSelectLocation,
  onSelectQuadrant,
  onDistanceChange,
  onDistanceCommit,
  onDistanceCancel,
  onMinRowsChange,
  onMinRowsCommit,
  onMinRowsCancel,
  onToggleCollapse,
}: QuickPropertiesTabProps) {
  const { t } = useI18n();
  if (!hasDocument) {
    return (
      <p className="drafting-settings__notice" role="status">
        {t('drafting_settings.no_document')}
      </p>
    );
  }
  if (qpMode === null) {
    return (
      <p className="drafting-settings__notice" role="status">
        {t('drafting_settings.qp.unavailable')}
      </p>
    );
  }
  const unavailable = t('drafting_settings.unavailable');
  return (
    <div className="drafting-settings__tab-body drafting-settings__quick-properties">
      <div className="drafting-settings__top-row">
        <label className="drafting-settings__check">
          <input
            id="drafting-settings-qp-display"
            type="checkbox"
            checked={qpOn}
            disabled={qpDisabled}
            onChange={event => onToggleQuickProperties(event.target.checked)}
          />
          <span>{t('drafting_settings.qp.display_on_selection')}</span>
        </label>
      </div>
      <fieldset className="drafting-settings__group-box">
        <legend>{t('drafting_settings.qp.palette_display')}</legend>
        <label className="drafting-settings__radio-row">
          <input
            id="drafting-settings-qp-all-objects"
            type="radio"
            name="drafting-settings-qp-display"
            checked={qpMode === 1}
            disabled={qpDisabled || !qpOn}
            onChange={onSelectAllObjects}
          />
          <span>{t('drafting_settings.qp.all_objects')}</span>
        </label>
        <label
          className="drafting-settings__radio-row"
          title={!qpCustomizationKnown ? unavailable : undefined}
        >
          <input
            id="drafting-settings-qp-specified"
            type="radio"
            name="drafting-settings-qp-display"
            checked={qpMode === 2}
            disabled={qpSpecifiedDisabled}
            title={!qpCustomizationKnown ? unavailable : undefined}
            onChange={onSelectSpecifiedObjects}
          />
          <span>{t('drafting_settings.qp.specified_properties')}</span>
        </label>
      </fieldset>
      <fieldset className="drafting-settings__group-box">
        <legend>{t('drafting_settings.qp.palette_location')}</legend>
        <label className="drafting-settings__radio-row">
          <input
            id="drafting-settings-qp-cursor-dependent"
            type="radio"
            name="drafting-settings-qp-location"
            checked={qpLocation === 0}
            disabled={qpLocationDisabled}
            onChange={() => onSelectLocation(0)}
          />
          <span>{t('drafting_settings.qp.cursor_dependent')}</span>
        </label>
        <div
          className="drafting-settings__subrow"
          title={!qpConfigKnown ? unavailable : undefined}
        >
          <label htmlFor="drafting-settings-qp-quadrant">
            {t('drafting_settings.qp.quadrant')}
          </label>
          <select
            id="drafting-settings-qp-quadrant"
            className="drafting-settings__sub-input"
            value={qpQuadrant}
            disabled={qpPlacementDisabled}
            title={!qpConfigKnown ? unavailable : undefined}
            onChange={event => onSelectQuadrant(event.target.value)}
          >
            {QUICK_PROPERTIES_QUADRANT_OPTIONS.map(option => (
              <option key={option.token} value={option.token}>{t(option.labelKey)}</option>
            ))}
          </select>
        </div>
        <div
          className="drafting-settings__subrow"
          title={!qpConfigKnown ? unavailable : undefined}
        >
          <label htmlFor="drafting-settings-qp-distance">
            {t('drafting_settings.qp.distance_pixels')}
          </label>
          <input
            id="drafting-settings-qp-distance"
            className="drafting-settings__sub-input"
            type="text"
            inputMode="numeric"
            value={qpDistanceText}
            disabled={qpPlacementDisabled}
            aria-invalid={qpDistanceErrorKey !== null}
            title={!qpConfigKnown ? unavailable : undefined}
            onChange={event => onDistanceChange(event.target.value)}
            onKeyDown={event => {
              if (event.key === 'Enter') {
                event.preventDefault();
                onDistanceCommit();
              } else if (event.key === 'Escape') onDistanceCancel();
            }}
            onBlur={onDistanceCommit}
          />
          {qpDistanceErrorKey ? (
            <p className="drafting-settings__error" role="alert">{t(qpDistanceErrorKey)}</p>
          ) : null}
        </div>
        <label className="drafting-settings__radio-row">
          <input
            id="drafting-settings-qp-static"
            type="radio"
            name="drafting-settings-qp-location"
            checked={qpLocation === 1}
            disabled={qpLocationDisabled}
            onChange={() => onSelectLocation(1)}
          />
          <span>{t('drafting_settings.qp.static')}</span>
        </label>
      </fieldset>
      <fieldset className="drafting-settings__group-box">
        <legend>{t('drafting_settings.qp.palette_behavior')}</legend>
        <label
          className="drafting-settings__check"
          title={!qpConfigKnown ? unavailable : undefined}
        >
          <input
            id="drafting-settings-qp-collapse"
            type="checkbox"
            checked={qpAutoCollapse}
            disabled={qpPrefsDisabled}
            title={!qpConfigKnown ? unavailable : undefined}
            onChange={event => onToggleCollapse(event.target.checked)}
          />
          <span>{t('drafting_settings.qp.collapse_automatically')}</span>
        </label>
        <div
          className="drafting-settings__subrow"
          title={!qpConfigKnown ? unavailable : undefined}
        >
          <label htmlFor="drafting-settings-qp-min-rows">
            {t('drafting_settings.qp.minimum_rows')}
          </label>
          <input
            id="drafting-settings-qp-min-rows"
            className="drafting-settings__sub-input"
            type="text"
            inputMode="numeric"
            value={qpMinRowsText}
            disabled={qpPrefsDisabled}
            aria-invalid={qpMinRowsErrorKey !== null}
            title={!qpConfigKnown ? unavailable : undefined}
            onChange={event => onMinRowsChange(event.target.value)}
            onKeyDown={event => {
              if (event.key === 'Enter') {
                event.preventDefault();
                onMinRowsCommit();
              } else if (event.key === 'Escape') onMinRowsCancel();
            }}
            onBlur={onMinRowsCommit}
          />
          {qpMinRowsErrorKey ? (
            <p className="drafting-settings__error" role="alert">{t(qpMinRowsErrorKey)}</p>
          ) : null}
        </div>
      </fieldset>
    </div>
  );
}
