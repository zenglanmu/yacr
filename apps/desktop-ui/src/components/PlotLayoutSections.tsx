// Shared Plot / Page Setup layout sections.
//
// The Plot dialog and the Page Setup dialog use the same two-column official
// layout: Printer/plotter, Paper size, Plot area, Plot offset and Plot scale on
// the left; Plot style table, Shaded viewport options, Plot options and Drawing
// orientation on the right. The sections below render the official shapes and
// keep the real stored values: editable fields stay writable, unavailable
// controls stay disabled with one short neutral reason. Long explanations and
// development notes are not part of the dialog surface.
import React from 'react';
import { useI18n } from '../context.ts';
import { Icon } from '../icons.tsx';
import { Button } from './primitives.tsx';
import {
  PLOT_ORIENTATION_ROWS,
  PLOT_SCALE_PRESETS,
  PLOT_UNAVAILABLE_KEY,
  formatPlotPreviewNumber,
  plotOrientationRotation,
  plotScaleSelection,
  plotUpsideDownRotation,
} from '../cad/plot-dialog.ts';
import type { PlotOrientation } from '../cad/plot-dialog.ts';
import type { PageSetupDraft } from '../cad/page-setup.ts';

/** The stored paper facts the shared preview and size groups render. */
export interface PlotPaperView {
  readonly width: number;
  readonly height: number;
  readonly label: string;
}

/** The editable page-setup draft binding shared by Plot and Page Setup. */
export interface PlotDraftBinding {
  readonly values: PageSetupDraft | null;
  readonly enabled: boolean;
  readonly onChange: (field: keyof PageSetupDraft, value: string) => void;
}

/** The Plot-to-file PDF Options entry (real only in the Plot dialog). */
export interface PlotPdfEntry {
  readonly enabled: boolean;
  readonly pendingKey: string | null;
  readonly onOpen: () => void;
}

function draftNumber(raw: string | undefined, fallback: number): number {
  const value = Number(String(raw ?? '').trim());
  return Number.isFinite(value) ? value : fallback;
}

export interface PlotPrinterSectionProps {
  readonly idPrefix: string;
  readonly device: string | null;
  readonly paper: PlotPaperView | null;
  readonly values: PageSetupDraft | null;
  /** `null` hides the Plot-to-file row (Page Setup has no such control). */
  readonly plotToFile: { readonly checked: boolean } | null;
  /** `null` hides the PDF Options entry. */
  readonly pdfEntry: PlotPdfEntry | null;
}

export function PlotPrinterSection({
  idPrefix,
  device,
  paper,
  values,
  plotToFile,
  pdfEntry,
}: PlotPrinterSectionProps) {
  const { t } = useI18n();
  const previewWidth = values !== null
    ? draftNumber(values.width, paper?.width ?? Number.NaN)
    : paper?.width ?? Number.NaN;
  const previewHeight = values !== null
    ? draftNumber(values.height, paper?.height ?? Number.NaN)
    : paper?.height ?? Number.NaN;
  const deviceText = device ?? t('plot_dialog.value.none');
  return (
    <section
      className="plot-dialog__group"
      aria-labelledby={`${idPrefix}-printer-heading`}
      data-testid={`${idPrefix}-printer`}
    >
      <h3 id={`${idPrefix}-printer-heading`} className="plot-dialog__group-title">
        {t('plot_dialog.group.printer_plotter')}
      </h3>
      <div className="plot-dialog__printer-grid">
        <div className="plot-dialog__fields">
          <div className="plot-dialog__row">
            <label className="plot-dialog__label" htmlFor={`${idPrefix}-printer-name`}>
              {t('plot_dialog.field.name')}
            </label>
            <select
              id={`${idPrefix}-printer-name`}
              className="plot-dialog__control"
              disabled
              title={t(PLOT_UNAVAILABLE_KEY)}
            >
              <option>{deviceText}</option>
            </select>
            <Button size="xs" disabled title={t(PLOT_UNAVAILABLE_KEY)}>
              {t('plot_dialog.field.properties')}
            </Button>
          </div>
          <div className="plot-dialog__row">
            <span className="plot-dialog__label">{t('plot_dialog.field.plotter')}</span>
            <span className="plot-dialog__text" data-real="true">{deviceText}</span>
          </div>
          <div className="plot-dialog__row">
            <span className="plot-dialog__label">{t('plot_dialog.field.where')}</span>
            <span className="plot-dialog__text">{t('plot_dialog.value.not_applicable')}</span>
          </div>
          <div className="plot-dialog__row plot-dialog__row--top">
            <span className="plot-dialog__label">{t('plot_dialog.field.description')}</span>
            <span className="plot-dialog__text">{t('plot_dialog.value.printer_description')}</span>
          </div>
          {plotToFile !== null ? (
            <label className="plot-dialog__check" title={t(PLOT_UNAVAILABLE_KEY)}>
              <input type="checkbox" checked={plotToFile.checked} readOnly disabled />
              <span>{t('plot_dialog.field.plot_to_file')}</span>
            </label>
          ) : null}
          {pdfEntry !== null ? (
            <div className="plot-dialog__row">
              <Button
                size="xs"
                disabled={!pdfEntry.enabled}
                title={pdfEntry.pendingKey !== null
                  ? t(pdfEntry.pendingKey)
                  : t('plot_dialog.pdf_options_hint')}
                data-testid={`${idPrefix}-pdf-options`}
                onClick={() => { pdfEntry.onOpen(); }}
              >
                {t('plot_dialog.pdf_options')}
              </Button>
            </div>
          ) : null}
        </div>
        <div className="plot-dialog__printer-preview">
          <div
            className="plot-dialog__paper-preview"
            aria-hidden="true"
            data-testid={`${idPrefix}-paper-preview`}
          >
            {paper !== null ? (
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
        </div>
      </div>
    </section>
  );
}

export interface PlotPaperSizeSectionProps {
  readonly idPrefix: string;
  readonly paper: PlotPaperView | null;
  readonly binding: PlotDraftBinding;
}

export function PlotPaperSizeSection({ idPrefix, paper, binding }: PlotPaperSizeSectionProps) {
  const { t } = useI18n();
  const { values, enabled, onChange } = binding;
  return (
    <section
      className="plot-dialog__group"
      aria-labelledby={`${idPrefix}-paper-size-heading`}
      data-testid={`${idPrefix}-paper-size`}
    >
      <h3 id={`${idPrefix}-paper-size-heading`} className="plot-dialog__group-title">
        {t('plot_dialog.group.paper_size')}
      </h3>
      {values !== null ? (
        <div className="plot-dialog__fields">
          <input
            id={`${idPrefix}-paper-name`}
            className="plot-dialog__control"
            type="text"
            value={values.paperName}
            aria-label={t('page_setup.paper_name')}
            autoComplete="off"
            spellCheck={false}
            disabled={!enabled}
            title={enabled ? undefined : t(PLOT_UNAVAILABLE_KEY)}
            onChange={event => onChange('paperName', event.target.value)}
          />
          <div className="plot-dialog__row">
            <input
              id={`${idPrefix}-paper-width`}
              className="plot-dialog__control plot-dialog__control--dim"
              type="text"
              inputMode="decimal"
              value={values.width}
              aria-label={t('page_setup.width')}
              autoComplete="off"
              spellCheck={false}
              disabled={!enabled}
              title={enabled ? undefined : t(PLOT_UNAVAILABLE_KEY)}
              onChange={event => onChange('width', event.target.value)}
            />
            <span className="plot-dialog__unit">{t('plot_dialog.value.mm')}</span>
            <input
              id={`${idPrefix}-paper-height`}
              className="plot-dialog__control plot-dialog__control--dim"
              type="text"
              inputMode="decimal"
              value={values.height}
              aria-label={t('page_setup.height')}
              autoComplete="off"
              spellCheck={false}
              disabled={!enabled}
              title={enabled ? undefined : t(PLOT_UNAVAILABLE_KEY)}
              onChange={event => onChange('height', event.target.value)}
            />
            <span className="plot-dialog__unit">{t('plot_dialog.value.mm')}</span>
          </div>
        </div>
      ) : paper !== null ? (
        <output
          id={`${idPrefix}-paper-size`}
          className="plot-dialog__value"
          data-real="true"
        >
          {paper.label}
        </output>
      ) : (
        <p className="plot-dialog__notice" role="status">{t('plot_dialog.paper_none')}</p>
      )}
    </section>
  );
}

export interface PlotPlotAreaSectionProps {
  readonly idPrefix: string;
  readonly whatToPlotKey: string;
}

export function PlotPlotAreaSection({ idPrefix, whatToPlotKey }: PlotPlotAreaSectionProps) {
  const { t } = useI18n();
  return (
    <section
      className="plot-dialog__group"
      aria-labelledby={`${idPrefix}-plot-area-heading`}
      data-testid={`${idPrefix}-plot-area`}
    >
      <h3 id={`${idPrefix}-plot-area-heading`} className="plot-dialog__group-title">
        {t('plot_dialog.group.plot_area')}
      </h3>
      <div className="plot-dialog__row">
        <label className="plot-dialog__label" htmlFor={`${idPrefix}-what-to-plot`}>
          {t('plot_dialog.field.what_to_plot')}
        </label>
        <select
          id={`${idPrefix}-what-to-plot`}
          className="plot-dialog__control"
          disabled
          title={t(PLOT_UNAVAILABLE_KEY)}
        >
          <option>{t(whatToPlotKey)}</option>
        </select>
      </div>
    </section>
  );
}

export interface PlotPlotOffsetSectionProps {
  readonly idPrefix: string;
}

export function PlotPlotOffsetSection({ idPrefix }: PlotPlotOffsetSectionProps) {
  const { t } = useI18n();
  return (
    <section
      className="plot-dialog__group"
      aria-labelledby={`${idPrefix}-plot-offset-heading`}
      data-testid={`${idPrefix}-plot-offset`}
    >
      <h3 id={`${idPrefix}-plot-offset-heading`} className="plot-dialog__group-title">
        {t('plot_dialog.group.plot_offset')}
      </h3>
      <div className="plot-dialog__row">
        <label className="plot-dialog__label" htmlFor={`${idPrefix}-offset-x`}>
          {t('plot_dialog.field.offset_x')}
        </label>
        <input
          id={`${idPrefix}-offset-x`}
          className="plot-dialog__control plot-dialog__control--dim"
          type="text"
          value=""
          readOnly
          disabled
          title={t(PLOT_UNAVAILABLE_KEY)}
        />
        <span className="plot-dialog__unit">{t('plot_dialog.value.mm')}</span>
      </div>
      <div className="plot-dialog__row">
        <label className="plot-dialog__label" htmlFor={`${idPrefix}-offset-y`}>
          {t('plot_dialog.field.offset_y')}
        </label>
        <input
          id={`${idPrefix}-offset-y`}
          className="plot-dialog__control plot-dialog__control--dim"
          type="text"
          value=""
          readOnly
          disabled
          title={t(PLOT_UNAVAILABLE_KEY)}
        />
        <span className="plot-dialog__unit">{t('plot_dialog.value.mm')}</span>
      </div>
      <label className="plot-dialog__check" title={t(PLOT_UNAVAILABLE_KEY)}>
        <input type="checkbox" disabled />
        <span>{t('plot_dialog.field.center_plot')}</span>
      </label>
    </section>
  );
}

export interface PlotScaleSectionProps {
  readonly idPrefix: string;
  readonly binding: PlotDraftBinding;
  readonly scaleLabel: string | null;
}

export function PlotScaleSection({ idPrefix, binding, scaleLabel }: PlotScaleSectionProps) {
  const { t } = useI18n();
  const { values, enabled, onChange } = binding;
  const scaleText = values?.scale ?? '';
  const colon = scaleText.indexOf(':');
  const numerator = colon >= 0 ? scaleText.slice(0, colon) : scaleText;
  const denominator = colon >= 0 ? scaleText.slice(colon + 1) : '';
  const disabledTitle = enabled ? undefined : t(PLOT_UNAVAILABLE_KEY);
  return (
    <section
      className="plot-dialog__group"
      aria-labelledby={`${idPrefix}-plot-scale-heading`}
      data-testid={`${idPrefix}-plot-scale`}
    >
      <h3 id={`${idPrefix}-plot-scale-heading`} className="plot-dialog__group-title">
        {t('plot_dialog.group.plot_scale')}
      </h3>
      <label className="plot-dialog__check" title={t(PLOT_UNAVAILABLE_KEY)}>
        <input type="checkbox" disabled />
        <span>{t('plot_dialog.field.fit_to_paper')}</span>
      </label>
      {values !== null ? (
        <>
          <div className="plot-dialog__row">
            <label className="plot-dialog__label" htmlFor={`${idPrefix}-scale-select`}>
              {t('plot_dialog.field.scale')}
            </label>
            <select
              id={`${idPrefix}-scale-select`}
              className="plot-dialog__control"
              value={plotScaleSelection(values.scale)}
              disabled={!enabled}
              title={disabledTitle}
              onChange={event => {
                if (event.target.value !== 'custom') onChange('scale', event.target.value);
              }}
            >
              {PLOT_SCALE_PRESETS.map(preset => (
                <option key={preset} value={preset}>{preset}</option>
              ))}
              <option value="custom">{t('plot_dialog.value.custom')}</option>
            </select>
          </div>
          <div className="plot-dialog__row">
            <input
              id={`${idPrefix}-scale`}
              className="plot-dialog__control plot-dialog__control--dim"
              type="text"
              value={numerator}
              aria-label={t('page_setup.scale')}
              autoComplete="off"
              spellCheck={false}
              disabled={!enabled}
              title={disabledTitle}
              onChange={event => onChange('scale', `${event.target.value}:${denominator}`)}
            />
            <span className="plot-dialog__unit">{t('plot_dialog.value.mm')}</span>
            <input
              id={`${idPrefix}-scale-denominator`}
              className="plot-dialog__control plot-dialog__control--dim"
              type="text"
              value={denominator}
              aria-label={t('plot_dialog.field.scale')}
              autoComplete="off"
              spellCheck={false}
              disabled={!enabled}
              title={disabledTitle}
              onChange={event => onChange('scale', `${numerator}:${event.target.value}`)}
            />
            <span className="plot-dialog__unit">{t('plot_dialog.value.unit')}</span>
          </div>
        </>
      ) : scaleLabel !== null ? (
        <div className="plot-dialog__row">
          <span className="plot-dialog__label">{t('plot_dialog.field.scale')}</span>
          <output className="plot-dialog__value" data-real="true">{scaleLabel}</output>
        </div>
      ) : (
        <span className="plot-dialog__notice">{t('plot_dialog.paper_none')}</span>
      )}
      <label className="plot-dialog__check" title={t(PLOT_UNAVAILABLE_KEY)}>
        <input type="checkbox" disabled />
        <span>{t('plot_dialog.field.scale_lineweights')}</span>
      </label>
    </section>
  );
}

export interface PlotShadedSectionProps {
  readonly idPrefix: string;
}

export function PlotShadedSection({ idPrefix }: PlotShadedSectionProps) {
  const { t } = useI18n();
  return (
    <section
      className="plot-dialog__group"
      aria-labelledby={`${idPrefix}-shaded-heading`}
      data-testid={`${idPrefix}-shaded`}
    >
      <h3 id={`${idPrefix}-shaded-heading`} className="plot-dialog__group-title">
        {t('plot_dialog.group.shaded_viewport_options')}
      </h3>
      <div className="plot-dialog__row">
        <label className="plot-dialog__label" htmlFor={`${idPrefix}-shade-plot`}>
          {t('plot_dialog.field.shade_plot')}
        </label>
        <select
          id={`${idPrefix}-shade-plot`}
          className="plot-dialog__control"
          disabled
          title={t(PLOT_UNAVAILABLE_KEY)}
        >
          <option>{t('plot_dialog.value.as_displayed')}</option>
        </select>
      </div>
      <div className="plot-dialog__row">
        <label className="plot-dialog__label" htmlFor={`${idPrefix}-quality`}>
          {t('plot_dialog.field.quality')}
        </label>
        <select
          id={`${idPrefix}-quality`}
          className="plot-dialog__control"
          disabled
          title={t(PLOT_UNAVAILABLE_KEY)}
        >
          <option>{t('plot_dialog.value.normal')}</option>
        </select>
      </div>
      <div className="plot-dialog__row">
        <label className="plot-dialog__label" htmlFor={`${idPrefix}-dpi`}>
          {t('plot_dialog.field.dpi')}
        </label>
        <input
          id={`${idPrefix}-dpi`}
          className="plot-dialog__control"
          type="text"
          value=""
          readOnly
          disabled
          title={t(PLOT_UNAVAILABLE_KEY)}
        />
      </div>
    </section>
  );
}

export interface PlotOrientationSectionProps {
  readonly idPrefix: string;
  readonly orientation: PlotOrientation | null;
  readonly upsideDown: boolean;
  readonly rotation: number | null;
  readonly enabled: boolean;
  readonly onChange: (field: keyof PageSetupDraft, value: string) => void;
}

export function PlotOrientationSection({
  idPrefix,
  orientation,
  upsideDown,
  rotation,
  enabled,
  onChange,
}: PlotOrientationSectionProps) {
  const { t } = useI18n();
  const disabledTitle = enabled ? undefined : t(PLOT_UNAVAILABLE_KEY);
  return (
    <section
      className="plot-dialog__group"
      aria-labelledby={`${idPrefix}-orientation-heading`}
      data-testid={`${idPrefix}-orientation`}
    >
      <h3 id={`${idPrefix}-orientation-heading`} className="plot-dialog__group-title">
        {t('plot_dialog.group.drawing_orientation')}
      </h3>
      <div className="plot-dialog__orientation">
        <div className="plot-dialog__radios">
          {PLOT_ORIENTATION_ROWS.map(row => (
            <label key={row.id} className="plot-dialog__radio" title={disabledTitle}>
              <input
                type="radio"
                name={`${idPrefix}-orientation`}
                checked={orientation === row.id}
                disabled={!enabled}
                onChange={() => onChange('rotation', plotOrientationRotation(row.id, upsideDown))}
              />
              <span>{t(row.labelKey)}</span>
            </label>
          ))}
          {orientation === null ? (
            <span className="plot-dialog__notice">{t('plot_dialog.orientation_none')}</span>
          ) : null}
          <label className="plot-dialog__check" title={disabledTitle}>
            <input
              type="checkbox"
              checked={upsideDown}
              disabled={!enabled}
              onChange={event => onChange('rotation', plotUpsideDownRotation(rotation ?? 0, event.target.checked))}
            />
            <span>{t('plot_dialog.field.upside_down')}</span>
          </label>
        </div>
        <span className="plot-dialog__orientation-preview" aria-hidden="true">
          <Icon name="drawing" size={26} />
        </span>
      </div>
    </section>
  );
}
