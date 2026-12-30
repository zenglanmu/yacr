// Direction Control dialog, opened from Drawing Units' Direction...
//
// The official dialog offers the four compass base angles (East 0.00, North
// 90.00, West 180.00, South 270.00) plus Other with an Angle: field and a
// Pick an Angle point button. This build writes the real persisted
// `angleBaseDegrees` through the existing typed command
// `UNITS ANGLE DIRECTION <preset|other X> <CW|CCW>` (preserving the document's
// current clockwise sense). Pick an Angle needs interactive picking and has no
// host model, so it stays disabled without inventing a value.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import type { CadUnits } from '../cad/units-format.ts';
import type { UnitsDirectionPreset } from '../cad/units-dialog.ts';
import {
  BASE_ANGLE_OPTIONS,
  directionDegreesText,
  directionDraft,
  directionDraftErrorKey,
  directionPlan,
  draftDegreesText,
  presetDegreesLabel,
} from '../cad/units-direction.ts';
import type { DirectionDraft } from '../cad/units-direction.ts';

export interface UnitsDirectionDialogProps {
  /** The host's real units block, or `null` when unavailable. */
  readonly units: CadUnits | null;
  readonly onClose: () => void;
  /** Called after a successful write with the new preset and normalized degrees text. */
  readonly onApplied?: (preset: UnitsDirectionPreset, degrees: string) => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

export function UnitsDirectionDialog({ units, onClose, onApplied }: UnitsDirectionDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const [draft, setDraft] = useState<DirectionDraft | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const dialogRef = useRef<HTMLElement | null>(null);
  const initialRef = useRef<HTMLInputElement | null>(null);
  const previousFocusRef = useRef<HTMLElement | null>(null);

  const activeDraft = draft ?? (units ? directionDraft(units) : null);
  const plan = units && activeDraft ? directionPlan(units, activeDraft) : null;
  const errorKey = activeDraft ? directionDraftErrorKey(activeDraft) : null;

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
        if (busy) return;
        event.preventDefault();
        event.stopPropagation();
        onClose();
        return;
      }
      if (event.key !== 'Tab') return;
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
  }, [busy, onClose]);

  function update(next: Partial<DirectionDraft>) {
    if (!units || !activeDraft) return;
    setDraft({ ...activeDraft, ...next });
    setError(null);
  }

  function selectPreset(preset: UnitsDirectionPreset) {
    if (!units || !activeDraft) return;
    setDraft({ ...activeDraft, preset, degrees: draftDegreesText(activeDraft, preset) });
    setError(null);
  }

  async function apply(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!plan || !plan.changed || plan.errorKey !== null || plan.command === null || busy) return;
    if (!activeDraft) return;
    setBusy(true);
    setError(null);
    try {
      const command = plan.command;
      await shell.submitCommand(command);
      const normalized = directionDegreesText(activeDraft);
      if (normalized !== null) onApplied?.(activeDraft.preset, normalized);
      setDraft(null);
      onClose();
    } catch (reason) {
      setError(t('units_direction.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  const disabled = busy || units === null || activeDraft === null;
  const describedBy = [
    errorKey !== null ? 'units-direction-plan-error' : null,
    error !== null ? 'units-direction-error' : null,
  ].filter(Boolean).join(' ');

  return createPortal(
    <div
      className="units-direction__backdrop"
      onPointerDown={event => {
        if (event.target === event.currentTarget && !busy) onClose();
      }}
    >
      <section
        ref={dialogRef}
        className="units-direction"
        role="dialog"
        aria-modal="true"
        aria-labelledby="units-direction-heading"
        aria-describedby={describedBy.length > 0 ? describedBy : undefined}
        data-testid="units-direction-dialog"
        tabIndex={-1}
      >
        <header className="units-direction__head">
          <h2 id="units-direction-heading">
            <Icon name="settings" size={15} />{t('units_direction.title')}
          </h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} disabled={busy} onClick={onClose} />
        </header>
        <div className="units-direction__body">
          {units === null || activeDraft === null ? (
            <p className="units-direction__notice" role="status">{t('units_dialog.no_units')}</p>
          ) : (
            <form id="units-direction-form" className="units-direction__form" onSubmit={event => { void apply(event); }}>
              <fieldset className="units-direction__group">
                <legend>{t('units_direction.base_angle')}</legend>
                {BASE_ANGLE_OPTIONS.map((option, index) => (
                  <label className="units-direction__radio" key={option.preset}>
                    <input
                      ref={index === 0 ? initialRef : undefined}
                      type="radio"
                      name="units-direction-preset"
                      value={option.preset}
                      checked={activeDraft.preset === option.preset}
                      disabled={disabled}
                      onChange={() => selectPreset(option.preset)}
                    />
                    <span>
                      {t(`units_dialog.direction.${option.preset}`)} {presetDegreesLabel(option.preset)}
                    </span>
                  </label>
                ))}
                <div className="units-direction__other">
                  <label className="units-direction__radio">
                    <input
                      type="radio"
                      name="units-direction-preset"
                      value="other"
                      checked={activeDraft.preset === 'other'}
                      disabled={disabled}
                      onChange={() => selectPreset('other')}
                    />
                    <span>{t('units_dialog.direction.other')}</span>
                  </label>
                  <label className="units-direction__angle" htmlFor="units-direction-angle">
                    <span>{t('units_direction.angle')}</span>
                    <input
                      id="units-direction-angle"
                      type="text"
                      inputMode="decimal"
                      value={activeDraft.degrees}
                      autoComplete="off"
                      spellCheck={false}
                      disabled={disabled || activeDraft.preset !== 'other'}
                      onChange={event => update({ preset: 'other', degrees: event.target.value })}
                    />
                  </label>
                  <span className="units-direction__pick-type">{t('units_direction.pick_type')}</span>
                </div>
              </fieldset>
              {errorKey !== null ? (
                <p id="units-direction-plan-error" className="units-direction__error" role="alert">{t(errorKey)}</p>
              ) : null}
              {error !== null ? (
                <p id="units-direction-error" className="units-direction__error" role="alert">{error}</p>
              ) : null}
              <footer className="units-direction__footer">
                <Button
                  type="button"
                  size="xs"
                  disabled
                  data-pending="true"
                  title={t('units_direction.pick_pending')}
                >
                  {t('units_direction.pick')}
                </Button>
                <span className="units-direction__spacer" />
                <Button
                  type="submit"
                  variant="solid"
                  size="xs"
                  icon="check"
                  iconSize={13}
                  disabled={disabled || !plan || !plan.changed || plan.errorKey !== null}
                  aria-busy={busy || undefined}
                >
                  {t('dialog.options.ok')}
                </Button>
                <Button type="button" disabled={busy} onClick={onClose}>{t('dialog.options.cancel')}</Button>
              </footer>
            </form>
          )}
        </div>
      </section>
    </div>,
    document.body,
  );
}
