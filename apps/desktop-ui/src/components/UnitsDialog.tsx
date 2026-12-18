// AutoCAD-style Drawing Units dialog (bare UNITS).
//
// Reads the document's real `cad_status.units` block and edits it through the
// existing typed UNITS commands (`UNITS <unit> <precision>`, `UNITS LENGTH`,
// `UNITS ANGLE`, `UNITS ANGLE DIRECTION`). The host owns validation, header
// revisions and persistence; this dialog stages a local draft and emits only
// the changed commands.
//
// Official 2024 layout: Length (Type / Precision), Angle (Type / Precision /
// Clockwise), Insertion scale, Sample Output, Lighting, then OK / Cancel /
// Direction... / Help. Sample Output is derived live from the draft through the
// shared `units-format.ts` formatters. The inline Base direction / Base angle
// fields moved into the separate Direction Control dialog (Direction...), which
// writes the same real `angleBaseDegrees`. `$INSUNITS` insertion scaling and
// Lighting intensity units are not modelled, so those controls are disabled
// with pending reasons. The host-only declared `lengthUnit` stays inside the
// Length group, explicitly labelled as an extension rather than Insertion
// scale.
import React, { useEffect, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  ANGLE_FORMAT_TOKENS,
  LENGTH_FORMAT_TOKENS,
  LENGTH_UNIT_TOKENS,
  PRECISION_OPTIONS,
  unitsDialogPlan,
  unitsDraft,
} from '../cad/units-dialog.ts';
import type { UnitsDraft } from '../cad/units-dialog.ts';
import { unitsSampleOutput } from '../cad/units-sample-output.ts';
import { UnitsDirectionDialog } from './UnitsDirectionDialog.tsx';
import './units-dialog.css';

export interface UnitsDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function UnitsDialog({ onClose }: UnitsDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const units = shell.status?.units ?? null;
  const [draft, setDraft] = useState<UnitsDraft | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [directionOpen, setDirectionOpen] = useState(false);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  const activeDraft = draft ?? (units ? unitsDraft(units) : null);
  const plan = units && activeDraft ? unitsDialogPlan(units, activeDraft) : null;
  const sample = activeDraft ? unitsSampleOutput(activeDraft) : null;

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      if (directionOpen) return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose, directionOpen]);

  function update<K extends keyof UnitsDraft>(field: K, value: UnitsDraft[K]) {
    if (!units) return;
    setDraft(previous => ({ ...(previous ?? unitsDraft(units)), [field]: value }));
    setError(null);
  }

  function resetDraft() {
    setDraft(null);
    setError(null);
  }

  function onDirectionApplied(preset: UnitsDraft['directionPreset'], degrees: string) {
    if (!units) return;
    setDraft(previous => {
      const base = previous ?? unitsDraft(units);
      return { ...base, directionPreset: preset, directionDegrees: degrees };
    });
    setError(null);
  }

  async function apply(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!plan || !plan.changed || plan.errorKey !== null || busy) return;
    setBusy(true);
    setError(null);
    try {
      for (const line of plan.commands) await shell.submitCommand(line);
      setDraft(null);
    } catch (reason) {
      setError(t('units_dialog.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  const disabled = busy || !hasDocument || units === null || activeDraft === null;

  return createPortal(
    <div
      className="units-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        className="units-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="units-dialog-heading"
        data-testid="units-dialog"
      >
        <header className="units-dialog__head">
          <h2 id="units-dialog-heading"><Icon name="settings" size={15} />{t('units_dialog.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="units-dialog__body">
          <p className="units-dialog__hint">{t('units_dialog.hint')}</p>
          {!hasDocument ? (
            <p className="units-dialog__notice" role="status">{t('units_dialog.no_document')}</p>
          ) : units === null || activeDraft === null ? (
            <p className="units-dialog__notice" role="status">{t('units_dialog.no_units')}</p>
          ) : (
            <form id="units-dialog-form" className="units-dialog__form" onSubmit={event => { void apply(event); }}>
              <div className="units-dialog__layout">
                <section className="units-dialog__card">
                  <h3 className="units-dialog__section">{t('units_dialog.section_length')}</h3>
                  <label className="units-dialog__field">
                    <span>{t('units_dialog.length_format')}</span>
                    <select
                      id="units-length-format"
                      value={activeDraft.lengthFormat}
                      disabled={disabled}
                      onChange={event => update('lengthFormat', event.target.value as UnitsDraft['lengthFormat'])}
                    >
                      {LENGTH_FORMAT_TOKENS.map(format => (
                        <option key={format} value={format}>{t(`units_dialog.length_format.${format}`)}</option>
                      ))}
                    </select>
                  </label>
                  <label className="units-dialog__field">
                    <span>{t('units_dialog.precision')}</span>
                    <select
                      id="units-length-precision"
                      value={activeDraft.lengthPrecision}
                      disabled={disabled}
                      onChange={event => update('lengthPrecision', event.target.value)}
                    >
                      {PRECISION_OPTIONS.map(value => (
                        <option key={value} value={String(value)}>{value}</option>
                      ))}
                    </select>
                  </label>
                  <label className="units-dialog__field">
                    <span>{t('units_dialog.length_unit_ext')}</span>
                    <select
                      id="units-length-unit"
                      value={activeDraft.lengthUnit}
                      disabled={disabled}
                      onChange={event => update('lengthUnit', event.target.value as UnitsDraft['lengthUnit'])}
                    >
                      {activeDraft.lengthUnit === '' ? (
                        <option value="">{t('units_dialog.unit.unknown')}</option>
                      ) : null}
                      {LENGTH_UNIT_TOKENS.map(unit => (
                        <option key={unit} value={unit}>{t(`units_dialog.unit.${unit}`)}</option>
                      ))}
                    </select>
                  </label>
                  <p className="units-dialog__ext-note">{t('units_dialog.length_unit_ext_note')}</p>
                </section>
                <section className="units-dialog__card">
                  <h3 className="units-dialog__section">{t('units_dialog.section_angle')}</h3>
                  <label className="units-dialog__field">
                    <span>{t('units_dialog.angle_format')}</span>
                    <select
                      id="units-angle-format"
                      value={activeDraft.angleFormat}
                      disabled={disabled}
                      onChange={event => update('angleFormat', event.target.value as UnitsDraft['angleFormat'])}
                    >
                      {ANGLE_FORMAT_TOKENS.map(format => (
                        <option key={format} value={format}>{t(`units_dialog.angle_format.${format}`)}</option>
                      ))}
                    </select>
                  </label>
                  <label className="units-dialog__field">
                    <span>{t('units_dialog.precision')}</span>
                    <select
                      id="units-angle-precision"
                      value={activeDraft.anglePrecision}
                      disabled={disabled}
                      onChange={event => update('anglePrecision', event.target.value)}
                    >
                      {PRECISION_OPTIONS.map(value => (
                        <option key={value} value={String(value)}>{value}</option>
                      ))}
                    </select>
                  </label>
                  <label className="units-dialog__check">
                    <input
                      id="units-angle-clockwise"
                      type="checkbox"
                      checked={activeDraft.angleClockwise}
                      disabled={disabled}
                      onChange={event => update('angleClockwise', event.target.checked)}
                    />
                    <span>{t('units_dialog.clockwise')}</span>
                  </label>
                </section>
                <section className="units-dialog__card units-dialog__card--wide">
                  <h3 className="units-dialog__section">{t('units_dialog.section_insertion_scale')}</h3>
                  <label className="units-dialog__field">
                    <span>{t('units_dialog.insertion_scale_label')}</span>
                    <select
                      id="units-insertion-scale"
                      value=""
                      disabled
                      data-pending="true"
                      aria-describedby="units-insertion-scale-pending"
                      onChange={() => {}}
                    >
                      <option value="">{t('units_dialog.pending_value')}</option>
                    </select>
                  </label>
                  <p id="units-insertion-scale-pending" className="units-dialog__pending-note" data-pending="true">
                    {t('units_dialog.insertion_scale_pending')}
                  </p>
                </section>
                <section className="units-dialog__card units-dialog__card--wide">
                  <h3 className="units-dialog__section">{t('units_dialog.section_sample_output')}</h3>
                  <dl className="units-dialog__sample">
                    <dt>{t('units_dialog.sample_length')}</dt>
                    <dd data-testid="units-sample-length">
                      {sample?.valid ? sample.lengthText : '—'}
                    </dd>
                    <dt>{t('units_dialog.sample_angle')}</dt>
                    <dd data-testid="units-sample-angle">
                      {sample?.valid ? sample.angleText : '—'}
                    </dd>
                  </dl>
                </section>
                <section className="units-dialog__card units-dialog__card--wide">
                  <h3 className="units-dialog__section">{t('units_dialog.section_lighting')}</h3>
                  <label className="units-dialog__field">
                    <span>{t('units_dialog.lighting_label')}</span>
                    <select
                      id="units-lighting-units"
                      value=""
                      disabled
                      data-pending="true"
                      aria-describedby="units-lighting-units-pending"
                      onChange={() => {}}
                    >
                      <option value="">{t('units_dialog.pending_value')}</option>
                    </select>
                  </label>
                  <p id="units-lighting-units-pending" className="units-dialog__pending-note" data-pending="true">
                    {t('units_dialog.lighting_pending')}
                  </p>
                </section>
              </div>
              {plan?.errorKey !== null && plan?.errorKey !== undefined ? (
                <p className="units-dialog__error" role="alert">{t(plan.errorKey)}</p>
              ) : null}
              <p className="units-dialog__pending-note" data-pending="true">
                {t('units_dialog.pending_note')}
              </p>
            </form>
          )}
          {error !== null ? <p className="units-dialog__error" role="alert">{error}</p> : null}
        </div>
        <footer className="units-dialog__footer">
          <Button
            type="button"
            size="xs"
            disabled={disabled || draft === null}
            onClick={resetDraft}
          >
            {t('units_dialog.reset')}
          </Button>
          <span className="units-dialog__spacer" />
          <Button
            type="submit"
            form="units-dialog-form"
            variant="solid"
            size="xs"
            icon="check"
            iconSize={13}
            disabled={disabled || !plan || !plan.changed || plan.errorKey !== null}
            aria-busy={busy || undefined}
          >
            {t('dialog.options.ok')}
          </Button>
          <Button type="button" onClick={onClose}>{t('dialog.options.cancel')}</Button>
          <Button
            type="button"
            disabled={disabled}
            onClick={() => setDirectionOpen(true)}
          >
            {t('units_dialog.direction_button')}
          </Button>
          <Button
            type="button"
            disabled
            data-pending="true"
            title={t('dialog.options.help_pending')}
          >
            {t('dialog.options.help')}
          </Button>
        </footer>
        {directionOpen && units !== null ? (
          <UnitsDirectionDialog
            units={units}
            onClose={() => setDirectionOpen(false)}
            onApplied={onDirectionApplied}
          />
        ) : null}
      </section>
    </div>,
    document.body,
  );
}
