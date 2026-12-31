// Plot options group shared by the Plot and Page Setup dialogs.
//
// The rows report the real fixed truth where this build has one (object
// lineweights and transparency always on; plot styles and background plotting
// off) and otherwise stay disabled with a short neutral reason. Plot and Page
// Setup pass their own official row set (`PLOT_OPTION_ROWS` / five rows).
import React from 'react';
import { useI18n } from '../context.ts';
import {
  PLOT_OPTION_ROWS,
} from '../cad/plot-dialog.ts';
import type { PlotOptionRow } from '../cad/plot-dialog.ts';

export interface PlotOptionsGroupProps {
  readonly rows?: readonly PlotOptionRow[];
  readonly idPrefix?: string;
}

export function PlotOptionsGroup({
  rows = PLOT_OPTION_ROWS,
  idPrefix = 'plot-dialog',
}: PlotOptionsGroupProps) {
  const { t } = useI18n();
  return (
    <section
      className="plot-dialog__group"
      aria-labelledby={`${idPrefix}-plot-options-heading`}
      data-testid={`${idPrefix}-plot-options`}
    >
      <h3 id={`${idPrefix}-plot-options-heading`} className="plot-dialog__group-title">
        {t('plot_dialog.group.plot_options')}
      </h3>
      {rows.map(row => {
        const reasonId = `${idPrefix}-plot-option-reason-${row.id}`;
        return (
          <React.Fragment key={row.id}>
            <label
              className="plot-dialog__check"
              title={t(row.reasonKey)}
              data-testid={`plot-option-${row.id}`}
              data-state={row.checked === null ? 'pending' : 'fixed'}
              data-real={row.checked === null ? undefined : 'true'}
            >
              <input
                type="checkbox"
                checked={row.checked === true}
                readOnly
                disabled
                aria-describedby={reasonId}
              />
              <span>{t(row.labelKey)}</span>
            </label>
            <span id={reasonId} className="sr-only">{t(row.reasonKey)}</span>
          </React.Fragment>
        );
      })}
    </section>
  );
}
