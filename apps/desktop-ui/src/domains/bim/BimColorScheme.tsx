// The BIM color scheme panel.
//
// The host owns the document's `"Area"` scheme row (`tables/color-schemes.json`)
// and every validation refusal. This panel only reads the typed rule fields,
// builds `COLORSCHEME <label> <min> <max> <color>` through
// `./color-scheme-model.ts`, and dispatches it on the shell's one command
// funnel. It never reads the current scheme: no status projection exists for
// the table, so the fields start at an empty/neutral rule instead of inventing
// stored data.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { colorSchemeCommand, colorSchemeInputError } from './color-scheme-model.ts';
import './color-scheme.css';

const DEFAULT_MIN = '0';
const DEFAULT_MAX = '10';
const DEFAULT_COLOR = '#3C6E9A';

export function BimColorSchemeBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [label, setLabel] = useState('');
  const [min, setMin] = useState(DEFAULT_MIN);
  const [max, setMax] = useState(DEFAULT_MAX);
  const [color, setColor] = useState(DEFAULT_COLOR);
  const input = { label, min, max, color };
  const command = colorSchemeCommand(input);
  const error = colorSchemeInputError(input);

  return (
    <div className="bim-colorscheme">
      <p className="concept-panel__hint">{t('bim.colorscheme.hint')}</p>
      <div className="bim-colorscheme__fields">
        <label className="bim-colorscheme__field">
          <span>{t('bim.colorscheme.label')}</span>
          <input
            className="bim-schedule__input bim-colorscheme__label"
            type="text"
            value={label}
            aria-label={t('bim.colorscheme.label')}
            onChange={event => setLabel(event.currentTarget.value)}
          />
        </label>
        <label className="bim-colorscheme__field">
          <span>{t('bim.colorscheme.min')}</span>
          <input
            className="bim-schedule__input bim-colorscheme__min"
            type="text"
            inputMode="decimal"
            value={min}
            aria-label={t('bim.colorscheme.min')}
            onChange={event => setMin(event.currentTarget.value)}
          />
        </label>
        <label className="bim-colorscheme__field">
          <span>{t('bim.colorscheme.max')}</span>
          <input
            className="bim-schedule__input bim-colorscheme__max"
            type="text"
            inputMode="decimal"
            value={max}
            aria-label={t('bim.colorscheme.max')}
            onChange={event => setMax(event.currentTarget.value)}
          />
        </label>
        <label className="bim-colorscheme__field">
          <span>{t('bim.colorscheme.color')}</span>
          <input
            className="bim-schedule__input bim-colorscheme__color"
            type="text"
            value={color}
            aria-label={t('bim.colorscheme.color')}
            onChange={event => setColor(event.currentTarget.value)}
          />
        </label>
        <button
          type="button"
          className="concept-panel__action"
          disabled={command === null}
          onClick={() => {
            if (command !== null) shell.runCommand(command);
          }}
        >
          {t('bim.colorscheme.apply')}
        </button>
      </div>
      {error === null ? null : (
        <p className="concept-panel__hint" role="alert">{t(error)}</p>
      )}
    </div>
  );
}
