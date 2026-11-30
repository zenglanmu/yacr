// The drawing surface's sheet list.
//
// The rows are the host's real `cad_status.layouts[]` (name, viewport count, and
// whether the representation layer can draw it). Clicking a row sends the same
// `SPACE` command as the layout tabs; the active sheet is marked from
// `cad_status.activeSpace`. Nothing here invents a sheet or a view.
import React, { useState } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { activeSpaceOf, layoutTabsOf } from '../../cad/cad-status.ts';
import type { CadLayoutTab } from '../../cad/cad-status.ts';

export function DrawingSheetsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const layouts = layoutTabsOf(shell.status);
  const active = activeSpaceOf(shell.status);
  const activeId = active.kind === 'paper' ? active.id : null;
  const [error, setError] = useState('');

  const open = async (layout: CadLayoutTab) => {
    setError('');
    try {
      const answer = await invoke('cad_command', { command: `SPACE #${layout.id}` });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(t('drawing.sheet.refused'));
      }
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  return (
    <div className="drawing-sheets">
      <div className="sw-tree__toolbar">
        <span className="sw-tree__count">{t('drawing.sheets.count', { count: layouts.length })}</span>
      </div>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
      <ul className="sw-tree">
        {layouts.map(layout => {
          const isActive = activeId === layout.id;
          return (
            <li
              key={`sheet:${layout.id}`}
              className={`drawing-sheets__row${isActive ? ' is-active' : ''}`}
            >
              <button
                type="button"
                className="drawing-sheets__select"
                aria-pressed={isActive}
                onClick={() => void open(layout)}
              >
                <Icon name={isActive ? 'check' : 'open'} size={13} />
                <span className="drawing-sheets__name">{layout.name || `#${layout.id}`}</span>
                <span className="drawing-sheets__meta">
                  {layout.supported
                    ? t('drawing.sheets.views', { count: layout.viewportCount })
                    : t('drawing.sheets.unsupported')}
                </span>
              </button>
              {layout.supported ? null : (
                <p className="concept-panel__hint">{layout.reason ?? ''}</p>
              )}
            </li>
          );
        })}
      </ul>
      {layouts.length === 0 ? (
        <p className="concept-panel__hint">{t('drawing.sheets.empty')}</p>
      ) : null}
      <p className="concept-panel__hint">{t('drawing.sheets.hint')}</p>
    </div>
  );
}
