// Purge dialog (bare `PURGE`).
//
// The layout follows the two-view dialog: the Purgeable Items / Find
// Non-Purgeable Items tabs, the `Named Items Not Used` tree on the left, the
// Preview / Options / Purge Unnamed Objects column on the right, and the
// Purge Checked Items / Purge All / Close / Help footer.
//
// The dialog reads the host's real candidates (`cad_purge_candidates`): the
// eight categories the host can purge (Blocks, Dimension styles, Groups, Layers,
// Linetypes, Materials, Multileader styles, Text styles) list their actual
// unused rows (only empty groups are unused), and every row's checkbox selects
// that exact stored name. `Purge Checked Items` builds `PURGE <KIND> <name>...`
// lines (one per category with
// checked items) through the shared command funnel; bare `PURGE` is never
// submitted (it is the local dialog selector). The Find Non-Purgeable Items
// view lists the host's non-purgeable rows with their stable refusal reasons.
// The seven unmodelled types, Options and Purge Unnamed Objects stay explicit
// disabled placeholders; the host remains the authority for what is unused and
// for every refusal, and its answer stays on the command line / banner — the
// dialog only reports what it submitted and refreshes the read.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import { invoke } from '../host/invoke.ts';
import {
  PURGE_MODELED_ROWS,
  PURGE_OPTIONS_ROWS,
  PURGE_TABS,
  PURGE_TYPE_ROWS,
  PURGE_UNNAMED_ROWS,
  nonPurgeableCandidates,
  purgeAllAllowed,
  purgeAllCommands,
  purgeCandidateKey,
  purgeCheckAllAllowed,
  purgeCheckedAllowed,
  purgeCheckedCommands,
  purgeCheckedCount,
  purgeClearAllAllowed,
  purgeKindCandidates,
  purgeKindCheckState,
  purgeReasonCodes,
  purgeReasonKey,
  purgeRootCheckState,
  purgeSelectionKeys,
  readPurgeCandidates,
} from '../commands/purge-dialog.ts';
import type {
  PurgeCandidate,
  PurgeCandidateKind,
  PurgeCandidatesAnswer,
  PurgeTabId,
} from '../commands/purge-dialog.ts';
import './purge-dialog.css';

export interface PurgeDialogProps {
  readonly onClose: () => void;
}

const EMPTY_ANSWER: PurgeCandidatesAnswer = Object.freeze({
  revision: 0,
  candidates: Object.freeze([]),
});

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

interface CandidatesState {
  readonly phase: 'idle' | 'loading' | 'ready' | 'error';
  readonly answer: PurgeCandidatesAnswer;
  readonly reason: string;
}

export function PurgeDialog({ onClose }: PurgeDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const firstTabRef = useRef<HTMLButtonElement | null>(null);
  const rootCheckRef = useRef<HTMLInputElement | null>(null);
  const initializedFor = useRef<string | null>(null);
  const [view, setView] = useState<PurgeTabId>('purgeable');
  const [checked, setChecked] = useState<Set<string>>(() => new Set<string>());
  const [state, setState] = useState<CandidatesState>(() => ({
    phase: 'idle',
    answer: EMPTY_ANSWER,
    reason: '',
  }));
  const [reloadNonce, setReloadNonce] = useState(0);
  const [busy, setBusy] = useState(false);
  const [submitted, setSubmitted] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  // Modal mechanics shared with the other dialogs: initial focus on the first
  // tab, a Tab trap, Escape to close and focus restored to the opener.
  useConfirmDialogFocus({ dialog: dialogRef, initial: firstTabRef }, onClose);

  const documentOpen = shell.documentOpen;
  const documentLabel = shell.documentLabel;
  const commandResult = shell.commandResult;
  const candidates = state.answer.candidates;
  const loading = state.phase === 'loading';
  const rootState = useMemo(
    () => purgeRootCheckState(candidates, checked),
    [candidates, checked],
  );
  const checkedCount = useMemo(
    () => purgeCheckedCount(candidates, checked),
    [candidates, checked],
  );
  const checkedLines = useMemo(
    () => purgeCheckedCommands(candidates, checked),
    [candidates, checked],
  );

  useEffect(() => {
    if (rootCheckRef.current) rootCheckRef.current.indeterminate = rootState === 'partial';
  }, [rootState]);

  // Read the real candidates whenever the drawing (or its command result)
  // changes. The selection starts as Check All for the first answer of a
  // document and is pruned to still-existing purgeable rows on later refreshes.
  useEffect(() => {
    if (!documentOpen || documentLabel === null) {
      initializedFor.current = null;
      setChecked(new Set<string>());
      setState({ phase: 'idle', answer: EMPTY_ANSWER, reason: '' });
      return undefined;
    }
    let live = true;
    setState(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));
    readPurgeCandidates(invoke)
      .then(answer => {
        if (!live) return;
        setState({ phase: 'ready', answer, reason: '' });
        const keys = new Set(purgeSelectionKeys(answer.candidates));
        if (initializedFor.current !== documentLabel) {
          initializedFor.current = documentLabel;
          setChecked(keys);
        } else {
          setChecked(previous => new Set([...previous].filter(key => keys.has(key))));
        }
      })
      .catch((reason: unknown) => {
        if (!live) return;
        setState(previous => ({ phase: 'error', answer: previous.answer, reason: reasonText(reason) }));
      });
    return () => { live = false; };
  }, [documentOpen, documentLabel, commandResult, reloadNonce]);

  const readyToCheck = documentOpen && !loading && state.phase !== 'error';
  const canChecked = view === 'purgeable' && readyToCheck
    && purgeCheckedAllowed(candidates, checked, documentOpen, busy);
  const canAll = view === 'purgeable' && purgeAllAllowed(documentOpen, busy);
  const canCheckAll = view === 'purgeable' && readyToCheck
    && purgeCheckAllAllowed(candidates, busy);
  const canClearAll = view === 'purgeable' && purgeClearAllAllowed(busy);
  const checkedTitle = !documentOpen
    ? t('purge.no_document')
    : loading
      ? t('purge.loading')
      : checkedCount === 0
        ? t('purge.checked_none')
        : checkedLines === null
          ? t('purge.item_invalid_name')
          : undefined;
  const allTitle = documentOpen ? undefined : t('purge.no_document');

  function selectTab(id: PurgeTabId) {
    setView(id);
    setSubmitted(null);
    setError(null);
  }

  function onTabKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, current: PurgeTabId) {
    if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;
    const index = PURGE_TABS.findIndex(tab => tab.id === current);
    if (index < 0) return;
    let nextIndex = index;
    if (event.key === 'ArrowRight') nextIndex = (index + 1) % PURGE_TABS.length;
    else if (event.key === 'ArrowLeft') nextIndex = (index - 1 + PURGE_TABS.length) % PURGE_TABS.length;
    else if (event.key === 'Home') nextIndex = 0;
    else nextIndex = PURGE_TABS.length - 1;
    const target = PURGE_TABS[nextIndex];
    if (!target) return;
    event.preventDefault();
    selectTab(target.id);
    document.getElementById(`purge-tab-${target.id}`)?.focus({ preventScroll: true });
  }

  function toggleCandidate(candidate: PurgeCandidate) {
    const key = purgeCandidateKey(candidate.kind, candidate.name);
    setChecked(previous => {
      const next = new Set(previous);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
    setSubmitted(null);
    setError(null);
  }

  function toggleKind(kind: PurgeCandidateKind, select: boolean) {
    const keys = purgeKindCandidates(candidates, kind)
      .map(candidate => purgeCandidateKey(candidate.kind, candidate.name));
    setChecked(previous => {
      const next = new Set(previous);
      for (const key of keys) {
        if (select) next.add(key);
        else next.delete(key);
      }
      return next;
    });
    setSubmitted(null);
    setError(null);
  }

  function toggleAll(select: boolean) {
    setChecked(select ? new Set(purgeSelectionKeys(candidates)) : new Set<string>());
    setSubmitted(null);
    setError(null);
  }

  async function submitLines(lines: readonly string[]): Promise<void> {
    if (busy || !documentOpen || lines.length === 0) return;
    setBusy(true);
    setError(null);
    setSubmitted(null);
    const done: string[] = [];
    try {
      for (const line of lines) {
        await shell.submitCommand(line);
        done.push(line);
      }
      setSubmitted(done.join(', '));
    } catch (reason) {
      if (done.length > 0) setSubmitted(done.join(', '));
      setError(t('purge.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
      setReloadNonce(previous => previous + 1);
    }
  }

  function reasonLabel(code: string | null): string {
    const key = purgeReasonKey(code);
    if (key === 'purge.reason.unknown') return t(key, { code: code ?? '' });
    return t(key);
  }

  const nonPurgeable = nonPurgeableCandidates(candidates);
  const reasonCodes = purgeReasonCodes(candidates);
  const showingInitialLoad = loading && candidates.length === 0;
  const showingInitialError = state.phase === 'error' && candidates.length === 0;

  return createPortal(
    <div
      className="purge-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="purge-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="purge-dialog-heading"
        tabIndex={-1}
      >
        <header className="purge-dialog__head">
          <h2 id="purge-dialog-heading">
            <Icon name="trash" size={15} />
            {t('purge.title')}
          </h2>
          <IconButton icon="close" size="xs" label={t('purge.close')} onClick={onClose} />
        </header>
        <div className="purge-dialog__body">
          <div className="purge-dialog__tabs" role="tablist" aria-label={t('purge.tabs_label')}>
            {PURGE_TABS.map((tab, index) => (
              <button
                key={tab.id}
                id={`purge-tab-${tab.id}`}
                type="button"
                role="tab"
                aria-selected={view === tab.id}
                aria-controls={`purge-panel-${tab.id}`}
                tabIndex={view === tab.id ? 0 : -1}
                className={[
                  'purge-dialog__tab',
                  view === tab.id ? 'is-selected' : '',
                ].filter(Boolean).join(' ')}
                ref={index === 0 ? firstTabRef : undefined}
                onClick={() => selectTab(tab.id)}
                onKeyDown={event => onTabKeyDown(event, tab.id)}
              >
                {t(tab.labelKey)}
              </button>
            ))}
          </div>

          <div className="purge-dialog__panels">
            <div
              id="purge-panel-purgeable"
              className="purge-dialog__split"
              role="tabpanel"
              aria-labelledby="purge-tab-purgeable"
              hidden={view !== 'purgeable'}
            >
              <div className="purge-dialog__pane">
                <div className="purge-dialog__pane-head">
                  <span>{t('purge.tree.named_not_used')}</span>
                  <span className="purge-dialog__pane-actions">
                    <button
                      type="button"
                      className="purge-dialog__link"
                      disabled={!canCheckAll}
                      onClick={() => toggleAll(true)}
                    >
                      {t('purge.check_all')}
                    </button>
                    <button
                      type="button"
                      className="purge-dialog__link"
                      disabled={!canClearAll}
                      onClick={() => toggleAll(false)}
                    >
                      {t('purge.clear_all')}
                    </button>
                  </span>
                </div>
                <div
                  className="purge-dialog__tree"
                  role="tree"
                  aria-label={t('purge.tree.named_not_used')}
                  aria-busy={loading || undefined}
                >
                  <div className="purge-dialog__tree-row is-root" role="treeitem" aria-level={1}>
                    <span className="purge-dialog__twisty" aria-hidden="true">
                      <Icon name="chevronDown" size={10} />
                    </span>
                    <label className="purge-dialog__check">
                      <input
                        ref={rootCheckRef}
                        type="checkbox"
                        checked={rootState === 'all'}
                        disabled={busy || loading || purgeSelectionKeys(candidates).length === 0}
                        aria-checked={rootState === 'partial' ? 'mixed' : rootState === 'all'}
                        aria-label={t('purge.tree.all_items')}
                        onChange={() => toggleAll(rootState !== 'all')}
                      />
                      <span className="purge-dialog__row-label">{t('purge.tree.all_items')}</span>
                    </label>
                  </div>
                  {showingInitialLoad ? (
                    <p className="purge-dialog__empty" role="status">{t('purge.loading')}</p>
                  ) : null}
                  {showingInitialError ? (
                    <div className="purge-dialog__empty" role="alert">
                      <p>{t('purge.candidates_error', { reason: state.reason })}</p>
                      <button
                        type="button"
                        className="purge-dialog__link"
                        onClick={() => setReloadNonce(previous => previous + 1)}
                      >
                        {t('purge.retry')}
                      </button>
                    </div>
                  ) : null}
                  {showingInitialError ? null : PURGE_TYPE_ROWS.map(row => {
                    const candidateKind = row.candidateKind;
                    if (row.kind === null || candidateKind === null) {
                      return (
                        <div
                          key={row.key}
                          className="purge-dialog__tree-row is-type is-unmodeled"
                          role="treeitem"
                          aria-level={2}
                          aria-disabled="true"
                          title={t('purge.type.unmodeled_hint')}
                        >
                          <span className="purge-dialog__twisty" aria-hidden="true">
                            <Icon name="chevronRight" size={10} />
                          </span>
                          <label className="purge-dialog__check">
                            <input type="checkbox" disabled aria-label={t(row.labelKey)} />
                            <span className="purge-dialog__row-label">{t(row.labelKey)}</span>
                          </label>
                          <span className="purge-dialog__tag">{t('purge.unmodeled')}</span>
                        </div>
                      );
                    }
                    const rows = purgeKindCandidates(candidates, candidateKind);
                    const kindState = purgeKindCheckState(candidates, candidateKind, checked);
                    const empty = rows.length === 0;
                    return (
                      <React.Fragment key={row.key}>
                        <div
                          className="purge-dialog__tree-row is-type"
                          role="treeitem"
                          aria-level={2}
                          aria-expanded={empty ? false : true}
                        >
                          <span className="purge-dialog__twisty" aria-hidden="true">
                            <Icon name={empty ? 'chevronRight' : 'chevronDown'} size={10} />
                          </span>
                          <label
                            className="purge-dialog__check"
                            title={t('purge.type.command_hint', { kind: row.kind })}
                          >
                            <input
                              type="checkbox"
                              checked={kindState === 'all'}
                              disabled={busy || empty || loading}
                              aria-checked={kindState === 'partial' ? 'mixed' : kindState === 'all'}
                              aria-label={t(row.labelKey)}
                              ref={element => {
                                if (element) element.indeterminate = kindState === 'partial';
                              }}
                              onChange={() => toggleKind(candidateKind, kindState !== 'all')}
                            />
                            <span className="purge-dialog__row-label">{t(row.labelKey)}</span>
                          </label>
                          <span className="purge-dialog__count">{rows.length}</span>
                        </div>
                        {rows.map(candidate => {
                          const key = purgeCandidateKey(candidate.kind, candidate.name);
                          return (
                            <div
                              key={key}
                              className="purge-dialog__tree-row is-item"
                              role="treeitem"
                              aria-level={3}
                              title={candidate.name}
                            >
                              <label className="purge-dialog__check">
                                <input
                                  type="checkbox"
                                  checked={checked.has(key)}
                                  disabled={busy}
                                  aria-label={candidate.name}
                                  onChange={() => toggleCandidate(candidate)}
                                />
                                <span className="purge-dialog__row-label">{candidate.name}</span>
                              </label>
                            </div>
                          );
                        })}
                      </React.Fragment>
                    );
                  })}
                </div>
                <p className="purge-dialog__tree-hint">{t('purge.tree.hint')}</p>
              </div>

              <div className="purge-dialog__side">
                <section className="purge-dialog__group" aria-labelledby="purge-preview-heading">
                  <h3 id="purge-preview-heading" className="purge-dialog__group-title">
                    {t('purge.preview.title')}
                  </h3>
                  <p className="purge-dialog__placeholder">{t('purge.preview.placeholder')}</p>
                </section>
                <section className="purge-dialog__group" aria-labelledby="purge-options-heading">
                  <h3 id="purge-options-heading" className="purge-dialog__group-title">
                    {t('purge.options.title')}
                  </h3>
                  {PURGE_OPTIONS_ROWS.map(row => (
                    <label
                      key={row.key}
                      className="purge-dialog__pending-row"
                      htmlFor={`purge-option-${row.key}`}
                      title={t('purge.options.pending')}
                    >
                      <input
                        id={`purge-option-${row.key}`}
                        type="checkbox"
                        disabled
                        aria-describedby="purge-options-pending"
                      />
                      <span>{t(row.labelKey)}</span>
                    </label>
                  ))}
                  <p id="purge-options-pending" className="purge-dialog__pending">
                    {t('purge.options.pending')}
                  </p>
                </section>
                <section className="purge-dialog__group" aria-labelledby="purge-unnamed-heading">
                  <h3 id="purge-unnamed-heading" className="purge-dialog__group-title">
                    {t('purge.unnamed.title')}
                  </h3>
                  {PURGE_UNNAMED_ROWS.map(row => (
                    <label
                      key={row.key}
                      className="purge-dialog__pending-row"
                      htmlFor={`purge-unnamed-${row.key}`}
                      title={t('purge.unnamed.pending')}
                    >
                      <input
                        id={`purge-unnamed-${row.key}`}
                        type="checkbox"
                        disabled
                        aria-describedby="purge-unnamed-pending"
                      />
                      <span>{t(row.labelKey)}</span>
                    </label>
                  ))}
                  <p id="purge-unnamed-pending" className="purge-dialog__pending">
                    {t('purge.unnamed.pending')}
                  </p>
                </section>
              </div>
            </div>

            <div
              id="purge-panel-nonPurgeable"
              className="purge-dialog__split"
              role="tabpanel"
              aria-labelledby="purge-tab-nonPurgeable"
              hidden={view !== 'nonPurgeable'}
            >
              <div className="purge-dialog__pane">
                <div className="purge-dialog__pane-head">
                  <span>{t('purge.tree.named_in_use')}</span>
                </div>
                <div
                  className="purge-dialog__tree is-readonly"
                  role="tree"
                  aria-label={t('purge.tree.named_in_use')}
                  aria-busy={loading || undefined}
                >
                  <div className="purge-dialog__tree-row is-root is-unmodeled" role="treeitem" aria-level={1}>
                    <span className="purge-dialog__twisty" aria-hidden="true">
                      <Icon name="chevronRight" size={10} />
                    </span>
                    <label className="purge-dialog__check">
                      <input type="checkbox" disabled aria-label={t('purge.tree.all_items')} />
                      <span className="purge-dialog__row-label">{t('purge.tree.all_items')}</span>
                    </label>
                  </div>
                  {showingInitialLoad ? (
                    <p className="purge-dialog__empty" role="status">{t('purge.loading')}</p>
                  ) : null}
                  {showingInitialError ? (
                    <p className="purge-dialog__empty" role="alert">
                      {t('purge.candidates_error', { reason: state.reason })}
                    </p>
                  ) : null}
                  {!showingInitialLoad && !showingInitialError && nonPurgeable.length === 0 ? (
                    <p className="purge-dialog__empty">{t('purge.nonpurgeable.empty')}</p>
                  ) : null}
                  {showingInitialLoad || showingInitialError ? null : PURGE_MODELED_ROWS.map(row => {
                    const candidateKind = row.candidateKind;
                    if (candidateKind === null) return null;
                    const rows = nonPurgeable.filter(candidate => candidate.kind === candidateKind);
                    if (rows.length === 0) return null;
                    return (
                      <React.Fragment key={row.key}>
                        <div
                          className="purge-dialog__tree-row is-type is-unmodeled"
                          role="treeitem"
                          aria-level={2}
                          aria-expanded={true}
                        >
                          <span className="purge-dialog__twisty" aria-hidden="true">
                            <Icon name="chevronDown" size={10} />
                          </span>
                          <label className="purge-dialog__check">
                            <input type="checkbox" disabled aria-label={t(row.labelKey)} />
                            <span className="purge-dialog__row-label">{t(row.labelKey)}</span>
                          </label>
                          <span className="purge-dialog__count">{rows.length}</span>
                        </div>
                        {rows.map(candidate => (
                          <div
                            key={purgeCandidateKey(candidate.kind, candidate.name)}
                            className="purge-dialog__tree-row is-item is-nonpurgeable"
                            role="treeitem"
                            aria-level={3}
                            title={candidate.name}
                          >
                            <label className="purge-dialog__check">
                              <input
                                type="checkbox"
                                disabled
                                aria-label={candidate.name}
                              />
                              <span className="purge-dialog__row-label">{candidate.name}</span>
                            </label>
                            <span
                              className="purge-dialog__reason"
                              title={reasonLabel(candidate.reason)}
                            >
                              {reasonLabel(candidate.reason)}
                            </span>
                          </div>
                        ))}
                      </React.Fragment>
                    );
                  })}
                </div>
              </div>

              <div className="purge-dialog__side">
                <section className="purge-dialog__group" aria-labelledby="purge-non-preview-heading">
                  <h3 id="purge-non-preview-heading" className="purge-dialog__group-title">
                    {t('purge.preview.title')}
                  </h3>
                  <p className="purge-dialog__placeholder">{t('purge.preview.placeholder')}</p>
                </section>
                <section className="purge-dialog__group" aria-labelledby="purge-reasons-heading">
                  <h3 id="purge-reasons-heading" className="purge-dialog__group-title">
                    {t('purge.nonpurgeable.reasons')}
                  </h3>
                  {reasonCodes.length > 0 ? (
                    reasonCodes.map(code => (
                      <p key={code} className="purge-dialog__reason-item">
                        <span className="purge-dialog__tag">{code}</span>
                        <span>{reasonLabel(code)}</span>
                      </p>
                    ))
                  ) : (
                    <p className="purge-dialog__placeholder">
                      {t('purge.nonpurgeable.reasons_pending')}
                    </p>
                  )}
                </section>
                <section className="purge-dialog__group" aria-labelledby="purge-details-heading">
                  <h3 id="purge-details-heading" className="purge-dialog__group-title">
                    {t('purge.nonpurgeable.details')}
                  </h3>
                  <div className="purge-dialog__details" aria-disabled="true">
                    <span>{t('purge.nonpurgeable.named_item')}</span>
                    <span>{t('purge.nonpurgeable.size')}</span>
                    <span>{t('purge.nonpurgeable.usage_count')}</span>
                  </div>
                  <Button
                    size="xs"
                    disabled
                    title={t('purge.nonpurgeable.pending')}
                    aria-describedby="purge-details-pending"
                  >
                    {t('purge.nonpurgeable.select_objects')}
                  </Button>
                  <p id="purge-details-pending" className="purge-dialog__pending">
                    {t('purge.nonpurgeable.pending')}
                  </p>
                </section>
              </div>
            </div>
          </div>

          <div className="purge-dialog__messages">
            {documentOpen ? null : (
              <p className="purge-dialog__notice" role="status">{t('purge.no_document')}</p>
            )}
            {state.phase === 'error' && candidates.length > 0 ? (
              <p className="purge-dialog__error" role="alert">
                {t('purge.candidates_error', { reason: state.reason })}
              </p>
            ) : null}
            {submitted !== null ? (
              <div className="purge-dialog__submitted" role="status">
                <p>{t('purge.submitted', { commands: submitted })}</p>
                <p className="purge-dialog__submitted-hint">{t('purge.submitted_hint')}</p>
              </div>
            ) : null}
            {error !== null ? <p className="purge-dialog__error" role="alert">{error}</p> : null}
          </div>
        </div>
        <footer className="purge-dialog__footer">
          <Button
            size="xs"
            variant="solid"
            icon="check"
            iconSize={13}
            disabled={!canChecked}
            title={checkedTitle}
            aria-busy={busy || undefined}
            onClick={() => {
              if (checkedLines !== null) void submitLines(checkedLines);
            }}
          >
            {t('purge.checked')}
          </Button>
          <Button
            size="xs"
            disabled={!canAll}
            title={allTitle}
            onClick={() => { void submitLines(purgeAllCommands()); }}
          >
            {t('purge.all')}
          </Button>
          <span className="purge-dialog__spacer" />
          <Button onClick={onClose}>{t('purge.close')}</Button>
          <Button disabled title={t('purge.help_pending')}>{t('purge.help')}</Button>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
