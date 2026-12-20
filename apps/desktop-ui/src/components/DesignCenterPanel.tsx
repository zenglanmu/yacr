// DesignCenter folders float (`ADCENTER` / `ADCNAVIGATE <path>` / `ADCCLOSE`).
//
// This is the read-only local folder browser slice: a path field, Up / Refresh
// and a list of the real entries the host returned through
// `cad_designcenter_folder`. Folders can be entered; files are listed as plain
// items (no thumbnail, no content index, no insert, no redefine, no second
// window). History lists the locations visited during this session only.
//
// What is deliberately missing is said out loud: Insert, Redefine, Search and
// Favorites stay disabled with the pending note, the Open Drawings tab is a
// disabled placeholder (this build has one document), and the footer names the
// unmodelled parts. Host refusals are shown verbatim: the panel never turns a
// failed read into an empty folder.
//
// Non-modal chrome float like the Tool Palettes panel: no backdrop, no focus
// trap, initial focus + Escape through the shared `useSurfacePanelFocus` hook,
// and a repeat `ADCENTER`/`ADCNAVIGATE` re-focuses and reloads by focusRevision.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import { useSurfacePanelFocus } from './surface-focus.ts';
import {
  DESIGN_CENTER_PENDING_ACTIONS,
  DESIGN_CENTER_TABS,
  designCenterEntryKindKey,
  designCenterEntrySizeText,
  designCenterHistorySnapshot,
  joinDesignCenterPath,
  readDesignCenterFolder,
  recordDesignCenterLocation,
  sortDesignCenterEntries,
  subscribeDesignCenterHistory,
} from '../tools/design-center.ts';
import type { DesignCenterFolderAnswer, DesignCenterTabId } from '../tools/design-center.ts';
import './design-center.css';

interface DesignCenterPanelProps {
  /** Bumped by every `ADCENTER`/`ADCNAVIGATE`, so a repeat request re-focuses. */
  readonly focusRevision: number;
  /** The folder `ADCNAVIGATE <path>` asked to load, or `null` for bare `ADCENTER`. */
  readonly requestPath: string | null;
  readonly onClose: () => void;
}

type FolderPhase = 'idle' | 'loading' | 'ready' | 'error';

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function DesignCenterPanel({
  focusRevision,
  requestPath,
  onClose,
}: DesignCenterPanelProps) {
  const { t } = useI18n();
  const { panelRef } = useSurfacePanelFocus(onClose);
  const pathInputRef = useRef<HTMLInputElement | null>(null);
  const requestSeq = useRef(0);
  const [tab, setTab] = useState<DesignCenterTabId>('folders');
  const [pathInput, setPathInput] = useState(requestPath ?? '');
  const [phase, setPhase] = useState<FolderPhase>('idle');
  const [current, setCurrent] = useState<DesignCenterFolderAnswer | null>(null);
  const [hostError, setHostError] = useState('');
  const [inputError, setInputError] = useState<string | null>(null);
  const history = useSyncExternalStore(
    subscribeDesignCenterHistory,
    designCenterHistorySnapshot,
    designCenterHistorySnapshot,
  );

  async function load(rawPath: string): Promise<void> {
    const trimmed = rawPath.trim();
    if (trimmed.length === 0) {
      // A local check only; the host is never asked to read an empty path.
      setInputError(t('design_center.path_required'));
      return;
    }
    setInputError(null);
    const seq = requestSeq.current + 1;
    requestSeq.current = seq;
    setPhase('loading');
    setHostError('');
    try {
      const answer = await readDesignCenterFolder(invoke, trimmed);
      if (requestSeq.current !== seq) return;
      setCurrent(answer);
      setPathInput(answer.path);
      setPhase('ready');
      recordDesignCenterLocation(answer.path);
    } catch (reason) {
      if (requestSeq.current !== seq) return;
      setCurrent(null);
      setHostError(reasonText(reason));
      setPhase('error');
    }
  }

  useEffect(() => {
    pathInputRef.current?.focus({ preventScroll: true });
    // `ADCENTER` and `ADCNAVIGATE` both bring the Folders view forward; the
    // History list stays one tab click away.
    setTab('folders');
    if (requestPath !== null && requestPath.trim().length > 0) {
      setPathInput(requestPath);
      void load(requestPath);
    }
    // Only a new open/navigation request triggers this; `load` closes over the
    // current state setters and the i18n translator.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [focusRevision]);

  function submitPath(): void {
    void load(pathInput);
  }

  function goUp(): void {
    if (current === null || current.parent === null) return;
    setPathInput(current.parent);
    void load(current.parent);
  }

  function refresh(): void {
    if (current === null) return;
    void load(current.path);
  }

  function enterFolder(name: string): void {
    if (current === null) return;
    const next = joinDesignCenterPath(current.path, name);
    setPathInput(next);
    void load(next);
  }

  function openHistory(location: string): void {
    setTab('folders');
    setPathInput(location);
    void load(location);
  }

  const entries = current === null ? [] : sortDesignCenterEntries(current.entries);
  const pendingTitle = t('design_center.pending.note');
  const busy = phase === 'loading';

  return (
    <aside
      ref={panelRef}
      tabIndex={-1}
      className="quick-view design-center"
      role="dialog"
      aria-label={t('design_center.title')}
      data-testid="design-center"
    >
      <header className="quick-view__head">
        <span className="quick-view__title">
          <Icon name="palette" size={14} />
          {t('design_center.title')}
        </span>
        <div className="design-center__actions" role="group" aria-label={t('design_center.actions_label')}>
          {DESIGN_CENTER_PENDING_ACTIONS.map(action => (
            <button
              key={action.id}
              type="button"
              className="design-center__action"
              disabled
              data-pending="true"
              title={pendingTitle}
            >
              {t(action.labelKey)}
            </button>
          ))}
        </div>
        <IconButton
          icon="close"
          size="xs"
          label={t('design_center.close')}
          onClick={onClose}
        />
      </header>

      <div className="quick-view__tabs design-center__tabs" role="tablist" aria-label={t('design_center.title')}>
        {DESIGN_CENTER_TABS.map(item => item.pending ? (
          <button
            key={item.id}
            type="button"
            role="tab"
            aria-selected={false}
            aria-disabled="true"
            disabled
            data-pending="true"
            title={t('design_center.open_drawings_pending')}
            className="quick-view__tab"
          >
            {t(item.labelKey)}
          </button>
        ) : (
          <button
            key={item.id}
            type="button"
            role="tab"
            aria-selected={tab === item.id}
            className={tab === item.id ? 'quick-view__tab is-active' : 'quick-view__tab'}
            onClick={() => setTab(item.id as DesignCenterTabId)}
          >
            {t(item.labelKey)}
          </button>
        ))}
      </div>

      {tab === 'folders' ? (
        <section className="design-center__folders" role="tabpanel" data-testid="design-center-folders">
          <form
            className="design-center__pathbar"
            onSubmit={event => { event.preventDefault(); submitPath(); }}
          >
            <label className="design-center__path-label" htmlFor="design-center-path">
              {t('design_center.path_label')}
            </label>
            <input
              id="design-center-path"
              ref={pathInputRef}
              type="text"
              value={pathInput}
              placeholder={t('design_center.path_placeholder')}
              spellCheck={false}
              autoComplete="off"
              onChange={event => { setPathInput(event.target.value); setInputError(null); }}
            />
            <Button type="submit" size="xs" disabled={busy}>{t('design_center.go')}</Button>
            <Button
              type="button"
              size="xs"
              disabled={busy || current === null || current.parent === null}
              onClick={goUp}
            >
              {t('design_center.up')}
            </Button>
            <Button
              type="button"
              size="xs"
              disabled={busy || current === null}
              onClick={refresh}
            >
              {t('design_center.refresh')}
            </Button>
          </form>

          {inputError !== null ? (
            <p className="design-center__error" role="alert">{inputError}</p>
          ) : null}

          {phase === 'loading' ? (
            <p className="design-center__status" role="status">{t('design_center.loading')}</p>
          ) : null}

          {phase === 'idle' ? (
            <p className="design-center__status" role="note">{t('design_center.empty.prompt')}</p>
          ) : null}

          {phase === 'error' ? (
            <div className="design-center__error" role="alert" data-testid="design-center-error">
              <p>{t('design_center.error.host_refusal')}</p>
              <pre className="design-center__reason">{hostError}</pre>
            </div>
          ) : null}

          {phase === 'ready' && current !== null ? (
            <>
              <p className="quick-view__subtitle design-center__count" role="status">
                {t('design_center.count', { count: entries.length })}
              </p>
              {current.truncated ? (
                <p className="design-center__note" role="status">{t('design_center.truncated')}</p>
              ) : null}
              {entries.length === 0 ? (
                <p className="quick-view__empty">{t('design_center.empty.folder')}</p>
              ) : (
                <div className="design-center__grid-wrap">
                  <table className="design-center__grid">
                    <thead>
                      <tr>
                        <th scope="col">{t('design_center.column.name')}</th>
                        <th scope="col">{t('design_center.column.type')}</th>
                        <th scope="col">{t('design_center.column.size')}</th>
                      </tr>
                    </thead>
                    <tbody>
                      {entries.map((entry, index) => (
                        <tr key={`${entry.name}:${index}`}>
                          <th scope="row">
                            {entry.isDirectory ? (
                              <button
                                type="button"
                                className="design-center__entry design-center__entry--folder"
                                title={t('design_center.enter_folder')}
                                onClick={() => enterFolder(entry.name)}
                              >
                                {entry.name}
                              </button>
                            ) : (
                              <span
                                className="design-center__entry design-center__entry--file"
                                title={t('design_center.pending.file_open')}
                              >
                                {entry.name}
                              </span>
                            )}
                          </th>
                          <td>{t(designCenterEntryKindKey(entry.isDirectory))}</td>
                          <td>{designCenterEntrySizeText(entry.size, t('design_center.size.unavailable'))}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </>
          ) : null}
        </section>
      ) : (
        <section className="design-center__history" role="tabpanel" data-testid="design-center-history">
          <p className="quick-view__subtitle">{t('design_center.history.session_only')}</p>
          {history.length === 0 ? (
            <p className="quick-view__empty">{t('design_center.history.empty')}</p>
          ) : (
            <ul className="design-center__history-list" aria-label={t('design_center.tab.history')}>
              {history.map(location => (
                <li key={location}>
                  <button
                    type="button"
                    className="design-center__history-row"
                    title={location}
                    onClick={() => openHistory(location)}
                  >
                    {location}
                  </button>
                </li>
              ))}
            </ul>
          )}
        </section>
      )}

      <footer className="design-center__footer">
        <p className="design-center__pending-note" role="note">{pendingTitle}</p>
        <Button size="xs" onClick={onClose}>{t('design_center.close')}</Button>
      </footer>
    </aside>
  );
}
