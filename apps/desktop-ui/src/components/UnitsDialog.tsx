// AutoCAD-style Drawing Units dialog (bare UNITS).
//
// Reads the document's real `cad_status.units` block and edits it through the
// existing typed UNITS commands (`UNITS <unit> <precision>`, `UNITS LENGTH`,
// `UNITS ANGLE`, `UNITS ANGLE DIRECTION`). The host owns validation, header
// revisions and persistence; this dialog stages a local draft and emits only
// the changed commands. `$INSUNITS` insertion scaling is not modelled.
import React, { useEffect, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  ANGLE_FORMAT_TOKENS,
  DIRECTION_PRESETS,
  LENGTH_FORMAT_TOKENS,
  LENGTH_UNIT_TOKENS,
  PRECISION_OPTIONS,
  unitsDialogPlan,
  unitsDraft,
} from '../cad/units-dialog.ts';
import type { UnitsDraft } from '../cad/units-dialog.ts';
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
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  const activeDraft = draft ?? (units ? unitsDraft(units) : null);
  const plan = units && activeDraft ? unitsDialogPlan(units, activeDraft) : null;

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  function update<K extends keyof UnitsDraft>(field: K, value: UnitsDraft[K]) {
    if (!units) return;
    setDraft(previous => ({ ...(previous ?? unitsDraft(units)), [field]: value }));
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
            <form className="units-dialog__form" onSubmit={event => { void apply(event); }}>
              <div className="units-dialog__layout">
                <section className="units-dialog__card">
                  <h3 className="units-dialog__section">{t('units_dialog.section_length')}</h3>
                  <label className="units-dialog__field">
                    <span>{t('units_dialog.length_unit')}</span>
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
                  <label className="units-dialog__field">
                    <span>{t('units_dialog.direction')}</span>
                    <select
                      id="units-direction-preset"
                      value={activeDraft.directionPreset}
                      disabled={disabled}
                      onChange={event => update('directionPreset', event.target.value as UnitsDraft['directionPreset'])}
                    >
                      {DIRECTION_PRESETS.map(preset => (
                        <option key={preset} value={preset}>{t(`units_dialog.direction.${preset}`)}</option>
                      ))}
                    </select>
                  </label>
                  {activeDraft.directionPreset === 'other' ? (
                    <label className="units-dialog__field">
                      <span>{t('units_dialog.direction_degrees')}</span>
                      <input
                        id="units-direction-degrees"
                        type="text"
                        inputMode="decimal"
                        value={activeDraft.directionDegrees}
                        autoComplete="off"
                        spellCheck={false}
                        disabled={disabled}
                        onChange={event => update('directionDegrees', event.target.value)}
                      />
                    </label>
                  ) : null}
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
              </div>
              {plan?.errorKey !== null && plan?.errorKey !== undefined ? (
                <p className="units-dialog__error" role="alert">{t(plan.errorKey)}</p>
              ) : null}
              <div className="units-dialog__actions">
                <Button
                  size="xs"
                  disabled={disabled || draft === null}
                  onClick={() => { setDraft(null); setError(null); }}
                >
                  {t('units_dialog.reset')}
                </Button>
                <Button
                  type="submit"
                  variant="solid"
                  size="xs"
                  icon="check"
                  iconSize={13}
                  disabled={disabled || !plan || !plan.changed || plan.errorKey !== null}
                  aria-busy={busy || undefined}
                >
                  {t('units_dialog.apply')}
                </Button>
              </div>
            </form>
          )}
          {error !== null ? <p className="units-dialog__error" role="alert">{error}</p> : null}
        </div>
        <footer className="units-dialog__footer">
          <Button onClick={onClose}>{t('dialog.options.close')}</Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
