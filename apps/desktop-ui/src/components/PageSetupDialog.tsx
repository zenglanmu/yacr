// Page Setup dialog (the Manager's `Modify...` form and the second step of
// `New...`).
//
// The layout reuses the Plot dialog's official two-column sections: Page setup,
// Printer/plotter, Paper size, Plot area, Plot offset, Plot scale, Plot style
// table, Shaded viewport options, Plot options (the five Page Setup rows) and
// Drawing orientation. The Page setup `Name:` shows the setup name being edited
// next to the drawing sheet icon. An unbound layout's stored page setup shows
// `<None>`; a New Page Setup passes the name typed in the New Page Setup dialog
// and a named `Modify...` passes the selected library name. Layout mode OK
// dispatches the existing `PAGESETUP <layout> <paper> <width> <height>
// <num>:<den> <rotation>` command; for a new named setup it then captures the
// written values with `PAGESETUP SAVE <name> <layout>`. Named-target mode
// submits `PAGESETUP MODIFY <name> …` only (it never writes the layout row).
// The host remains the authority for layout
// resolution, validation, one transaction/undo step and the stored PLOTSETTINGS
// row. The footer is the official Preview... (unavailable) / OK / Cancel / Help
// row.
import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import {
  initialPageSetupLayout,
  pageSetupChanged,
  pageSetupDraft,
  pageSetupFieldErrorKey,
  pageSetupLayoutErrorKey,
  pageSetupLayouts,
  pageSetupSaveCommand,
} from '../cad/page-setup.ts';
import type { PageSetupDraft } from '../cad/page-setup.ts';
import { pageSetupModifyCommand } from '../cad/page-setup-binding.ts';
import {
  pageSetupCommandWithPlotArea,
  plotAreaFromToken,
  plotAreaSelectionChanged,
  plotPrintableInset,
  plotTypeFromStatus,
} from '../cad/plot-area.ts';
import type { PlotAreaKind } from '../cad/plot-area.ts';
import {
  PAGE_SETUP_OPTION_ROWS,
  PLOT_UNAVAILABLE_KEY,
  formatPlotScaleNumber,
  plotOrientation,
  plotPaperLabel,
  plotUpsideDown,
} from '../cad/plot-dialog.ts';
import { PlotOptionsGroup } from './PlotOptionsGroup.tsx';
import { PlotStyleSection } from './PlotDialog.tsx';
import {
  PlotOrientationSection,
  PlotPaperSizeSection,
  PlotPlotAreaSection,
  PlotPlotOffsetSection,
  PlotPrinterSection,
  PlotScaleSection,
  PlotShadedSection,
} from './PlotLayoutSections.tsx';
import './plot-dialog.css';

export interface PageSetupDialogProps {
  readonly onClose: () => void;
  /** The Manager's selected layout; ignored when it is not a real layout row. */
  readonly initialLayout?: string | null;
  /** The setup name shown in the title and `Name:` row; `null` shows `<None>`. */
  readonly setupName?: string | null;
  /** Initial values for a new named setup (the chosen `Start with` base). */
  readonly initialDraft?: PageSetupDraft | null;
  /** Initial plot area for a new named setup from a named base, or `null`. */
  readonly initialPlotType?: string | null;
  /** When set, OK also captures the written layout values under this name. */
  readonly saveAs?: string | null;
  /** Called after a new named setup was written and saved. */
  readonly onSaved?: (() => void) | null;
  /** When true, OK submits `PAGESETUP MODIFY <setupName> …` only (named row). */
  readonly namedTarget?: boolean;
  /** Captured read-only device name of the named row (named-target display). */
  readonly deviceName?: string | null;
  /** Captured read-only plot style sheet of the named row. */
  readonly plotStyleSheet?: string | null;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function PageSetupDialog({
  onClose,
  initialLayout = null,
  setupName = null,
  initialDraft = null,
  initialPlotType = null,
  saveAs = null,
  onSaved = null,
  namedTarget = false,
  deviceName = null,
  plotStyleSheet = null,
}: PageSetupDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const layouts = useMemo(() => pageSetupLayouts(shell.status), [shell.status?.layouts]);
  const [selected, setSelected] = useState<string | null>(() => (
    typeof initialLayout === 'string' && layouts.some(layout => layout.name === initialLayout)
      ? initialLayout
      : initialPageSetupLayout(shell.status)
  ));
  const [draft, setDraft] = useState<PageSetupDraft | null>(() => initialDraft);
  const initialArea = plotAreaFromToken(initialPlotType);
  const [areaDraft, setAreaDraft] = useState<PlotAreaKind | null>(() => initialArea);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [applied, setApplied] = useState(false);
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const initialRef = useRef<HTMLButtonElement | null>(null);
  const lastSelectedRef = useRef<string | null>(selected);
  const loading = shell.status?.loading === true;
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;
  const named = namedTarget === true && setupName !== null && setupName.trim() !== '';

  const selectedLayout = layouts.find(layout => layout.name === selected) ?? null;
  const paper = selectedLayout?.paper ?? null;
  const values = draft ?? (paper ? pageSetupDraft(paper) : null);
  const storedPlotType = named ? initialArea : plotTypeFromStatus(paper);
  const shownPlotType = areaDraft ?? storedPlotType;
  const areaChanged = !named && plotAreaSelectionChanged(storedPlotType, shownPlotType);
  const layoutError = named || !selectedLayout ? null : pageSetupLayoutErrorKey(selectedLayout.name);
  const fieldErrors = values ? {
    paperName: pageSetupFieldErrorKey('paperName', values.paperName),
    width: pageSetupFieldErrorKey('width', values.width),
    height: pageSetupFieldErrorKey('height', values.height),
    scale: pageSetupFieldErrorKey('scale', values.scale),
    rotation: pageSetupFieldErrorKey('rotation', values.rotation),
  } : null;
  const firstErrorKey = layoutError
    ?? fieldErrors?.paperName ?? fieldErrors?.width ?? fieldErrors?.height
    ?? fieldErrors?.scale ?? fieldErrors?.rotation ?? null;
  const changed = named ? false : paper && values && firstErrorKey === null
    ? pageSetupChanged(paper, values) === true || areaChanged
    : false;
  const disabled = busy || !hasDocument || (!named && !selectedLayout) || values === null;
  const editable = !disabled;
  const plotAreaEnabled = !named && editable && storedPlotType !== null;
  const plotAreaPendingKey = named
    ? 'plot_dialog.unavailable'
    : !hasDocument || (!named && selectedLayout === null) || values === null
      ? 'plot_dialog.pending.no_page_setup'
      : storedPlotType === null
        ? 'plot_dialog.unavailable'
        : null;
  const setupDisplayName = setupName !== null && setupName.trim() !== ''
    ? setupName
    : t('page_setup.name_none');

  useEffect(() => {
    if (selected !== null && layouts.some(layout => layout.name === selected)) return;
    const fallback = initialPageSetupLayout(shell.status);
    if (selected !== fallback) setSelected(fallback);
  }, [layouts, selected, shell.status?.activeSpace]);

  useEffect(() => {
    // Reset only when the edited layout actually changes after mount; the
    // initial draft belongs to the layout selected when the dialog opened.
    if (named) return;
    if (lastSelectedRef.current === selected) return;
    lastSelectedRef.current = selected;
    setDraft(null);
    setAreaDraft(null);
    setError(null);
    setApplied(false);
  }, [selected, named]);

  // The local write owns the dialog until it settles: Escape, the backdrop and
  // the close/cancel buttons stand down while a submit is in flight so a
  // dismissed dialog can never hide a refusal or race a second write.
  const requestClose = useCallback(() => {
    if (busy) return;
    onClose();
  }, [busy, onClose]);

  useConfirmDialogFocus({ dialog: dialogRef, initial: initialRef }, requestClose);

  function updateField(field: keyof PageSetupDraft, value: string) {
    setDraft(previous => {
      const base = previous ?? (paper ? pageSetupDraft(paper) : null);
      return base === null ? previous : { ...base, [field]: value };
    });
    setError(null);
    setApplied(false);
  }

  async function submit(): Promise<void> {
    if (!values || disabled) return;
    if (firstErrorKey !== null) {
      setError(t(firstErrorKey));
      return;
    }
    const line = named && setupName !== null
      ? pageSetupModifyCommand(setupName, values)
      : selectedLayout === null
        ? null
        : pageSetupCommandWithPlotArea(
          selectedLayout.name,
          values,
          storedPlotType,
          shownPlotType,
        );
    if (line === null) {
      setError(t(named ? 'page_setup.error.name' : 'page_setup.error.paper_name'));
      return;
    }
    const saveLine = saveAs === null || selectedLayout === null
      ? null
      : pageSetupSaveCommand(saveAs, selectedLayout.name);
    if (saveAs !== null && saveLine === null) {
      setError(t('page_setup.error.name'));
      return;
    }
    setBusy(true);
    setError(null);
    setApplied(false);
    try {
      await shell.submitCommand(line);
      if (saveLine !== null) await shell.submitCommand(saveLine);
      if (!named) {
        setDraft(null);
        setAreaDraft(null);
      }
      setApplied(true);
      if (saveLine !== null || named) onSaved?.();
    } catch (reason) {
      setError(t('page_setup.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  const title = t('page_setup.title_space', { space: setupDisplayName });
  const okTitle = firstErrorKey !== null
    ? t(firstErrorKey)
    : !hasDocument
      ? t(loading ? 'plot_dialog.loading' : 'page_setup.no_document')
      : busy
        ? t('linux.busy')
        : undefined;
  const describedBy = [
    applied ? 'page-setup-applied' : null,
    firstErrorKey !== null ? 'page-setup-field-error' : null,
    error !== null ? 'page-setup-error' : null,
  ].filter(Boolean).join(' ');
  const device = named ? deviceName : paper?.plotDevice ?? null;
  const plotStyle = named ? plotStyleSheet : paper?.plotStyle ?? null;
  const paperView = !named && paper !== null
    ? {
      width: paper.width,
      height: paper.height,
      label: plotPaperLabel(paper),
      printableInset: plotPrintableInset(paper.margins),
    }
    : values !== null
      ? {
          width: Number(values.width),
          height: Number(values.height),
          label: values.paperName,
        }
      : null;
  const scaleLabel = named
    ? values?.scale ?? null
    : paper === null
      ? null
      : `${formatPlotScaleNumber(paper.scaleNumerator)}:${formatPlotScaleNumber(paper.scaleDenominator)}`;
  const shownRotation = values === null
    ? paper?.rotation ?? null
    : Number(values.rotation.trim() || Number.NaN);
  const rotationNumber = shownRotation !== null && Number.isFinite(shownRotation)
    ? shownRotation
    : null;
  const shownOrientation = rotationNumber === null ? null : plotOrientation(rotationNumber);
  const upsideDown = rotationNumber === null ? false : plotUpsideDown(rotationNumber);

  return createPortal(
    <div
      className="plot-dialog__backdrop plot-dialog__backdrop--nested"
      onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}
    >
      <div
        ref={dialogRef}
        className="plot-dialog plot-dialog--page-setup"
        role="dialog"
        aria-modal="true"
        aria-labelledby="page-setup-heading"
        aria-describedby={describedBy.length > 0 ? describedBy : undefined}
        aria-busy={busy || undefined}
        data-testid="page-setup"
        tabIndex={-1}
      >
        <header className="plot-dialog__head">
          <h2 id="page-setup-heading">
            <Icon name="printer" size={15} />
            {title}
          </h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('page_setup.cancel')}
            disabled={busy}
            onClick={requestClose}
          />
        </header>
        <div className="plot-dialog__body">
          {!hasDocument ? (
            <p className="plot-dialog__notice" role="status">
              {loading ? t('plot_dialog.loading') : t('page_setup.no_document')}
            </p>
          ) : layouts.length === 0 ? (
            <p className="plot-dialog__notice" role="status">{t('page_setup.empty')}</p>
          ) : selectedLayout !== null && paper === null && values === null ? (
            <p className="plot-dialog__notice" role="status">{t('page_setup.no_paper')}</p>
          ) : null}

          <div className="plot-dialog__columns">
            <div className="plot-dialog__column plot-dialog__column--left">
              <section
                className="plot-dialog__group"
                aria-labelledby="page-setup-name-heading"
                data-testid="page-setup-name"
              >
                <h3 id="page-setup-name-heading" className="plot-dialog__group-title">
                  {t('plot_dialog.group.page_setup')}
                </h3>
                <div className="plot-dialog__row page-setup__name-row">
                  <span className="plot-dialog__label">{t('plot_dialog.field.name')}</span>
                  <span className="page-setup__name-value" data-testid="page-setup-name-value">
                    {setupDisplayName}
                  </span>
                  <span className="page-setup__name-icon" aria-hidden="true">
                    <Icon name="drawing" size={28} />
                  </span>
                </div>
              </section>

              <PlotPrinterSection
                idPrefix="page-setup"
                device={device}
                paper={paperView}
                values={values}
                plotToFile={null}
                pdfEntry={null}
              />

              <PlotPaperSizeSection
                idPrefix="page-setup"
                paper={paperView}
                binding={{ values, enabled: editable, onChange: updateField }}
              />

              <PlotPlotAreaSection
                idPrefix="page-setup"
                plotType={shownPlotType}
                enabled={plotAreaEnabled}
                pendingKey={plotAreaPendingKey}
                onChange={kind => {
                  setAreaDraft(kind);
                  setError(null);
                  setApplied(false);
                }}
              />

              <PlotPlotOffsetSection idPrefix="page-setup" />

              <PlotScaleSection
                idPrefix="page-setup"
                binding={{ values, enabled: editable, onChange: updateField }}
                scaleLabel={scaleLabel}
              />
            </div>

            <div className="plot-dialog__column plot-dialog__column--right">
              <PlotStyleSection
                idPrefix="page-setup"
                model={{ plotStyle }}
                showDisplayPlotStyles
              />

              <PlotShadedSection idPrefix="page-setup" />

              <PlotOptionsGroup idPrefix="page-setup" rows={PAGE_SETUP_OPTION_ROWS} />

              <PlotOrientationSection
                idPrefix="page-setup"
                orientation={shownOrientation}
                upsideDown={upsideDown}
                rotation={rotationNumber}
                enabled={editable}
                onChange={updateField}
              />
            </div>
          </div>

          <div className="plot-dialog__messages">
            {applied ? (
              <p id="page-setup-applied" className="plot-dialog__applied" role="status">{t('page_setup.applied')}</p>
            ) : null}
            {firstErrorKey !== null ? (
              <p id="page-setup-field-error" className="plot-dialog__error" role="alert">{t(firstErrorKey)}</p>
            ) : null}
            {error !== null ? (
              <p id="page-setup-error" className="plot-dialog__error" role="alert">{error}</p>
            ) : null}
          </div>
        </div>
        <footer className="plot-dialog__footer">
          <Button size="xs" disabled title={t(PLOT_UNAVAILABLE_KEY)}>
            {t('page_setup.preview')}
          </Button>
          <span className="plot-dialog__spacer" />
          <Button
            size="xs"
            variant="solid"
            disabled={disabled || (!named && saveAs === null && !changed) || firstErrorKey !== null}
            title={okTitle}
            aria-busy={busy || undefined}
            onClick={() => { void submit(); }}
          >
            {t('page_setup.ok')}
          </Button>
          <Button ref={initialRef} size="xs" disabled={busy} onClick={requestClose}>
            {t('page_setup.cancel')}
          </Button>
          <Button size="xs" disabled title={t(PLOT_UNAVAILABLE_KEY)}>
            {t('page_setup.help')}
          </Button>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
