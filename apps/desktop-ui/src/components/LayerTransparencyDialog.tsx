// AutoCAD 2024's Layer Transparency dialog for the layers palette's Transparency
// cell.
//
// The 2024 Help page has no dialog screenshot: it names the `Layer Transparency`
// dialog and its single `Transparency Value` field and documents 0–90 as the
// accepted percentage (the higher the number, the more transparent the layer).
// The layer table grammar itself accepts 0..=100; this dialog follows the
// official dialog's narrower 0–90 range and says so in its note.
//
// Validation is local before any write: a whole number in 0..=90 is sent as the
// percent-transparent integer through the row's existing property-write callback
// (`cad_set_layer_property` key `transparency`); anything else shows the local
// error and never reaches the wire. The palette's store read-back stays
// authoritative and a host refusal uses its existing error line. Help is
// disabled with pending copy because no Help viewer is wired.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Button } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { transparencyErrorKey, transparencyPayload } from '../layers/layer-attributes.ts';
import './layer-attribute-dialogs.css';

export interface LayerTransparencyDialogProps {
  /** The layer the dialog addresses (reported as `data-layer`). */
  readonly layerName: string;
  /** The layer's current stored transparency, verbatim from the host. */
  readonly current: string;
  /** A write is in flight: OK is unavailable. */
  readonly busy: boolean;
  /** OK: a validated percent-transparent integer in `0..=90`. */
  readonly onCommit: (value: string) => void;
  /** Cancel, Escape or a backdrop press. */
  readonly onClose: () => void;
}

export function LayerTransparencyDialog({
  layerName,
  current,
  busy,
  onCommit,
  onClose,
}: LayerTransparencyDialogProps) {
  const { t } = useI18n();
  const [draft, setDraft] = useState(typeof current === 'string' ? current : '');
  const [errorKey, setErrorKey] = useState<string | null>(null);
  const inputRef = useRef<HTMLInputElement | null>(null);
  const focusedOnce = useRef(false);

  // Initial focus: the numeric field, with its current value selected so a
  // replacement is one keystroke away.
  useEffect(() => {
    if (focusedOnce.current) return;
    focusedOnce.current = true;
    inputRef.current?.focus?.({ preventScroll: true });
    inputRef.current?.select?.();
  }, []);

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

  const submit = () => {
    if (busy) return;
    const key = transparencyErrorKey(draft);
    if (key !== null) {
      setErrorKey(key);
      return;
    }
    const payload = transparencyPayload(draft);
    if (payload === null) {
      setErrorKey('layers.transparency_dialog.error_integer');
      return;
    }
    onCommit(payload);
  };

  const error = errorKey !== null ? t(errorKey) : null;

  return createPortal(
    <div
      className="layer-attr-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
      onClick={event => event.stopPropagation()}
      onContextMenu={event => event.stopPropagation()}
      onKeyDown={event => event.stopPropagation()}
    >
      <section
        className="layer-attr-dialog layer-transparency-dialog"
        data-layer={layerName}
        role="dialog"
        aria-modal="true"
        aria-labelledby="layer-transparency-title"
        aria-describedby="layer-transparency-hint"
      >
        <header className="layer-attr-dialog__head">
          <h2 id="layer-transparency-title">{t('layers.transparency_dialog.title')}</h2>
        </header>
        <form
          className="layer-attr-dialog__form"
          onSubmit={event => {
            event.preventDefault();
            submit();
          }}
        >
          <div className="layer-attr-dialog__body">
            <label className="layer-attr-dialog__label" htmlFor="layer-transparency-value">
              {t('layers.transparency_dialog.value_label')}
            </label>
            <input
              id="layer-transparency-value"
              ref={inputRef}
              className="layer-attr-dialog__input"
              type="text"
              inputMode="numeric"
              value={draft}
              autoComplete="off"
              spellCheck={false}
              disabled={busy}
              aria-invalid={error !== null || undefined}
              aria-describedby="layer-transparency-hint"
              onChange={event => { setDraft(event.target.value); setErrorKey(null); }}
            />
            <p id="layer-transparency-hint" className="layer-attr-dialog__note">
              {t('layers.transparency_dialog.hint')}
            </p>
            <p className="layer-attr-dialog__note">
              {t('layers.transparency_dialog.bounds_note')}
            </p>
            {error !== null ? (
              <p className="layer-attr-dialog__error" role="alert">{error}</p>
            ) : null}
            <p id="layer-transparency-pending-note" className="layer-attr-dialog__note">
              {t('layers.attribute_dialog.help_pending')}
            </p>
          </div>
          <footer className="layer-attr-dialog__footer">
            <Button variant="ghost" size="sm" type="submit" disabled={busy}>
              {t('dialog.options.ok')}
            </Button>
            <Button variant="ghost" size="sm" onClick={onClose}>
              {t('dialog.options.cancel')}
            </Button>
            <Button
              variant="ghost"
              size="sm"
              disabled
              title={t('layers.attribute_dialog.help_pending')}
              aria-describedby="layer-transparency-pending-note"
            >
              {t('layers.attribute_dialog.help')}
            </Button>
          </footer>
        </form>
      </section>
    </div>,
    document.body,
  );
}
