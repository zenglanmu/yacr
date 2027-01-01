// The HPGAPTOL gap-tolerance field shared by every HATCH surface.
//
// It is a pure view over the host's reported value plus the one local draft:
//
//   * the shown value comes from `cad_status.systemVariables[]` (the HPGAPTOL
//     row, `cad/hatch-gap-tolerance.ts`) and never from a local mirror or a
//     guessed default;
//   * Enter (or the inline apply button) sends `SETVAR HPGAPTOL <text>`
//     through the shell's one command funnel, the same write SETVAR/SYSVDLG
//     use; Escape drops the draft and shows the host value again; the host's
//     status echo is the only thing that moves the shown value after a write;
//   * text outside the host's own grammar is refused here, before any write,
//     with a catalog sentence (never clamped, never sent); a write the host
//     refuses still reaches the user through the existing error banner and
//     command history — the control never claims the change landed;
//   * without a drawing open, when the host does not project HPGAPTOL, or when
//     the shared admission does not admit the SETVAR write (a read-only viewer
//     carrier), the field is disabled instead of pretending.
import React, { useEffect, useId, useRef, useState } from 'react';
import { Icon } from '../icons.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  HATCH_GAP_ADMISSION_LINE,
  HATCH_GAP_APPLY_KEY,
  HATCH_GAP_FAILED_KEY,
  HATCH_GAP_HINT_KEY,
  HATCH_GAP_INVALID_KEY,
  HATCH_GAP_LABEL_KEY,
  HATCH_GAP_UNAVAILABLE_KEY,
  hatchGapToleranceErrorKey,
  hatchGapToleranceSetCommand,
  hatchGapToleranceValue,
} from '../cad/hatch-gap-tolerance.ts';
import './hatch-gap-tolerance.css';

export interface HatchGapToleranceFieldProps {
  /** Disable while the owner is writing (the Hatch Edit dialog's busy lock). */
  readonly disabled?: boolean;
  /** Render the visible label (the Hatch Options panel); the dialog row supplies it. */
  readonly showLabel?: boolean;
  /** Focus the input on mount (the chrome-local dialog). */
  readonly autoFocus?: boolean;
  /** Called after the write was queued (the chrome-local dialog closes on it). */
  readonly onApplied?: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function HatchGapToleranceField({
  disabled: ownerBusy = false,
  showLabel = false,
  autoFocus = false,
  onApplied,
}: HatchGapToleranceFieldProps) {
  const { t } = useI18n();
  const shell = useShell();
  const inputId = useId();
  const hintId = useId();
  const inputRef = useRef<HTMLInputElement | null>(null);
  const autoFocused = useRef(false);
  const [draft, setDraft] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const label = t(HATCH_GAP_LABEL_KEY);
  const hostValue = hatchGapToleranceValue(shell.status);
  const hostAvailable = hostValue !== null;
  const loading = Boolean(shell.status?.loading);
  const hasDocument = Boolean(shell.status?.documentLabel) && !loading;
  // The shared admission answers for the command name and the document gate;
  // the representative value is valid so the answer is never about the payload.
  const admitted = shell.canCommand(HATCH_GAP_ADMISSION_LINE);
  const disabled = busy || ownerBusy || !hasDocument || !hostAvailable || !admitted;
  const shown = draft ?? hostValue ?? '';
  const hint = !hasDocument
    ? t('hatch_edit.no_document')
    : t(hostAvailable ? HATCH_GAP_HINT_KEY : HATCH_GAP_UNAVAILABLE_KEY);
  const title = busy
    ? t('linux.busy')
    : !hasDocument
      ? t('hatch_edit.no_document')
      : !hostAvailable
        ? t(HATCH_GAP_UNAVAILABLE_KEY)
        : hint;

  useEffect(() => {
    if (!autoFocus || disabled || autoFocused.current) return;
    const target = inputRef.current;
    if (target === null) return;
    autoFocused.current = true;
    target.focus({ preventScroll: true });
  }, [autoFocus, disabled]);

  async function commit(): Promise<void> {
    if (disabled) return;
    const text = draft;
    if (text === null) return;
    const errorKey = hatchGapToleranceErrorKey(text);
    if (errorKey !== null) {
      setError(t(errorKey));
      return;
    }
    const line = hatchGapToleranceSetCommand(text);
    if (line === null) {
      setError(t(HATCH_GAP_INVALID_KEY));
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(line);
    } catch (reason) {
      setBusy(false);
      setError(t(HATCH_GAP_FAILED_KEY, { reason: reasonText(reason) }));
      return;
    }
    // The host echo is the only value shown afterwards: clearing the draft
    // returns the field to the reported value (unchanged if the host refused,
    // with the refusal in the existing error banner/history).
    setDraft(null);
    setBusy(false);
    onApplied?.();
  }

  function onKeyDown(event: React.KeyboardEvent<HTMLInputElement>): void {
    // An IME owns its Enter/Escape (including the legacy keyCode 229).
    if (event.nativeEvent.isComposing || event.keyCode === 229) return;
    if (event.key === 'Escape') {
      // A typed draft is cancelled here without closing the owner dialog or
      // cancelling the running HATCH tool; an untouched field lets the owner
      // handle Escape (blur / close).
      if (draft === null && error === null) return;
      event.preventDefault();
      event.stopPropagation();
      setDraft(null);
      setError(null);
      return;
    }
    if (event.key === 'Enter') {
      // Commit only this field: never submit the Hatch Edit form's OK or the
      // running tool's Enter step.
      event.preventDefault();
      event.stopPropagation();
      void commit();
    }
  }

  return (
    <span
      className="hatch-gap"
      data-hatch-gap-field="true"
      role="group"
      aria-label={label}
      title={title}
    >
      {showLabel ? (
        <label className="hatch-gap__label" htmlFor={inputId} title={label}>{label}</label>
      ) : null}
      <input
        ref={inputRef}
        id={inputId}
        className="hatch-gap__input"
        type="text"
        inputMode="decimal"
        autoComplete="off"
        spellCheck={false}
        value={shown}
        placeholder={hostAvailable ? undefined : t('system_variables.not_stored')}
        disabled={disabled}
        aria-label={label}
        aria-invalid={error !== null ? true : undefined}
        aria-describedby={hintId}
        title={title}
        data-hatch-gap-input="true"
        onChange={event => {
          setDraft(event.target.value);
          setError(null);
        }}
        onKeyDown={onKeyDown}
      />
      <button
        type="button"
        className="hatch-gap__apply"
        aria-label={t(HATCH_GAP_APPLY_KEY)}
        title={disabled ? title : t(HATCH_GAP_APPLY_KEY)}
        disabled={disabled || draft === null}
        onClick={() => { void commit(); }}
      >
        <Icon name="check" size={12} />
      </button>
      <span className="hatch-gap__hint" id={hintId}>{hint}</span>
      {error !== null ? (
        <span className="hatch-gap__error" role="alert">{error}</span>
      ) : null}
    </span>
  );
}
