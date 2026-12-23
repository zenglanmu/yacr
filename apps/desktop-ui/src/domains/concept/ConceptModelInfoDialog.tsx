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
  modelInfoStatistics,
} from './model-info.ts';
import type {
  ConceptModelInfoCategoryId,
  ModelInfoFileSource,
  ModelInfoStatRow,
  ModelInfoStatusSource,
} from './model-info.ts';
import { ConceptModelInfoFilePage } from './ConceptModelInfoFilePage.tsx';
import { ConceptModelInfoComponentsPage } from './ConceptModelInfoComponentsPage.tsx';
import { ConceptModelInfoCreditsPage } from './ConceptModelInfoCreditsPage.tsx';
import { ConceptModelInfoDimensionsPage } from './ConceptModelInfoDimensionsPage.tsx';
import { ConceptModelInfoRenderingPage } from './ConceptModelInfoRenderingPage.tsx';
import { ConceptModelInfoStatisticsPage } from './ConceptModelInfoStatisticsPage.tsx';
import { ConceptModelInfoTextPage } from './ConceptModelInfoTextPage.tsx';
import { DisabledCheck, Group } from './ConceptModelInfoControls.tsx';
import {
  AnimationPage,
  ClassificationsPage,
  GeoPage,
} from './ConceptModelInfoStaticPages.tsx';
import { ConceptModelInfoSidebar } from './ConceptModelInfoSidebar.tsx';
import type { ModelInfoCreditsView } from './model-info-credits.ts';
import { modelInfoCredits } from './model-info-credits.ts';
import type { ModelInfoRenderingView } from './model-info-rendering.ts';
import { modelInfoRendering } from './model-info-rendering.ts';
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

interface ModelInfoPageInputs {
  readonly t: Translator;
  readonly status: ModelInfoStatusSource | null;
  readonly fileSource: ModelInfoFileSource | null;
  readonly credits: ModelInfoCreditsView;
  readonly rendering: ModelInfoRenderingView;
  readonly statisticsRows: readonly ModelInfoStatRow[];
  readonly purgeAdmitted: boolean;
  readonly purgeTitle: string;
  readonly auditAdmitted: boolean;
  readonly auditTitle: string;
  readonly runPurge: () => void;
  readonly runAudit: () => void;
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
  inputs: ModelInfoPageInputs,
): React.ReactNode {
  const { t, status, fileSource } = inputs;
  switch (id) {
    case 'animation':
      return <AnimationPage t={t} />;
    case 'classifications':
      return <ClassificationsPage t={t} />;
    case 'components':
      return <ConceptModelInfoComponentsPage t={t} />;
    case 'credits':
      return <ConceptModelInfoCreditsPage t={t} view={inputs.credits} />;
    case 'dimensions':
      return <ConceptModelInfoDimensionsPage t={t} />;
    case 'file':
      return <ConceptModelInfoFilePage t={t} source={fileSource} />;
    case 'geo-location':
      return <GeoPage t={t} />;
    case 'rendering':
      return <ConceptModelInfoRenderingPage t={t} view={inputs.rendering} />;
    case 'statistics':
      return (
        <ConceptModelInfoStatisticsPage
          t={t}
          rows={inputs.statisticsRows}
          purgeAdmitted={inputs.purgeAdmitted}
          purgeTitle={inputs.purgeTitle}
          auditAdmitted={inputs.auditAdmitted}
          auditTitle={inputs.auditTitle}
          runPurge={inputs.runPurge}
          runAudit={inputs.runAudit}
        />
      );
    case 'text':
      return <ConceptModelInfoTextPage t={t} />;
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

  function registerTab(id: ConceptModelInfoCategoryId, node: HTMLButtonElement | null): void {
    tabRefs.current[id] = node;
  }

  const status = shell.status as unknown as ModelInfoStatusSource | null;
  const fileSource: ModelInfoFileSource = {
    documentLabel: shell.documentLabel ?? status?.documentLabel ?? null,
    documentProperties: status?.documentProperties ?? null,
  };
  // The window reads the host status and owns the command actions; the
  // extracted pages only receive resolved views and callbacks as props.
  const creditsView = modelInfoCredits({
    documentLabel: shell.status?.documentLabel ?? null,
    loading: shell.status?.loading === true,
    documentProperties: shell.status?.documentProperties ?? null,
  });
  const renderingView = modelInfoRendering({
    documentLabel: shell.status?.documentLabel ?? null,
    loading: shell.status?.loading === true,
    visualStyle: shell.status?.visualStyle,
    bodyEdges: shell.status?.bodyEdges,
    bodyEdgeColor: shell.status?.bodyEdgeColor,
    guideStyle: shell.status?.guideStyle,
    msaaMode: shell.status?.msaaMode,
  });
  const statisticsRows = modelInfoStatistics(status);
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
  const auditAdmitted = shell.canCommand('AUDIT');
  const auditTitle = auditAdmitted
    ? t('concept.model_info.statistics.audit_hint')
    : t(
      shell.status?.documentLabel
        ? 'concept.model_info.unavailable'
        : 'units_dialog.no_document',
    );
  function runAudit(): void {
    if (!shell.canCommand('AUDIT')) return;
    // The audit report is presented by the shared chrome. Closing this window
    // first keeps that feedback visible instead of stacking two overlays.
    closeConceptModelInfoDialog();
    shell.runCommand('AUDIT');
  }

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
          <ConceptModelInfoSidebar
            t={t}
            active={active}
            registerTab={registerTab}
            onSelect={selectConceptModelInfoCategory}
            onKeyDown={onCategoryKeyDown}
          />
          <div
            className="concept-model-info__content"
            role="tabpanel"
            id={`concept-model-info-panel-${active}`}
            aria-labelledby={`concept-model-info-tab-${active}`}
          >
            {renderPage(active, {
              t,
              status,
              fileSource,
              credits: creditsView,
              rendering: renderingView,
              statisticsRows,
              purgeAdmitted,
              purgeTitle,
              auditAdmitted,
              auditTitle,
              runPurge,
              runAudit,
            })}
          </div>
        </div>
      </section>
    </div>
  );
}
