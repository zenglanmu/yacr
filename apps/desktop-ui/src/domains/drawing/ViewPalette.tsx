// The drawing View Palette tray panel.
//
// The reference's Task Pane View Palette lists the standard views and inserts
// one on the drawing sheet. This build has no drag-placement model, so a click
// dispatches the existing `DRAWVIEW` spelling and the host's fixed layout decides
// the position (the hint sentence says exactly that). Views are insertable only
// on a paper sheet; in model space every insert button is disabled and the panel
// names the step that is missing instead of firing a command the host refuses.
//
// The source section is read-only: it lists the document's imported source views
// (`cad_status.sourceSurfaces[]`) and opens one through its own command
// (`VIEW RESTORE <name>` / `VIEWSOURCE <id>`). A row with neither stays
// informational — no camera is invented here.
import React, { useState } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { activeSpaceOf, sourceSurfacesOf } from '../../cad/cad-status.ts';
import { VIEW_PALETTE_ITEMS, sourceViewCommand, viewPaletteCommand } from './view-palette.ts';
import './drawing-view-palette.css';

/**
 * The host's own refusal text for a non-ack answer.
 *
 * `cad_command` normally rejects with its verbatim sentence (the `invoke` seam
 * hands it over as the `Error` message), so the catch below is the real path. If
 * a host answers a non-ack object instead, its `error`/`reason`/`message` is
 * still the authority; the last resort is the command line itself, never an
 * invented success or a re-worded refusal.
 */
function refusalText(answer: unknown, command: string): string {
  if (answer && typeof answer === 'object') {
    const record = answer as Record<string, unknown>;
    for (const key of ['error', 'reason', 'message']) {
      const value = record[key];
      if (typeof value === 'string' && value !== '') return value;
    }
  }
  return command;
}

export function ViewPaletteBody() {
  const { t } = useI18n();
  const shell = useShell();
  const canInsert = activeSpaceOf(shell.status).kind === 'paper';
  const sourceViews = sourceSurfacesOf(shell.status).filter(row => row.kind === 'view');
  const [error, setError] = useState('');
  const [scaleText, setScaleText] = useState('1');
  const [scaleError, setScaleError] = useState('');

  const run = async (command: string) => {
    setError('');
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(refusalText(answer, command));
      }
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  // A tile composes `DRAWVIEW <direction> [SCALE <k>]` with the current scale.
  // Invalid scale text is refused locally: it names the field error and does
  // not dispatch a command the host would refuse.
  const insert = (direction: string) => {
    const command = viewPaletteCommand(direction, scaleText);
    if (command === null) {
      setScaleError(t('drawing.view_palette.scale_invalid'));
      return;
    }
    setScaleError('');
    void run(command);
  };

  return (
    <div className="drawing-view-palette">
      <section className="drawing-view-palette__section drawing-view-palette__section--standard">
        <p className="concept-panel__name drawing-view-palette__title">
          {t('drawing.view_palette.standard_views')}
        </p>
        <label className="drawing-view-palette__scale">
          <span>{t('drawing.view_palette.scale_label')}</span>
          <input
            type="number"
            step="any"
            min="0"
            className="drawing-view-palette__scale-input"
            value={scaleText}
            aria-invalid={scaleError !== ''}
            onChange={event => {
              setScaleText(event.target.value);
              setScaleError('');
            }}
          />
        </label>
        {scaleError !== '' ? (
          <p
            className="concept-panel__hint drawing-view-palette__scale-error"
            role="alert"
          >
            {scaleError}
          </p>
        ) : null}
        <ul
          className="drawing-view-palette__views"
          aria-label={t('drawing.view_palette.standard_views')}
        >
          {VIEW_PALETTE_ITEMS.map(item => (
            <li key={item.id} className="drawing-view-palette__view">
              <button
                type="button"
                className="drawing-sheets__select drawing-view-palette__tile"
                disabled={!canInsert}
                title={t(item.labelKey)}
                onClick={() => insert(item.direction)}
              >
                <span className="drawing-view-palette__thumb" aria-hidden="true">
                  <Icon name={item.icon} size={22} />
                </span>
                <span className="drawing-view-palette__label">{t(item.labelKey)}</span>
              </button>
            </li>
          ))}
        </ul>
        {canInsert ? null : (
          <p className="concept-panel__hint drawing-view-palette__no-sheet">
            {t('drawing.view_palette.no_sheet')}
          </p>
        )}
        <p className="concept-panel__hint drawing-view-palette__hint">
          {t('drawing.view_palette.hint')}
        </p>
        {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
      </section>

      <section className="drawing-view-palette__section drawing-view-palette__section--source">
        <p className="concept-panel__name drawing-view-palette__title">
          {t('drawing.view_palette.source_views')}
        </p>
        {sourceViews.length === 0 ? (
          <p className="concept-panel__hint">{t('drawing.view_palette.source_empty')}</p>
        ) : (
          <ul className="sw-tree">
            {sourceViews.map(row => {
              const command = sourceViewCommand(row);
              const label = row.name !== '' ? row.name : `#${row.id}`;
              return (
                <li key={`source:${row.id}`} className="sw-tree__row">
                  {command === null ? (
                    <>
                      <Icon name="reference" size={13} />
                      <span className="sw-tree__name" title={label}>{label}</span>
                    </>
                  ) : (
                    <button
                      type="button"
                      className="drawing-sheets__select"
                      onClick={() => void run(command)}
                    >
                      <Icon name="reference" size={13} />
                      <span className="sw-tree__name">{label}</span>
                    </button>
                  )}
                </li>
              );
            })}
          </ul>
        )}
        <p className="concept-panel__hint">{t('drawing.view_palette.source_hint')}</p>
      </section>
    </div>
  );
}
