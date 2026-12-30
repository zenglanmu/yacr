// The BIM tray's System Browser: a read-only hierarchy over the host's
// `cad_bim_query` rows, grouped by MEP discipline and category.
//
// The panel owns no geometry and no system-assignment state. It loads the
// document's MEP query pages through `loadSystemBrowserRows` (bounded by
// `MAX_SYSTEM_BROWSER_ROWS`; a truncated load says how many rows it loaded and
// the host total), groups the host rows with `systemBrowserGroups`, and lets a
// row ask the host's `cad_select_entities` to select that component.
// Unsupported / waiting / stale / failed reads are distinct states; no open
// document, an empty document and a document with no MEP rows are all explicit.
import React, { useEffect, useMemo, useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { BIM_UNSET_KEY } from '../../bim/bim-view.ts';
import type { BimRow } from '../../bim/bim-query.ts';
import { selectBimEntities } from '../../bim/selection.ts';
import { systemBrowserGroups } from './system-browser-model.ts';
import type { SystemBrowserRow } from './system-browser-model.ts';
import {
  loadSystemBrowserRows,
  MAX_SYSTEM_BROWSER_ROWS,
} from './system-browser-load.ts';
import type { SystemBrowserLoadPhase } from './system-browser-load.ts';

export { MAX_SYSTEM_BROWSER_ROWS };

type Phase = 'loading' | 'no-document' | SystemBrowserLoadPhase;

interface ViewState {
  readonly phase: Phase;
  readonly rows: readonly BimRow[];
  readonly total: number;
  readonly truncated: boolean;
  readonly reason: string | null;
}

const LOADING: ViewState = Object.freeze({
  phase: 'loading', rows: [], total: 0, truncated: false, reason: null,
});

const NO_DOCUMENT: ViewState = Object.freeze({
  phase: 'no-document', rows: [], total: 0, truncated: false, reason: null,
});

export function BimSystemBrowserBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.documentLabel ?? null;
  const [state, setState] = useState<ViewState>(LOADING);
  const [selectionError, setSelectionError] = useState<string | null>(null);
  const [selecting, setSelecting] = useState(false);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    setSelectionError(null);
    if (documentLabel === null) {
      setState(NO_DOCUMENT);
      return;
    }
    let cancelled = false;
    setState(LOADING);
    void loadSystemBrowserRows(invoke, { isCancelled: () => cancelled }).then(result => {
      if (!cancelled) setState(result);
    });
    return () => { cancelled = true; };
  }, [documentLabel, reloadToken]);

  const groups = useMemo(() => systemBrowserGroups(state.rows), [state.rows]);
  const mepCount = useMemo(() => groups.reduce((sum, group) => sum + group.count, 0), [groups]);
  const visibleGroups = groups.filter(group => group.count > 0);

  const choose = async (row: SystemBrowserRow) => {
    if (selecting) return;
    setSelectionError(null);
    setSelecting(true);
    try {
      const result = await selectBimEntities(invoke, row.entityIds);
      if (result.kind === 'error') setSelectionError(result.reason);
    } finally {
      setSelecting(false);
    }
  };

  return (
    <div className="bim-system-browser">
      <div className="bim-schedule__head">
        <p className="concept-panel__hint">{t('bim.system_browser.hint')}</p>
        <button
          type="button"
          className="concept-panel__action"
          disabled={documentLabel === null || state.phase === 'loading'}
          onClick={() => setReloadToken(token => token + 1)}
        >
          {t('bim.refresh')}
        </button>
      </div>

      {state.phase === 'loading' || state.phase === 'waiting' ? (
        <p className="concept-panel__hint" role="status">{t('bim.schedule.waiting')}</p>
      ) : null}

      {state.phase === 'no-document' ? (
        <p className="concept-panel__hint">{t('bim.dock.browser.no_document')}</p>
      ) : null}

      {state.phase === 'unsupported' ? (
        <p className="concept-panel__hint" role="status">
          {t('bim.schedule.unsupported')}
          {' '}
          <code>{state.reason ?? ''}</code>
        </p>
      ) : null}

      {state.phase === 'error' ? (
        <p className="concept-panel__hint" role="alert">
          {t('bim.read_failed', { reason: state.reason ?? '' })}
        </p>
      ) : null}

      {state.phase === 'stale' ? (
        <p className="concept-panel__hint" role="status">{t('bim.stale')}</p>
      ) : null}

      {state.phase === 'empty' ? (
        <p className="concept-panel__hint">{t('bim.system_browser.empty')}</p>
      ) : null}

      {state.phase === 'ready' ? (
        <>
          {state.truncated ? (
            <p className="concept-panel__hint" role="status">
              {t('bim.system_browser.truncated', { loaded: state.rows.length, total: state.total })}
            </p>
          ) : null}
          {mepCount === 0 ? (
            <p className="concept-panel__hint">{t('bim.system_browser.empty')}</p>
          ) : (
            <>
              <p className="concept-panel__hint">
                {t('bim.summary.total', { count: mepCount })}
              </p>
              {selectionError !== null ? (
                <p className="concept-panel__hint" role="alert">
                  {t('bim.select_failed', { reason: selectionError })}
                </p>
              ) : null}
              {visibleGroups.map(group => (
                <details
                  key={group.id}
                  className="bim-system-browser__discipline"
                  open
                >
                  <summary className="bim-system-browser__summary">
                    <span>{t(group.labelKey)}</span>
                    <span className="bim-schedule__count">{group.count}</span>
                  </summary>
                  {group.categories.map(category => (
                    <div key={category.category} className="bim-system-browser__category">
                      <div className="bim-schedule__group-row is-on">
                        <span>{t(category.labelKey)}</span>
                        <span className="bim-schedule__count">{category.count}</span>
                      </div>
                      <ul className="concept-rows bim-system-browser__rows">
                        {category.rows.map(row => (
                          <li key={row.key}>
                            <span
                              className="concept-rows__label"
                              title={row.name ?? t(BIM_UNSET_KEY)}
                            >
                              {row.name ?? t(BIM_UNSET_KEY)}
                            </span>
                            <button
                              type="button"
                              className="concept-panel__action"
                              title={t('bim.row.select_hint')}
                              aria-label={`${t('bim.schedule.select')} ${row.name ?? t(BIM_UNSET_KEY)}`}
                              disabled={selecting || row.entityIds.length === 0}
                              onClick={() => { void choose(row); }}
                            >
                              {t('bim.schedule.select')}
                            </button>
                          </li>
                        ))}
                      </ul>
                    </div>
                  ))}
                </details>
              ))}
            </>
          )}
        </>
      ) : null}
    </div>
  );
}
