// The Model Info window: a fixed overlay with the eleven-category sidebar and
// the selected page. The component gates itself on the open flag and is mounted
// by the host dialog layer. Real values come from `cad_status`; controls without
// a backing store or command stay disabled with a neutral title.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import type { Translator } from '../../i18n.ts';
import {
  closeConceptModelInfoDialog,
  conceptModelInfoDialogCategory,
  conceptModelInfoDialogOpen,
  selectConceptModelInfoCategory,
  subscribeConceptModelInfoDialog,
} from './model-info-dialog.ts';
import { unitsDraft } from '../../cad/units-dialog.ts';
import type { UnitsDraft } from '../../cad/units-dialog.ts';
import {
  CONCEPT_MODEL_INFO_CATEGORIES,
  modelInfoFile,
  modelInfoStatistics,
} from './model-info.ts';
import type {
  ConceptModelInfoCategoryId,
  ModelInfoFileSource,
  ModelInfoStatusSource,
  ModelInfoValueRow,
} from './model-info.ts';
import {
  MODEL_INFO_FILE_FIELDS,
  modelInfoFileApplyDisabled,
  modelInfoFileDraft,
  modelInfoFileEditable,
  modelInfoFilePlan,
  modelInfoFileSnapshot,
} from './model-info-file.ts';
import type { ModelInfoFileEditDraft, ModelInfoFileField } from './model-info-file.ts';
import {
  MODEL_INFO_ANGLE_FORMAT_OPTIONS,
  MODEL_INFO_DIRECTION_OPTIONS,
  MODEL_INFO_LENGTH_FORMAT_OPTIONS,
  MODEL_INFO_LENGTH_UNIT_OPTIONS,
  MODEL_INFO_PRECISION_OPTIONS,
  modelInfoUnitsApplyDisabled,
  modelInfoUnitsDraft,
  modelInfoUnitsEditable,
  modelInfoUnitsPlan,
} from './model-info-units.ts';
import './concept-model-info.css';

function Group({
  titleKey,
  t,
  children,
}: {
  readonly titleKey: string;
  readonly t: Translator;
  readonly children: React.ReactNode;
}) {
  return (
    <section className="concept-model-info__group" aria-label={t(titleKey)}>
      <h3 className="concept-model-info__group-title">{t(titleKey)}</h3>
      {children}
    </section>
  );
}

function DisabledCheck({ labelKey, t }: { readonly labelKey: string; readonly t: Translator }) {
  const title = t('concept.model_info.unavailable');
  return (
    <label className="concept-model-info__check is-disabled" title={title}>
      <input type="checkbox" disabled />
      <span>{t(labelKey)}</span>
    </label>
  );
}

function DisabledSpinbox({ labelKey, t }: { readonly labelKey: string; readonly t: Translator }) {
  const title = t('concept.model_info.unavailable');
  return (
    <span className="concept-model-info__spinbox" title={title}>
      <input
        type="text"
        className="concept-model-info__spin"
        value=""
        readOnly
        disabled
        aria-label={t(labelKey)}
      />
      <span className="concept-model-info__spin-buttons" aria-hidden="true">
        <span />
        <span />
      </span>
    </span>
  );
}

function DisabledButton({
  labelKey,
  t,
  className,
}: {
  readonly labelKey: string;
  readonly t: Translator;
  readonly className?: string;
}) {
  return (
    <button
      type="button"
      className={className ?? 'concept-model-info__button'}
      title={t('concept.model_info.unavailable')}
      disabled
    >
      {t(labelKey)}
    </button>
  );
}

function ValueField({ row, t }: { readonly row: ModelInfoValueRow; readonly t: Translator }) {
  const text = row.available
    ? row.valueKey !== undefined
      ? t(row.valueKey)
      : row.value ?? ''
    : '';
  const title = row.available
    ? t('concept.model_info.read_only')
    : t('concept.model_info.unavailable');
  return (
    <div className="concept-model-info__field">
      <span className="concept-model-info__field-label">{t(row.labelKey)}</span>
      <input
        type="text"
        className="concept-model-info__input"
        value={text}
        readOnly
        disabled
        title={title}
        aria-label={t(row.labelKey)}
      />
    </div>
  );
}

function AnimationPage({ t }: { readonly t: Translator }) {
  return (
    <>
      <Group titleKey="concept.model_info.animation.scene_transitions" t={t}>
        <DisabledCheck labelKey="concept.model_info.animation.enable_scene_transitions" t={t} />
        <div className="concept-model-info__row">
          <DisabledSpinbox labelKey="concept.model_info.animation.scene_transitions" t={t} />
          <span className="concept-model-info__unit">{t('concept.model_info.animation.seconds')}</span>
        </div>
      </Group>
      <Group titleKey="concept.model_info.animation.scene_delay" t={t}>
        <div className="concept-model-info__row">
          <DisabledSpinbox labelKey="concept.model_info.animation.scene_delay" t={t} />
          <span className="concept-model-info__unit">{t('concept.model_info.animation.seconds')}</span>
        </div>
      </Group>
    </>
  );
}

function ClassificationsPage({ t }: { readonly t: Translator }) {
  return (
    <Group titleKey="concept.model_info.classifications.group" t={t}>
      <div className="concept-model-info__row concept-model-info__row--stacked">
        <ul
          className="concept-model-info__list"
          aria-label={t('concept.model_info.classifications.list_label')}
          title={t('concept.model_info.unavailable')}
        >
          <li className="concept-model-info__list-item is-disabled">
            {t('concept.model_info.unavailable')}
          </li>
        </ul>
      </div>
      <div className="concept-model-info__button-row">
        <DisabledButton labelKey="concept.model_info.classifications.import" t={t} />
      </div>
    </Group>
  );
}

function ComponentsPage({ t }: { readonly t: Translator }) {
  return (
    <Group titleKey="concept.model_info.components.group" t={t}>
      <div className="concept-model-info__row concept-model-info__row--stacked">
        <DisabledCheck labelKey="concept.model_info.components.hide_rest" t={t} />
        <DisabledCheck labelKey="concept.model_info.components.hide_similar" t={t} />
        <DisabledCheck labelKey="concept.model_info.components.show_axes" t={t} />
      </div>
    </Group>
  );
}

function CreditsPage({ t }: { readonly t: Translator }) {
  return (
    <>
      <Group titleKey="concept.model_info.credits.model_credit" t={t}>
        <div className="concept-model-info__button-row">
          <DisabledButton labelKey="concept.model_info.credits.claim" t={t} />
        </div>
      </Group>
      <Group titleKey="concept.model_info.credits.authors" t={t}>
        <ul
          className="concept-model-info__list"
          aria-label={t('concept.model_info.credits.authors')}
          title={t('concept.model_info.unavailable')}
        >
          <li className="concept-model-info__list-item is-disabled">
            {t('concept.model_info.unavailable')}
          </li>
        </ul>
      </Group>
    </>
  );
}

function DimensionsPage({ t }: { readonly t: Translator }) {
  return (
    <>
      <Group titleKey="concept.model_info.dimensions.font" t={t}>
        <div className="concept-model-info__button-row">
          <DisabledButton labelKey="concept.model_info.dimensions.fonts" t={t} />
          <DisabledButton labelKey="concept.model_info.dimensions.color" t={t} />
        </div>
      </Group>
      <Group titleKey="concept.model_info.dimensions.leader" t={t}>
        <div className="concept-model-info__field">
          <span className="concept-model-info__field-label">
            {t('concept.model_info.dimensions.leader')}
          </span>
          <input
            type="text"
            className="concept-model-info__input"
            value=""
            readOnly
            disabled
            title={t('concept.model_info.unavailable')}
            aria-label={t('concept.model_info.dimensions.leader')}
          />
        </div>
      </Group>
      <Group titleKey="concept.model_info.dimensions.alignment" t={t}>
        <fieldset className="concept-model-info__radio-group" disabled>
          <label className="concept-model-info__radio" title={t('concept.model_info.unavailable')}>
            <input type="radio" name="concept-model-info-dimension-alignment" disabled />
            <span>{t('concept.model_info.dimensions.align_screen')}</span>
          </label>
          <label className="concept-model-info__radio" title={t('concept.model_info.unavailable')}>
            <input type="radio" name="concept-model-info-dimension-alignment" disabled />
            <span>{t('concept.model_info.dimensions.align_dimension')}</span>
          </label>
        </fieldset>
      </Group>
    </>
  );
}

function FilePage({
  t,
  source,
}: {
  readonly t: Translator;
  readonly source: ModelInfoFileSource | null;
}) {
  const shell = useShell();
  const snapshot = modelInfoFileSnapshot(source);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;
  const [draft, setDraft] = useState<ModelInfoFileEditDraft | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const active = snapshot === null ? null : draft ?? modelInfoFileDraft(snapshot);
  const plan = modelInfoFilePlan(snapshot, active);
  const editable = modelInfoFileEditable(hasDocument, snapshot);
  const disabled = busy || !editable || active === null;
  const applyDisabled = modelInfoFileApplyDisabled(editable, plan, busy);
  const unavailableTitle = t('concept.model_info.unavailable');
  const applyTitle = applyDisabled
    ? !hasDocument
      ? t('concept.model_info.file.empty')
      : snapshot === null
        ? t('concept.model_info.file.unavailable')
        : plan !== null && plan.errorKey !== null
          ? t(plan.errorKey)
          : plan !== null && !plan.changed
            ? t('concept.model_info.file.apply_no_changes')
            : unavailableTitle
    : undefined;
  const nameRow = modelInfoFile(source).rows.find(row => row.id === 'name') ?? null;

  function updateField(field: ModelInfoFileField, value: string) {
    if (!snapshot) return;
    setDraft(previous => {
      const base = previous ?? modelInfoFileDraft(snapshot);
      return base === null ? previous : { ...base, fields: { ...base.fields, [field]: value } };
    });
    setError(null);
  }

  function updateCustom(name: string, value: string) {
    if (!snapshot) return;
    setDraft(previous => {
      const base = previous ?? modelInfoFileDraft(snapshot);
      return base === null
        ? previous
        : { ...base, customValues: { ...base.customValues, [name]: value } };
    });
    setError(null);
  }

  // Mirror the Units page: sequential real `DWGPROPS ...` lines through the
  // shared submit funnel. A thrown rejection keeps the draft and shows the
  // original reason; lines already sent stay applied (the host is the
  // authority). The page never writes a submitted value into its own fields:
  // clearing the draft lets the next host status re-seed them.
  async function applyFile() {
    if (!plan || plan.errorKey !== null || !plan.changed || busy) return;
    setBusy(true);
    setError(null);
    try {
      for (const line of plan.commands) await shell.submitCommand(line);
      setDraft(null);
    } catch (reason) {
      setError(t('concept.model_info.file.error.failed', { reason: unitsReasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  return (
    <>
      {!hasDocument ? (
        <p className="concept-model-info__empty">{t('concept.model_info.file.empty')}</p>
      ) : snapshot === null ? (
        <p className="concept-model-info__empty">{t('concept.model_info.file.unavailable')}</p>
      ) : null}
      <Group titleKey="concept.model_info.file.group" t={t}>
        {nameRow ? <ValueField row={nameRow} t={t} /> : null}
        {MODEL_INFO_FILE_FIELDS.map(field => (
          <label key={field.id} className="concept-model-info__field">
            <span className="concept-model-info__field-label">{t(field.labelKey)}</span>
            <input
              type="text"
              className="concept-model-info__input"
              value={active?.fields[field.id] ?? ''}
              disabled={disabled}
              title={disabled ? unavailableTitle : undefined}
              aria-label={t(field.labelKey)}
              onChange={event => updateField(field.id, event.target.value)}
            />
          </label>
        ))}
      </Group>
      {snapshot && snapshot.custom.length > 0 ? (
        <Group titleKey="concept.model_info.file.custom" t={t}>
          {snapshot.custom.map(row => (
            <label key={row.name} className="concept-model-info__field">
              <span className="concept-model-info__field-label" title={row.name}>
                {row.name}
              </span>
              <input
                type="text"
                className="concept-model-info__input"
                value={active?.customValues[row.name] ?? row.value}
                disabled={disabled}
                title={disabled ? unavailableTitle : undefined}
                aria-label={row.name}
                onChange={event => updateCustom(row.name, event.target.value)}
              />
            </label>
          ))}
          <p className="concept-model-info__hint">{t('concept.model_info.file.custom_note')}</p>
        </Group>
      ) : null}
      {plan !== null && plan.errorKey !== null ? (
        <p className="concept-model-info__error" role="alert">{t(plan.errorKey)}</p>
      ) : null}
      {error !== null ? <p className="concept-model-info__error" role="alert">{error}</p> : null}
      <div className="concept-model-info__units-actions">
        <button
          type="button"
          className="concept-model-info__button concept-model-info__button--primary"
          disabled={applyDisabled}
          title={applyTitle}
          aria-busy={busy || undefined}
          onClick={() => { void applyFile(); }}
        >
          {t('concept.model_info.file.apply')}
        </button>
        <p className="concept-model-info__apply-note">
          {t('concept.model_info.file.apply_note')}
        </p>
      </div>
    </>
  );
}

function GeoPage({ t }: { readonly t: Translator }) {
  return (
    <>
      <Group titleKey="concept.model_info.geo.group" t={t}>
        <div className="concept-model-info__geo">
          <span className="concept-model-info__geo-icon" aria-hidden="true">
            <Icon name="pin" size={18} />
          </span>
          <span>{t('concept.model_info.geo.unavailable')}</span>
        </div>
        <div className="concept-model-info__button-row">
          <DisabledButton labelKey="concept.model_info.geo.add_location" t={t} />
        </div>
      </Group>
      <div className="concept-model-info__advanced">
        <h3 className="concept-model-info__advanced-title">
          {t('concept.model_info.geo.advanced')}
        </h3>
        <DisabledButton labelKey="concept.model_info.geo.set_manual" t={t} />
      </div>
    </>
  );
}

function RenderingPage({ t }: { readonly t: Translator }) {
  return (
    <Group titleKey="concept.model_info.rendering.group" t={t}>
      <DisabledCheck labelKey="concept.model_info.rendering.anti_aliased" t={t} />
    </Group>
  );
}

function StatisticsPage({
  t,
  status,
}: {
  readonly t: Translator;
  readonly status: ModelInfoStatusSource | null;
}) {
  const shell = useShell();
  const rows = modelInfoStatistics(status);
  // Bare PURGE is the shared Purge dialog selector: the chrome answers it with
  // the real candidate read and the dialog submits typed `PURGE <KIND> ...`
  // lines through the one command funnel. Admission decides whether it can run
  // right now (an open, idle document); the host stays the authority for every
  // candidate and result, so this page never reports a purge itself.
  const purgeAdmitted = shell.canCommand('PURGE');
  const purgeTitle = purgeAdmitted
    ? t('concept.model_info.statistics.purge_hint')
    : t(
      shell.status?.documentLabel
        ? 'concept.model_info.unavailable'
        : 'units_dialog.no_document',
    );

  function runPurge(): void {
    if (!shell.canCommand('PURGE')) return;
    // The Purge dialog is its own chrome surface. Closing this window first
    // leaves the real dialog unobstructed instead of stacking two overlays.
    closeConceptModelInfoDialog();
    shell.runCommand('PURGE');
  }

  return (
    <Group titleKey="concept.model_info.statistics.entire_model" t={t}>
      <DisabledCheck labelKey="concept.model_info.statistics.show_nested" t={t} />
      <table className="concept-model-info__table">
        <thead>
          <tr>
            <th scope="col">{t('concept.model_info.statistics.name')}</th>
            <th scope="col" className="concept-model-info__count-cell">
              {t('concept.model_info.statistics.count')}
            </th>
          </tr>
        </thead>
        <tbody>
          {rows.map(row => (
            <tr key={row.id}>
              <td>{t(row.labelKey)}</td>
              <td className="concept-model-info__count-cell">{row.count}</td>
            </tr>
          ))}
          {rows.length === 0 ? (
            <tr className="is-placeholder">
              <td colSpan={2}>{t('concept.model_info.statistics.empty')}</td>
            </tr>
          ) : null}
        </tbody>
      </table>
      <div className="concept-model-info__button-row">
        <button
          type="button"
          className="concept-model-info__button"
          disabled={!purgeAdmitted}
          title={purgeTitle}
          onClick={runPurge}
        >
          {t('concept.model_info.statistics.purge')}
        </button>
        {/* No repair command exists: the drawing audit is detect-only, so a
            button that claims to fix problems stays disabled with a neutral
            title rather than reporting an audit as a repair. */}
        <DisabledButton labelKey="concept.model_info.statistics.fix" t={t} />
      </div>
    </Group>
  );
}

function TextPage({ t }: { readonly t: Translator }) {
  return (
    <>
      <Group titleKey="concept.model_info.text.screen" t={t}>
        <div className="concept-model-info__button-row">
          <DisabledButton labelKey="concept.model_info.text.fonts" t={t} />
          <DisabledButton labelKey="concept.model_info.text.color" t={t} />
        </div>
      </Group>
      <Group titleKey="concept.model_info.text.leader" t={t}>
        <div className="concept-model-info__button-row">
          <DisabledButton labelKey="concept.model_info.text.fonts" t={t} />
          <DisabledButton labelKey="concept.model_info.text.color" t={t} />
        </div>
      </Group>
    </>
  );
}

interface UnitsOption {
  readonly token: string;
  readonly labelKey?: string;
  readonly disabled?: boolean;
}

const UNAVAILABLE_OPTIONS: readonly UnitsOption[] = Object.freeze([
  Object.freeze({ token: '', labelKey: 'units_dialog.value_unknown' }),
]);

const UNIT_PRECISION_OPTIONS: readonly UnitsOption[] = Object.freeze(
  MODEL_INFO_PRECISION_OPTIONS.map(value => Object.freeze({ token: String(value) })),
);

function unitsReasonText(reason: unknown): string {
  return reason instanceof Error ? reason.message : String(reason ?? '');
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
  readonly options: readonly UnitsOption[];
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

function UnitsPage({
  t,
  status,
}: {
  readonly t: Translator;
  readonly status: ModelInfoStatusSource | null;
}) {
  const shell = useShell();
  const units = status?.units ?? null;
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;
  const [draft, setDraft] = useState<UnitsDraft | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const activeDraft = draft ?? modelInfoUnitsDraft(units);
  const plan = modelInfoUnitsPlan(units, activeDraft);
  const editable = modelInfoUnitsEditable(hasDocument, units);
  const disabled = busy || !editable || activeDraft === null;
  const applyDisabled = modelInfoUnitsApplyDisabled(editable, plan, busy);
  const unavailableTitle = t('concept.model_info.unavailable');
  const applyTitle = applyDisabled
    ? !hasDocument
      ? t('units_dialog.no_document')
      : units === null
        ? t('concept.model_info.units.unavailable')
        : plan !== null && plan.errorKey === null && !plan.changed
          ? t('concept.model_info.units.apply_no_changes')
          : unavailableTitle
    : undefined;
  const lengthFormatOptions = activeDraft ? MODEL_INFO_LENGTH_FORMAT_OPTIONS : UNAVAILABLE_OPTIONS;
  const lengthUnitOptions = activeDraft
    ? [
      ...(activeDraft.lengthUnit === ''
        ? [Object.freeze({
          token: '',
          labelKey: 'concept.model_info.units.length_unit_unset',
          disabled: true,
        })]
        : []),
      ...MODEL_INFO_LENGTH_UNIT_OPTIONS,
    ]
    : UNAVAILABLE_OPTIONS;
  const angleFormatOptions = activeDraft ? MODEL_INFO_ANGLE_FORMAT_OPTIONS : UNAVAILABLE_OPTIONS;
  const directionOptions = activeDraft ? MODEL_INFO_DIRECTION_OPTIONS : UNAVAILABLE_OPTIONS;

  function update<K extends keyof UnitsDraft>(field: K, value: UnitsDraft[K]) {
    if (!units) return;
    const seed = unitsDraft(units);
    setDraft(previous => ({ ...(previous ?? seed), [field]: value }));
    setError(null);
  }

  // Mirror the Drawing Units apply: sequential real `UNITS ...` lines through
  // the shared submit funnel. A thrown rejection keeps the draft and shows the
  // original reason; lines already sent stay applied (the host is the
  // authority). A refusal the host reports is recorded by the shared command
  // log, and the next status refresh is what re-seeds the fields.
  async function applyUnits() {
    if (!plan || plan.errorKey !== null || !plan.changed || busy) return;
    setBusy(true);
    setError(null);
    try {
      for (const line of plan.commands) await shell.submitCommand(line);
      setDraft(null);
    } catch (reason) {
      setError(t('units_dialog.error.failed', { reason: unitsReasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  return (
    <>
      {!hasDocument ? (
        <p className="concept-model-info__empty">{t('units_dialog.no_document')}</p>
      ) : units === null ? (
        <p className="concept-model-info__empty">{t('concept.model_info.units.unavailable')}</p>
      ) : null}
      <Group titleKey="concept.model_info.units.format" t={t}>
        <UnitsSelect
          labelKey="concept.model_info.units.length_format"
          t={t}
          value={activeDraft?.lengthFormat ?? ''}
          options={lengthFormatOptions}
          disabled={disabled}
          title={unavailableTitle}
          onChange={value => update('lengthFormat', value as UnitsDraft['lengthFormat'])}
        />
        <UnitsSelect
          labelKey="concept.model_info.units.length_unit"
          t={t}
          value={activeDraft?.lengthUnit ?? ''}
          options={lengthUnitOptions}
          disabled={disabled}
          title={unavailableTitle}
          onChange={value => update('lengthUnit', value as UnitsDraft['lengthUnit'])}
        />
        <UnitsSelect
          labelKey="concept.model_info.units.area"
          t={t}
          value=""
          options={UNAVAILABLE_OPTIONS}
          disabled
          title={unavailableTitle}
        />
        <UnitsSelect
          labelKey="concept.model_info.units.volume"
          t={t}
          value=""
          options={UNAVAILABLE_OPTIONS}
          disabled
          title={unavailableTitle}
        />
        <UnitsSelect
          labelKey="concept.model_info.units.precision"
          t={t}
          value={activeDraft?.lengthPrecision ?? ''}
          options={UNIT_PRECISION_OPTIONS}
          disabled={disabled}
          title={unavailableTitle}
          onChange={value => update('lengthPrecision', value)}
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
          onChange={value => update('angleFormat', value as UnitsDraft['angleFormat'])}
        />
        <UnitsSelect
          labelKey="concept.model_info.units.angle_precision"
          t={t}
          value={activeDraft?.anglePrecision ?? ''}
          options={UNIT_PRECISION_OPTIONS}
          disabled={disabled}
          title={unavailableTitle}
          onChange={value => update('anglePrecision', value)}
        />
        <UnitsSelect
          labelKey="concept.model_info.units.angle_direction"
          t={t}
          value={activeDraft?.directionPreset ?? ''}
          options={directionOptions}
          disabled={disabled}
          title={unavailableTitle}
          onChange={value => update('directionPreset', value as UnitsDraft['directionPreset'])}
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
              onChange={event => update('directionDegrees', event.target.value)}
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
            onChange={event => update('angleClockwise', event.target.checked)}
          />
          <span>{t('units_dialog.clockwise')}</span>
        </label>
        <DisabledCheck labelKey="concept.model_info.units.enable_angle_snapping" t={t} />
      </Group>
      {plan?.errorKey !== null && plan?.errorKey !== undefined ? (
        <p className="concept-model-info__error" role="alert">{t(plan.errorKey)}</p>
      ) : null}
      {error !== null ? <p className="concept-model-info__error" role="alert">{error}</p> : null}
      <div className="concept-model-info__units-actions">
        <button
          type="button"
          className="concept-model-info__button concept-model-info__button--primary"
          disabled={applyDisabled}
          title={applyTitle}
          aria-busy={busy || undefined}
          onClick={() => { void applyUnits(); }}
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

function renderPage(
  id: ConceptModelInfoCategoryId,
  t: Translator,
  status: ModelInfoStatusSource | null,
  fileSource: ModelInfoFileSource | null,
): React.ReactNode {
  switch (id) {
    case 'animation':
      return <AnimationPage t={t} />;
    case 'classifications':
      return <ClassificationsPage t={t} />;
    case 'components':
      return <ComponentsPage t={t} />;
    case 'credits':
      return <CreditsPage t={t} />;
    case 'dimensions':
      return <DimensionsPage t={t} />;
    case 'file':
      return <FilePage t={t} source={fileSource} />;
    case 'geo-location':
      return <GeoPage t={t} />;
    case 'rendering':
      return <RenderingPage t={t} />;
    case 'statistics':
      return <StatisticsPage t={t} status={status} />;
    case 'text':
      return <TextPage t={t} />;
    case 'units':
      return <UnitsPage t={t} status={status} />;
  }
}

const EMPTY_TAB_REFS: Record<ConceptModelInfoCategoryId, HTMLButtonElement | null> = {
  animation: null,
  classifications: null,
  components: null,
  credits: null,
  dimensions: null,
  file: null,
  'geo-location': null,
  rendering: null,
  statistics: null,
  text: null,
  units: null,
};

export function ConceptModelInfoDialog() {
  const { t } = useI18n();
  const shell = useShell();
  const open = useSyncExternalStore(
    subscribeConceptModelInfoDialog,
    conceptModelInfoDialogOpen,
    conceptModelInfoDialogOpen,
  );
  // The store owns the selected category as well as the open flag: a deep link
  // from the status bar changes it before/while the window is open, and a tab
  // click writes it back, so there is one source and no stale local copy.
  const active = useSyncExternalStore(
    subscribeConceptModelInfoDialog,
    conceptModelInfoDialogCategory,
    conceptModelInfoDialogCategory,
  );
  const activeRef = useRef<ConceptModelInfoCategoryId>(active);
  activeRef.current = active;
  const tabRefs = useRef<Record<ConceptModelInfoCategoryId, HTMLButtonElement | null>>({
    ...EMPTY_TAB_REFS,
  });

  // Move focus into the window when it opens; Escape closes it and the opener
  // gets focus back when the window closes again.
  useEffect(() => {
    if (!open) return;
    const previous = document.activeElement;
    tabRefs.current[activeRef.current]?.focus();
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      closeConceptModelInfoDialog();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => {
      window.removeEventListener('keydown', onKeyDown, true);
      if (previous instanceof HTMLElement && previous.isConnected) previous.focus();
    };
  }, [open]);

  if (!open) return null;

  function focusCategory(index: number): void {
    const count = CONCEPT_MODEL_INFO_CATEGORIES.length;
    const next = CONCEPT_MODEL_INFO_CATEGORIES[(index + count) % count];
    selectConceptModelInfoCategory(next.id);
    tabRefs.current[next.id]?.focus();
  }

  function onCategoryKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, index: number): void {
    if (event.key === 'ArrowDown' || event.key === 'ArrowRight') {
      event.preventDefault();
      focusCategory(index + 1);
    } else if (event.key === 'ArrowUp' || event.key === 'ArrowLeft') {
      event.preventDefault();
      focusCategory(index - 1);
    } else if (event.key === 'Home') {
      event.preventDefault();
      focusCategory(0);
    } else if (event.key === 'End') {
      event.preventDefault();
      focusCategory(CONCEPT_MODEL_INFO_CATEGORIES.length - 1);
    }
  }

  const status = shell.status as unknown as ModelInfoStatusSource | null;
  const fileSource: ModelInfoFileSource = {
    documentLabel: shell.documentLabel ?? status?.documentLabel ?? null,
    documentProperties: status?.documentProperties ?? null,
  };

  return (
    <div
      className="concept-model-info-layer"
      onPointerDown={event => {
        if (event.target === event.currentTarget) closeConceptModelInfoDialog();
      }}
    >
      <section
        className="concept-model-info"
        role="dialog"
        aria-modal="true"
        aria-labelledby="concept-model-info-title"
      >
        <header className="concept-model-info__titlebar">
          <span className="concept-model-info__title-icon" aria-hidden="true">
            <Icon name="info" size={16} />
          </span>
          <h2 id="concept-model-info-title" className="concept-model-info__title">
            {t('concept.model_info.title')}
          </h2>
          <button
            type="button"
            className="concept-model-info__close-x"
            aria-label={t('concept.model_info.close')}
            title={t('concept.model_info.close')}
            onClick={closeConceptModelInfoDialog}
          >
            <Icon name="close" size={14} />
          </button>
        </header>
        <div className="concept-model-info__body">
          <div
            className="concept-model-info__categories"
            role="tablist"
            aria-orientation="vertical"
            aria-label={t('concept.model_info.categories')}
          >
            {CONCEPT_MODEL_INFO_CATEGORIES.map((category, index) => {
              const selected = category.id === active;
              return (
                <button
                  key={category.id}
                  ref={node => { tabRefs.current[category.id] = node; }}
                  type="button"
                  role="tab"
                  id={`concept-model-info-tab-${category.id}`}
                  className={`concept-model-info__category${selected ? ' is-active' : ''}`}
                  aria-selected={selected}
                  aria-controls={`concept-model-info-panel-${category.id}`}
                  tabIndex={selected ? 0 : -1}
                  onClick={() => selectConceptModelInfoCategory(category.id)}
                  onKeyDown={event => onCategoryKeyDown(event, index)}
                >
                  {t(category.labelKey)}
                </button>
              );
            })}
          </div>
          <div
            className="concept-model-info__content"
            role="tabpanel"
            id={`concept-model-info-panel-${active}`}
            aria-labelledby={`concept-model-info-tab-${active}`}
          >
            {renderPage(active, t, status, fileSource)}
          </div>
        </div>
      </section>
    </div>
  );
}
