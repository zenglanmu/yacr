// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Plot dialog (bare `PLOT` / `PRINT`).
//
// The layout follows the official dialog: the left column carries Page setup,
// Printer/plotter, Paper size, Number of copies, Plot area, Plot offset and
// Plot scale; the right column carries Plot style table, Shaded viewport
// options, Plot options and Drawing orientation; the footer carries Preview,
// Apply to Layout, OK, Cancel, Help and the More Options arrow.
//
// Real data comes from `cad/plot-dialog.ts`. Paper name/width/height, scale and
// rotation are **editable** because the stored page setup carries them and the
// typed `PAGESETUP` write accepts them: `Apply to Layout` (and `OK`, before it
// plots) submits exactly that command through the shared shell funnel, so the
// host keeps its validation, its one transaction and its one undo step. Every
// other control stays disabled with a short neutral unavailable title — never a
// fabricated editable value. `OK` then invokes the host's own `PLOT` command and
// reports the host's answer honestly.
//
// The `Name:` list in the Page setup group is the drawing's **named library**
// (`cad_page_setups`, the same store the Page Setup Manager edits): selecting an
// entry loads its stored values into the fields, and `Add...` captures this
// layout's setup under a new name with one real `PAGESETUP SAVE <name> <layout>`.
// Neither path writes anything by itself; the write stays `Apply to Layout`/`OK`.
import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import { invoke } from '../host/invoke.ts';
import { PdfOptionsDialog } from './PdfOptionsDialog.tsx';
import { PlotOptionsGroup } from './PlotOptionsGroup.tsx';
import {
  PlotOrientationSection,
  PlotPaperSizeSection,
  PlotPlotAreaSection,
  PlotPlotOffsetSection,
  PlotPrinterSection,
  PlotScaleSection,
  PlotShadedSection,
} from './PlotLayoutSections.tsx';
import {
  PLOT_UNAVAILABLE_KEY,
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
  plotUpsideDown,
} from '../cad/plot-dialog.ts';
import { pdfOptionsEntry } from '../cad/pdf-options.ts';
import { pageSetupLibraryNameToken, readPageSetupLibrary } from '../cad/page-setup.ts';
import type { PageSetupDraft, PageSetupLibrary } from '../cad/page-setup.ts';
import { plotAreaFromToken, plotAreaSelectionChanged } from '../cad/plot-area.ts';
import type { PlotAreaKind } from '../cad/plot-area.ts';
import { openPlotStyleTableFromPlot } from '../chrome/surfaces.ts';
import './plot-dialog.css';

export interface PlotDialogProps {
  readonly onClose: () => void;
}

/** The Plot style table group shared with the Page Setup dialog. */
export interface PlotStyleModel {
  readonly plotStyle: string | null;
}

export interface PlotStyleSectionProps {
  readonly idPrefix: string;
  readonly model: PlotStyleModel;
  /** Page Setup shows the official `Display plot styles` checkbox. */
  readonly showDisplayPlotStyles?: boolean;
}

export function PlotStyleSection({
  idPrefix,
  model,
  showDisplayPlotStyles = false,
}: PlotStyleSectionProps) {
  const { t } = useI18n();
  return (
    <section
      className="plot-dialog__group"
      aria-labelledby={`${idPrefix}-plot-style-heading`}
      data-testid={`${idPrefix}-plot-style`}
    >
      <h3 id={`${idPrefix}-plot-style-heading`} className="plot-dialog__group-title">
        {t('plot_dialog.group.plot_style_table')}
      </h3>
      <div className="plot-dialog__row">
        <select
          className="plot-dialog__control"
          disabled
          title={t(PLOT_UNAVAILABLE_KEY)}
          aria-label={t('plot_dialog.group.plot_style_table')}
        >
          <option>{model.plotStyle ?? t('plot_dialog.value.none')}</option>
        </select>
        <IconButton
          icon="table"
          size="xs"
          disabled={model.plotStyle === null}
          label={t('plot_dialog.field.plot_style_edit')}
          title={model.plotStyle === null
            ? t(PLOT_UNAVAILABLE_KEY)
            : t('plot_dialog.style.inspect_hint')}
          onClick={() => {
            if (model.plotStyle !== null) openPlotStyleTableFromPlot(model.plotStyle);
          }}
        />
      </div>
      {showDisplayPlotStyles ? (
        <label className="plot-dialog__check" title={t(PLOT_UNAVAILABLE_KEY)}>
          <input type="checkbox" disabled />
          <span>{t('plot_dialog.field.display_plot_styles')}</span>
        </label>
      ) : null}
    </section>
  );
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
  const controls = useMemo(
    () => plotDialogControls(model),
    [model.editable, model.plotType],
  );
  // The PDF Options sub-dialog. PLOT really writes a vector file (.svg/.pdf), so
  // the entry follows a ready drawing rather than the official Plot-to-file
  // checkbox; the dialog reports the PDF target read-only.
  const [pdfOptionsOpen, setPdfOptionsOpen] = useState(false);
  const pdfEntry = useMemo(
    () => pdfOptionsEntry({ hasDocument: model.hasDocument }),
    [model.hasDocument],
  );
  // The edited page setup: `null` means "show the stored record". A successful
  // write clears the draft so the fields re-project from `cad_status` (the host
  // stays the authority for what was stored).
  const [draft, setDraft] = useState<PageSetupDraft | null>(null);
  // `null` means "show the stored plot area"; a selection is only remembered
  // once the user actually picks one, so an unchanged write stays the old line.
  const [areaDraft, setAreaDraft] = useState<PlotAreaKind | null>(null);
  const [busy, setBusy] = useState(false);
  const [submitted, setSubmitted] = useState(false);
  const [applied, setApplied] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // The initial focus is chosen once on open: OK when it is admissible, else
  // Cancel, so the keyboard never lands on a disabled default button.
  const [openWithOk] = useState(() => plotOkAllowed(shell.status, shell.pending));
  const shellBusy = busy || shell.pending;
  const canOk = plotOkAllowed(shell.status, shellBusy);
  // The local write/plot submission owns the dialog until it settles: Escape,
  // the backdrop and the close/cancel buttons stand down while it is in flight
  // so a dismissed dialog can never hide a refusal or race a second submit.
  const requestClose = useCallback(() => {
    if (busy) return;
    onClose();
  }, [busy, onClose]);
  const values = draft ?? plotDialogDraft(model);
  const firstErrorKey = values === null ? null : plotDraftError(model, values);
  const shownPlotType = areaDraft ?? model.plotType;
  const areaChanged = plotAreaSelectionChanged(model.plotType, shownPlotType);
  const changed = values !== null
    && (plotDraftChanged(model, values) === true || areaChanged);
  const applyCommand = values === null
    ? null
    : plotApplyCommand(model, values, shownPlotType);
  const canApply = controls.paperSize.enabled && changed && firstErrorKey === null
    && !shellBusy && applyCommand !== null;
  const fieldsEnabled = controls.paperSize.enabled && !busy;
  // The drawing's named page setups: `null` until the host read answers, or when
  // this carrier has no such lane (the model then renders a disabled list rather
  // than an empty one that would read as "this drawing has none").
  const [library, setLibrary] = useState<PageSetupLibrary | null>(null);
  const [selectedSetup, setSelectedSetup] = useState<string | null>(null);
  const [addingName, setAddingName] = useState<string | null>(null);
  const mountedRef = useRef(true);
  const pageSetup = plotPageSetupModel(model, library, selectedSetup);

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
    if (busy) return;
    setError(null);
    setApplied(false);
    setSubmitted(false);
    setSelectedSetup(name === '' ? null : name);
    const picked = pageSetup.options.find(option => option.value === name)?.entry ?? null;
    setDraft(plotPageSetupDraft(picked));
    setAreaDraft(picked === null ? null : plotAreaFromToken(picked.plotType));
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
  useConfirmDialogFocus({ dialog: dialogRef, initial: initialRef }, requestClose);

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
  const pageSetupTitle = pageSetup.selectPendingKey !== null
    ? t(pageSetup.selectPendingKey)
    : pageSetup.label ?? undefined;

  function updateField(field: keyof PageSetupDraft, value: string): void {
    if (!fieldsEnabled) return;
    setDraft(previous => {
      const base = previous ?? plotDialogDraft(model);
      return base === null ? previous : { ...base, [field]: value };
    });
    setError(null);
    setApplied(false);
  }

  /** Write the edited page setup; the host validates, stores and can UNDO it. */
  async function writePageSetup(): Promise<boolean> {
    if (applyCommand === null || !changed) return false;
    await shell.submitCommand(applyCommand);
    setDraft(null);
    setAreaDraft(null);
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

  const shownRotation = values === null
    ? model.paper?.rotation ?? null
    : Number(values.rotation.trim() || Number.NaN);
  const rotationNumber = shownRotation !== null && Number.isFinite(shownRotation)
    ? shownRotation
    : null;
  const shownOrientation = rotationNumber === null ? null : plotOrientation(rotationNumber);
  const upsideDown = rotationNumber === null ? false : plotUpsideDown(rotationNumber);
  const paperView = model.paper === null
    ? null
    : { ...model.paper, printableInset: model.printableInset };
  const alertText = error ?? (firstErrorKey !== null ? t(firstErrorKey) : null);
  const statusText = applied
    ? t('plot_dialog.applied')
    : submitted ? t('plot_dialog.submitted') : null;
  const describedBy = [
    alertText !== null ? 'plot-dialog-error' : null,
    alertText === null && statusText !== null ? 'plot-dialog-status' : null,
  ].filter(Boolean).join(' ');

  return createPortal(
    <div
      className="plot-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}
    >
      <div
        ref={dialogRef}
        className="plot-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="plot-dialog-heading"
        aria-describedby={describedBy.length > 0 ? describedBy : undefined}
        aria-busy={busy || undefined}
        data-testid="plot-dialog"
        tabIndex={-1}
      >
        <header className="plot-dialog__head">
          <h2 id="plot-dialog-heading">
            <Icon name="printer" size={15} />
            {title}
          </h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('plot_dialog.cancel')}
            disabled={busy}
            onClick={requestClose}
          />
        </header>
        <div className="plot-dialog__body">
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
                    disabled={!pageSetup.selectEnabled || busy}
                    title={pageSetupTitle}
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
                      : undefined}
                    onClick={() => { setAddingName(''); setError(null); }}
                  >
                    {t('plot_dialog.field.add')}
                  </Button>
                </div>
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

              <PlotPrinterSection
                idPrefix="plot-dialog"
                device={model.plotDevice}
                paper={paperView}
                values={values}
                plotToFile={controls.plotToFile}
                pdfEntry={pdfEntry.visible
                  ? {
                    enabled: pdfEntry.enabled && !busy,
                    pendingKey: pdfEntry.pendingKey,
                    onOpen: () => { if (!busy) setPdfOptionsOpen(true); },
                  }
                  : null}
              />

              <PlotPaperSizeSection
                idPrefix="plot-dialog"
                paper={paperView}
                binding={{ values, enabled: fieldsEnabled, onChange: updateField }}
              />

              <section
                className="plot-dialog__group"
                aria-labelledby="plot-dialog-copies-heading"
                data-testid="plot-dialog-copies"
              >
                <h3 id="plot-dialog-copies-heading" className="plot-dialog__group-title">
                  {t('plot_dialog.group.number_of_copies')}
                </h3>
                <div
                  className="plot-dialog__spin"
                  data-testid="plot-dialog-copies-spin"
                  title={t(controls.copies.pendingKey ?? PLOT_UNAVAILABLE_KEY)}
                >
                  <input
                    id="plot-dialog-copies"
                    className="plot-dialog__spin-value"
                    type="text"
                    value={String(model.copies)}
                    readOnly
                    disabled
                    title={t(controls.copies.pendingKey ?? PLOT_UNAVAILABLE_KEY)}
                    aria-label={t('plot_dialog.group.number_of_copies')}
                  />
                  <span className="plot-dialog__spin-buttons" aria-hidden="true">
                    <button
                      type="button"
                      className="plot-dialog__spin-button"
                      disabled
                      tabIndex={-1}
                      title={t(controls.copies.pendingKey ?? PLOT_UNAVAILABLE_KEY)}
                    >
                      <Icon name="chevronUp" size={8} />
                    </button>
                    <button
                      type="button"
                      className="plot-dialog__spin-button"
                      disabled
                      tabIndex={-1}
                      title={t(controls.copies.pendingKey ?? PLOT_UNAVAILABLE_KEY)}
                    >
                      <Icon name="chevronDown" size={8} />
                    </button>
                  </span>
                </div>
              </section>

              <PlotPlotAreaSection
                idPrefix="plot-dialog"
                plotType={shownPlotType}
                enabled={controls.plotArea.enabled && !busy}
                pendingKey={controls.plotArea.pendingKey}
                onChange={kind => {
                  if (busy) return;
                  setAreaDraft(kind);
                  setError(null);
                  setApplied(false);
                }}
              />

              <PlotPlotOffsetSection idPrefix="plot-dialog" />

              <PlotScaleSection
                idPrefix="plot-dialog"
                binding={{ values, enabled: fieldsEnabled, onChange: updateField }}
                scaleLabel={model.scaleLabel}
              />
            </div>

            <div className="plot-dialog__column plot-dialog__column--right">
              <PlotStyleSection idPrefix="plot-dialog" model={model} />

              <PlotShadedSection idPrefix="plot-dialog" />

              <PlotOptionsGroup />

              <PlotOrientationSection
                idPrefix="plot-dialog"
                orientation={shownOrientation}
                upsideDown={upsideDown}
                rotation={rotationNumber}
                enabled={fieldsEnabled}
                onChange={updateField}
              />
            </div>
          </div>
        </div>
        <footer className="plot-dialog__footer">
          <Button
            size="xs"
            disabled
            title={t(PLOT_UNAVAILABLE_KEY)}
          >
            {t('plot_dialog.preview')}
          </Button>
          {alertText !== null ? (
            <span
              id="plot-dialog-error"
              className="plot-dialog__error plot-dialog__feedback"
              role="alert"
              title={alertText}
            >
              {alertText}
            </span>
          ) : statusText !== null ? (
            <span
              id="plot-dialog-status"
              className="plot-dialog__applied plot-dialog__feedback"
              role="status"
              title={statusText}
            >
              {statusText}
            </span>
          ) : null}
          <span className="plot-dialog__spacer" />
          <Button
            size="xs"
            disabled={!canApply}
            title={!changed
              ? t('plot_dialog.apply.unchanged')
              : firstErrorKey !== null
                ? t(firstErrorKey)
                : undefined}
            onClick={() => { void applyToLayout(); }}
          >
            {t('plot_dialog.apply_to_layout')}
          </Button>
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
            disabled={busy}
            onClick={requestClose}
          >
            {t('plot_dialog.cancel')}
          </Button>
          <Button
            size="xs"
            disabled
            title={t(PLOT_UNAVAILABLE_KEY)}
          >
            {t('plot_dialog.help')}
          </Button>
          <IconButton
            icon="chevronLeft"
            size="xs"
            disabled
            label={t('plot_dialog.more_options')}
            title={t(PLOT_UNAVAILABLE_KEY)}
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
