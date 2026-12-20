// Plot dialog (bare `PLOT` / `PRINT`).
//
// The layout follows the official dialog: the left column carries Page setup,
// Printer/plotter, Paper size, Number of copies, Plot area, Plot offset,
// Plot scale and Preview; the right column carries Plot style table, Shaded
// viewport options, Plot options and Drawing orientation; the footer carries
// Apply to Layout, OK, Cancel, Help and the More Options arrow.
//
// Real data comes from `cad/plot-dialog.ts`. Paper name/width/height, scale and
// rotation are **editable** because the stored page setup carries them and the
// typed `PAGESETUP` write accepts them: `Apply to Layout` (and `OK`, before it
// plots) submits exactly that command through the shared shell funnel, so the
// host keeps its validation, its one transaction and its one undo step. Every
// other control stays disabled with the pending reason the model gives it —
// never a fabricated editable value. `OK` then invokes the host's own `PLOT`
// command and reports the host's answer honestly.
//
// The `Name:` list in the Page setup group is the drawing's **named library**
// (`cad_page_setups`, the same store the Page Setup Manager edits): selecting an
// entry loads its stored values into the fields, and `Add...` captures this
// layout's setup under a new name with one real `PAGESETUP SAVE <name> <layout>`.
// Neither path writes anything by itself; the write stays `Apply to Layout`/`OK`.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import { invoke } from '../host/invoke.ts';
import { PdfOptionsDialog } from './PdfOptionsDialog.tsx';
import { PlotOptionsGroup } from './PlotOptionsGroup.tsx';
import {
  PLOT_EDIT_HINT_KEY,
  PLOT_ORIENTATION_ROWS,
  PLOT_PENDING_HINT_KEY,
  PLOT_PENDING_NOTE_KEY,
  PLOT_DEVICE_TAG_KEY,
  PLOT_PRINTER_NOTE_KEY,
  PLOT_STYLE_NOTE_KEY,
  PLOT_REAL_HINT_KEY,
  PLOT_SCALE_PRESETS,
  formatPlotPreviewNumber,
  plotApplyCommand,
  plotDialogControls,
  plotDialogDraft,
  plotDialogModel,
  plotPageSetupDraft,
  plotPageSetupModel,
  plotPageSetupSaveCommand,
  plotDraftChanged,
  plotDraftError,
  plotOkAllowed,
  plotOrientation,
  plotOrientationRotation,
  plotUpsideDown,
  plotUpsideDownRotation,
  plotScaleSelection,
} from '../cad/plot-dialog.ts';
import { pdfOptionsEntry } from '../cad/pdf-options.ts';
import { pageSetupLibraryNameToken, readPageSetupLibrary } from '../cad/page-setup.ts';
import type { PageSetupDraft, PageSetupLibrary } from '../cad/page-setup.ts';
import './plot-dialog.css';

export interface PlotDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

/** The draft's numeric field as a finite number, else `null`. */
function draftNumber(raw: string | undefined, fallback: number): number {
  const value = Number(String(raw ?? '').trim());
  return Number.isFinite(value) ? value : fallback;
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
  const controls = useMemo(() => plotDialogControls(model), [model.editable]);
  // The PDF Options sub-dialog. Its entry exists only in the Plot-to-file
  // (PDF-capable) context; the dialog reports the PDF target read-only.
  const [pdfOptionsOpen, setPdfOptionsOpen] = useState(false);
  const pdfEntry = useMemo(
    () => pdfOptionsEntry({
      hasDocument: model.hasDocument,
      plotToFile: controls.plotToFile.checked,
    }),
    [model.hasDocument, controls.plotToFile.checked],
  );
  // The edited page setup: `null` means "show the stored record". A successful
  // write clears the draft so the fields re-project from `cad_status` (the host
  // stays the authority for what was stored).
  const [draft, setDraft] = useState<PageSetupDraft | null>(null);
  const [busy, setBusy] = useState(false);
  const [submitted, setSubmitted] = useState(false);
  const [applied, setApplied] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // The initial focus is chosen once on open: OK when it is admissible, else
  // Cancel, so the keyboard never lands on a disabled default button.
  const [openWithOk] = useState(() => plotOkAllowed(shell.status, shell.pending));
  const shellBusy = busy || shell.pending;
  const canOk = plotOkAllowed(shell.status, shellBusy);
  const values = draft ?? plotDialogDraft(model);
  const firstErrorKey = values === null ? null : plotDraftError(model, values);
  const changed = values === null ? false : plotDraftChanged(model, values) === true;
  const applyCommand = values === null ? null : plotApplyCommand(model, values);
  const canApply = controls.paperSize.enabled && changed && firstErrorKey === null
    && !shellBusy && applyCommand !== null;
  // The drawing's named page setups: `null` until the host read answers, or when
  // this carrier has no such lane (the model then renders a pending list rather
  // than an empty one that would read as "this drawing has none").
  const [library, setLibrary] = useState<PageSetupLibrary | null>(null);
  const [selectedSetup, setSelectedSetup] = useState<string | null>(null);
  const [addingName, setAddingName] = useState<string | null>(null);
  const mountedRef = useRef(true);
  const pageSetup = plotPageSetupModel(model, library, selectedSetup);
  const pageSetupNote = pageSetup.selected === ''
    ? t('plot_dialog.page_setup_none_hint')
    : t('plot_dialog.page_setup.seeded', { name: pageSetup.selected });

  useEffect(() => {
    mountedRef.current = true;
    void refreshPageSetups();
    return () => { mountedRef.current = false; };
  }, []);

  /** Re-read the named library; a refusal leaves it unavailable, never empty. */
  async function refreshPageSetups(): Promise<void> {
    try {
      const answer = await readPageSetupLibrary(invoke);
      if (mountedRef.current) setLibrary(answer);
    } catch {
      if (mountedRef.current) setLibrary(null);
    }
  }

  /** Load one named page setup's stored values into the editable fields. */
  function selectPageSetup(name: string): void {
    setError(null);
    setApplied(false);
    setSubmitted(false);
    setSelectedSetup(name === '' ? null : name);
    const picked = pageSetup.options.find(option => option.value === name)?.entry ?? null;
    setDraft(plotPageSetupDraft(picked));
  }

  /** `Add...`: capture this layout's stored page setup under a name. */
  async function addPageSetup(): Promise<void> {
    if (busy || addingName === null) return;
    const typed = addingName.trim();
    if (pageSetupLibraryNameToken(typed) === null) {
      setError(t('page_setup_manager.named.name_invalid'));
      return;
    }
    const line = plotPageSetupSaveCommand(model, typed);
    if (line === null) {
      setError(t('plot_dialog.page_setup.add_pending'));
      return;
    }
    setBusy(true);
    setError(null);
    setApplied(false);
    setSubmitted(false);
    try {
      // Straight to the host command, exactly like the Page Setup Manager's
      // library writes: the shared funnel upper-cases the argument tail, and a
      // captured **name** is user content that must keep its spelling. The line
      // is the local grammar's own (`PAGESETUP SAVE <name> <layout>`), and the
      // host still owns every refusal (`pagesetup.*`, `layout.*`).
      const answer = await invoke('cad_command', { command: line });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        const refusal = (answer as { error?: unknown } | null)?.error;
        throw new Error(
          typeof refusal === 'string' && refusal !== ''
            ? refusal
            : t('plot_dialog.error.refused'),
        );
      }
      setAddingName(null);
      setSelectedSetup(typed);
      // The desktop applies a queued command on its next owner tick, so the list
      // is re-read once instead of trusting the queue acknowledgement.
      setTimeout(() => { if (mountedRef.current) void refreshPageSetups(); }, 200);
    } catch (reason) {
      setError(t('plot_dialog.page_setup.save_failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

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
  const editTitle = t(PLOT_EDIT_HINT_KEY);
  const fieldTitle = controls.paperSize.enabled ? editTitle : pendingTitle;

  function updateField(field: keyof PageSetupDraft, value: string): void {
    if (!controls.paperSize.enabled) return;
    const seed = draft ?? plotDialogDraft(model);
    if (seed === null) return;
    setDraft({ ...seed, [field]: value });
    setError(null);
    setApplied(false);
  }

  /** Write the edited page setup; the host validates, stores and can UNDO it. */
  async function writePageSetup(): Promise<boolean> {
    if (applyCommand === null || !changed) return false;
    await shell.submitCommand(applyCommand);
    setDraft(null);
    // The layout stores the values, not the name: once they are written the
    // dropdown returns to `<None>` instead of implying a binding this build has
    // no way to persist (see `PlotDialogModel.pageSetupName`).
    setSelectedSetup(null);
    return true;
  }

  async function applyToLayout(): Promise<void> {
    if (busy || !canApply) return;
    setBusy(true);
    setError(null);
    setSubmitted(false);
    try {
      await writePageSetup();
      setApplied(true);
    } catch (reason) {
      setError(t('plot_dialog.error.apply_failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  async function runPlot(): Promise<void> {
    if (busy || !canOk) return;
    if (firstErrorKey !== null) {
      setError(t(firstErrorKey));
      return;
    }
    setBusy(true);
    setError(null);
    setSubmitted(false);
    setApplied(false);
    try {
      // OK plots with the settings the dialog shows: when they differ from the
      // stored page setup, write it first (one real PAGESETUP), then plot.
      // Direct invoke: the local selector already claimed the typed bare word,
      // so the dialog itself must reach the host command to run it.
      await writePageSetup();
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

  const previewWidth = values !== null
    ? draftNumber(values.width, model.paper?.width ?? Number.NaN)
    : model.paper?.width ?? Number.NaN;
  const previewHeight = values !== null
    ? draftNumber(values.height, model.paper?.height ?? Number.NaN)
    : model.paper?.height ?? Number.NaN;
  const shownRotation = values === null
    ? model.paper?.rotation ?? null
    : Number(values.rotation.trim() || Number.NaN);
  const shownOrientation = shownRotation === null ? null : plotOrientation(shownRotation);
  const upsideDown = shownRotation !== null && plotUpsideDown(shownRotation);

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
          <p id="plot-dialog-edit-note" className="plot-dialog__edit" role="note">
            {model.editable ? editTitle : t('plot_dialog.pending.no_page_setup')}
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
                  <select
                    id="plot-dialog-page-setup-name"
                    className="plot-dialog__control"
                    value={pageSetup.selected}
                    disabled={!pageSetup.selectEnabled}
                    title={pageSetup.selectPendingKey === null
                      ? t('plot_dialog.page_setup.hint')
                      : t(pageSetup.selectPendingKey)}
                    aria-describedby="plot-dialog-page-setup-note"
                    onChange={event => selectPageSetup(event.target.value)}
                  >
                    {pageSetup.options.map(option => (
                      <option key={option.value} value={option.value}>
                        {option.value === ''
                          ? t('plot_dialog.value.page_setup_none')
                          : option.label ?? option.value}
                      </option>
                    ))}
                  </select>
                  <Button
                    size="xs"
                    disabled={!pageSetup.add.enabled || shellBusy}
                    title={pageSetup.add.pendingKey !== null
                      ? t(pageSetup.add.pendingKey)
                      : t('plot_dialog.page_setup.add_hint')}
                    aria-describedby="plot-dialog-page-setup-note"
                    onClick={() => { setAddingName(''); setError(null); }}
                  >
                    {t('plot_dialog.field.add')}
                  </Button>
                </div>
                <p id="plot-dialog-page-setup-note" className="plot-dialog__notice" role="note">
                  {pageSetupNote}
                </p>
                {pageSetup.entry !== null ? (
                  <output
                    className="plot-dialog__value"
                    data-real="true"
                    title={realTitle}
                    data-testid="plot-dialog-page-setup-detail"
                  >
                    {pageSetup.label}
                  </output>
                ) : null}
                {pageSetup.emptyKey !== null ? (
                  <p className="plot-dialog__notice" role="status">{t(pageSetup.emptyKey)}</p>
                ) : null}
                {pageSetup.pendingKey !== null ? (
                  <p className="plot-dialog__notice" role="status">{t(pageSetup.pendingKey)}</p>
                ) : null}
                {addingName !== null ? (
                  <form
                    className="plot-dialog__row"
                    data-testid="plot-dialog-page-setup-new"
                    onSubmit={event => { event.preventDefault(); void addPageSetup(); }}
                    // Escape closes this form, not the dialog: the dialog's
                    // window-level Escape handler skips a default-prevented event.
                    onKeyDown={event => {
                      if (event.key !== 'Escape') return;
                      event.preventDefault();
                      setAddingName(null);
                    }}
                  >
                    <label className="plot-dialog__label" htmlFor="plot-dialog-page-setup-new-name">
                      {t('page_setup_manager.named.new_name')}
                    </label>
                    <input
                      id="plot-dialog-page-setup-new-name"
                      className="plot-dialog__control"
                      type="text"
                      value={addingName}
                      autoFocus
                      autoComplete="off"
                      spellCheck={false}
                      title={t('plot_dialog.page_setup.add_hint')}
                      onChange={event => setAddingName(event.target.value)}
                    />
                    <Button type="submit" size="xs" disabled={shellBusy}>
                      {t('page_setup_manager.named.confirm')}
                    </Button>
                    <Button type="button" size="xs" onClick={() => setAddingName(null)}>
                      {t('page_setup_manager.named.cancel')}
                    </Button>
                  </form>
                ) : null}
              </section>

              <section
                className="plot-dialog__group"
                aria-labelledby="plot-dialog-printer-heading"
                data-testid="plot-dialog-printer"
              >
                <h3 id="plot-dialog-printer-heading" className="plot-dialog__group-title">
                  {t('plot_dialog.group.printer_plotter')}
                  <span className="plot-dialog__tag">{t(PLOT_DEVICE_TAG_KEY)}</span>
                </h3>
                <div className="plot-dialog__row">
                  <label className="plot-dialog__label" htmlFor="plot-dialog-printer-name">
                    {t('plot_dialog.field.name')}
                  </label>
                  <select
                    id="plot-dialog-printer-name"
                    className="plot-dialog__control"
                    disabled
                    title={t(PLOT_PRINTER_NOTE_KEY)}
                    aria-describedby="plot-dialog-pending-note"
                  >
                    <option>{model.plotDevice ?? t('plot_dialog.value.no_device')}</option>
                  </select>
                  <Button
                    size="xs"
                    disabled
                    title={t(PLOT_PRINTER_NOTE_KEY)}
                    aria-describedby="plot-dialog-pending-note"
                  >
                    {t('plot_dialog.field.properties')}
                  </Button>
                </div>
                <p
                  className="plot-dialog__notice"
                  role="note"
                  title={t(PLOT_PRINTER_NOTE_KEY)}
                >
                  {t(PLOT_PRINTER_NOTE_KEY)}
                </p>
                <label
                  className="plot-dialog__check"
                  title={t(controls.plotToFile.pendingKey ?? PLOT_PENDING_HINT_KEY)}
                >
                  <input
                    type="checkbox"
                    checked={controls.plotToFile.checked}
                    readOnly
                    disabled
                    aria-describedby="plot-dialog-pending-note"
                  />
                  <span>{t('plot_dialog.field.plot_to_file')}</span>
                </label>
                {pdfEntry.visible ? (
                  <Button
                    size="xs"
                    disabled={!pdfEntry.enabled}
                    title={pdfEntry.pendingKey !== null
                      ? t(pdfEntry.pendingKey)
                      : t('plot_dialog.pdf_options_hint')}
                    data-testid="plot-dialog-pdf-options"
                    onClick={() => { setPdfOptionsOpen(true); }}
                  >
                    {t('plot_dialog.pdf_options')}
                  </Button>
                ) : null}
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
                            width: formatPlotPreviewNumber(previewWidth),
                          })}
                        </span>
                        <span className="plot-dialog__paper-height">
                          {t('plot_dialog.paper_preview_height', {
                            height: formatPlotPreviewNumber(previewHeight),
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
                {controls.paperSize.enabled && values !== null ? (
                  <div className="plot-dialog__fields">
                    <div className="plot-dialog__row">
                      <label className="plot-dialog__label" htmlFor="plot-dialog-paper-name">
                        {t('page_setup.paper_name')}
                      </label>
                      <input
                        id="plot-dialog-paper-name"
                        className="plot-dialog__control"
                        type="text"
                        value={values.paperName}
                        autoComplete="off"
                        spellCheck={false}
                        title={fieldTitle}
                        onChange={event => updateField('paperName', event.target.value)}
                      />
                    </div>
                    <div className="plot-dialog__row">
                      <label className="plot-dialog__label" htmlFor="plot-dialog-paper-width">
                        {t('page_setup.width')}
                      </label>
                      <input
                        id="plot-dialog-paper-width"
                        className="plot-dialog__control"
                        type="text"
                        inputMode="decimal"
                        value={values.width}
                        autoComplete="off"
                        spellCheck={false}
                        title={fieldTitle}
                        onChange={event => updateField('width', event.target.value)}
                      />
                      <span className="plot-dialog__unit">{t('plot_dialog.value.mm')}</span>
                    </div>
                    <div className="plot-dialog__row">
                      <label className="plot-dialog__label" htmlFor="plot-dialog-paper-height">
                        {t('page_setup.height')}
                      </label>
                      <input
                        id="plot-dialog-paper-height"
                        className="plot-dialog__control"
                        type="text"
                        inputMode="decimal"
                        value={values.height}
                        autoComplete="off"
                        spellCheck={false}
                        title={fieldTitle}
                        onChange={event => updateField('height', event.target.value)}
                      />
                      <span className="plot-dialog__unit">{t('plot_dialog.value.mm')}</span>
                    </div>
                  </div>
                ) : model.paper !== null ? (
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
                  data-pending={controls.copies.enabled ? undefined : 'true'}
                  title={controls.copies.pendingKey !== null ? t(controls.copies.pendingKey) : undefined}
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
                <label
                  className="plot-dialog__check"
                  title={t(controls.centerPlot.pendingKey ?? PLOT_PENDING_HINT_KEY)}
                >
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
                <label
                  className="plot-dialog__check"
                  title={t(controls.fitToPaper.pendingKey ?? PLOT_PENDING_HINT_KEY)}
                >
                  <input type="checkbox" disabled aria-describedby="plot-dialog-pending-note" />
                  <span>{t('plot_dialog.field.fit_to_paper')}</span>
                </label>
                {controls.scale.enabled && values !== null ? (
                  <>
                    <div className="plot-dialog__row">
                      <label className="plot-dialog__label" htmlFor="plot-dialog-scale-select">
                        {t('plot_dialog.field.scale')}
                      </label>
                      <select
                        id="plot-dialog-scale-select"
                        className="plot-dialog__control"
                        value={plotScaleSelection(values.scale)}
                        title={fieldTitle}
                        onChange={event => {
                          if (event.target.value !== 'custom') updateField('scale', event.target.value);
                        }}
                      >
                        {PLOT_SCALE_PRESETS.map(preset => (
                          <option key={preset} value={preset}>{preset}</option>
                        ))}
                        <option value="custom">{t('plot_dialog.value.custom')}</option>
                      </select>
                    </div>
                    <div className="plot-dialog__row">
                      <label className="plot-dialog__label" htmlFor="plot-dialog-scale">
                        {t('page_setup.scale')}
                      </label>
                      <input
                        id="plot-dialog-scale"
                        className="plot-dialog__control"
                        type="text"
                        value={values.scale}
                        autoComplete="off"
                        spellCheck={false}
                        title={fieldTitle}
                        onChange={event => updateField('scale', event.target.value)}
                      />
                    </div>
                  </>
                ) : model.scaleLabel !== null ? (
                  <div className="plot-dialog__row">
                    <span className="plot-dialog__label">{t('plot_dialog.field.scale')}</span>
                    <output className="plot-dialog__value" data-real="true" title={realTitle}>
                      {model.scaleLabel}
                    </output>
                  </div>
                ) : (
                  <span className="plot-dialog__notice">{t('plot_dialog.paper_none')}</span>
                )}
                <label
                  className="plot-dialog__check"
                  title={t(controls.scaleLineweights.pendingKey ?? PLOT_PENDING_HINT_KEY)}
                >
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
                  <span className="plot-dialog__tag">{t(PLOT_DEVICE_TAG_KEY)}</span>
                </h3>
                <div className="plot-dialog__row">
                  <select
                    className="plot-dialog__control"
                    disabled
                    title={t(PLOT_STYLE_NOTE_KEY)}
                    aria-describedby="plot-dialog-pending-note"
                    aria-label={t('plot_dialog.group.plot_style_table')}
                  >
                    <option>{model.plotStyle ?? t('plot_dialog.value.none')}</option>
                  </select>
                  <IconButton
                    icon="pencil"
                    size="xs"
                    disabled
                    label={t('plot_dialog.field.plot_style_edit')}
                    title={t(PLOT_STYLE_NOTE_KEY)}
                    aria-describedby="plot-dialog-pending-note"
                  />
                </div>
                <p
                  className="plot-dialog__notice"
                  role="note"
                  title={t(PLOT_STYLE_NOTE_KEY)}
                >
                  {t(PLOT_STYLE_NOTE_KEY)}
                </p>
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

              <PlotOptionsGroup />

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
                      <label
                        key={row.id}
                        className="plot-dialog__radio"
                        title={controls.orientation.enabled ? editTitle : realTitle}
                      >
                        <input
                          type="radio"
                          name="plot-dialog-orientation"
                          checked={shownOrientation === row.id}
                          disabled={!controls.orientation.enabled}
                          onChange={() => updateField('rotation', plotOrientationRotation(row.id, upsideDown))}
                        />
                        <span>{t(row.labelKey)}</span>
                      </label>
                    ))}
                    {shownOrientation === null ? (
                      <span className="plot-dialog__notice">
                        {t('plot_dialog.orientation_none')}
                      </span>
                    ) : null}
                    <label className="plot-dialog__check" title={controls.upsideDown.enabled ? t('plot_dialog.orientation.upside_down') : realTitle}>
                      <input
                        type="checkbox"
                        checked={upsideDown}
                        disabled={!controls.upsideDown.enabled}
                        onChange={event => updateField('rotation', plotUpsideDownRotation(shownRotation ?? 0, event.target.checked))}
                      />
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
            {applied ? (
              <p className="plot-dialog__applied" role="status">{t('plot_dialog.applied')}</p>
            ) : null}
            {submitted ? (
              <div className="plot-dialog__submitted" role="status">
                <p>{t('plot_dialog.submitted')}</p>
                <p className="plot-dialog__submitted-hint">{t('plot_dialog.submitted_hint')}</p>
              </div>
            ) : null}
            {firstErrorKey !== null ? (
              <p className="plot-dialog__error" role="alert">{t(firstErrorKey)}</p>
            ) : null}
            {error !== null ? (
              <p className="plot-dialog__error" role="alert">{error}</p>
            ) : null}
          </div>
        </div>
        <footer className="plot-dialog__footer">
          <Button
            size="xs"
            disabled={!canApply}
            title={!changed
              ? t('plot_dialog.apply.unchanged')
              : firstErrorKey !== null
                ? t(firstErrorKey)
                : editTitle}
            onClick={() => { void applyToLayout(); }}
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
        {pdfOptionsOpen ? (
          <PdfOptionsDialog onClose={() => setPdfOptionsOpen(false)} />
        ) : null}
      </div>
    </div>,
    document.body,
  );
}
