// The Model Info window: a fixed overlay with the eleven-category sidebar and
// the selected page. The shared open flag, active category store, focus and
// keyboard wiring, host status reads and command actions live in
// `useModelInfoDialog.ts`; this module gates on the open flag, renders the
// overlay/sidebar/page wiring and keeps the editable Units draft state.
import React, { useState } from 'react';
import { Icon } from '../../icons.tsx';
import { useShell } from '../../context.ts';
import type { Translator } from '../../i18n.ts';
import {
  closeConceptModelInfoDialog,
  selectConceptModelInfoCategory,
} from './model-info-dialog.ts';
import { unitsDraft } from '../../cad/units-dialog.ts';
import type { UnitsDraft } from '../../cad/units-dialog.ts';
import type {
  ConceptModelInfoCategoryId,
  ModelInfoStatusSource,
} from './model-info.ts';
import { ConceptModelInfoFilePage } from './ConceptModelInfoFilePage.tsx';
import { ConceptModelInfoComponentsPage } from './ConceptModelInfoComponentsPage.tsx';
import { ConceptModelInfoCreditsPage } from './ConceptModelInfoCreditsPage.tsx';
import { ConceptModelInfoDimensionsPage } from './ConceptModelInfoDimensionsPage.tsx';
import { ConceptModelInfoRenderingPage } from './ConceptModelInfoRenderingPage.tsx';
import { ConceptModelInfoStatisticsPage } from './ConceptModelInfoStatisticsPage.tsx';
import { ConceptModelInfoTextPage } from './ConceptModelInfoTextPage.tsx';
import { ConceptModelInfoUnitsPage } from './ConceptModelInfoUnitsPage.tsx';
import type { ConceptModelInfoUnitsOption } from './ConceptModelInfoUnitsPage.tsx';
import {
  AnimationPage,
  ClassificationsPage,
  GeoPage,
} from './ConceptModelInfoStaticPages.tsx';
import { ConceptModelInfoSidebar } from './ConceptModelInfoSidebar.tsx';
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
import { useModelInfoDialog } from './useModelInfoDialog.ts';
import type { ModelInfoPageInputs } from './useModelInfoDialog.ts';
import './concept-model-info.css';

function unitsReasonText(reason: unknown): string {
  return reason instanceof Error ? reason.message : String(reason ?? '');
}

const UNAVAILABLE_OPTIONS: readonly ConceptModelInfoUnitsOption[] = Object.freeze([
  Object.freeze({ token: '', labelKey: 'units_dialog.value_unknown' }),
]);

const UNIT_PRECISION_OPTIONS: readonly ConceptModelInfoUnitsOption[] = Object.freeze(
  MODEL_INFO_PRECISION_OPTIONS.map(value => Object.freeze({ token: String(value) })),
);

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
  const emptyKey = !hasDocument
    ? 'units_dialog.no_document'
    : units === null
      ? 'concept.model_info.units.unavailable'
      : null;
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
    <ConceptModelInfoUnitsPage
      t={t}
      activeDraft={activeDraft}
      disabled={disabled}
      applyDisabled={applyDisabled}
      applyTitle={applyTitle}
      unavailableTitle={unavailableTitle}
      unavailableOptions={UNAVAILABLE_OPTIONS}
      precisionOptions={UNIT_PRECISION_OPTIONS}
      lengthFormatOptions={lengthFormatOptions}
      lengthUnitOptions={lengthUnitOptions}
      angleFormatOptions={angleFormatOptions}
      directionOptions={directionOptions}
      emptyKey={emptyKey}
      planErrorKey={plan?.errorKey ?? null}
      submitError={error}
      busy={busy}
      onUpdate={update}
      onApply={applyUnits}
    />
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

export function ConceptModelInfoDialog() {
  const model = useModelInfoDialog();
  const { t, open, active, registerTab, onCategoryKeyDown } = model;

  if (!open) return null;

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
            {renderPage(active, model)}
          </div>
        </div>
      </section>
    </div>
  );
}
