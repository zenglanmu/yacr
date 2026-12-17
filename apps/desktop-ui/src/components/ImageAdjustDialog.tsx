// AutoCAD Image Adjust palette as a chrome-local dialog (bare IMAGEADJUST).
//
// Reads the one selected raster image's stored `adjust` block from
// `cad_status.images[]` and writes the draft through the existing
// `IMAGEADJUST <brightness> <contrast> <fade> [MONO|COLOR>` / `IMAGEADJUST
// RESET` grammar. The host remains the authority for selection, range and the
// display transfer (which is a declared renderer approximation).
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  IMAGE_ADJUST_DEFAULTS,
  IMAGE_ADJUST_FIELDS,
  imageAdjustCommand,
  imageAdjustFieldKey,
  imageAdjustTarget,
} from '../properties/image-adjust.ts';
import type { ImageAdjustField, ImageAdjustValues } from '../properties/image-adjust.ts';
import './image-adjust.css';

export interface ImageAdjustDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function ImageAdjustDialog({ onClose }: ImageAdjustDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const target = imageAdjustTarget(shell.status);
  const current = target?.values ?? IMAGE_ADJUST_DEFAULTS;
  const [draft, setDraft] = useState<ImageAdjustValues | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const firstRef = useRef<HTMLInputElement | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;
  const disabled = busy || !hasDocument || target === null;
  const values = draft ?? current;

  useEffect(() => {
    if (target !== null) firstRef.current?.focus?.({ preventScroll: true });
  }, [target?.id]);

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

  function updateField(field: ImageAdjustField, raw: string) {
    const parsed = Number(raw);
    const next = Number.isFinite(parsed) ? Math.min(100, Math.max(0, Math.round(parsed))) : values[field];
    setDraft({ ...values, [field]: next });
    setError(null);
  }

  function resetDraft() {
    setDraft({ ...IMAGE_ADJUST_DEFAULTS });
    setError(null);
  }

  async function submit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (disabled) return;
    const command = imageAdjustCommand(current, values);
    if (command === null) {
      onClose();
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(command);
      onClose();
    } catch (reason) {
      setError(t('image_adjust.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  return createPortal(
    <div
      className="image-adjust__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section className="image-adjust" role="dialog" aria-modal="true" aria-labelledby="image-adjust-heading">
        <header className="image-adjust__head">
          <h2 id="image-adjust-heading"><Icon name="image" size={15} />{t('image_adjust.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <form className="image-adjust__form" onSubmit={event => { void submit(event); }}>
          <div className="image-adjust__body">
            <p className="image-adjust__hint">{t('image_adjust.hint')}</p>
            {!hasDocument ? (
              <p className="image-adjust__notice" role="status">{t('image_adjust.no_document')}</p>
            ) : target === null ? (
              <p className="image-adjust__notice" role="status">{t('image_adjust.no_selection')}</p>
            ) : (
              <>
                <div className="image-adjust__target">
                  <Icon name="image" size={18} />
                  <div className="image-adjust__target-text">
                    <strong title={target.file ?? undefined}>{target.file ?? t('classicimage.fileNone')}</strong>
                    <span>{t('classicimage.pixels', { width: target.pixels[0], height: target.pixels[1] })}</span>
                  </div>
                </div>
                <div className="image-adjust__fields">
                  {IMAGE_ADJUST_FIELDS.map((field, index) => (
                    <div className="image-adjust__row" key={field}>
                      <label className="image-adjust__label" htmlFor={`image-adjust-${field}`}>
                        {t(imageAdjustFieldKey(field))}
                      </label>
                      <input
                        ref={index === 0 ? firstRef : undefined}
                        id={`image-adjust-${field}`}
                        className="image-adjust__slider"
                        type="range"
                        min={0}
                        max={100}
                        step={1}
                        value={values[field]}
                        disabled={disabled}
                        aria-label={t(imageAdjustFieldKey(field))}
                        onChange={event => updateField(field, event.target.value)}
                      />
                      <input
                        className="image-adjust__number"
                        type="number"
                        min={0}
                        max={100}
                        step={1}
                        value={values[field]}
                        disabled={disabled}
                        aria-label={`${t(imageAdjustFieldKey(field))} (%)`}
                        onChange={event => updateField(field, event.target.value)}
                      />
                      <span className="image-adjust__unit">%</span>
                    </div>
                  ))}
                </div>
                <label className="image-adjust__check">
                  <input
                    type="checkbox"
                    checked={values.monochrome}
                    disabled={disabled}
                    onChange={event => {
                      setDraft({ ...values, monochrome: event.target.checked });
                      setError(null);
                    }}
                  />
                  <span>{t('image_adjust.monochrome')}</span>
                </label>
                <p className="image-adjust__approx">{t('image_adjust.approx')}</p>
              </>
            )}
            {error !== null ? <p className="image-adjust__error" role="alert">{error}</p> : null}
          </div>
          <footer className="image-adjust__footer">
            <Button type="button" size="xs" disabled={disabled} onClick={resetDraft}>
              {t('image_adjust.reset')}
            </Button>
            <span className="image-adjust__spacer" />
            <Button type="button" onClick={onClose}>{t('dialog.options.cancel')}</Button>
            <Button
              type="submit"
              variant="solid"
              icon="check"
              iconSize={14}
              disabled={disabled}
              aria-busy={busy || undefined}
            >
              {t('dialog.options.ok')}
            </Button>
          </footer>
        </form>
      </section>
    </div>,
    document.body,
  );
}
