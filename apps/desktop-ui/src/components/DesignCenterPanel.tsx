// DesignCenter folders float (`ADCENTER` / `ADCNAVIGATE <path>` / `ADCCLOSE`).
//
// This is the read-only local folder browser plus the drawing content index: a
// path field, Up / Refresh and a list of the real entries the host returned
// through `cad_designcenter_folder`. Folders can be entered; files can be
// selected and inspected read-only through `cad_designcenter_content`, which
// shows the drawing's real blocks, layers, linetypes, text styles and dimension
// styles parsed from a temporary import. Selecting a block enables Insert (and
// each block row offers the same action), which sends `ADCINSERT "<path>" BLOCK
// "<name>"` through the one command funnel and refreshes the content index.
// Redefine (top and row actions) sends the same line with a trailing `REDEFINE`
// and is enabled only when `cad_status.blocks` confirms a same-name block in the
// current drawing; an older host without `blocks` stays disabled instead of
// guessing a target. No thumbnail, no non-block insert and no second window.
// History lists the locations visited during this session only.
//
// Search and Favorites stay disabled with a short title, and the Open Drawings
// tab is a disabled placeholder (one document). Host refusals are shown
// verbatim: the panel never turns a failed read into an empty folder, an empty
// content index or a fabricated redefine success.
//
// Non-modal chrome float like the Tool Palettes panel: no backdrop, no focus
// trap, initial focus + Escape through the shared `useSurfacePanelFocus` hook,
// and a repeat `ADCENTER`/`ADCNAVIGATE` re-focuses and reloads by focusRevision.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import { useSurfacePanelFocus } from './surface-focus.ts';
import {
  DESIGN_CENTER_PENDING_ACTIONS,
  DESIGN_CENTER_TABS,
  designCenterContentTotal,
  designCenterCurrentBlockExists,
  designCenterCurrentBlockMemberCount,
  designCenterEntryKindKey,
  designCenterEntrySizeText,
  designCenterFlagText,
  designCenterHexColor,
  designCenterHistorySnapshot,
  designCenterInsertCommand,
  designCenterRedefineCommand,
  joinDesignCenterPath,
  readDesignCenterContent,
  readDesignCenterFolder,
  recordDesignCenterLocation,
  sortDesignCenterEntries,
  subscribeDesignCenterHistory,
} from '../tools/design-center.ts';
import type {
  DesignCenterContentAnswer,
  DesignCenterFolderAnswer,
  DesignCenterTabId,
} from '../tools/design-center.ts';
import './design-center.css';

interface DesignCenterPanelProps {
  /** Bumped by every `ADCENTER`/`ADCNAVIGATE`, so a repeat request re-focuses. */
  readonly focusRevision: number;
  /** The folder `ADCNAVIGATE <path>` asked to load, or `null` for bare `ADCENTER`. */
  readonly requestPath: string | null;
  readonly onClose: () => void;
}

type FolderPhase = 'idle' | 'loading' | 'ready' | 'error';
type ContentPhase = 'idle' | 'loading' | 'ready' | 'error';

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function DesignCenterPanel({
  focusRevision,
  requestPath,
  onClose,
}: DesignCenterPanelProps) {
  const { t } = useI18n();
  const shell = useShell();
  const { panelRef } = useSurfacePanelFocus(onClose);
  const pathInputRef = useRef<HTMLInputElement | null>(null);
  const requestSeq = useRef(0);
  const contentSeq = useRef(0);
  const [tab, setTab] = useState<DesignCenterTabId>('folders');
  const [pathInput, setPathInput] = useState(requestPath ?? '');
  const [phase, setPhase] = useState<FolderPhase>('idle');
  const [current, setCurrent] = useState<DesignCenterFolderAnswer | null>(null);
  const [hostError, setHostError] = useState('');
  const [inputError, setInputError] = useState<string | null>(null);
  const [selectedPath, setSelectedPath] = useState<string | null>(null);
  const [contentPhase, setContentPhase] = useState<ContentPhase>('idle');
  const [content, setContent] = useState<DesignCenterContentAnswer | null>(null);
  const [contentError, setContentError] = useState('');
  const [selectedBlock, setSelectedBlock] = useState<string | null>(null);
  const [inserting, setInserting] = useState(false);
  const [insertError, setInsertError] = useState('');
  const [redefining, setRedefining] = useState(false);
  const [redefineError, setRedefineError] = useState('');
  const [redefineNoticeKey, setRedefineNoticeKey] = useState('');
  const insertWatch = useRef(false);
  const insertBaseline = useRef('');
  const redefineWatch = useRef(false);
  const redefineBaseline = useRef('');
  const redefineStatusBaseline = useRef<{ status: unknown }>({ status: null });
  const redefineTarget = useRef<{
    readonly name: string;
    readonly memberCount: number;
    readonly baselineMembers: number | null;
  } | null>(null);
  const history = useSyncExternalStore(
    subscribeDesignCenterHistory,
    designCenterHistorySnapshot,
    designCenterHistorySnapshot,
  );

  function clearContent(): void {
    contentSeq.current += 1;
    setContent(null);
    setContentPhase('idle');
    setContentError('');
    setSelectedBlock(null);
    setInsertError('');
    setRedefineError('');
    setRedefineNoticeKey('');
    redefineWatch.current = false;
    redefineTarget.current = null;
  }

  async function load(rawPath: string): Promise<void> {
    const trimmed = rawPath.trim();
    if (trimmed.length === 0) {
      // A local check only; the host is never asked to read an empty path.
      setInputError(t('design_center.path_required'));
      return;
    }
    setInputError(null);
    setSelectedPath(null);
    clearContent();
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

  async function inspectContent(rawPath: string, keepSelection = false): Promise<void> {
    const trimmed = rawPath.trim();
    if (trimmed.length === 0) {
      setInputError(t('design_center.path_required'));
      return;
    }
    setInputError(null);
    if (!keepSelection) {
      setSelectedBlock(null);
      redefineWatch.current = false;
      redefineTarget.current = null;
    }
    setInsertError('');
    setRedefineError('');
    setRedefineNoticeKey('');
    const seq = contentSeq.current + 1;
    contentSeq.current = seq;
    setSelectedPath(trimmed);
    setContentPhase('loading');
    setContentError('');
    try {
      const answer = await readDesignCenterContent(invoke, trimmed);
      if (contentSeq.current !== seq) return;
      setContent(answer);
      setSelectedPath(answer.path);
      setContentPhase('ready');
      if (keepSelection) {
        setSelectedBlock(previous => previous !== null && answer.blocks.some(block => block.name === previous)
          ? previous
          : null);
      }
    } catch (reason) {
      if (contentSeq.current !== seq) return;
      setContent(null);
      setContentError(reasonText(reason));
      setContentPhase('error');
      setSelectedBlock(null);
    }
  }

  function inspectSelected(): void {
    if (selectedPath !== null) {
      void inspectContent(selectedPath);
      return;
    }
    const trimmed = pathInput.trim();
    if (trimmed.length === 0) {
      setInputError(t('design_center.path_required'));
      return;
    }
    void inspectContent(trimmed);
  }

  function selectFile(name: string): void {
    if (current === null) return;
    setSelectedPath(joinDesignCenterPath(current.path, name));
    clearContent();
  }

  /**
   * Submit `ADCINSERT "<path>" BLOCK "<name>"` through the one command funnel
   * and refresh the inspected content index. A host refusal is shown verbatim
   * from the next host status/command answer; nothing here fabricates success.
   */
  async function insertBlock(sourcePath: string, blockName: string): Promise<void> {
    if (inserting || redefining || contentBusy) return;
    const line = designCenterInsertCommand(sourcePath, blockName);
    if (line === null) {
      setInsertError(t('design_center.insert.invalid_name'));
      return;
    }
    redefineWatch.current = false;
    setRedefineError('');
    setRedefineNoticeKey('');
    const status = shell.status as { readonly error?: unknown } | null;
    insertBaseline.current = status !== null && typeof status.error === 'string' ? status.error : '';
    insertWatch.current = true;
    setInsertError('');
    setInserting(true);
    try {
      await shell.submitCommand(line);
      if (content !== null && content.path === sourcePath) {
        await inspectContent(sourcePath, true);
      }
    } catch (reason) {
      insertWatch.current = false;
      setInsertError(reasonText(reason));
    } finally {
      setInserting(false);
    }
  }

  /**
   * Submit `ADCINSERT "<path>" BLOCK "<name>" REDEFINE` through the one command
   * funnel and refresh the inspected content index with the selection kept. A
   * host refusal is shown verbatim from the next host status/command answer;
   * success is confirmed only when a fresh `cad_status.blocks` reports the
   * target block with the source block's member count.
   */
  async function redefineBlock(
    sourcePath: string,
    blockName: string,
    memberCount: number,
  ): Promise<void> {
    if (inserting || redefining || contentBusy) return;
    const line = designCenterRedefineCommand(sourcePath, blockName);
    if (line === null) {
      setRedefineError(t('design_center.redefine.invalid_name'));
      return;
    }
    const status = shell.status as { readonly error?: unknown } | null;
    redefineBaseline.current = status !== null && typeof status.error === 'string' ? status.error : '';
    redefineStatusBaseline.current.status = shell.status;
    redefineTarget.current = {
      name: blockName,
      memberCount,
      baselineMembers: designCenterCurrentBlockMemberCount(shell.status, blockName),
    };
    redefineWatch.current = true;
    setInsertError('');
    setRedefineError('');
    setRedefineNoticeKey('');
    setRedefining(true);
    try {
      await shell.submitCommand(line);
      if (content !== null && content.path === sourcePath) {
        await inspectContent(sourcePath, true);
      }
    } catch (reason) {
      redefineWatch.current = false;
      setRedefineError(reasonText(reason));
    } finally {
      setRedefining(false);
    }
  }

  useEffect(() => {
    if (!insertWatch.current) return;
    const status = shell.status as { readonly error?: unknown } | null;
    const statusError = status !== null && typeof status.error === 'string' ? status.error : '';
    const result = shell.commandResult;
    const resultError = result !== null && result !== undefined && result.kind === 'failed'
      ? result.error
      : '';
    const current = statusError !== '' ? statusError : resultError;
    if (current !== '' && current !== insertBaseline.current) {
      insertWatch.current = false;
      setInsertError(current);
    }
  }, [shell.status, shell.commandResult]);

  useEffect(() => {
    if (!redefineWatch.current) return;
    const status = shell.status as { readonly error?: unknown } | null;
    const statusError = status !== null && typeof status.error === 'string' ? status.error : '';
    const result = shell.commandResult;
    const resultError = result !== null && result !== undefined && result.kind === 'failed'
      ? result.error
      : '';
    const current = statusError !== '' ? statusError : resultError;
    if (current !== '' && current !== redefineBaseline.current) {
      redefineWatch.current = false;
      setRedefineNoticeKey('');
      setRedefineError(current);
      return;
    }
    const target = redefineTarget.current;
    if (target !== null && shell.status !== redefineStatusBaseline.current.status) {
      redefineWatch.current = false;
      const members = designCenterCurrentBlockMemberCount(shell.status, target.name);
      if (members !== null && members === target.memberCount
        && target.baselineMembers !== null && target.baselineMembers !== target.memberCount) {
        setRedefineError('');
        setRedefineNoticeKey('design_center.redefine.succeeded');
      }
    }
  }, [shell.status, shell.commandResult]);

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
  const contentBusy = contentPhase === 'loading';
  const yes = t('design_center.content.yes');
  const no = t('design_center.content.no');
  const unavailable = t('design_center.size.unavailable');
  const insertLine = content !== null && selectedBlock !== null
    ? designCenterInsertCommand(content.path, selectedBlock)
    : null;
  const selectedBlockRow = content !== null && selectedBlock !== null
    ? content.blocks.find(block => block.name === selectedBlock) ?? null
    : null;
  const insertReady = contentPhase === 'ready' && content !== null && selectedBlock !== null
    && insertLine !== null;
  const canInsert = insertReady && insertLine !== null && !inserting && !redefining && !contentBusy
    && shell.canCommand(insertLine);
  const insertTitle: string = canInsert && insertLine !== null
    ? insertLine
    : contentPhase !== 'ready' || content === null
      ? t('design_center.insert.unavailable')
      : selectedBlock === null
        ? t('design_center.insert.select_block')
        : insertLine === null
          ? t('design_center.insert.invalid_name')
          : t('design_center.insert.unavailable');
  const redefineLine = content !== null && selectedBlock !== null
    ? designCenterRedefineCommand(content.path, selectedBlock)
    : null;
  const redefineTargetExists = selectedBlock === null
    ? null
    : designCenterCurrentBlockExists(shell.status, selectedBlock);
  const redefineReady = contentPhase === 'ready' && content !== null && selectedBlock !== null
    && selectedBlockRow !== null && redefineLine !== null && redefineTargetExists === true;
  const canRedefine = redefineReady && redefineLine !== null && !inserting && !redefining
    && !contentBusy && shell.canCommand(redefineLine);
  const redefineTitle: string = canRedefine && redefineLine !== null
    ? redefineLine
    : contentPhase !== 'ready' || content === null
      ? t('design_center.redefine.unavailable')
      : selectedBlock === null
        ? t('design_center.redefine.select_block')
        : redefineLine === null
          ? t('design_center.redefine.invalid_name')
          : redefineTargetExists === null
            ? t('design_center.redefine.target_unknown')
            : redefineTargetExists === false
              ? t('design_center.redefine.target_missing')
              : t('design_center.redefine.unavailable');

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
          <button
            type="button"
            className="design-center__action"
            data-testid="design-center-insert"
            disabled={!canInsert}
            title={insertTitle}
            onClick={() => {
              if (canInsert && content !== null && selectedBlock !== null) {
                void insertBlock(content.path, selectedBlock);
              }
            }}
          >
            {t('design_center.action.insert')}
          </button>
          <button
            type="button"
            className="design-center__action"
            data-testid="design-center-redefine"
            disabled={!canRedefine}
            title={redefineTitle}
            onClick={() => {
              if (canRedefine && content !== null && selectedBlock !== null && selectedBlockRow !== null) {
                void redefineBlock(content.path, selectedBlock, selectedBlockRow.memberCount);
              }
            }}
          >
            {t('design_center.action.redefine')}
          </button>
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
            title={item.id === 'history' ? t('design_center.history.session_only') : undefined}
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
              disabled={busy || contentBusy || (selectedPath === null && pathInput.trim().length === 0)}
              onClick={inspectSelected}
            >
              {t('design_center.content.inspect')}
            </Button>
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
              <p className="design-center__count" role="status">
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
                      {entries.map((entry, index) => {
                        const entryPath = joinDesignCenterPath(current.path, entry.name);
                        return (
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
                                <button
                                  type="button"
                                  className={entryPath === selectedPath
                                    ? 'design-center__entry design-center__entry--file is-selected'
                                    : 'design-center__entry design-center__entry--file'}
                                  title={t('design_center.pending.file_open')}
                                  onClick={() => selectFile(entry.name)}
                                >
                                  {entry.name}
                                </button>
                              )}
                            </th>
                            <td>{t(designCenterEntryKindKey(entry.isDirectory))}</td>
                            <td>{designCenterEntrySizeText(entry.size, t('design_center.size.unavailable'))}</td>
                          </tr>
                        );
                      })}
                    </tbody>
                  </table>
                </div>
              )}

              <section
                className="design-center__content"
                data-testid="design-center-content"
                aria-label={t('design_center.content.title')}
              >
                <div className="design-center__content-head">
                  <h3
                    className="design-center__section-title"
                    title={t('design_center.content.hint')}
                  >
                    {t('design_center.content.title')}
                  </h3>
                  {selectedPath !== null ? (
                    <p className="design-center__selected" title={selectedPath}>
                      {t('design_center.content.selected', { path: selectedPath })}
                    </p>
                  ) : null}
                </div>

                {inserting ? (
                  <p className="design-center__status" role="status">{t('design_center.insert.inserting')}</p>
                ) : null}

                {redefining ? (
                  <p className="design-center__status" role="status">{t('design_center.redefine.redefining')}</p>
                ) : null}

                {redefineNoticeKey !== '' ? (
                  <p className="design-center__status" role="status">{t(redefineNoticeKey)}</p>
                ) : null}

                {insertError !== '' ? (
                  <div className="design-center__error" role="alert" data-testid="design-center-insert-error">
                    <p>{t('design_center.insert.failed')}</p>
                    <pre className="design-center__reason">{insertError}</pre>
                  </div>
                ) : null}

                {redefineError !== '' ? (
                  <div className="design-center__error" role="alert" data-testid="design-center-redefine-error">
                    <p>{t('design_center.redefine.failed')}</p>
                    <pre className="design-center__reason">{redefineError}</pre>
                  </div>
                ) : null}

                {contentPhase === 'loading' ? (
                  <p className="design-center__status" role="status">{t('design_center.content.loading')}</p>
                ) : null}

                {contentPhase === 'error' ? (
                  <div className="design-center__error" role="alert" data-testid="design-center-content-error">
                    <p>{t('design_center.content.error.host_refusal')}</p>
                    <pre className="design-center__reason">{contentError}</pre>
                  </div>
                ) : null}

                {contentPhase === 'ready' && content !== null ? (
                  <div className="design-center__content-body">
                    <p className="design-center__count" role="status">
                      {t('design_center.content.format', { format: content.format.toUpperCase() })}
                    </p>
                    {content.truncated ? (
                      <p className="design-center__note" role="status">{t('design_center.content.truncated')}</p>
                    ) : null}
                    {designCenterContentTotal(content.counts) === 0 ? (
                      <p className="quick-view__empty">{t('design_center.content.empty')}</p>
                    ) : (
                      <div className="design-center__content-sections">
                        <section className="design-center__content-section" data-testid="design-center-content-blocks">
                          <h4>
                            {t('design_center.content.blocks')}
                            <span className="design-center__count">{content.counts.blocks}</span>
                          </h4>
                          {content.blocks.length === 0 ? (
                            <p className="quick-view__empty">{t('design_center.content.empty.blocks')}</p>
                          ) : (
                            <table className="design-center__grid">
                              <thead>
                                <tr>
                                  <th scope="col">{t('design_center.content.column.name')}</th>
                                  <th scope="col">{t('design_center.content.column.members')}</th>
                                  <th scope="col">{t('design_center.content.column.action')}</th>
                                </tr>
                              </thead>
                              <tbody>
                                {content.blocks.map((block, index) => {
                                  const rowLine = designCenterInsertCommand(content.path, block.name);
                                  const canInsertRow = rowLine !== null && !inserting && !redefining && !contentBusy
                                    && shell.canCommand(rowLine);
                                  const rowRedefineLine = designCenterRedefineCommand(content.path, block.name);
                                  const rowTargetExists = designCenterCurrentBlockExists(shell.status, block.name);
                                  const canRedefineRow = rowRedefineLine !== null && rowTargetExists === true
                                    && !inserting && !redefining && !contentBusy
                                    && shell.canCommand(rowRedefineLine);
                                  const rowRedefineTitle = rowRedefineLine === null
                                    ? t('design_center.redefine.invalid_name')
                                    : rowTargetExists === null
                                      ? t('design_center.redefine.target_unknown')
                                      : rowTargetExists === false
                                        ? t('design_center.redefine.target_missing')
                                        : t('design_center.redefine.action');
                                  return (
                                  <tr key={`${block.name}:${index}`}>
                                    <th scope="row">
                                      <button
                                        type="button"
                                        className={selectedBlock === block.name
                                          ? 'design-center__block is-selected'
                                          : 'design-center__block'}
                                        onClick={() => {
                                          setSelectedBlock(block.name);
                                          setInsertError('');
                                          setRedefineError('');
                                          setRedefineNoticeKey('');
                                          redefineWatch.current = false;
                                          redefineTarget.current = null;
                                        }}
                                      >
                                        {block.name}
                                      </button>
                                    </th>
                                    <td>{block.memberCount}</td>
                                    <td>
                                      <Button
                                        type="button"
                                        size="xs"
                                        disabled={!canInsertRow}
                                        title={rowLine === null
                                          ? t('design_center.insert.invalid_name')
                                          : t('design_center.insert.action')}
                                        onClick={() => { void insertBlock(content.path, block.name); }}
                                      >
                                        {t('design_center.action.insert')}
                                      </Button>
                                      <Button
                                        type="button"
                                        size="xs"
                                        data-action="redefine"
                                        disabled={!canRedefineRow}
                                        title={rowRedefineTitle}
                                        onClick={() => { void redefineBlock(content.path, block.name, block.memberCount); }}
                                      >
                                        {t('design_center.action.redefine')}
                                      </Button>
                                    </td>
                                  </tr>
                                  );
                                })}
                              </tbody>
                            </table>
                          )}
                        </section>

                        <section className="design-center__content-section" data-testid="design-center-content-layers">
                          <h4>
                            {t('design_center.content.layers')}
                            <span className="design-center__count">{content.counts.layers}</span>
                          </h4>
                          {content.layers.length === 0 ? (
                            <p className="quick-view__empty">{t('design_center.content.empty.layers')}</p>
                          ) : (
                            <table className="design-center__grid">
                              <thead>
                                <tr>
                                  <th scope="col">{t('design_center.content.column.name')}</th>
                                  <th scope="col">{t('design_center.content.column.visible')}</th>
                                  <th scope="col">{t('design_center.content.column.locked')}</th>
                                  <th scope="col">{t('design_center.content.column.color')}</th>
                                  <th scope="col">{t('design_center.content.column.linetype')}</th>
                                </tr>
                              </thead>
                              <tbody>
                                {content.layers.map((layer, index) => (
                                  <tr key={`${layer.name}:${index}`}>
                                    <th scope="row">{layer.name}</th>
                                    <td>{designCenterFlagText(layer.visible, yes, no, unavailable)}</td>
                                    <td>{designCenterFlagText(layer.locked, yes, no, unavailable)}</td>
                                    <td>{designCenterHexColor(layer.colorRgb)}</td>
                                    <td>{layer.linetype}</td>
                                  </tr>
                                ))}
                              </tbody>
                            </table>
                          )}
                        </section>

                        <section className="design-center__content-section" data-testid="design-center-content-linetypes">
                          <h4>
                            {t('design_center.content.linetypes')}
                            <span className="design-center__count">{content.counts.linetypes}</span>
                          </h4>
                          {content.linetypes.length === 0 ? (
                            <p className="quick-view__empty">{t('design_center.content.empty.linetypes')}</p>
                          ) : (
                            <table className="design-center__grid">
                              <thead>
                                <tr>
                                  <th scope="col">{t('design_center.content.column.name')}</th>
                                  <th scope="col">{t('design_center.content.column.pattern')}</th>
                                  <th scope="col">{t('design_center.content.column.complex')}</th>
                                </tr>
                              </thead>
                              <tbody>
                                {content.linetypes.map((linetype, index) => (
                                  <tr key={`${linetype.name}:${index}`}>
                                    <th scope="row">{linetype.name}</th>
                                    <td>
                                      {linetype.pattern.length === 0
                                        ? t('design_center.content.continuous')
                                        : linetype.pattern.map(element => String(element)).join(', ')}
                                    </td>
                                    <td>{designCenterFlagText(linetype.complex, yes, no, unavailable)}</td>
                                  </tr>
                                ))}
                              </tbody>
                            </table>
                          )}
                        </section>

                        <section className="design-center__content-section" data-testid="design-center-content-textstyles">
                          <h4>
                            {t('design_center.content.text_styles')}
                            <span className="design-center__count">{content.counts.textStyles}</span>
                          </h4>
                          {content.textStyles.length === 0 ? (
                            <p className="quick-view__empty">{t('design_center.content.empty.text_styles')}</p>
                          ) : (
                            <table className="design-center__grid">
                              <thead>
                                <tr>
                                  <th scope="col">{t('design_center.content.column.name')}</th>
                                  <th scope="col">{t('design_center.content.column.fonts')}</th>
                                  <th scope="col">{t('design_center.content.column.height')}</th>
                                  <th scope="col">{t('design_center.content.column.annotative')}</th>
                                </tr>
                              </thead>
                              <tbody>
                                {content.textStyles.map((style, index) => (
                                  <tr key={`${style.name}:${index}`}>
                                    <th scope="row">{style.name}</th>
                                    <td>{style.fonts.length === 0 ? unavailable : style.fonts.join(', ')}</td>
                                    <td>{style.height === null ? unavailable : String(style.height)}</td>
                                    <td>{designCenterFlagText(style.annotative, yes, no, unavailable)}</td>
                                  </tr>
                                ))}
                              </tbody>
                            </table>
                          )}
                        </section>

                        <section className="design-center__content-section" data-testid="design-center-content-dimstyles">
                          <h4>
                            {t('design_center.content.dim_styles')}
                            <span className="design-center__count">{content.counts.dimStyles}</span>
                          </h4>
                          {content.dimStyles.length === 0 ? (
                            <p className="quick-view__empty">{t('design_center.content.empty.dim_styles')}</p>
                          ) : (
                            <table className="design-center__grid">
                              <thead>
                                <tr>
                                  <th scope="col">{t('design_center.content.column.name')}</th>
                                  <th scope="col">{t('design_center.content.column.text_height')}</th>
                                  <th scope="col">{t('design_center.content.column.arrow_size')}</th>
                                  <th scope="col">{t('design_center.content.column.scale')}</th>
                                  <th scope="col">{t('design_center.content.column.text_style')}</th>
                                </tr>
                              </thead>
                              <tbody>
                                {content.dimStyles.map((style, index) => (
                                  <tr key={`${style.name}:${index}`}>
                                    <th scope="row">{style.name}</th>
                                    <td>{String(style.textHeight)}</td>
                                    <td>{String(style.arrowSize)}</td>
                                    <td>{String(style.scale)}</td>
                                    <td>{style.textStyle}</td>
                                  </tr>
                                ))}
                              </tbody>
                            </table>
                          )}
                        </section>
                      </div>
                    )}
                  </div>
                ) : null}
              </section>
            </>
          ) : null}
        </section>
      ) : (
        <section className="design-center__history" role="tabpanel" data-testid="design-center-history">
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
        <Button size="xs" onClick={onClose}>{t('design_center.close')}</Button>
      </footer>
    </aside>
  );
}
