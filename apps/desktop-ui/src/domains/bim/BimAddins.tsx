// The BIM Add-ins tray panel.
//
// The list is the shell's plugin registry snapshot, read once on mount (and on
// the refresh button) through `readPluginStatus`. That call is shell-level, so
// the panel does not depend on the open document. A carrier without the registry
// commands answers `supported: false` with its real diagnostics; the panel shows
// that state explicitly and never paints it as an empty list. Any other failure
// is its own explicit error state with the host's message.
import React, { useEffect, useState } from 'react';
import { useI18n } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { readPluginStatus } from '../../plugins/plugin-manager.ts';
import type { PluginInvoke, PluginStatusFrame } from '../../plugins/types.ts';
import {
  addinKindLabelKey,
  addinListPhase,
  addinRows,
  addinStatusLabelKey,
} from './addins-model.ts';
import './addins.css';

/** The plugin manager's invoke seam, bound to the one shell transport. */
const pluginInvoke: PluginInvoke = (command, args) => invoke(command, args);

type LoadState =
  | { readonly phase: 'loading' }
  | { readonly phase: 'ready'; readonly frame: PluginStatusFrame }
  | { readonly phase: 'error'; readonly reason: string };

export function BimAddinsBody() {
  const { t } = useI18n();
  const [state, setState] = useState<LoadState>({ phase: 'loading' });
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    let cancelled = false;
    setState({ phase: 'loading' });
    void readPluginStatus(pluginInvoke).then(
      frame => {
        if (!cancelled) setState({ phase: 'ready', frame });
      },
      (error: unknown) => {
        if (cancelled) return;
        const reason = error instanceof Error ? error.message : String(error);
        setState({ phase: 'error', reason });
      },
    );
    return () => { cancelled = true; };
  }, [reloadToken]);

  const refresh = () => {
    setReloadToken(token => token + 1);
  };

  const frame = state.phase === 'ready' ? state.frame : null;
  const phase = frame === null ? null : addinListPhase(frame);
  const rows = frame === null ? [] : addinRows(frame);

  return (
    <div className="bim-addins">
      <div className="bim-addins__head">
        <p className="concept-panel__hint">{t('bim.addins.hint')}</p>
        <button
          type="button"
          className="concept-panel__action"
          disabled={state.phase === 'loading'}
          onClick={refresh}
        >
          {t('bim.stale_refresh')}
        </button>
      </div>

      {state.phase === 'loading' ? (
        <p className="concept-panel__hint" role="status">{t('bim.schedule.waiting')}</p>
      ) : null}

      {state.phase === 'error' ? (
        <p className="concept-panel__hint" role="alert">
          {t('bim.addins.error', { reason: state.reason })}
        </p>
      ) : null}

      {frame !== null && phase === 'unsupported' ? (
        <div className="concept-panel__hint" role="status">
          <p>{t('bim.addins.unsupported')}</p>
          <p><code>{frame.carrier}</code></p>
          {frame.diagnostics.length === 0 ? null : (
            <ul className="bim-addins__diagnostics">
              {frame.diagnostics.map((line, index) => (
                <li key={`${index}:${line}`}><code>{line}</code></li>
              ))}
            </ul>
          )}
        </div>
      ) : null}

      {frame !== null && phase === 'empty' ? (
        <p className="concept-panel__hint">{t('bim.addins.empty')}</p>
      ) : null}

      {frame !== null && phase === 'ready' ? (
        <ul className="concept-rows bim-addins__rows">
          {rows.map(row => (
            <li key={row.key} data-addin-id={row.id} data-addin-kind={row.kind}>
              <span className="concept-rows__label" title={row.name}>{row.name}</span>
              {row.version === '' ? null : (
                <span className="concept-rows__value">{row.version}</span>
              )}
              <span className="concept-rows__value">{t(addinKindLabelKey(row.kind))}</span>
              <span
                className="concept-rows__value"
                title={row.status === 'ok' ? undefined : row.status}
              >
                {t(addinStatusLabelKey(row))}
              </span>
            </li>
          ))}
        </ul>
      ) : null}
    </div>
  );
}
