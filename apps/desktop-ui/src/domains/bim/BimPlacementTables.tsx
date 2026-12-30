// The BIM placement-tables panel.
//
// The host owns every table build, its paper/model-space semantics and every
// refusal: `SCHEDULE` places an independent schedule table and `LEGEND` places
// an independent legend table at the typed coordinates. This panel only reads
// the typed fields, builds the command through `./placement-tables-model.ts`,
// and dispatches it on the shell's one command funnel. It never writes a table
// or a file locally and never reports success on its own; the host's command
// status and error channel own the outcome.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import {
  legendPlacementCommand,
  placementTablesInputError,
  schedulePlacementCommand,
} from './placement-tables-model.ts';
import './placement-tables.css';

export function BimPlacementTablesBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [x, setX] = useState('');
  const [y, setY] = useState('');
  const [title, setTitle] = useState('');
  const input = { x, y, title };
  const scheduleCommand = schedulePlacementCommand(input);
  const legendCommand = legendPlacementCommand(input);
  const error = placementTablesInputError(input);

  return (
    <div className="bim-placement-tables">
      <p className="concept-panel__hint">{t('bim.placement.tables.hint')}</p>
      <div className="bim-placement-tables__fields">
        <label className="bim-placement-tables__field">
          <span>{t('bim.placement.tables.x')}</span>
          <input
            className="bim-schedule__input bim-placement-tables__input"
            type="text"
            inputMode="decimal"
            value={x}
            aria-label={t('bim.placement.tables.x')}
            onChange={event => setX(event.currentTarget.value)}
          />
        </label>
        <label className="bim-placement-tables__field">
          <span>{t('bim.placement.tables.y')}</span>
          <input
            className="bim-schedule__input bim-placement-tables__input"
            type="text"
            inputMode="decimal"
            value={y}
            aria-label={t('bim.placement.tables.y')}
            onChange={event => setY(event.currentTarget.value)}
          />
        </label>
        <label className="bim-placement-tables__field">
          <span>{t('bim.placement.tables.title_field')}</span>
          <input
            className="bim-schedule__input bim-placement-tables__input bim-placement-tables__title"
            type="text"
            value={title}
            aria-label={t('bim.placement.tables.title_field')}
            onChange={event => setTitle(event.currentTarget.value)}
          />
        </label>
        <button
          type="button"
          className="concept-panel__action"
          disabled={scheduleCommand === null}
          onClick={() => {
            if (scheduleCommand !== null) shell.runCommand(scheduleCommand);
          }}
        >
          {t('bim.placement.tables.schedule')}
        </button>
        <button
          type="button"
          className="concept-panel__action"
          disabled={legendCommand === null}
          onClick={() => {
            if (legendCommand !== null) shell.runCommand(legendCommand);
          }}
        >
          {t('bim.placement.tables.legend')}
        </button>
      </div>
      {error === null ? null : (
        <p className="concept-panel__hint bim-placement-tables__error" role="alert">{t(error)}</p>
      )}
    </div>
  );
}
