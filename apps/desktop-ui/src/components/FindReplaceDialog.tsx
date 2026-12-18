// Find and Replace: AutoCAD 2024's text-search dialog over the host FIND line.
//
// Builds either `FIND <needle>` (report) or `FIND <needle> => <replacement>`
// (replace in one transaction, empty replacement deletes) and submits it through
// the shared command funnel. The host owns matching, case/block inclusion flags
// (FINDMATCH/FINDINCLUDE) and every refusal; this dialog only refuses client
// shape mistakes (empty needle, `=>` inside the needle, control characters).
//
// Of the AutoCAD 2024 Search Options only `Match case` (FINDMATCH) and `Search
// blocks` (FINDINCLUDE) are modelled; both read their checked state from
// `cad_status.findOptions` and send the real toggle command (the next status
// echo is authoritative — no local mirror). Every other control in the official
// dialog is not modelled by this host and is rendered disabled with an explicit
// pending hint.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { DOCUMENT_SCOPED_COMMANDS } from '../commands/gating.ts';
import { NO_DOCUMENT_KEY, unavailableReasonKey } from '../commands/commands.ts';
import {
  DEFAULT_FIND_REPLACE_DRAFT,
  findCommand,
  findOptionsOf,
  findReplaceErrorKey,
  replaceAllCommand,
} from '../search/find-replace.ts';
import type { FindReplaceDraft } from '../search/find-replace.ts';
import './find-replace.css';

/** One checkbox row of the official Search Options group. */
export interface FindOptionRow {
  readonly id: string;
  readonly labelKey: string;
  /** The real host toggle command, or `null` when the option is unmodelled. */
  readonly command: 'FINDMATCH' | 'FINDINCLUDE' | null;
  readonly hintKey: string;
}

/**
 * The official AutoCAD 2024 Search Options order (eight rows). Only `Match
 * case` (row 1) and `Search blocks` (row 5) are modelled; the other six stay
 * disabled with an explicit pending hint.
 */
export const FIND_SEARCH_OPTIONS: readonly FindOptionRow[] = Object.freeze([
  { id: 'match_case', labelKey: 'find_replace.option.match_case', command: 'FINDMATCH', hintKey: 'find_replace.match_case_hint' },
  { id: 'find_whole_words', labelKey: 'find_replace.option.find_whole_words', command: null, hintKey: 'find_replace.not_modelled_hint' },
  { id: 'use_wildcards', labelKey: 'find_replace.option.use_wildcards', command: null, hintKey: 'find_replace.not_modelled_hint' },
  { id: 'search_xrefs', labelKey: 'find_replace.option.search_xrefs', command: null, hintKey: 'find_replace.not_modelled_hint' },
  { id: 'search_blocks', labelKey: 'find_replace.option.search_blocks', command: 'FINDINCLUDE', hintKey: 'find_replace.search_blocks_hint' },
  { id: 'ignore_hidden', labelKey: 'find_replace.option.ignore_hidden', command: null, hintKey: 'find_replace.not_modelled_hint' },
  { id: 'match_diacritics', labelKey: 'find_replace.option.match_diacritics', command: null, hintKey: 'find_replace.not_modelled_hint' },
  { id: 'half_full_width', labelKey: 'find_replace.option.half_full_width', command: null, hintKey: 'find_replace.not_modelled_hint' },
]);

/** One Text Types row (all six are unmodelled in this build). */
export interface FindTextTypeRow {
  readonly id: string;
  readonly labelKey: string;
}

/** The official AutoCAD 2024 Text Types order (six rows, all disabled). */
export const FIND_TEXT_TYPES: readonly FindTextTypeRow[] = Object.freeze([
  { id: 'block_attribute', labelKey: 'find_replace.text_type.block_attribute' },
  { id: 'dimension_leader', labelKey: 'find_replace.text_type.dimension_leader' },
  { id: 'single_multiline', labelKey: 'find_replace.text_type.single_multiline' },
  { id: 'table_text', labelKey: 'find_replace.text_type.table_text' },
  { id: 'hyperlink_description', labelKey: 'find_replace.text_type.hyperlink_description' },
  { id: 'hyperlink', labelKey: 'find_replace.text_type.hyperlink' },
]);

/** A disabled, unmodelled checkbox: explicit pending marker and tooltip only. */
function PendingCheckbox({
  id,
  labelKey,
  hintKey = 'find_replace.not_modelled_hint',
}: {
  readonly id: string;
  readonly labelKey: string;
  readonly hintKey?: string;
}) {
  const { t } = useI18n();
  return (
    <label
      className="find-replace__check find-replace__check--pending"
      title={t(hintKey)}
    >
      <input
        id={`find-replace-${id}`}
        type="checkbox"
        defaultChecked={false}
        disabled
        title={t(hintKey)}
      />
      <span>{t(labelKey)}</span>
      <span className="find-replace__mode-pending">{t('find_replace.pending')}</span>
    </label>
  );
}

export interface FindReplaceDialogProps {
  readonly onClose: () => void;
}

export function FindReplaceDialog({ onClose }: FindReplaceDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const needleRef = useRef<HTMLInputElement | null>(null);
  const [draft, setDraft] = useState<FindReplaceDraft>(DEFAULT_FIND_REPLACE_DRAFT);
  const [busy, setBusy] = useState(false);
  const [submitError, setSubmitError] = useState<string | null>(null);
  const [optionsOpen, setOptionsOpen] = useState(true);

  useEffect(() => {
    needleRef.current?.focus?.({ preventScroll: true });
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  const errorKey = findReplaceErrorKey(draft.needle, draft.replacement);
  const reportLine = findCommand(draft.needle);
  const replaceLine = replaceAllCommand(draft.needle, draft.replacement);
  const liveError = errorKey === null || errorKey === 'find_replace.needle_required' ? null : t(errorKey);

  // The real host switches, or `null` when cad_status omits the block (no
  // document / older host). Absence disables the controls instead of guessing.
  const findOptions = findOptionsOf(shell.status);
  const matchCase = findOptions?.matchCase ?? false;
  const includeBlocks = findOptions?.includeBlocks ?? false;
  const matchCaseAdmitted = shell.canCommand('FINDMATCH');
  const includeBlocksAdmitted = shell.canCommand('FINDINCLUDE');
  const matchCaseDisabled = busy || findOptions === null || !matchCaseAdmitted;
  const includeBlocksDisabled = busy || findOptions === null || !includeBlocksAdmitted;

  function optionTitle(
    command: 'FINDMATCH' | 'FINDINCLUDE',
    admitted: boolean,
    hintKey: string,
  ): string {
    if (findOptions === null) return t('find_replace.find_options_unavailable');
    if (!admitted) {
      return t(unavailableReasonKey(command, { status: shell.status, pending: shell.pending }), {
        command: t(command === 'FINDMATCH' ? 'draw.kind.findmatch' : 'draw.kind.findinclude'),
      });
    }
    return t(hintKey);
  }

  function admissionRefusal(line: string | null): string | null {
    if (line === null) return null;
    if (shell.canCommand(line)) return null;
    if (DOCUMENT_SCOPED_COMMANDS.includes('FIND') && shell.status && !shell.loading && !shell.documentOpen) {
      return t(NO_DOCUMENT_KEY, { command: t('draw.kind.find') });
    }
    return t(unavailableReasonKey('FIND', { status: shell.status, pending: shell.pending }), {
      command: t('draw.kind.find'),
    });
  }

  const reportRefusal = useMemo(() => admissionRefusal(reportLine), [reportLine, shell, t]);
  const replaceRefusal = useMemo(() => admissionRefusal(replaceLine), [replaceLine, shell, t]);

  function update(key: keyof FindReplaceDraft, value: string) {
    setDraft(previous => ({ ...previous, [key]: value }));
    setSubmitError(null);
  }

  async function submit(kind: 'find' | 'replace') {
    const line = kind === 'find' ? reportLine : replaceLine;
    const refusal = kind === 'find' ? reportRefusal : replaceRefusal;
    if (line === null || refusal !== null || busy) return;
    setBusy(true);
    setSubmitError(null);
    try {
      await shell.submitCommand(line);
      onClose();
    } catch (error) {
      setSubmitError(t('find_replace.submit_failed', {
        reason: error instanceof Error ? error.message : String(error ?? ''),
      }));
    } finally {
      setBusy(false);
    }
  }

  async function toggleMatchCase(next: boolean) {
    // FINDMATCH is a toggle: send it once only when the requested state differs
    // from the host-reported one. No optimistic mirror: cad_status decides.
    if (matchCaseDisabled || !shell.canCommand('FINDMATCH')) return;
    if (findOptions === null || next === findOptions.matchCase) return;
    setBusy(true);
    setSubmitError(null);
    try {
      await shell.submitCommand('FINDMATCH');
    } catch (error) {
      setSubmitError(t('find_replace.toggle_failed', {
        reason: error instanceof Error ? error.message : String(error ?? ''),
      }));
    } finally {
      setBusy(false);
    }
  }

  async function toggleSearchBlocks(next: boolean) {
    // FINDINCLUDE is a toggle: same host-echo discipline as Match case.
    if (includeBlocksDisabled || !shell.canCommand('FINDINCLUDE')) return;
    if (findOptions === null || next === findOptions.includeBlocks) return;
    setBusy(true);
    setSubmitError(null);
    try {
      await shell.submitCommand('FINDINCLUDE');
    } catch (error) {
      setSubmitError(t('find_replace.toggle_failed', {
        reason: error instanceof Error ? error.message : String(error ?? ''),
      }));
    } finally {
      setBusy(false);
    }
  }

  return createPortal(
    <div
      className="find-replace__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section className="find-replace" role="dialog" aria-modal="true" aria-labelledby="find-replace-title">
        <header className="find-replace__head">
          <h2 id="find-replace-title"><Icon name="search" size={15} />{t('find_replace.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <form className="find-replace__form" onSubmit={event => { event.preventDefault(); void submit('replace'); }}>
          <div className="find-replace__body">
            <div className="find-replace__top">
              <div className="find-replace__field">
                <label className="find-replace__label" htmlFor="find-replace-needle">
                  {t('find_replace.needle')}
                </label>
                <input
                  id="find-replace-needle"
                  ref={needleRef}
                  className="find-replace__control"
                  type="text"
                  value={draft.needle}
                  placeholder={t('find_replace.needle_placeholder')}
                  autoComplete="off"
                  spellCheck={false}
                  disabled={busy}
                  aria-describedby="find-replace-hint"
                  aria-invalid={liveError !== null ? true : undefined}
                  onChange={event => update('needle', event.target.value)}
                />
              </div>
              <div className="find-replace__where">
                <label className="find-replace__label" htmlFor="find-replace-where">
                  {t('find_replace.find_where')}
                </label>
                <div className="find-replace__where-row">
                  <select
                    id="find-replace-where"
                    className="find-replace__control find-replace__select"
                    defaultValue="entire"
                    disabled
                    title={t('find_replace.find_where.pending')}
                    aria-describedby="find-replace-where-note"
                  >
                    <option value="entire">{t('find_replace.find_where_value')}</option>
                  </select>
                  <button
                    type="button"
                    className="find-replace__select-objects"
                    disabled
                    title={t('find_replace.find_where.pending')}
                    aria-label={t('find_replace.select_objects')}
                  >
                    <Icon name="select" size={14} />
                  </button>
                </div>
                <p id="find-replace-where-note" className="find-replace__note">
                  {t('find_replace.find_where.pending')}
                </p>
              </div>
              <div className="find-replace__field">
                <label className="find-replace__label" htmlFor="find-replace-replacement">
                  {t('find_replace.replacement')}
                </label>
                <input
                  id="find-replace-replacement"
                  className="find-replace__control"
                  type="text"
                  value={draft.replacement}
                  placeholder={t('find_replace.replacement_placeholder')}
                  autoComplete="off"
                  spellCheck={false}
                  disabled={busy}
                  aria-describedby="find-replace-hint"
                  onChange={event => update('replacement', event.target.value)}
                />
              </div>
              <div className="find-replace__list-results">
                <label
                  className="find-replace__check find-replace__check--pending"
                  title={t('find_replace.list_results.pending')}
                >
                  <input
                    id="find-replace-list-results"
                    type="checkbox"
                    defaultChecked={false}
                    disabled
                    title={t('find_replace.list_results.pending')}
                    aria-describedby="find-replace-list-results-note"
                  />
                  <span>{t('find_replace.list_results')}</span>
                  <span className="find-replace__mode-pending">{t('find_replace.pending')}</span>
                </label>
                <p id="find-replace-list-results-note" className="find-replace__note">
                  {t('find_replace.list_results.pending')}
                </p>
              </div>
            </div>
            <p id="find-replace-hint" className="find-replace__hint">{t('find_replace.hint')}</p>
            {liveError ? <p className="find-replace__error" role="alert">{liveError}</p> : null}
            {reportRefusal ? <p className="find-replace__error" role="alert">{reportRefusal}</p> : null}
            {submitError ? <p className="find-replace__error" role="alert">{submitError}</p> : null}
            <div className="find-replace__actions">
              <button
                type="button"
                className="find-replace__expand"
                aria-expanded={optionsOpen}
                aria-controls="find-replace-options"
                aria-label={t('find_replace.advanced_options')}
                title={t(optionsOpen ? 'find_replace.collapse_options' : 'find_replace.expand_options')}
                onClick={() => setOptionsOpen(open => !open)}
              >
                <Icon name={optionsOpen ? 'chevronUp' : 'chevronDown'} size={14} />
              </button>
              <Button
                type="button"
                disabled
                title={t('find_replace.replace_one.pending')}
              >
                {t('find_replace.replace_one_action')}
              </Button>
              <Button
                type="submit"
                disabled={busy || replaceLine === null || replaceRefusal !== null}
                title={replaceRefusal ?? undefined}
              >
                {t('find_replace.replace_action')}
              </Button>
              <Button
                type="button"
                disabled={busy || reportLine === null || reportRefusal !== null}
                title={reportRefusal ?? undefined}
                onClick={() => { void submit('find'); }}
              >
                {t('find_replace.find_action')}
              </Button>
              <Button type="button" onClick={onClose}>
                {t('find_replace.done_action')}
              </Button>
              <Button
                type="button"
                disabled
                title={t('find_replace.help.pending')}
              >
                {t('find_replace.help_action')}
              </Button>
            </div>
            <div id="find-replace-options" className="find-replace__groups" hidden={!optionsOpen}>
              <fieldset className="find-replace__group">
                <legend>{t('find_replace.search_options')}</legend>
                <div className="find-replace__group-rows">
                  {FIND_SEARCH_OPTIONS.map(option => {
                    if (option.command === 'FINDMATCH') {
                      return (
                        <label
                          key={option.id}
                          className="find-replace__check"
                          title={optionTitle('FINDMATCH', matchCaseAdmitted, option.hintKey)}
                        >
                          <input
                            id={`find-replace-option-${option.id}`}
                            type="checkbox"
                            checked={matchCase}
                            disabled={matchCaseDisabled}
                            onChange={event => { void toggleMatchCase(event.target.checked); }}
                          />
                          <span>{t(option.labelKey)}</span>
                        </label>
                      );
                    }
                    if (option.command === 'FINDINCLUDE') {
                      return (
                        <label
                          key={option.id}
                          className="find-replace__check"
                          title={optionTitle('FINDINCLUDE', includeBlocksAdmitted, option.hintKey)}
                        >
                          <input
                            id={`find-replace-option-${option.id}`}
                            type="checkbox"
                            checked={includeBlocks}
                            disabled={includeBlocksDisabled}
                            onChange={event => { void toggleSearchBlocks(event.target.checked); }}
                          />
                          <span>{t(option.labelKey)}</span>
                        </label>
                      );
                    }
                    return (
                      <PendingCheckbox
                        key={option.id}
                        id={`option-${option.id}`}
                        labelKey={option.labelKey}
                        hintKey={option.hintKey}
                      />
                    );
                  })}
                </div>
                <p className="find-replace__note">{t('find_replace.search_options.pending')}</p>
              </fieldset>
              <fieldset className="find-replace__group">
                <legend>{t('find_replace.text_types')}</legend>
                <div className="find-replace__group-rows">
                  {FIND_TEXT_TYPES.map(item => (
                    <PendingCheckbox
                      key={item.id}
                      id={`text-type-${item.id}`}
                      labelKey={item.labelKey}
                    />
                  ))}
                </div>
                <p className="find-replace__note">{t('find_replace.text_types.pending')}</p>
              </fieldset>
            </div>
            <div className="find-replace__preview-box">
              <span className="find-replace__preview-label">{t('find_replace.preview')}</span>
              {reportLine === null ? (
                <code className="find-replace__preview">{t('find_replace.preview_empty')}</code>
              ) : (
                <>
                  <code className="find-replace__preview">
                    {t('find_replace.preview_find', { command: reportLine })}
                  </code>
                  {replaceLine !== null ? (
                    <code className="find-replace__preview">
                      {t('find_replace.preview_replace', { command: replaceLine })}
                    </code>
                  ) : null}
                </>
              )}
            </div>
          </div>
        </form>
      </section>
    </div>,
    document.body,
  );
}
