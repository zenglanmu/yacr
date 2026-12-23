// The Model Info > Units page display: the edit controls for the real document
// units block plus the Apply action. The dialog owns the draft, busy and error
// state and the awaiting UNITS command funnel; this page only renders the props
// and callbacks it receives.
import type { Translator } from '../../i18n.ts';
import type { UnitsDraft } from '../../cad/units-dialog.ts';
import { DisabledCheck, Group } from './ConceptModelInfoControls.tsx';

export interface ConceptModelInfoUnitsOption {
  readonly token: string;
  readonly labelKey?: string;
  readonly disabled?: boolean;
}

function UnitsSelect({
  labelKey,
  t,
  value,
  options,
  disabled,
  title,
  onChange,
}: {
  readonly labelKey: string;
  readonly t: Translator;
  readonly value: string;
  readonly options: readonly ConceptModelInfoUnitsOption[];
  readonly disabled: boolean;
  readonly title: string;
  readonly onChange?: (value: string) => void;
}) {
  return (
    <label className="concept-model-info__field" title={disabled ? title : undefined}>
      <span className="concept-model-info__field-label">{t(labelKey)}</span>
      <select
        className="concept-model-info__select"
        value={value}
        disabled={disabled}
        title={disabled ? title : undefined}
        aria-label={t(labelKey)}
        onChange={event => onChange?.(event.target.value)}
      >
        {options.map(option => (
          <option key={option.token} value={option.token} disabled={option.disabled === true}>
            {option.labelKey === undefined ? option.token : t(option.labelKey)}
          </option>
        ))}
      </select>
    </label>
  );
}

export function ConceptModelInfoUnitsPage({
  t,
  activeDraft,
  disabled,
  applyDisabled,
  applyTitle,
  unavailableTitle,
  unavailableOptions,
  precisionOptions,
  lengthFormatOptions,
  lengthUnitOptions,
  angleFormatOptions,
  directionOptions,
  emptyKey,
  planErrorKey,
  submitError,
  busy,
  onUpdate,
  onApply,
}: {
  readonly t: Translator;
  readonly activeDraft: UnitsDraft | null;
  readonly disabled: boolean;
  readonly applyDisabled: boolean;
  readonly applyTitle: string | undefined;
  readonly unavailableTitle: string;
  readonly unavailableOptions: readonly ConceptModelInfoUnitsOption[];
  readonly precisionOptions: readonly ConceptModelInfoUnitsOption[];
  readonly lengthFormatOptions: readonly ConceptModelInfoUnitsOption[];
  readonly lengthUnitOptions: readonly ConceptModelInfoUnitsOption[];
  readonly angleFormatOptions: readonly ConceptModelInfoUnitsOption[];
  readonly directionOptions: readonly ConceptModelInfoUnitsOption[];
  readonly emptyKey: string | null;
  readonly planErrorKey: string | null;
  readonly submitError: string | null;
  readonly busy: boolean;
  readonly onUpdate: <K extends keyof UnitsDraft>(field: K, value: UnitsDraft[K]) => void;
  readonly onApply: () => void;
}) {
  return (
    <>
      {emptyKey !== null ? (
        <p className="concept-model-info__empty">{t(emptyKey)}</p>
      ) : null}
      <Group titleKey="concept.model_info.units.format" t={t}>
        <UnitsSelect
          labelKey="concept.model_info.units.length_format"
          t={t}
          value={activeDraft?.lengthFormat ?? ''}
          options={lengthFormatOptions}
          disabled={disabled}
          title={unavailableTitle}
          onChange={value => onUpdate('lengthFormat', value as UnitsDraft['lengthFormat'])}
        />
        <UnitsSelect
          labelKey="concept.model_info.units.length_unit"
          t={t}
          value={activeDraft?.lengthUnit ?? ''}
          options={lengthUnitOptions}
          disabled={disabled}
          title={unavailableTitle}
          onChange={value => onUpdate('lengthUnit', value as UnitsDraft['lengthUnit'])}
        />
        <UnitsSelect
          labelKey="concept.model_info.units.area"
          t={t}
          value=""
          options={unavailableOptions}
          disabled
          title={unavailableTitle}
        />
        <UnitsSelect
          labelKey="concept.model_info.units.volume"
          t={t}
          value=""
          options={unavailableOptions}
          disabled
          title={unavailableTitle}
        />
        <UnitsSelect
          labelKey="concept.model_info.units.precision"
          t={t}
          value={activeDraft?.lengthPrecision ?? ''}
          options={precisionOptions}
          disabled={disabled}
          title={unavailableTitle}
          onChange={value => onUpdate('lengthPrecision', value)}
        />
        <DisabledCheck labelKey="concept.model_info.units.enable_length_snapping" t={t} />
        {activeDraft?.lengthFormat === 'architectural' ? (
          <DisabledCheck labelKey="concept.model_info.units.force_display_zero" t={t} />
        ) : null}
        {activeDraft?.lengthFormat === 'decimal' || activeDraft?.lengthFormat === 'fractional' ? (
          <DisabledCheck labelKey="concept.model_info.units.display_units_format" t={t} />
        ) : null}
      </Group>
      <Group titleKey="concept.model_info.units.angle" t={t}>
        <UnitsSelect
          labelKey="concept.model_info.units.angle_format"
          t={t}
          value={activeDraft?.angleFormat ?? ''}
          options={angleFormatOptions}
          disabled={disabled}
          title={unavailableTitle}
          onChange={value => onUpdate('angleFormat', value as UnitsDraft['angleFormat'])}
        />
        <UnitsSelect
          labelKey="concept.model_info.units.angle_precision"
          t={t}
          value={activeDraft?.anglePrecision ?? ''}
          options={precisionOptions}
          disabled={disabled}
          title={unavailableTitle}
          onChange={value => onUpdate('anglePrecision', value)}
        />
        <UnitsSelect
          labelKey="concept.model_info.units.angle_direction"
          t={t}
          value={activeDraft?.directionPreset ?? ''}
          options={directionOptions}
          disabled={disabled}
          title={unavailableTitle}
          onChange={value => onUpdate('directionPreset', value as UnitsDraft['directionPreset'])}
        />
        {activeDraft?.directionPreset === 'other' ? (
          <label className="concept-model-info__field" title={disabled ? unavailableTitle : undefined}>
            <span className="concept-model-info__field-label">
              {t('units_dialog.direction_degrees')}
            </span>
            <input
              type="text"
              className="concept-model-info__input"
              value={activeDraft.directionDegrees}
              disabled={disabled}
              inputMode="decimal"
              title={disabled ? unavailableTitle : undefined}
              aria-label={t('units_dialog.direction_degrees')}
              onChange={event => onUpdate('directionDegrees', event.target.value)}
            />
          </label>
        ) : null}
        <label
          className={`concept-model-info__check${disabled ? ' is-disabled' : ''}`}
          title={disabled ? unavailableTitle : undefined}
        >
          <input
            type="checkbox"
            checked={activeDraft?.angleClockwise ?? false}
            disabled={disabled}
            onChange={event => onUpdate('angleClockwise', event.target.checked)}
          />
          <span>{t('units_dialog.clockwise')}</span>
        </label>
        <DisabledCheck labelKey="concept.model_info.units.enable_angle_snapping" t={t} />
      </Group>
      {planErrorKey !== null ? (
        <p className="concept-model-info__error" role="alert">{t(planErrorKey)}</p>
      ) : null}
      {submitError !== null ? <p className="concept-model-info__error" role="alert">{submitError}</p> : null}
      <div className="concept-model-info__units-actions">
        <button
          type="button"
          className="concept-model-info__button concept-model-info__button--primary"
          disabled={applyDisabled}
          title={applyTitle}
          aria-busy={busy || undefined}
          onClick={() => { void onApply(); }}
        >
          {t('concept.model_info.units.apply')}
        </button>
        <p className="concept-model-info__apply-note">
          {t('concept.model_info.units.apply_note')}
        </p>
      </div>
    </>
  );
}
