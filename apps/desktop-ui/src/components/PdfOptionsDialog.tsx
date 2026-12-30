// PDF Options dialog (opened by the Plot dialog's `PDF Options...` button).
//
// It renders the nine rows from `cad/pdf-options.ts`. One row is a real,
// persisted setting: **Include layer information** reads the host's
// `cad_settings.pdfIncludeLayers` through `cad/pdf-options.ts`, writes it with
// the shared `cad_set_setting` path and only changes the checkbox after a
// fresh snapshot confirms the value. Every other row is read-only: fixed
// truths (text is converted to geometry, merge is overwrite), not-applicable
// (font capture) or pending with the reason this build has no setting for it.
// The PDF writer and the host PLOT command remain the authority.
//
// It renders inside the Plot dialog's modal (no portal) so the Plot dialog's
// focus trap still contains it; this dialog's capture-phase key handler closes
// only itself on Escape / backdrop and traps Tab inside its own card.
import React, { useEffect, useRef, useState } from 'react';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import {
  PDF_OPTIONS_MODEL,
  PDF_OPTIONS_STATE_KEYS,
  readPdfLayersPreference,
  writePdfLayersPreference,
} from '../cad/pdf-options.ts';
import type { PdfOptionRow, PdfLayersPreference } from '../cad/pdf-options.ts';
import './plot-dialog.css';

export interface PdfOptionsDialogProps {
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

/** Live state of the one editable row. */
interface EditableControl {
  /** Whether the host reported a boolean preference. */
  readonly known: boolean;
  readonly checked: boolean;
  readonly busy: boolean;
  readonly onToggle: (next: boolean) => void;
}

function PdfOptionRowView({
  row,
  editable,
}: {
  readonly row: PdfOptionRow;
  readonly editable: EditableControl | null;
}) {
  const { t } = useI18n();
  const reasonId = `pdf-option-reason-${row.id}`;
  // An editable row whose preference the host did not report falls back to the
  // pending presentation: disabled with a reason, never a fabricated value.
  const unavailable = row.state === 'editable' && (editable === null || !editable.known);
  const state = unavailable ? 'pending' : row.state;
  const stateKey = PDF_OPTIONS_STATE_KEYS[state];
  const reasonKey = unavailable ? 'pdf_options.reason.layers_unavailable' : row.reasonKey;
  const reason = t(reasonKey);
  return (
    <div
      className="pdf-options__row"
      data-testid={`pdf-option-${row.id}`}
      data-state={state}
    >
      {row.valueKey !== null ? (
        <p className="plot-dialog__field-line" title={reason}>
          <span className="plot-dialog__label">{t(row.labelKey)}</span>
          <output className="plot-dialog__value" data-real="true" title={reason}>
            {t(row.valueKey)}
          </output>
        </p>
      ) : (
        <label
          className="plot-dialog__check"
          title={reason}
          data-real={row.state === 'fixed' || (row.state === 'editable' && !unavailable)
            ? 'true'
            : undefined}
          data-pending={state === 'pending' ? 'true' : undefined}
          data-editable={row.state === 'editable' ? 'true' : undefined}
        >
          {row.state === 'editable' && editable !== null ? (
            <input
              type="checkbox"
              checked={editable.checked}
              disabled={!editable.known || editable.busy}
              aria-busy={editable.busy || undefined}
              aria-describedby={reasonId}
              onChange={event => editable.onToggle(event.target.checked)}
            />
          ) : (
            <input
              type="checkbox"
              checked={row.checked === true}
              readOnly
              disabled
              aria-describedby={reasonId}
            />
          )}
          <span>{t(row.labelKey)}</span>
        </label>
      )}
      <p id={reasonId} className="pdf-options__reason">
        <span className="pdf-options__state" data-state={state}>{t(stateKey)}</span>
        {' '}
        {reason}
      </p>
    </div>
  );
}

export function PdfOptionsDialog({ onClose }: PdfOptionsDialogProps) {
  const { t } = useI18n();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const closeRef = useRef<HTMLButtonElement | null>(null);
  const previousFocusRef = useRef<HTMLElement | null>(null);
  const mountedRef = useRef(true);
  const [layersPreference, setLayersPreference] = useState<PdfLayersPreference | 'loading'>('loading');
  const [layersBusy, setLayersBusy] = useState(false);
  const [layersError, setLayersError] = useState<{ reasonKey: string; reason: string } | null>(null);

  // The preference is read from the host on open; nothing seeds the checkbox
  // from a local guess. While loading, and when the host does not report the
  // field, the control is disabled (see `unavailable` above).
  useEffect(() => {
    mountedRef.current = true;
    void refreshLayersPreference();
    return () => { mountedRef.current = false; };
  }, []);

  async function refreshLayersPreference(): Promise<void> {
    const preference = await readPdfLayersPreference(invoke);
    if (mountedRef.current) setLayersPreference(preference);
  }

  /** Write the preference and let the confirmed host snapshot decide the value. */
  async function toggleLayers(next: boolean): Promise<void> {
    if (layersBusy) return;
    setLayersBusy(true);
    setLayersError(null);
    try {
      const result = await writePdfLayersPreference(invoke, next);
      if (!mountedRef.current) return;
      if (result.kind === 'confirmed') {
        setLayersPreference(result.checked ? 'on' : 'off');
      } else {
        setLayersError({ reasonKey: result.reasonKey, reason: result.reason });
      }
    } catch (reason) {
      if (mountedRef.current) {
        setLayersError({
          reasonKey: 'pdf_options.error.not_saved',
          reason: reason instanceof Error ? reason.message : String(reason ?? ''),
        });
      }
    } finally {
      if (mountedRef.current) setLayersBusy(false);
    }
  }

  const layersControl: EditableControl = {
    known: layersPreference === 'on' || layersPreference === 'off',
    checked: layersPreference === 'on',
    busy: layersBusy,
    onToggle: next => { void toggleLayers(next); },
  };

  useEffect(() => {
    previousFocusRef.current = document.activeElement instanceof HTMLElement
      ? document.activeElement
      : null;
    closeRef.current?.focus({ preventScroll: true });
    return () => {
      const target = previousFocusRef.current;
      previousFocusRef.current = null;
      if (target && target.isConnected !== false && typeof target.focus === 'function') {
        try {
          target.focus({ preventScroll: true });
        } catch {
          // The opener may have unmounted with the Plot dialog.
        }
      }
    };
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        if (!layersBusy) onClose();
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
  }, [layersBusy, onClose]);

  return (
    <div
      className="plot-dialog__backdrop plot-dialog__backdrop--nested"
      onPointerDown={event => {
        if (event.target === event.currentTarget && !layersBusy) onClose();
      }}
    >
      <div
        ref={dialogRef}
        className="plot-dialog pdf-options"
        role="dialog"
        aria-modal="true"
        aria-labelledby="pdf-options-heading"
        aria-describedby="pdf-options-context-note pdf-options-read-only-note"
        aria-busy={layersBusy || undefined}
        data-testid="pdf-options-dialog"
        tabIndex={-1}
      >
        <header className="plot-dialog__head">
          <h2 id="pdf-options-heading">{t(PDF_OPTIONS_MODEL.titleKey)}</h2>
          <IconButton
            icon="close"
            size="xs"
            label={t(PDF_OPTIONS_MODEL.closeKey)}
            disabled={layersBusy}
            onClick={onClose}
          />
        </header>
        <div className="plot-dialog__body">
          <p id="pdf-options-context-note" className="plot-dialog__pending" role="note">
            {t(PDF_OPTIONS_MODEL.contextNoteKey)}
          </p>
          <p id="pdf-options-read-only-note" className="plot-dialog__notice" role="note">
            {t(PDF_OPTIONS_MODEL.readOnlyNoteKey)}
          </p>
          {PDF_OPTIONS_MODEL.groups.map(group => (
            <section
              key={group.id}
              className="plot-dialog__group"
              aria-labelledby={group.titleKey !== null ? `pdf-options-group-${group.id}` : undefined}
              data-testid={`pdf-options-group-${group.id}`}
            >
              {group.titleKey !== null ? (
                <h3 id={`pdf-options-group-${group.id}`} className="plot-dialog__group-title">
                  {t(group.titleKey)}
                </h3>
              ) : null}
              {group.rows.map(row => (
                <PdfOptionRowView
                  key={row.id}
                  row={row}
                  editable={row.state === 'editable' ? layersControl : null}
                />
              ))}
            </section>
          ))}
          {layersError !== null ? (
            <p className="plot-dialog__error" role="alert" data-testid="pdf-options-error">
              {layersError.reasonKey === 'pdf_options.error.not_reported'
                ? t(layersError.reasonKey)
                : t(layersError.reasonKey, { reason: layersError.reason })}
            </p>
          ) : null}
        </div>
        <footer className="plot-dialog__footer">
          <span className="plot-dialog__spacer" />
          <Button
            ref={closeRef}
            size="xs"
            variant="solid"
            disabled={layersBusy}
            onClick={onClose}
          >
            {t(PDF_OPTIONS_MODEL.closeKey)}
          </Button>
        </footer>
      </div>
    </div>
  );
}
