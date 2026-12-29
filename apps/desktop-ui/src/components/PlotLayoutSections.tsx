// Shared Plot / Page Setup layout sections.
//
// The Plot dialog and the Page Setup dialog use the same two-column official
// layout: Printer/plotter, Paper size, Plot area, Plot offset and Plot scale on
// the left; Plot style table, Shaded viewport options, Plot options and Drawing
// orientation on the right. The sections below render the official shapes and
// keep the real stored values: editable fields stay writable, unavailable
// controls stay disabled with one short neutral reason. Long explanations and
// development notes are not part of the dialog surface.
import React, { useEffect, useState } from 'react';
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
import {
  PLOT_PAPER_CUSTOM_VALUE,
  PLOT_PAPER_STORED_VALUE,
  plotPaperPreviewGeometry,
  plotPaperSelectState,
} from '../cad/plot-paper-catalog.ts';
import type { PlotPaperPreviewGeometry } from '../cad/plot-paper-catalog.ts';
import type { PlotOrientation } from '../cad/plot-dialog.ts';
import type { PageSetupDraft } from '../cad/page-setup.ts';
import {
  PLOT_AREA_OPTIONS,
  plotAreaFromToken,
  plotAreaOptionEnabled,
} from '../cad/plot-area.ts';
import type { PlotAreaKind } from '../cad/plot-area.ts';
import { PaperPreview, PlotPaperSizeSection, PlotPlotAreaSection, PlotPrinterSection } from "./paper-view.tsx";
import type { PaperPreviewProps, PlotDraftBinding, PlotPaperSizeSectionProps, PlotPaperView, PlotPdfEntry, PlotPlotAreaSectionProps, PlotPlotOffsetSectionProps, PlotPrinterSectionProps } from "./paper-view.tsx";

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
export { PlotPaperSizeSection, PlotPlotAreaSection, PlotPrinterSection } from "./paper-view.tsx";
export type { PlotDraftBinding, PlotPaperSizeSectionProps, PlotPaperView, PlotPdfEntry, PlotPlotAreaSectionProps, PlotPlotOffsetSectionProps, PlotPrinterSectionProps } from "./paper-view.tsx";
