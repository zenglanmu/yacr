// Page Setup dialog (the Manager's `Modify...` form; also the surface a
// host/test opens for one layout).
//
// The layout reuses the Plot dialog's official two-column sections: Page setup,
// Printer/plotter, Paper size, Plot area, Plot offset, Plot scale, Plot style
// table, Shaded viewport options, Plot options (the five Page Setup rows) and
// Drawing orientation. The Page setup `Name:` selects the drawing's paper
// layout and edits its stored page setup (paper name, width/height, scale and
// rotation). OK dispatches the existing
// `PAGESETUP <layout> <paper> <width> <height> <num>:<den> <rotation>` command;
// the host remains the authority for layout resolution, validation, one
// transaction/undo step and the stored PLOTSETTINGS row. The footer is the
// official OK / Cancel / Help trio.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import {
  initialPageSetupLayout,
  pageSetupChanged,
  pageSetupCommand,
  pageSetupDraft,
  pageSetupFieldErrorKey,
  pageSetupLayoutErrorKey,
  pageSetupLayouts,
} from '../cad/page-setup.ts';
import type { PageSetupDraft } from '../cad/page-setup.ts';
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
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function PageSetupDialog({ onClose, initialLayout = null }: PageSetupDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const layouts = useMemo(() => pageSetupLayouts(shell.status), [shell.status?.layouts]);
  const [selected, setSelected] = useState<string | null>(() => (
    typeof initialLayout === 'string' && layouts.some(layout => layout.name === initialLayout)
      ? initialLayout
      : initialPageSetupLayout(shell.status)
  ));
  const [draft, setDraft] = useState<PageSetupDraft | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [applied, setApplied] = useState(false);
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const initialRef = useRef<HTMLButtonElement | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  const selectedLayout = layouts.find(layout => layout.name === selected) ?? null;
  const paper = selectedLayout?.paper ?? null;
  const values = draft ?? (paper ? pageSetupDraft(paper) : null);
  const layoutError = selectedLayout ? pageSetupLayoutErrorKey(selectedLayout.name) : null;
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
  const changed = paper && values && firstErrorKey === null
    ? pageSetupChanged(paper, values) === true
    : false;
  const disabled = busy || !hasDocument || !selectedLayout || !paper;
  const editable = !disabled;

  useEffect(() => {
    if (selected !== null && layouts.some(layout => layout.name === selected)) return;
    const fallback = initialPageSetupLayout(shell.status);
    if (selected !== fallback) setSelected(fallback);
  }, [layouts, selected, shell.status?.activeSpace]);

  useEffect(() => {
    setDraft(null);
    setError(null);
    setApplied(false);
  }, [selected]);

  useConfirmDialogFocus({ dialog: dialogRef, initial: initialRef }, onClose);

  function updateField(field: keyof PageSetupDraft, value: string) {
    if (!paper) return;
    setDraft(previous => ({ ...(previous ?? pageSetupDraft(paper)), [field]: value }));
    setError(null);
    setApplied(false);
  }

  async function submit(): Promise<void> {
    if (!selectedLayout || !values || !paper || disabled) return;
    if (firstErrorKey !== null) {
      setError(t(firstErrorKey));
      return;
    }
    const line = pageSetupCommand(selectedLayout.name, values);
    if (line === null) {
      setError(t('page_setup.error.paper_name'));
      return;
    }
    setBusy(true);
    setError(null);
    setApplied(false);
    try {
      await shell.submitCommand(line);
      setDraft(null);
      setApplied(true);
    } catch (reason) {
      setError(t('page_setup.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  const title = selectedLayout === null
    ? t('page_setup.title')
    : t('page_setup.title_space', { space: selectedLayout.name });
  const device = paper?.plotDevice ?? null;
  const plotStyle = paper?.plotStyle ?? null;
  const paperView = paper === null
    ? null
    : { width: paper.width, height: paper.height, label: plotPaperLabel(paper) };
  const scaleLabel = paper === null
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
      className="plot-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="plot-dialog plot-dialog--page-setup"
        role="dialog"
        aria-modal="true"
        aria-labelledby="page-setup-heading"
        data-testid="page-setup"
        tabIndex={-1}
      >
        <header className="plot-dialog__head">
          <h2 id="page-setup-heading">
            <Icon name="printer" size={15} />
            {title}
          </h2>
          <IconButton icon="close" size="xs" label={t('page_setup.cancel')} onClick={onClose} />
        </header>
        <div className="plot-dialog__body">
          {!hasDocument ? (
            <p className="plot-dialog__notice" role="status">{t('page_setup.no_document')}</p>
          ) : layouts.length === 0 ? (
            <p className="plot-dialog__notice" role="status">{t('page_setup.empty')}</p>
          ) : selectedLayout !== null && paper === null ? (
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
                <div className="plot-dialog__row">
                  <label className="plot-dialog__label" htmlFor="page-setup-name">
                    {t('plot_dialog.field.name')}
                  </label>
                  <select
                    id="page-setup-name"
                    className="plot-dialog__control"
                    value={selected ?? ''}
                    disabled={busy || !hasDocument || layouts.length === 0}
                    title={layouts.length === 0 || !hasDocument
                      ? t(PLOT_UNAVAILABLE_KEY)
                      : undefined}
                    onChange={event => setSelected(event.target.value === '' ? null : event.target.value)}
                  >
                    {layouts.length === 0 ? (
                      <option value="">{t('plot_dialog.value.none')}</option>
                    ) : layouts.map(layout => (
                      <option key={layout.id} value={layout.name}>{layout.name}</option>
                    ))}
                  </select>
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

              <PlotPlotAreaSection idPrefix="page-setup" whatToPlotKey="plot_dialog.value.layout" />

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
              <p className="plot-dialog__applied" role="status">{t('page_setup.applied')}</p>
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
          <Button size="xs" disabled title={t(PLOT_UNAVAILABLE_KEY)}>
            {t('page_setup.preview')}
          </Button>
          <span className="plot-dialog__spacer" />
          <Button
            size="xs"
            variant="solid"
            disabled={disabled || !changed || firstErrorKey !== null}
            title={firstErrorKey !== null ? t(firstErrorKey) : undefined}
            aria-busy={busy || undefined}
            onClick={() => { void submit(); }}
          >
            {t('page_setup.ok')}
          </Button>
          <Button ref={initialRef} size="xs" onClick={onClose}>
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
