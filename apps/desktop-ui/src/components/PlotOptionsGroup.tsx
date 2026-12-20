// Plot options group of the Plot dialog.
//
// The eight options report their real fixed truth where this build has one
// (object lineweights and transparency always on; plot with plot styles and
// plot in background always off) and otherwise stay disabled with the pending
// reason. Every checkbox is read-only: `PlotDialog.tsx` stays inside the
// 1000-line code gate by rendering this group from its own component.
import React from 'react';
import { useI18n } from '../context.ts';
import {
  PLOT_OPTION_NOTE_KEY,
  PLOT_OPTION_ROWS,
  PLOT_OPTION_TAG_KEY,
} from '../cad/plot-dialog.ts';

export function PlotOptionsGroup() {
  const { t } = useI18n();
  return (
    <section
      className="plot-dialog__group"
      aria-labelledby="plot-dialog-plot-options-heading"
      data-testid="plot-dialog-plot-options"
    >
      <h3 id="plot-dialog-plot-options-heading" className="plot-dialog__group-title">
        {t('plot_dialog.group.plot_options')}
        <span className="plot-dialog__tag">{t(PLOT_OPTION_TAG_KEY)}</span>
      </h3>
      {PLOT_OPTION_ROWS.map(row => (
        <label
          key={row.id}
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
            aria-describedby="plot-dialog-plot-options-note"
          />
          <span>{t(row.labelKey)}</span>
          {row.checked === null ? (
            <span className="plot-dialog__tag">{t('plot_dialog.pending.tag')}</span>
          ) : null}
        </label>
      ))}
      <p id="plot-dialog-plot-options-note" className="plot-dialog__notice" role="note">
        {t(PLOT_OPTION_NOTE_KEY)}
      </p>
    </section>
  );
}
