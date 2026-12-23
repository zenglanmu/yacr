// Set Section Plane window: the six numeric inputs (origin X/Y/Z and normal
// X/Y/Z) that build one typed `SECTIONPLANE SET` line. The inputs start at the
// documented new-plane defaults and are never read from the host (there is no
// section-plane status read here). The command goes through the shell's one
// submit funnel; a refused result or a host error keeps the form open with the
// real sentence, and Escape/cancel closes without submitting.
import React, {
  useCallback,
  useEffect,
  useRef,
  useState,
  useSyncExternalStore,
} from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import type { CadCommandResult } from '../../cad/cad-command.ts';
import { useConfirmDialogFocus } from '../../components/confirm-focus.ts';
import {
  closeConceptSectionPlaneDialog,
  conceptSectionPlaneDialogOpen,
  SECTION_PLANE_DEFAULT_FIELDS,
  sectionPlaneFailureText,
  sectionPlaneSetCommand,
  sectionSubmitBaseline,
  sectionSubmitTransition,
  subscribeConceptSectionPlaneDialog,
} from './section-plane-dialog.ts';
import type {
  SectionFieldId,
  SectionPlaneFields,
  SectionSubmitAttempt,
} from './section-plane-dialog.ts';
import './concept-section-plane-dialog.css';

interface FieldConfig {
  readonly id: SectionFieldId;
  readonly key: keyof SectionPlaneFields;
  readonly axis: string;
  readonly labelKey: string;
}

const ORIGIN_FIELDS: readonly FieldConfig[] = Object.freeze([
  {
    id: 'origin_x',
    key: 'originX',
    axis: 'X',
    labelKey: 'concept.section_dialog.origin_x',
  },
  {
    id: 'origin_y',
    key: 'originY',
    axis: 'Y',
    labelKey: 'concept.section_dialog.origin_y',
  },
  {
    id: 'origin_z',
    key: 'originZ',
    axis: 'Z',
    labelKey: 'concept.section_dialog.origin_z',
  },
]);

const NORMAL_FIELDS: readonly FieldConfig[] = Object.freeze([
  {
    id: 'normal_x',
    key: 'normalX',
    axis: 'X',
    labelKey: 'concept.section_dialog.normal_x',
  },
  {
    id: 'normal_y',
    key: 'normalY',
    axis: 'Y',
    labelKey: 'concept.section_dialog.normal_y',
  },
  {
    id: 'normal_z',
    key: 'normalZ',
    axis: 'Z',
    labelKey: 'concept.section_dialog.normal_z',
  },
]);

function inputId(field: FieldConfig): string {
  return `concept-section-plane-${field.id.replace('_', '-')}`;
}

function SectionPlaneWindow() {
  const { t } = useI18n();
  const shell = useShell();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const firstFieldRef = useRef<HTMLInputElement | null>(null);
  const attemptRef = useRef<SectionSubmitAttempt | null>(null);
  const busyRef = useRef(false);
  const [fields, setFields] = useState<SectionPlaneFields>(
    () => ({ ...SECTION_PLANE_DEFAULT_FIELDS }),
  );
  const [invalidFields, setInvalidFields] = useState<readonly SectionFieldId[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState<SectionSubmitAttempt | null>(null);

  const busy = attempt !== null;
  busyRef.current = busy;
  const validation = sectionPlaneSetCommand(fields);
  const preview = validation.ok ? validation.command : null;
  const commandAvailable = shell.canCommand('SECTIONPLANE');
  const blockedKey = busy || shell.pending
    ? 'concept.section_dialog.busy'
    : !shell.documentOpen
      ? 'concept.section_dialog.disabled_no_document'
      : !commandAvailable
        ? 'concept.section_dialog.disabled_unavailable'
        : null;
  const submitDisabled = blockedKey !== null;

  // Escape closes only when no submit is in flight; the shared hook also traps
  // Tab inside the card, focuses the first field on open and restores focus.
  const cancel = useCallback(() => {
    if (busyRef.current) return;
    closeConceptSectionPlaneDialog();
  }, []);
  useConfirmDialogFocus({ dialog: dialogRef, initial: firstFieldRef }, cancel);

  // Settle the in-flight submit from the next result/status snapshot. Queue
  // admission alone is not success: the helper waits for the host's
  // SECTIONPLANE log entry or reports the host's own error sentence.
  useEffect(() => {
    if (attempt === null) return;
    const transition = sectionSubmitTransition({
      baseline: attempt.baseline,
      status: shell.status,
      commandResult: (shell.commandResult ?? null) as CadCommandResult | null,
    });
    if (transition.kind === 'wait') return;
    attemptRef.current = null;
    setAttempt(null);
    if (transition.kind === 'failed') {
      setError(sectionPlaneFailureText(t, transition.failure));
      return;
    }
    closeConceptSectionPlaneDialog();
  }, [attempt, shell.status, shell.commandResult, t]);

  function updateField(field: FieldConfig, value: string): void {
    if (busy) return;
    setFields(previous => ({ ...previous, [field.key]: value }));
    setInvalidFields([]);
    setError(null);
  }

  function resetDefaults(): void {
    if (busy) return;
    setFields({ ...SECTION_PLANE_DEFAULT_FIELDS });
    setInvalidFields([]);
    setError(null);
  }

  async function submit(): Promise<void> {
    if (attemptRef.current !== null || busy || shell.pending) return;
    if (!shell.documentOpen || !shell.canCommand('SECTIONPLANE')) return;
    const next = sectionPlaneSetCommand(fields);
    if (!next.ok) {
      setError(t(next.key));
      setInvalidFields(next.fields);
      return;
    }
    if (!shell.canCommand(next.command)) {
      setError(t('concept.section_dialog.failed', {
        reason: t('concept.section_dialog.disabled_unavailable'),
      }));
      return;
    }
    const pending: SectionSubmitAttempt = {
      command: next.command,
      baseline: sectionSubmitBaseline(
        shell.status,
        (shell.commandResult ?? null) as CadCommandResult | null,
      ),
    };
    attemptRef.current = pending;
    setAttempt(pending);
    setInvalidFields([]);
    setError(null);
    try {
      await shell.submitCommand(next.command);
    } catch (reason) {
      if (attemptRef.current !== pending) return;
      attemptRef.current = null;
      setAttempt(null);
      setError(t('concept.section_dialog.failed', {
        reason: reason instanceof Error ? reason.message : String(reason ?? ''),
      }));
    }
  }

  function renderFields(configs: readonly FieldConfig[], legendKey: string): React.ReactNode {
    return (
      <fieldset className="concept-section__group" disabled={busy}>
        <legend className="concept-section__legend">{t(legendKey)}</legend>
        <div className="concept-section__row">
          {configs.map(field => {
            const invalid = invalidFields.includes(field.id);
            const id = inputId(field);
            return (
              <label key={field.id} className="concept-section__field" htmlFor={id}>
                <span className="concept-section__axis" aria-hidden="true">{field.axis}</span>
                <input
                  ref={field.id === 'origin_x' ? firstFieldRef : undefined}
                  id={id}
                  className="concept-section__input"
                  type="text"
                  inputMode="decimal"
                  autoComplete="off"
                  spellCheck={false}
                  value={fields[field.key]}
                  disabled={busy}
                  aria-label={t(field.labelKey)}
                  aria-invalid={invalid ? true : undefined}
                  aria-describedby={error === null ? undefined : 'concept-section-plane-error'}
                  onChange={event => updateField(field, event.target.value)}
                />
              </label>
            );
          })}
        </div>
      </fieldset>
    );
  }

  return (
    <div
      className="concept-section-layer"
      onPointerDown={event => {
        if (event.target === event.currentTarget && !busy) closeConceptSectionPlaneDialog();
      }}
    >
      <section
        ref={dialogRef}
        className="concept-section"
        role="dialog"
        aria-modal="true"
        aria-labelledby="concept-section-plane-title"
        aria-describedby="concept-section-plane-intro"
        aria-busy={busy || undefined}
      >
        <header className="concept-section__titlebar">
          <span className="concept-section__title-icon" aria-hidden="true">
            <Icon name="view" size={16} />
          </span>
          <h2 id="concept-section-plane-title" className="concept-section__title">
            {t('concept.section_dialog.title')}
          </h2>
          <button
            type="button"
            className="concept-section__close-x"
            aria-label={t('concept.section_dialog.close')}
            title={t('concept.section_dialog.close')}
            disabled={busy}
            onClick={closeConceptSectionPlaneDialog}
          >
            <Icon name="close" size={14} />
          </button>
        </header>
        <form
          className="concept-section__form"
          noValidate
          onSubmit={event => {
            event.preventDefault();
            void submit();
          }}
        >
          <p id="concept-section-plane-intro" className="concept-section__note">
            {t('concept.section_dialog.defaults_note')}
          </p>
          {renderFields(ORIGIN_FIELDS, 'concept.section_dialog.origin')}
          {renderFields(NORMAL_FIELDS, 'concept.section_dialog.normal')}
          <div className="concept-section__preview" aria-live="polite">
            <span className="concept-section__preview-label">
              {t('concept.section_dialog.command_label')}
            </span>
            <code className="concept-section__command">
              {preview ?? t('concept.section_dialog.command_placeholder')}
            </code>
          </div>
          {error === null ? null : (
            <p id="concept-section-plane-error" className="concept-section__error" role="alert">
              {error}
            </p>
          )}
          <footer className="concept-section__footer">
            <button
              type="button"
              className="concept-section__button"
              disabled={busy}
              onClick={resetDefaults}
            >
              {t('concept.section_dialog.reset')}
            </button>
            <span className="concept-section__spacer" />
            <button
              type="button"
              className="concept-section__button"
              disabled={busy}
              onClick={closeConceptSectionPlaneDialog}
            >
              {t('concept.section_dialog.cancel')}
            </button>
            <button
              type="submit"
              className="concept-section__button concept-section__button--primary"
              disabled={submitDisabled}
              title={blockedKey === null ? undefined : t(blockedKey)}
              aria-busy={busy || undefined}
            >
              {busy
                ? t('concept.section_dialog.submitting')
                : t('concept.section_dialog.submit')}
            </button>
          </footer>
        </form>
      </section>
    </div>
  );
}

/** The concept Set Section Plane window; mounted by the dialog host. */
export function ConceptSectionPlaneDialog() {
  const open = useSyncExternalStore(
    subscribeConceptSectionPlaneDialog,
    conceptSectionPlaneDialogOpen,
    conceptSectionPlaneDialogOpen,
  );
  if (!open) return null;
  return <SectionPlaneWindow />;
}
