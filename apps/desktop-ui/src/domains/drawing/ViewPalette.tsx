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
import { VIEW_PALETTE_ITEMS, sourceViewCommand } from './view-palette.ts';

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

  return (
    <div className="drawing-view-palette">
      <p className="concept-panel__name">{t('drawing.view_palette.standard_views')}</p>
      <ul className="sw-tree">
        {VIEW_PALETTE_ITEMS.map(item => (
          <li key={item.id} className="sw-tree__row">
            <button
              type="button"
              className="drawing-sheets__select"
              disabled={!canInsert}
              onClick={() => void run(item.command)}
            >
              <Icon name={item.icon} size={13} />
              <span className="sw-tree__name">{t(item.labelKey)}</span>
            </button>
          </li>
        ))}
      </ul>
      {canInsert ? null : (
        <p className="concept-panel__hint">{t('drawing.view_palette.no_sheet')}</p>
      )}
      <p className="concept-panel__hint">{t('drawing.view_palette.hint')}</p>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}

      <p className="concept-panel__name">{t('drawing.view_palette.source_views')}</p>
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
    </div>
  );
}
