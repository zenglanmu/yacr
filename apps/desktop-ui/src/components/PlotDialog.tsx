// AutoCAD 2024 Plot dialog (bare `PLOT` / `PRINT`).
//
// The layout follows the official 2024 dialog: the left column carries Page
// setup, Printer/plotter, Paper size, Number of copies, Plot area, Plot offset,
// Plot scale and Preview; the right column carries Plot style table, Shaded
// viewport options, Plot options and Drawing orientation; the footer carries
// Apply to Layout, OK, Cancel, Help and the More Options arrow.
//
// Real data comes from `cad/plot-dialog.ts` (active space, layout paper, stored
// plot scale and rotation); those fields are read-only. Every control this
// build does not model is disabled with a pending title and the visible pending
// note — never a fabricated editable value. `OK` invokes the host's own `PLOT`
// command directly (the local selector only opens this dialog) and reports the
// host's answer honestly; the dialog stays open with the result line.
import React, { useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import { invoke } from '../host/invoke.ts';
import {
  PLOT_OPTION_ROWS,
  PLOT_ORIENTATION_ROWS,
  PLOT_PENDING_HINT_KEY,
  PLOT_PENDING_NOTE_KEY,
  PLOT_REAL_HINT_KEY,
  formatPlotPreviewNumber,
  plotDialogModel,
  plotOkAllowed,
} from '../cad/plot-dialog.ts';
import './plot-dialog.css';

export interface PlotDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function PlotDialog({ onClose }: PlotDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const initialRef = useRef<HTMLButtonElement | null>(null);
  // The space, paper and orientation are read from the live status; the memo
  // keys on the fields that feed the projection so a poll that changes nothing
  // else does not rebuild it.
  const model = useMemo(
    () => plotDialogModel(shell.status),
    [shell.status?.documentLabel, shell.status?.loading, shell.status?.activeSpace, shell.status?.layouts],
  );
  const [busy, setBusy] = useState(false);
  const [submitted, setSubmitted] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // The initial focus is chosen once on open: OK when it is admissible, else
  // Cancel, so the keyboard never lands on a disabled default button.
  const [openWithOk] = useState(() => plotOkAllowed(shell.status, shell.pending));
  const shellBusy = busy || shell.pending;
  const canOk = plotOkAllowed(shell.status, shellBusy);

  // Modal mechanics shared with the other dialogs: initial focus, a Tab trap,
  // Escape to close and focus restored to the opener.
  useConfirmDialogFocus({ dialog: dialogRef, initial: initialRef }, onClose);

  const title = model.space === null
    ? t('plot_dialog.title')
    : model.space.kind === 'model'
      ? t('plot_dialog.title_space', { space: t('layout.tab.model') })
      : model.space.name !== null
        ? t('plot_dialog.title_space', { space: model.space.name })
        : t('plot_dialog.title');
  const loading = shell.status?.loading === true;
  const okTitle = !model.hasDocument
    ? t(loading ? 'plot_dialog.loading' : 'plot_dialog.no_document')
    : shellBusy
      ? t('linux.busy')
      : undefined;
  const pendingTitle = t(PLOT_PENDING_HINT_KEY);
  const realTitle = t(PLOT_REAL_HINT_KEY);

  async function runPlot(): Promise<void> {
    if (busy || !canOk) return;
    setBusy(true);
    setError(null);
    setSubmitted(false);
    try {
      // Direct invoke: the local selector already claimed the typed bare word,
      // so the dialog itself must reach the host command to run it.
      const answer = await invoke('cad_command', { command: 'PLOT' });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        const refusal = (answer as { error?: unknown } | null)?.error;
        throw new Error(
          typeof refusal === 'string' && refusal !== ''
            ? refusal
            : t('plot_dialog.error.refused'),
        );
      }
      // Acceptance is queue admission, not a finished plot: the host's file
      // dialog and command feedback carry the real outcome.
      setSubmitted(true);
    } catch (reason) {
      setError(t('plot_dialog.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  return createPortal(
    <div
      className="plot-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="plot-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="plot-dialog-heading"
        data-testid="plot-dialog"
        tabIndex={-1}
      >
        <header className="plot-dialog__head">
          <h2 id="plot-dialog-heading">
            <Icon name="printer" size={15} />
            {title}
          </h2>
          <IconButton icon="close" size="xs" label={t('plot_dialog.cancel')} onClick={onClose} />
        </header>
        <div className="plot-dialog__body">
          <p id="plot-dialog-pending-note" className="plot-dialog__pending" role="note">
            {t(PLOT_PENDING_NOTE_KEY)}
          </p>
          {!model.hasDocument ? (
            <p className="plot-dialog__notice" role="status">
              {loading ? t('plot_dialog.loading') : t('plot_dialog.no_document')}
            </p>
          ) : null}

          <div className="plot-dialog__columns">
            <div className="plot-dialog__column plot-dialog__column--left">
              <section
                className="plot-dialog__group"
                aria-labelledby="plot-dialog-page-setup-heading"
                data-testid="plot-dialog-page-setup"
              >
                <h3 id="plot-dialog-page-setup-heading" className="plot-dialog__group-title">
                  {t('plot_dialog.group.page_setup')}
                </h3>
                <div className="plot-dialog__row">
                  <label className="plot-dialog__label" htmlFor="plot-dialog-page-setup-name">
                    {t('plot_dialog.field.name')}
                  </label>
                  <output
                    id="plot-dialog-page-setup-name"
                    className="plot-dialog__value"
                    data-real="true"
                    title={t('plot_dialog.page_setup_none_hint')}
                  >
                    {t('plot_dialog.value.page_setup_none')}
                  </output>
                  <Button
                    size="xs"
                    disabled
                    title={pendingTitle}
                    aria-describedby="plot-dialog-pending-note"
                  >
                    {t('plot_dialog.field.add')}
                  </Button>
                </div>
              </section>

              <section
                className="plot-dialog__group"
                aria-labelledby="plot-dialog-printer-heading"
                data-testid="plot-dialog-printer"
              >
                <h3 id="plot-dialog-printer-heading" className="plot-dialog__group-title">
                  {t('plot_dialog.group.printer_plotter')}
                  <span className="plot-dialog__tag">{t('plot_dialog.pending.tag')}</span>
                </h3>
                <div className="plot-dialog__row">
                  <label className="plot-dialog__label" htmlFor="plot-dialog-printer-name">
                    {t('plot_dialog.field.name')}
                  </label>
                  <select
                    id="plot-dialog-printer-name"
                    className="plot-dialog__control"
                    disabled
                    title={pendingTitle}
                    aria-describedby="plot-dialog-pending-note"
                  >
                    <option>{t('plot_dialog.value.none')}</option>
                  </select>
                  <Button
                    size="xs"
                    disabled
                    title={pendingTitle}
                    aria-describedby="plot-dialog-pending-note"
                  >
                    {t('plot_dialog.field.properties')}
                  </Button>
                </div>
                <p className="plot-dialog__field-line" title={pendingTitle}>
                  <span className="plot-dialog__label">{t('plot_dialog.field.plotter')}</span>
                  <span className="plot-dialog__pending-value">{t('plot_dialog.value.none')}</span>
                </p>
                <p className="plot-dialog__field-line" title={pendingTitle}>
                  <span className="plot-dialog__label">{t('plot_dialog.field.where')}</span>
                  <span className="plot-dialog__pending-value">{t('plot_dialog.value.not_applicable')}</span>
                </p>
                <p className="plot-dialog__field-line" title={pendingTitle}>
                  <span className="plot-dialog__label">{t('plot_dialog.field.description')}</span>
                  <span className="plot-dialog__pending-value">
                    {t('plot_dialog.value.printer_description')}
                  </span>
                </p>
                <label className="plot-dialog__check" title={pendingTitle}>
                  <input type="checkbox" disabled aria-describedby="plot-dialog-pending-note" />
                  <span>{t('plot_dialog.field.plot_to_file')}</span>
                </label>
                <div className="plot-dialog__printer-preview">
                  <div
                    className="plot-dialog__paper-preview"
                    aria-hidden="true"
                    data-testid="plot-dialog-paper-preview"
                  >
                    {model.paper !== null ? (
                      <>
                        <span className="plot-dialog__paper-width">
                          {t('plot_dialog.paper_preview_width', {
                            width: formatPlotPreviewNumber(model.paper.width),
                          })}
                        </span>
                        <span className="plot-dialog__paper-height">
                          {t('plot_dialog.paper_preview_height', {
                            height: formatPlotPreviewNumber(model.paper.height),
                          })}
                        </span>
                      </>
                    ) : null}
                  </div>
                  <IconButton
                    icon="image"
                    size="xs"
                    disabled
                    label={t('plot_dialog.field.partial_preview')}
                    title={pendingTitle}
                    aria-describedby="plot-dialog-pending-note"
                  />
                </div>
              </section>

              <section
                className="plot-dialog__group"
                aria-labelledby="plot-dialog-paper-size-heading"
                data-testid="plot-dialog-paper-size"
              >
                <h3 id="plot-dialog-paper-size-heading" className="plot-dialog__group-title">
                  {t('plot_dialog.group.paper_size')}
                </h3>
                {model.paper !== null ? (
                  <output
                    id="plot-dialog-paper-size"
                    className="plot-dialog__value"
                    data-real="true"
                    title={realTitle}
                  >
                    {model.paper.label}
                  </output>
                ) : (
                  <p className="plot-dialog__notice" role="status">{t('plot_dialog.paper_none')}</p>
                )}
              </section>

              <section
                className="plot-dialog__group"
                aria-labelledby="plot-dialog-copies-heading"
                data-testid="plot-dialog-copies"
              >
                <h3 id="plot-dialog-copies-heading" className="plot-dialog__group-title">
                  {t('plot_dialog.group.number_of_copies')}
                </h3>
                <output
                  id="plot-dialog-copies"
                  className="plot-dialog__value"
                  data-real="true"
                  title={t('plot_dialog.copies_hint')}
                >
                  {String(model.copies)}
                </output>
              </section>

              <section
                className="plot-dialog__group"
                aria-labelledby="plot-dialog-plot-area-heading"
                data-testid="plot-dialog-plot-area"
              >
                <h3 id="plot-dialog-plot-area-heading" className="plot-dialog__group-title">
                  {t('plot_dialog.group.plot_area')}
                  <span className="plot-dialog__tag">{t('plot_dialog.pending.tag')}</span>
                </h3>
                <div className="plot-dialog__row">
                  <label className="plot-dialog__label" htmlFor="plot-dialog-what-to-plot">
                    {t('plot_dialog.field.what_to_plot')}
                  </label>
                  <select
                    id="plot-dialog-what-to-plot"
                    className="plot-dialog__control"
                    disabled
                    title={pendingTitle}
                    aria-describedby="plot-dialog-pending-note"
                  >
                    <option>{t('plot_dialog.value.display')}</option>
                  </select>
                </div>
              </section>

              <section
                className="plot-dialog__group"
                aria-labelledby="plot-dialog-plot-offset-heading"
                data-testid="plot-dialog-plot-offset"
              >
                <h3 id="plot-dialog-plot-offset-heading" className="plot-dialog__group-title">
                  {t('plot_dialog.group.plot_offset')}
                  <span className="plot-dialog__tag">{t('plot_dialog.pending.tag')}</span>
                </h3>
                <div className="plot-dialog__row">
                  <label className="plot-dialog__label" htmlFor="plot-dialog-offset-x">
                    {t('plot_dialog.field.offset_x')}
                  </label>
                  <input
                    id="plot-dialog-offset-x"
                    className="plot-dialog__control"
                    type="text"
                    disabled
                    title={pendingTitle}
                    aria-describedby="plot-dialog-pending-note"
                  />
                  <span className="plot-dialog__unit">{t('plot_dialog.value.mm')}</span>
                </div>
                <div className="plot-dialog__row">
                  <label className="plot-dialog__label" htmlFor="plot-dialog-offset-y">
                    {t('plot_dialog.field.offset_y')}
                  </label>
                  <input
                    id="plot-dialog-offset-y"
                    className="plot-dialog__control"
                    type="text"
                    disabled
                    title={pendingTitle}
                    aria-describedby="plot-dialog-pending-note"
                  />
                  <span className="plot-dialog__unit">{t('plot_dialog.value.mm')}</span>
                </div>
                <label className="plot-dialog__check" title={pendingTitle}>
                  <input type="checkbox" disabled aria-describedby="plot-dialog-pending-note" />
                  <span>{t('plot_dialog.field.center_plot')}</span>
                </label>
              </section>

              <section
                className="plot-dialog__group"
                aria-labelledby="plot-dialog-plot-scale-heading"
                data-testid="plot-dialog-plot-scale"
              >
                <h3 id="plot-dialog-plot-scale-heading" className="plot-dialog__group-title">
                  {t('plot_dialog.group.plot_scale')}
                </h3>
                <div className="plot-dialog__row">
                  <span className="plot-dialog__label">{t('plot_dialog.field.scale')}</span>
                  {model.scaleLabel !== null ? (
                    <output className="plot-dialog__value" data-real="true" title={realTitle}>
                      {model.scaleLabel}
                    </output>
                  ) : (
                    <span className="plot-dialog__notice">{t('plot_dialog.paper_none')}</span>
                  )}
                </div>
                <label className="plot-dialog__check" title={pendingTitle}>
                  <input type="checkbox" disabled aria-describedby="plot-dialog-pending-note" />
                  <span>{t('plot_dialog.field.fit_to_paper')}</span>
                </label>
                <div className="plot-dialog__row">
                  <label className="plot-dialog__label" htmlFor="plot-dialog-scale-select">
                    {t('plot_dialog.field.scale')}
                  </label>
                  <select
                    id="plot-dialog-scale-select"
                    className="plot-dialog__control"
                    disabled
                    title={pendingTitle}
                    aria-describedby="plot-dialog-pending-note"
                  >
                    <option>{t('plot_dialog.value.custom')}</option>
                  </select>
                </div>
                <div className="plot-dialog__row" title={pendingTitle}>
                  <input
                    className="plot-dialog__control plot-dialog__control--short"
                    type="text"
                    disabled
                    aria-describedby="plot-dialog-pending-note"
                  />
                  <select
                    className="plot-dialog__control plot-dialog__control--short"
                    disabled
                    aria-describedby="plot-dialog-pending-note"
                  >
                    <option>{t('plot_dialog.value.mm')}</option>
                  </select>
                  <span className="plot-dialog__unit">=</span>
                  <input
                    className="plot-dialog__control plot-dialog__control--short"
                    type="text"
                    disabled
                    aria-describedby="plot-dialog-pending-note"
                  />
                  <span className="plot-dialog__unit">{t('plot_dialog.value.unit')}</span>
                </div>
                <label className="plot-dialog__check" title={pendingTitle}>
                  <input type="checkbox" disabled aria-describedby="plot-dialog-pending-note" />
                  <span>{t('plot_dialog.field.scale_lineweights')}</span>
                </label>
              </section>

              <div className="plot-dialog__preview-row">
                <Button
                  size="xs"
                  disabled
                  title={pendingTitle}
                  aria-describedby="plot-dialog-pending-note"
                >
                  {t('plot_dialog.preview')}
                </Button>
              </div>
            </div>

            <div className="plot-dialog__column plot-dialog__column--right">
              <section
                className="plot-dialog__group"
                aria-labelledby="plot-dialog-plot-style-heading"
                data-testid="plot-dialog-plot-style"
              >
                <h3 id="plot-dialog-plot-style-heading" className="plot-dialog__group-title">
                  {t('plot_dialog.group.plot_style_table')}
                  <span className="plot-dialog__tag">{t('plot_dialog.pending.tag')}</span>
                </h3>
                <div className="plot-dialog__row">
                  <select
                    className="plot-dialog__control"
                    disabled
                    title={pendingTitle}
                    aria-describedby="plot-dialog-pending-note"
                    aria-label={t('plot_dialog.group.plot_style_table')}
                  >
                    <option>{t('plot_dialog.value.none')}</option>
                  </select>
                  <IconButton
                    icon="pencil"
                    size="xs"
                    disabled
                    label={t('plot_dialog.field.plot_style_edit')}
                    title={pendingTitle}
                    aria-describedby="plot-dialog-pending-note"
                  />
                </div>
              </section>

              <section
                className="plot-dialog__group"
                aria-labelledby="plot-dialog-shaded-heading"
                data-testid="plot-dialog-shaded"
              >
                <h3 id="plot-dialog-shaded-heading" className="plot-dialog__group-title">
                  {t('plot_dialog.group.shaded_viewport_options')}
                  <span className="plot-dialog__tag">{t('plot_dialog.pending.tag')}</span>
                </h3>
                <div className="plot-dialog__row">
                  <label className="plot-dialog__label" htmlFor="plot-dialog-shade-plot">
                    {t('plot_dialog.field.shade_plot')}
                  </label>
                  <select
                    id="plot-dialog-shade-plot"
                    className="plot-dialog__control"
                    disabled
                    title={pendingTitle}
                    aria-describedby="plot-dialog-pending-note"
                  >
                    <option>{t('plot_dialog.value.as_displayed')}</option>
                  </select>
                </div>
                <div className="plot-dialog__row">
                  <label className="plot-dialog__label" htmlFor="plot-dialog-quality">
                    {t('plot_dialog.field.quality')}
                  </label>
                  <select
                    id="plot-dialog-quality"
                    className="plot-dialog__control"
                    disabled
                    title={pendingTitle}
                    aria-describedby="plot-dialog-pending-note"
                  >
                    <option>{t('plot_dialog.value.normal')}</option>
                  </select>
                </div>
                <div className="plot-dialog__row">
                  <label className="plot-dialog__label" htmlFor="plot-dialog-dpi">
                    {t('plot_dialog.field.dpi')}
                  </label>
                  <input
                    id="plot-dialog-dpi"
                    className="plot-dialog__control"
                    type="text"
                    disabled
                    title={pendingTitle}
                    aria-describedby="plot-dialog-pending-note"
                  />
                </div>
              </section>

              <section
                className="plot-dialog__group"
                aria-labelledby="plot-dialog-plot-options-heading"
                data-testid="plot-dialog-plot-options"
              >
                <h3 id="plot-dialog-plot-options-heading" className="plot-dialog__group-title">
                  {t('plot_dialog.group.plot_options')}
                  <span className="plot-dialog__tag">{t('plot_dialog.pending.tag')}</span>
                </h3>
                {PLOT_OPTION_ROWS.map(row => (
                  <label key={row.id} className="plot-dialog__check" title={pendingTitle}>
                    <input type="checkbox" disabled aria-describedby="plot-dialog-pending-note" />
                    <span>{t(row.labelKey)}</span>
                  </label>
                ))}
              </section>

              <section
                className="plot-dialog__group"
                aria-labelledby="plot-dialog-orientation-heading"
                data-testid="plot-dialog-orientation"
              >
                <h3 id="plot-dialog-orientation-heading" className="plot-dialog__group-title">
                  {t('plot_dialog.group.drawing_orientation')}
                </h3>
                <div className="plot-dialog__orientation">
                  <div className="plot-dialog__radios">
                    {PLOT_ORIENTATION_ROWS.map(row => (
                      <label key={row.id} className="plot-dialog__radio" title={realTitle}>
                        <input
                          type="radio"
                          name="plot-dialog-orientation"
                          checked={model.orientation === row.id}
                          readOnly
                          disabled
                        />
                        <span>{t(row.labelKey)}</span>
                      </label>
                    ))}
                    {model.orientation === null ? (
                      <span className="plot-dialog__notice">
                        {t('plot_dialog.orientation_none')}
                      </span>
                    ) : null}
                    <label className="plot-dialog__check" title={pendingTitle}>
                      <input type="checkbox" disabled aria-describedby="plot-dialog-pending-note" />
                      <span>{t('plot_dialog.field.upside_down')}</span>
                    </label>
                  </div>
                  <span className="plot-dialog__orientation-preview" aria-hidden="true">
                    <Icon name="drawing" size={26} />
                  </span>
                </div>
              </section>
            </div>
          </div>

          <div className="plot-dialog__messages">
            {submitted ? (
              <div className="plot-dialog__submitted" role="status">
                <p>{t('plot_dialog.submitted')}</p>
                <p className="plot-dialog__submitted-hint">{t('plot_dialog.submitted_hint')}</p>
              </div>
            ) : null}
            {error !== null ? (
              <p className="plot-dialog__error" role="alert">{error}</p>
            ) : null}
          </div>
        </div>
        <footer className="plot-dialog__footer">
          <Button
            size="xs"
            disabled
            title={pendingTitle}
            aria-describedby="plot-dialog-pending-note"
          >
            {t('plot_dialog.apply_to_layout')}
          </Button>
          <span className="plot-dialog__spacer" />
          <Button
            ref={openWithOk ? initialRef : undefined}
            size="xs"
            variant="solid"
            disabled={!canOk}
            title={okTitle}
            aria-busy={busy || undefined}
            onClick={() => { void runPlot(); }}
          >
            {t('plot_dialog.ok')}
          </Button>
          <Button
            ref={openWithOk ? undefined : initialRef}
            size="xs"
            onClick={onClose}
          >
            {t('plot_dialog.cancel')}
          </Button>
          <Button
            size="xs"
            disabled
            title={pendingTitle}
            aria-describedby="plot-dialog-pending-note"
          >
            {t('plot_dialog.help')}
          </Button>
          <IconButton
            icon="chevronLeft"
            size="xs"
            disabled
            label={t('plot_dialog.more_options')}
            title={pendingTitle}
            aria-describedby="plot-dialog-pending-note"
          />
        </footer>
      </div>
    </div>,
    document.body,
  );
}
