// Image Adjust palette as a chrome-local dialog (bare IMAGEADJUST).
//
// Reads the one selected raster image's stored `adjust` block from
// `cad_status.images[]` and writes the draft through the existing
// `IMAGEADJUST <brightness> <contrast> <fade> [MONO|COLOR>` / `IMAGEADJUST
// RESET` grammar. The host remains the authority for selection, range and the
// display transfer (which is a declared renderer approximation).
//
// Reference palette layout: Brightness between Dark/Light, Contrast between
// Low/High, Fade between Min/Max, an Image Preview column on the right, and
// Reset / OK / Cancel / Help at the bottom. Image Preview is NOT MODELLED: the
// host exposes no pixels/thumbnail channel, so the preview is a read-only
// disabled placeholder with a pending reason (never a fake image). Monochrome
// is a host extension, not a standard control, and is labelled as such; it
// still writes the real MONO/COLOR token. Help is disabled with a pending
// reason.
import React, { useCallback, useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { unavailableReasonKey } from '../commands/commands.ts';
import {
  IMAGE_ADJUST_DEFAULTS,
  IMAGE_ADJUST_FIELDS,
  imageAdjustCommand,
  imageAdjustFieldKey,
  imageAdjustTarget,
} from '../properties/image-adjust.ts';
import type { ImageAdjustField, ImageAdjustValues } from '../properties/image-adjust.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import './image-adjust.css';

export interface ImageAdjustDialogProps {
  readonly onClose: () => void;
}

/** Endpoint captions for each slider field. */
const ENDPOINT_KEYS: Readonly<Record<ImageAdjustField, { readonly low: string; readonly high: string }>> = Object.freeze({
  brightness: {
    low: 'image_adjust.endpoint.brightness_low',
    high: 'image_adjust.endpoint.brightness_high',
  },
  contrast: {
    low: 'image_adjust.endpoint.contrast_low',
    high: 'image_adjust.endpoint.contrast_high',
  },
  fade: {
    low: 'image_adjust.endpoint.fade_low',
    high: 'image_adjust.endpoint.fade_high',
  },
});

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

function statusError(status: { readonly error?: unknown } | null | undefined): string | null {
  return typeof status?.error === 'string' && status.error.length > 0 ? status.error : null;
}

function sleep(ms: number): Promise<void> {
  return new Promise(resolve => { setTimeout(resolve, ms); });
}

export function ImageAdjustDialog({ onClose }: ImageAdjustDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const sliderRef = useRef<HTMLInputElement | null>(null);
  const cancelRef = useRef<HTMLButtonElement | null>(null);
  const statusRef = useRef(shell.status);
  statusRef.current = shell.status;
  const target = imageAdjustTarget(shell.status);
  const current = target?.values ?? IMAGE_ADJUST_DEFAULTS;
  const [draft, setDraft] = useState<ImageAdjustValues | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const loading = shell.status?.loading === true;
  const hasDocument = Boolean(shell.status?.documentLabel) && !loading;
  const values = draft ?? current;
  const command = imageAdjustCommand(current, values);
  const admitted = command === null || shell.canCommand(command);
  const shellBusy = busy || shell.pending;
  const disabled = shellBusy || !hasDocument || target === null;
  const okDisabled = disabled || !admitted;
  const closureReason = command !== null && !admitted
    ? t(unavailableReasonKey(command, { status: shell.status, pending: shell.pending }), { command: 'IMAGEADJUST' })
    : null;
  const okTitle = !hasDocument
    ? t(loading ? 'field.loading' : 'image_adjust.no_document')
    : target === null
      ? t('image_adjust.no_selection')
      : shellBusy
        ? t('linux.busy')
        : closureReason ?? undefined;
  const describedBy = [
    'image-adjust-hint',
    (!hasDocument || target === null) ? 'image-adjust-notice' : null,
    error !== null ? 'image-adjust-error' : null,
  ].filter(Boolean).join(' ');

  // A write in flight keeps the dialog open: fields and the footer actions are
  // disabled while busy, so Escape, the backdrop and Close/Cancel share one
  // lock instead of dismissing the dialog behind the pending command.
  const requestClose = useCallback(() => {
    if (busy) return;
    onClose();
  }, [busy, onClose]);

  // Initial focus is the first slider when an image is selected, otherwise the
  // safe Cancel action; the shared hook also restores focus on close.
  useConfirmDialogFocus({ dialog: dialogRef, initial: target !== null ? sliderRef : cancelRef }, requestClose);

  useEffect(() => {
    if (target !== null) sliderRef.current?.focus?.({ preventScroll: true });
  }, [target?.id]);

  function updateField(field: ImageAdjustField, raw: string) {
    if (busy) return;
    const text = raw.trim();
    if (text === '') return;
    const parsed = Number(text);
    if (!Number.isFinite(parsed)) return;
    const next = Math.min(100, Math.max(0, Math.round(parsed)));
    setDraft({ ...values, [field]: next });
    setError(null);
  }

  function toggleMonochrome(checked: boolean) {
    if (busy) return;
    setDraft({ ...values, monochrome: checked });
    setError(null);
  }

  function resetDraft() {
    if (busy) return;
    setDraft({ ...IMAGE_ADJUST_DEFAULTS });
    setError(null);
  }

  async function submit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy || disabled) return;
    if (command === null) {
      onClose();
      return;
    }
    if (!admitted) {
      setError(t('image_adjust.error.failed', { reason: closureReason ?? '' }));
      return;
    }
    setBusy(true);
    setError(null);
    const statusBefore = statusRef.current;
    try {
      await shell.submitCommand(command);
      // The host answers through a fresh `cad_status` push. Its error is the
      // refusal sentence; a cleared error is acceptance. The dialog stays open
      // with the host message instead of silently dismissing a failed write.
      let hostReason: string | null = null;
      for (let attempt = 0; attempt < 10; attempt += 1) {
        await sleep(30);
        const currentStatus = statusRef.current;
        if (currentStatus === statusBefore) continue;
        hostReason = statusError(currentStatus);
        break;
      }
      if (hostReason !== null) {
        setError(t('image_adjust.error.failed', { reason: hostReason }));
        return;
      }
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
      onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}
    >
      <div
        ref={dialogRef}
        className="image-adjust"
        role="dialog"
        aria-modal="true"
        aria-labelledby="image-adjust-heading"
        aria-describedby={describedBy}
        aria-busy={shellBusy || undefined}
        data-testid="image-adjust-dialog"
        tabIndex={-1}
      >
        <header className="image-adjust__head">
          <h2 id="image-adjust-heading" title={t('image_adjust.title')}>
            <Icon name="image" size={15} />{t('image_adjust.title')}
          </h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('dialog.options.close')}
            title={busy ? t('linux.busy') : t('dialog.options.close')}
            disabled={busy}
            onClick={requestClose}
          />
        </header>
        <form className="image-adjust__form" onSubmit={event => { void submit(event); }}>
          <div className="image-adjust__body">
            <p id="image-adjust-hint" className="image-adjust__hint">{t('image_adjust.hint')}</p>
            {!hasDocument ? (
              <p id="image-adjust-notice" className="image-adjust__notice" role="status">
                {t(loading ? 'field.loading' : 'image_adjust.no_document')}
              </p>
            ) : target === null ? (
              <p id="image-adjust-notice" className="image-adjust__notice" role="status">
                {t('image_adjust.no_selection')}
              </p>
            ) : (
              <>
                <div className="image-adjust__layout">
                  <div className="image-adjust__left">
                    <div className="image-adjust__target">
                      <Icon name="image" size={18} />
                      <div className="image-adjust__target-text">
                        <strong title={target.file ?? t('classicimage.fileNone')}>
                          {target.file ?? t('classicimage.fileNone')}
                        </strong>
                        <span title={t('classicimage.pixels', { width: target.pixels[0], height: target.pixels[1] })}>
                          {t('classicimage.pixels', { width: target.pixels[0], height: target.pixels[1] })}
                        </span>
                      </div>
                    </div>
                    <div className="image-adjust__fields">
                      {IMAGE_ADJUST_FIELDS.map((field, index) => {
                        const endpoints = ENDPOINT_KEYS[field];
                        const fieldLabel = t(imageAdjustFieldKey(field));
                        return (
                          <div className="image-adjust__row" key={field}>
                            <label
                              className="image-adjust__label"
                              htmlFor={`image-adjust-${field}`}
                              title={fieldLabel}
                            >
                              {fieldLabel}
                            </label>
                            <span className="image-adjust__endpoint" title={t(endpoints.low)}>
                              {t(endpoints.low)}
                            </span>
                            <input
                              ref={index === 0 ? sliderRef : undefined}
                              id={`image-adjust-${field}`}
                              className="image-adjust__slider"
                              type="range"
                              min={0}
                              max={100}
                              step={1}
                              value={values[field]}
                              disabled={disabled}
                              aria-label={fieldLabel}
                              onChange={event => updateField(field, event.target.value)}
                            />
                            <span className="image-adjust__endpoint" title={t(endpoints.high)}>
                              {t(endpoints.high)}
                            </span>
                            <input
                              className="image-adjust__number"
                              type="number"
                              min={0}
                              max={100}
                              step={1}
                              value={values[field]}
                              disabled={disabled}
                              title={`${fieldLabel} (%)`}
                              aria-label={`${fieldLabel} (%)`}
                              onChange={event => updateField(field, event.target.value)}
                            />
                            <span className="image-adjust__unit">%</span>
                          </div>
                        );
                      })}
                    </div>
                    <label className="image-adjust__check">
                      <input
                        type="checkbox"
                        checked={values.monochrome}
                        disabled={disabled}
                        onChange={event => toggleMonochrome(event.target.checked)}
                      />
                      <span>{t('image_adjust.monochrome')}</span>
                      <span className="image-adjust__badge">{t('image_adjust.extension_badge')}</span>
                    </label>
                    <p className="image-adjust__extension-note">{t('image_adjust.monochrome_extension')}</p>
                    <p className="image-adjust__approx">{t('image_adjust.approx')}</p>
                  </div>
                  <aside
                    className="image-adjust__preview"
                    data-pending="true"
                    aria-disabled="true"
                    aria-label={t('image_adjust.preview_title')}
                  >
                    <h3 className="image-adjust__preview-title">{t('image_adjust.preview_title')}</h3>
                    <div className="image-adjust__preview-box">
                      <Icon name="image" size={28} />
                      <span>{t('image_adjust.preview_placeholder')}</span>
                    </div>
                    <p className="image-adjust__pending" data-pending="true">
                      {t('image_adjust.preview_pending')}
                    </p>
                  </aside>
                </div>
              </>
            )}
            {error !== null ? <p id="image-adjust-error" className="image-adjust__error" role="alert">{error}</p> : null}
          </div>
          <footer className="image-adjust__footer">
            <Button
              type="button"
              size="xs"
              disabled={disabled}
              title={shellBusy ? t('linux.busy') : undefined}
              onClick={resetDraft}
            >
              {t('image_adjust.reset')}
            </Button>
            <span className="image-adjust__spacer" />
            <Button
              type="submit"
              variant="solid"
              icon="check"
              iconSize={14}
              disabled={okDisabled}
              title={okTitle}
              aria-busy={busy || undefined}
            >
              {t('dialog.options.ok')}
            </Button>
            <Button
              ref={cancelRef}
              type="button"
              disabled={busy}
              title={busy ? t('linux.busy') : undefined}
              onClick={requestClose}
            >
              {t('dialog.options.cancel')}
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
        </form>
      </div>
    </div>,
    document.body,
  );
}
