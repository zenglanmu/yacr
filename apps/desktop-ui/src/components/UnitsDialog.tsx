// Drawing Units dialog (bare UNITS).
//
// Reads the document's real `cad_status.units` block and edits it through the
// existing typed UNITS commands (`UNITS <unit> <precision>`, `UNITS LENGTH`,
// `UNITS ANGLE`, `UNITS ANGLE DIRECTION`). The host owns validation, header
// revisions and persistence; this dialog stages a local draft and emits only
// the changed commands.
//
// Layout: Length (Type / Precision), Angle (Type / Precision / Clockwise),
// Insertion scale, Sample Output, Lighting, then OK / Cancel / Direction... /
// Help. Sample Output is derived live from the draft through the shared
// `units-format.ts` formatters. The inline Base direction / Base angle fields
// moved into the separate Direction Control dialog (Direction...), which writes
// the same real `angleBaseDegrees`. Insertion scaling and Lighting intensity
// units have no host model, so those controls stay disabled without inventing
// a value.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  ANGLE_FORMAT_TOKENS,
  LENGTH_FORMAT_TOKENS,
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

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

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
  const dialogRef = useRef<HTMLElement | null>(null);
  const initialRef = useRef<HTMLSelectElement | null>(null);
  const previousFocusRef = useRef<HTMLElement | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  const activeDraft = draft ?? (units ? unitsDraft(units) : null);
  const plan = units && activeDraft ? unitsDialogPlan(units, activeDraft) : null;
  const sample = activeDraft ? unitsSampleOutput(activeDraft) : null;

  useEffect(() => {
    previousFocusRef.current = document.activeElement instanceof HTMLElement
      ? document.activeElement
      : null;
    (initialRef.current ?? dialogRef.current)?.focus?.({ preventScroll: true });
    return () => {
      const target = previousFocusRef.current;
      previousFocusRef.current = null;
      if (target && document.contains(target) && typeof target.focus === 'function') {
        try {
          target.focus({ preventScroll: true });
        } catch {
          // The opener may have unmounted with the dialog owner.
        }
      }
    };
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key === 'Escape') {
        if (directionOpen || busy) return;
        event.preventDefault();
        event.stopPropagation();
        onClose();
        return;
      }
      if (event.key !== 'Tab' || directionOpen) return;
      const node = dialogRef.current;
      if (!node) return;
      const focusable = Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))
        .filter(element => element.getClientRects().length > 0);
      if (focusable.length === 0) {
        event.preventDefault();
        event.stopPropagation();
        node.focus();
        return;
      }
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      const active = document.activeElement;
      const inside = active !== null && node.contains(active);
      if (event.shiftKey && (!inside || active === first)) {
        event.preventDefault();
        event.stopPropagation();
        last.focus();
      } else if (!event.shiftKey && (!inside || active === last)) {
        event.preventDefault();
        event.stopPropagation();
        first.focus();
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [busy, onClose, directionOpen]);

  function update<K extends keyof UnitsDraft>(field: K, value: UnitsDraft[K]) {
    if (!units) return;
    setDraft(previous => ({ ...(previous ?? unitsDraft(units)), [field]: value }));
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
    if (!plan || plan.errorKey !== null || busy) return;
    if (!plan.changed) {
      onClose();
      return;
    }
    setBusy(true);
    setError(null);
    try {
      for (const line of plan.commands) await shell.submitCommand(line);
      setDraft(null);
      onClose();
    } catch (reason) {
      setError(t('units_dialog.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  const disabled = busy || !hasDocument || units === null || activeDraft === null;
  const describedBy = [
    plan?.errorKey !== null && plan?.errorKey !== undefined ? 'units-dialog-plan-error' : null,
    error !== null ? 'units-dialog-error' : null,
  ].filter(Boolean).join(' ');

  return createPortal(
    <div
      className="units-dialog__backdrop"
      onPointerDown={event => {
        if (event.target === event.currentTarget && !busy) onClose();
      }}
    >
      <section
        ref={dialogRef}
        className="units-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="units-dialog-heading"
        aria-describedby={describedBy.length > 0 ? describedBy : undefined}
        data-testid="units-dialog"
        tabIndex={-1}
      >
        <header className="units-dialog__head">
          <h2 id="units-dialog-heading"><Icon name="settings" size={15} />{t('units_dialog.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} disabled={busy} onClick={onClose} />
        </header>
        <div className="units-dialog__body">
          {!hasDocument ? (
            <p className="units-dialog__notice" role="status">{t('units_dialog.no_document')}</p>
          ) : units === null || activeDraft === null ? (
            <p className="units-dialog__notice" role="status">{t('units_dialog.no_units')}</p>
          ) : (
            <form id="units-dialog-form" className="units-dialog__form" onSubmit={event => { void apply(event); }}>
              <div className="units-dialog__layout">
                <fieldset className="units-dialog__group">
                  <legend>{t('units_dialog.section_length')}</legend>
                  <label className="units-dialog__field">
                    <span>{t('units_dialog.length_format')}</span>
                    <select
                      id="units-length-format"
                      ref={initialRef}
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
                </fieldset>
                <fieldset className="units-dialog__group">
                  <legend>{t('units_dialog.section_angle')}</legend>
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
                </fieldset>
                <fieldset className="units-dialog__group units-dialog__group--wide">
                  <legend>{t('units_dialog.section_insertion_scale')}</legend>
                  <label className="units-dialog__field">
                    <span>{t('units_dialog.insertion_scale_label')}</span>
                    <select
                      id="units-insertion-scale"
                      value=""
                      disabled
                      data-pending="true"
                      title={t('units_dialog.insertion_scale_unavailable')}
                      onChange={() => {}}
                    >
                      <option value="">{t('units_dialog.value_unknown')}</option>
                    </select>
                  </label>
                </fieldset>
                <fieldset className="units-dialog__group units-dialog__group--wide">
                  <legend>{t('units_dialog.section_sample_output')}</legend>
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
                </fieldset>
                <fieldset className="units-dialog__group units-dialog__group--wide">
                  <legend>{t('units_dialog.section_lighting')}</legend>
                  <label className="units-dialog__field">
                    <span>{t('units_dialog.lighting_label')}</span>
                    <select
                      id="units-lighting-units"
                      value=""
                      disabled
                      data-pending="true"
                      title={t('units_dialog.lighting_unavailable')}
                      onChange={() => {}}
                    >
                      <option value="">{t('units_dialog.value_unknown')}</option>
                    </select>
                  </label>
                </fieldset>
              </div>
              {plan?.errorKey !== null && plan?.errorKey !== undefined ? (
                <p id="units-dialog-plan-error" className="units-dialog__error" role="alert">{t(plan.errorKey)}</p>
              ) : null}
            </form>
          )}
          {error !== null ? <p id="units-dialog-error" className="units-dialog__error" role="alert">{error}</p> : null}
        </div>
        <footer className="units-dialog__footer">
          <Button
            type="submit"
            form="units-dialog-form"
            variant="solid"
            size="xs"
            disabled={disabled || !plan || plan.errorKey !== null}
            aria-busy={busy || undefined}
          >
            {t('dialog.options.ok')}
          </Button>
          <Button type="button" size="xs" disabled={busy} onClick={onClose}>{t('dialog.options.cancel')}</Button>
          <Button
            type="button"
            size="xs"
            disabled={disabled}
            onClick={() => setDirectionOpen(true)}
          >
            {t('units_dialog.direction_button')}
          </Button>
          <Button
            type="button"
            size="xs"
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
