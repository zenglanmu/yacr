// The BIM placement-tables panel.
//
// The host owns every table build, its paper/model-space semantics, the
// schedule lookup behind a refresh and every refusal: `SCHEDULE` places an
// independent schedule table, `LEGEND` places an independent legend table at
// the typed coordinates and `SCHEDULEREFRESH` refreshes the detail table of
// the named schedule; `LEGENDREFRESH` refreshes the table of the named legend.
// This panel only reads the typed fields, builds the command through
// `./placement-tables-model.ts`, and dispatches it on the shell's one command
// funnel. It never writes a table or a file locally, never paints an
// optimistic result and never reports success on its own; the host's command
// status and error channel own the outcome.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import {
  legendPlacementCommand,
  legendRefreshCommand,
  legendRefreshInputError,
  placementTablesInputError,
  scheduleRefreshCommand,
  scheduleRefreshInputError,
  schedulePlacementCommand,
} from './placement-tables-model.ts';
import './placement-tables.css';

export function BimPlacementTablesBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [x, setX] = useState('');
  const [y, setY] = useState('');
  const [title, setTitle] = useState('');
  const [refreshName, setRefreshName] = useState('');
  const [legendRefreshName, setLegendRefreshName] = useState('');
  const input = { x, y, title };
  const scheduleCommand = schedulePlacementCommand(input);
  const legendCommand = legendPlacementCommand(input);
  const error = placementTablesInputError(input);
  const refreshCommand = scheduleRefreshCommand(refreshName);
  const refreshError = scheduleRefreshInputError(refreshName);
  const legendRefresh = legendRefreshCommand(legendRefreshName);
  const legendRefreshError = legendRefreshInputError(legendRefreshName);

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
      <div className="bim-placement-tables__refresh">
        <div className="bim-placement-tables__fields">
          <label className="bim-placement-tables__field">
            <span>{t('bim.placement.tables.refresh_name')}</span>
            <input
              className="bim-schedule__input bim-placement-tables__input bim-placement-tables__name"
              type="text"
              value={refreshName}
              aria-label={t('bim.placement.tables.refresh_name')}
              onChange={event => setRefreshName(event.currentTarget.value)}
            />
          </label>
          <button
            type="button"
            className="concept-panel__action"
            disabled={refreshCommand === null}
            onClick={() => {
              if (refreshCommand !== null) shell.runCommand(refreshCommand);
            }}
          >
            {t('bim.placement.tables.refresh')}
          </button>
        </div>
        {refreshError === null ? null : (
          <p className="concept-panel__hint bim-placement-tables__error" role="alert">{t(refreshError)}</p>
        )}
      </div>
      <div className="bim-placement-tables__legend-refresh">
        <div className="bim-placement-tables__fields">
          <label className="bim-placement-tables__field">
            <span>{t('bim.placement.tables.legend_refresh_name')}</span>
            <input
              className="bim-schedule__input bim-placement-tables__input bim-placement-tables__name"
              type="text"
              value={legendRefreshName}
              aria-label={t('bim.placement.tables.legend_refresh_name')}
              onChange={event => setLegendRefreshName(event.currentTarget.value)}
            />
          </label>
          <button
            type="button"
            className="concept-panel__action"
            disabled={legendRefresh === null}
            onClick={() => {
              if (legendRefresh !== null) shell.runCommand(legendRefresh);
            }}
          >
            {t('bim.placement.tables.legend_refresh')}
          </button>
        </div>
        {legendRefreshError === null ? null : (
          <p className="concept-panel__hint bim-placement-tables__error" role="alert">{t(legendRefreshError)}</p>
        )}
      </div>
    </div>
  );
}
