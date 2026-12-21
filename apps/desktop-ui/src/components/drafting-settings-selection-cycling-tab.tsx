// Drafting Settings > Selection Cycling page.
//
// Official layout: Allow selection cycling on top, then the "Selection Cycling"
// group box with Display selection cycling list box, the indented Cursor-
// dependent placement rows (Quadrant and Distance in pixels), Static and Show
// title bar.
//
// Allow selection cycling is the one live control: it writes SELECTIONCYCLING
// through the ordinary `SETVAR` funnel and reads the host echo. The list-box
// display, placement and title bar remain disabled placeholders that keep the
// official shape and carry a short neutral reason.
import { useI18n } from '../context.ts';
import { QUICK_PROPERTIES_QUADRANT_OPTIONS } from './drafting-settings-fields.ts';

export interface SelectionCyclingTabProps {
  readonly hasDocument: boolean;
  readonly selectionCyclingKnown: boolean;
  readonly scOn: boolean;
  readonly scDisabled: boolean;
  readonly onToggleSelectionCycling: (next: boolean) => void;
}

export function SelectionCyclingTab({
  hasDocument,
  selectionCyclingKnown,
  scOn,
  scDisabled,
  onToggleSelectionCycling,
}: SelectionCyclingTabProps) {
  const { t } = useI18n();
  if (!hasDocument) {
    return (
      <p className="drafting-settings__notice" role="status">
        {t('drafting_settings.no_document')}
      </p>
    );
  }
  if (!selectionCyclingKnown) {
    return (
      <p className="drafting-settings__notice" role="status">
        {t('drafting_settings.sc.unavailable')}
      </p>
    );
  }
  const reason = t('drafting_settings.unavailable');
  return (
    <div className="drafting-settings__tab-body drafting-settings__selection-cycling">
      <div className="drafting-settings__top-row">
        <label className="drafting-settings__check">
          <input
            id="drafting-settings-sc-allow"
            type="checkbox"
            checked={scOn}
            disabled={scDisabled}
            onChange={event => onToggleSelectionCycling(event.target.checked)}
          />
          <span>{t('drafting_settings.sc.allow')}</span>
        </label>
      </div>
      <fieldset className="drafting-settings__group-box">
        <legend>{t('drafting_settings.sc.group')}</legend>
        <label className="drafting-settings__check" data-pending="true" title={reason}>
          <input
            id="drafting-settings-sc-list-box"
            type="checkbox"
            checked
            disabled
            readOnly
            data-pending="true"
            title={reason}
          />
          <span>{t('drafting_settings.sc.list_box')}</span>
        </label>
        <label className="drafting-settings__radio-row" data-pending="true" title={reason}>
          <input
            id="drafting-settings-sc-cursor-dependent"
            type="radio"
            name="drafting-settings-sc-location"
            checked
            disabled
            readOnly
            data-pending="true"
            title={reason}
          />
          <span>{t('drafting_settings.sc.cursor_dependent')}</span>
        </label>
        <div className="drafting-settings__subrow" data-pending="true" title={reason}>
          <label htmlFor="drafting-settings-sc-quadrant">
            {t('drafting_settings.sc.quadrant')}
          </label>
          <select
            id="drafting-settings-sc-quadrant"
            className="drafting-settings__sub-input"
            defaultValue="bottom-right"
            disabled
            data-pending="true"
            title={reason}
          >
            {QUICK_PROPERTIES_QUADRANT_OPTIONS.map(option => (
              <option key={option.token} value={option.token}>{t(option.labelKey)}</option>
            ))}
          </select>
        </div>
        <div className="drafting-settings__subrow" data-pending="true" title={reason}>
          <label htmlFor="drafting-settings-sc-distance">
            {t('drafting_settings.sc.distance_pixels')}
          </label>
          <input
            id="drafting-settings-sc-distance"
            className="drafting-settings__sub-input"
            type="text"
            value="25"
            readOnly
            disabled
            data-pending="true"
            title={reason}
          />
        </div>
        <label className="drafting-settings__radio-row" data-pending="true" title={reason}>
          <input
            id="drafting-settings-sc-static"
            type="radio"
            name="drafting-settings-sc-location"
            checked={false}
            disabled
            readOnly
            data-pending="true"
            title={reason}
          />
          <span>{t('drafting_settings.sc.static')}</span>
        </label>
        <label className="drafting-settings__check" data-pending="true" title={reason}>
          <input
            id="drafting-settings-sc-title-bar"
            type="checkbox"
            checked
            disabled
            readOnly
            data-pending="true"
            title={reason}
          />
          <span>{t('drafting_settings.sc.show_title_bar')}</span>
        </label>
      </fieldset>
    </div>
  );
}
