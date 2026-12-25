// File Explorer content body for the mechanical Task Pane drawer.
//
// It reuses the shipped DesignCenter folder read (`cad_designcenter_folder` via
// `readDesignCenterFolder`) for listing instead of adding a second folder-read
// command, IPC channel, storage key or fabricated entry; file rows add the one
// explicit-path open command (`cad_open_path`). A path field loads one real
// local folder; the host answer (resolved path, parent, entries and truncated
// flag) drives every row.
// Folder rows navigate through the existing `joinDesignCenterPath` helper and
// the host's own `parent` field; a root or missing parent keeps Up disabled and
// nothing is guessed. File rows are real open buttons: they join the listing
// folder with the entry name through the same helper and send the explicit path
// through the host's `cad_open_path` command. The host (not this body) decides
// which formats it can open and refuses the rest; its refusal text is shown
// verbatim in the panel, and the document outcome still arrives through
// `cad_status`. Opening is disabled while the folder is loading, while the
// shell is loading, and while one open request is in flight, so a double click
// cannot start two opens. States stay explicit: idle prompt, loading, ready
// (real entries, count and truncation), empty, unsupported (the host's
// `unsupported-runtime:` reason shown with the shared unavailable copy) and the
// host's verbatim refusal. The initial path is the first existing DesignCenter
// session-history location when there is one; otherwise the input stays empty
// and asks for a path, and no OS home directory is assumed.
// Successful reads reuse the existing session-history recorder. Styles live in
// the mechanical-scoped stylesheet and never reach outside the drawer.
import { useEffect, useRef, useState } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import {
  designCenterEntryKindKey,
  designCenterEntrySizeText,
  designCenterHistorySnapshot,
  joinDesignCenterPath,
  readDesignCenterFolder,
  recordDesignCenterLocation,
  sortDesignCenterEntries,
} from '../../tools/design-center.ts';
import type { DesignCenterFolderAnswer } from '../../tools/design-center.ts';
import './mechanical-taskpane-file-explorer.css';

type FolderPhase = 'idle' | 'loading' | 'ready' | 'error';

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function FileExplorerBody() {
  const { t } = useI18n();
  const shell = useShell();
  const initialPath = useRef((designCenterHistorySnapshot()[0] ?? '').trim()).current;
  const requestSeq = useRef(0);
  const openSeq = useRef(0);
  const [pathInput, setPathInput] = useState(initialPath);
  const [phase, setPhase] = useState<FolderPhase>(initialPath !== '' ? 'loading' : 'idle');
  const [current, setCurrent] = useState<DesignCenterFolderAnswer | null>(null);
  const [hostError, setHostError] = useState('');
  const [inputError, setInputError] = useState<string | null>(null);
  const [openError, setOpenError] = useState('');
  const [openingPath, setOpeningPath] = useState<string | null>(null);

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
    setOpenError('');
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
    if (initialPath !== '') void load(initialPath);
    // Only the mount reads the initial history location.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  useEffect(() => () => {
    requestSeq.current += 1;
    openSeq.current += 1;
  }, []);

  function submitPath(): void {
    void load(pathInput);
  }

  function goUp(): void {
    if (current === null || current.parent === null) return;
    const parent = current.parent;
    setPathInput(parent);
    void load(parent);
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

  async function openFile(name: string): Promise<void> {
    if (current === null || loading || shell.loading || openingPath !== null) return;
    const path = joinDesignCenterPath(current.path, name);
    const seq = openSeq.current + 1;
    openSeq.current = seq;
    setOpeningPath(path);
    setOpenError('');
    try {
      await invoke('cad_open_path', { path });
      if (openSeq.current !== seq) return;
      setOpeningPath(null);
    } catch (reason) {
      if (openSeq.current !== seq) return;
      setOpeningPath(null);
      setOpenError(reasonText(reason));
    }
  }

  const entries = current === null ? [] : sortDesignCenterEntries(current.entries);
  const loading = phase === 'loading';
  const openDisabled = loading || shell.loading || openingPath !== null;
  const unsupported = phase === 'error' && hostError.startsWith('unsupported-runtime:');

  return (
    <section
      className="sw-taskpane__file-explorer"
      aria-label={t('mechanical.taskpane.file_explorer')}
    >
      <form
        className="sw-taskpane__file-explorer-pathbar"
        onSubmit={event => {
          event.preventDefault();
          submitPath();
        }}
      >
        <label
          className="sw-taskpane__file-explorer-path-label"
          htmlFor="taskpane-file-explorer-path"
        >
          {t('design_center.path_label')}
        </label>
        <div className="sw-taskpane__file-explorer-pathrow">
          <input
            id="taskpane-file-explorer-path"
            type="text"
            className="sw-taskpane__file-explorer-input"
            value={pathInput}
            placeholder={t('design_center.path_placeholder')}
            spellCheck={false}
            autoComplete="off"
            onChange={event => {
              setPathInput(event.target.value);
              setInputError(null);
            }}
          />
          <button
            type="submit"
            className="sw-taskpane__file-explorer-button"
            disabled={loading}
            title={t('design_center.go')}
            aria-label={t('design_center.go')}
          >
            {t('design_center.go')}
          </button>
        </div>
        <div className="sw-taskpane__file-explorer-actions">
          <button
            type="button"
            className="sw-taskpane__file-explorer-button"
            disabled={loading || current === null || current.parent === null}
            title={t('design_center.up')}
            onClick={goUp}
          >
            {t('design_center.up')}
          </button>
          <button
            type="button"
            className="sw-taskpane__file-explorer-button"
            disabled={loading || current === null}
            title={t('design_center.refresh')}
            onClick={refresh}
          >
            {t('design_center.refresh')}
          </button>
        </div>
      </form>

      {inputError !== null ? (
        <p className="sw-taskpane__file-explorer-input-error" role="alert">{inputError}</p>
      ) : null}

      {openError !== '' ? (
        <p className="sw-taskpane__file-explorer-open-error" role="alert">{openError}</p>
      ) : null}

      {phase === 'idle' ? (
        <p className="sw-taskpane__file-explorer-state" role="note">
          {t('mechanical.taskpane.file_explorer_prompt')}
        </p>
      ) : null}

      {phase === 'loading' ? (
        <p
          className="sw-taskpane__file-explorer-state sw-taskpane__file-explorer-state--loading"
          role="status"
          aria-busy="true"
        >
          <Icon name="spinner" size={16} className="spin" />
          <span>{t('design_center.loading')}</span>
        </p>
      ) : null}

      {phase === 'error' ? (
        <div
          className="sw-taskpane__file-explorer-state sw-taskpane__file-explorer-state--error"
          role="alert"
        >
          <p>
            {t(unsupported
              ? 'options.pending.unavailable'
              : 'design_center.error.host_refusal')}
          </p>
          <pre className="sw-taskpane__file-explorer-reason">{hostError}</pre>
        </div>
      ) : null}

      {phase === 'ready' && current !== null ? (
        <>
          <p className="sw-taskpane__file-explorer-count" role="status">
            {t('design_center.count', { count: entries.length })}
          </p>
          {current.truncated ? (
            <p className="sw-taskpane__file-explorer-note" role="status">
              {t('design_center.truncated')}
            </p>
          ) : null}
          {entries.length === 0 ? (
            <p className="sw-taskpane__file-explorer-state">
              {t('design_center.empty.folder')}
            </p>
          ) : (
            <ul className="sw-taskpane__file-explorer-list">
              {entries.map((entry, index) => (
                <li key={`${entry.name}:${index}`} className="sw-taskpane__file-explorer-item">
                  {entry.isDirectory ? (
                    <button
                      type="button"
                      className="sw-taskpane__file-explorer-row sw-taskpane__file-explorer-row--folder"
                      title={t('design_center.enter_folder')}
                      onClick={() => enterFolder(entry.name)}
                    >
                      <span className="sw-taskpane__file-explorer-icon" aria-hidden="true">
                        <Icon name="open" size={14} />
                      </span>
                      <span className="sw-taskpane__file-explorer-name" title={entry.name}>
                        {entry.name}
                      </span>
                      <span className="sw-taskpane__file-explorer-kind">
                        {t(designCenterEntryKindKey(entry.isDirectory))}
                      </span>
                      <span className="sw-taskpane__file-explorer-size">
                        {designCenterEntrySizeText(entry.size, t('design_center.size.unavailable'))}
                      </span>
                    </button>
                  ) : (
                    <button
                      type="button"
                      className="sw-taskpane__file-explorer-row sw-taskpane__file-explorer-row--file"
                      data-kind="file"
                      title={t('start.recent_open', { name: entry.name })}
                      aria-label={t('start.recent_open', { name: entry.name })}
                      aria-busy={openingPath === joinDesignCenterPath(current.path, entry.name)}
                      disabled={openDisabled}
                      onClick={() => { void openFile(entry.name); }}
                    >
                      <span className="sw-taskpane__file-explorer-icon" aria-hidden="true">
                        <Icon name="drawing" size={14} />
                      </span>
                      <span className="sw-taskpane__file-explorer-name" title={entry.name}>
                        {entry.name}
                      </span>
                      <span className="sw-taskpane__file-explorer-kind">
                        {t(designCenterEntryKindKey(entry.isDirectory))}
                      </span>
                      <span className="sw-taskpane__file-explorer-size">
                        {designCenterEntrySizeText(entry.size, t('design_center.size.unavailable'))}
                      </span>
                    </button>
                  )}
                </li>
              ))}
            </ul>
          )}
        </>
      ) : null}
    </section>
  );
}
