// Find and Replace dialog over the host FIND line.
//
// Layout follows the Find and Replace dialog: Find what / Find where on
// the first row, Replace with below, List results, then the button row with the
// advanced-options expander on the left, and the Search Options / Text Types
// groups underneath.
//
// Builds either `FIND <needle>` (report) or `FIND <needle> => <replacement>`
// (replace in one transaction, empty replacement deletes) and submits it through
// the shared command funnel. The host owns matching, case/block inclusion flags
// (FINDMATCH/FINDINCLUDE) and every refusal; this dialog only refuses client
// shape mistakes (empty needle, `=>` inside the needle, control characters).
//
// Of the Search Options only `Match case` (FINDMATCH) and `Search blocks`
// (FINDINCLUDE) are modelled; both read their checked state from
// `cad_status.findOptions` and send the real toggle command (the next status
// echo is authoritative — no local mirror). Every other control in the dialog is
// not modelled by this host and is rendered disabled with a short neutral title.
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
  findReplaceReplacementErrorKey,
  replaceAllCommand,
} from '../search/find-replace.ts';
import type { FindReplaceDraft } from '../search/find-replace.ts';
import './find-replace.css';

/** One checkbox row of the Search Options group. */
export interface FindOptionRow {
  readonly id: string;
  readonly labelKey: string;
  /** The real host toggle command, or `null` when the option is unmodelled. */
  readonly command: 'FINDMATCH' | 'FINDINCLUDE' | null;
  readonly hintKey: string;
}

/**
 * The Search Options order (eight rows). Only `Match case` (row 1) and
 * `Search blocks` (row 5) are modelled; the other six stay disabled with a
 * short neutral title.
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

/** The Text Types order (six rows, all disabled). */
export const FIND_TEXT_TYPES: readonly FindTextTypeRow[] = Object.freeze([
  { id: 'block_attribute', labelKey: 'find_replace.text_type.block_attribute' },
  { id: 'dimension_leader', labelKey: 'find_replace.text_type.dimension_leader' },
  { id: 'single_multiline', labelKey: 'find_replace.text_type.single_multiline' },
  { id: 'table_text', labelKey: 'find_replace.text_type.table_text' },
  { id: 'hyperlink_description', labelKey: 'find_replace.text_type.hyperlink_description' },
  { id: 'hyperlink', labelKey: 'find_replace.text_type.hyperlink' },
]);

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

/** Enter submits; an IME composition Enter confirms its candidate instead. */
function isSubmitEnter(event: React.KeyboardEvent<HTMLInputElement>): boolean {
  return event.key === 'Enter'
    && !event.nativeEvent.isComposing
    && event.nativeEvent.keyCode !== 229
    && !event.repeat;
}

/** A disabled, unmodelled checkbox: disabled input and a short neutral title. */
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
  const dialogRef = useRef<HTMLElement | null>(null);
  const busyRef = useRef(false);
  const [draft, setDraft] = useState<FindReplaceDraft>(DEFAULT_FIND_REPLACE_DRAFT);
  const [busy, setBusy] = useState(false);
  const [submitError, setSubmitError] = useState<string | null>(null);
  const [optionsOpen, setOptionsOpen] = useState(true);

  // Initial focus on the first field; restore whatever had focus when the
  // dialog closes.
  useEffect(() => {
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    (needleRef.current ?? dialogRef.current)?.focus?.({ preventScroll: true });
    return () => {
      if (previous && document.contains(previous)) {
        try {
          previous.focus({ preventScroll: true });
        } catch {
          // The previous node may have unmounted with its owner.
        }
      }
    };
  }, []);

  // Escape closes the dialog and Tab stays inside it, never a tool behind it:
  // capture phase stops the shell's own Escape branch for the same press. An
  // IME owns its Escape.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        onClose();
        return;
      }
      if (event.key !== 'Tab') return;
      const node = dialogRef.current;
      if (!node) return;
      const focusable = Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))
        .filter(element => element.getClientRects().length > 0);
      if (focusable.length === 0) {
        event.preventDefault();
        event.stopPropagation();
        node.focus();
        return;
      }
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      const active = document.activeElement;
      const inside = active !== null && node.contains(active);
      if (event.shiftKey && (!inside || active === first)) {
        event.preventDefault();
        event.stopPropagation();
        last.focus();
      } else if (!event.shiftKey && (!inside || active === last)) {
        event.preventDefault();
        event.stopPropagation();
        first.focus();
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  const errorKey = findReplaceErrorKey(draft.needle, draft.replacement);
  const needleErrorKey = findReplaceErrorKey(draft.needle);
  const replacementErrorKey = findReplaceReplacementErrorKey(draft.replacement);
  const reportLine = findCommand(draft.needle);
  const replaceLine = replaceAllCommand(draft.needle, draft.replacement);
  const liveError = errorKey === null || errorKey === 'find_replace.needle_required' ? null : t(errorKey);
  const needleInvalid = needleErrorKey === 'find_replace.needle_arrow'
    || needleErrorKey === 'find_replace.control_char';
  const replacementInvalid = replacementErrorKey !== null;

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
  const findTitle = reportRefusal ?? (needleErrorKey !== null ? t(needleErrorKey) : undefined);
  const replaceTitle = replaceRefusal ?? (errorKey !== null ? t(errorKey) : undefined);

  function update(key: keyof FindReplaceDraft, value: string) {
    setDraft(previous => ({ ...previous, [key]: value }));
    setSubmitError(null);
  }

  async function submit(kind: 'find' | 'replace') {
    const line = kind === 'find' ? reportLine : replaceLine;
    const refusal = kind === 'find' ? reportRefusal : replaceRefusal;
    if (line === null || refusal !== null || busy || busyRef.current) return;
    busyRef.current = true;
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
      busyRef.current = false;
      setBusy(false);
    }
  }

  async function toggleMatchCase(next: boolean) {
    // FINDMATCH is a toggle: send it once only when the requested state differs
    // from the host-reported one. No optimistic mirror: cad_status decides.
    if (matchCaseDisabled || busyRef.current || !shell.canCommand('FINDMATCH')) return;
    if (findOptions === null || next === findOptions.matchCase) return;
    busyRef.current = true;
    setBusy(true);
    setSubmitError(null);
    try {
      await shell.submitCommand('FINDMATCH');
    } catch (error) {
      setSubmitError(t('find_replace.toggle_failed', {
        reason: error instanceof Error ? error.message : String(error ?? ''),
      }));
    } finally {
      busyRef.current = false;
      setBusy(false);
    }
  }

  async function toggleSearchBlocks(next: boolean) {
    // FINDINCLUDE is a toggle: same host-echo discipline as Match case.
    if (includeBlocksDisabled || busyRef.current || !shell.canCommand('FINDINCLUDE')) return;
    if (findOptions === null || next === findOptions.includeBlocks) return;
    busyRef.current = true;
    setBusy(true);
    setSubmitError(null);
    try {
      await shell.submitCommand('FINDINCLUDE');
    } catch (error) {
      setSubmitError(t('find_replace.toggle_failed', {
        reason: error instanceof Error ? error.message : String(error ?? ''),
      }));
    } finally {
      busyRef.current = false;
      setBusy(false);
    }
  }

  return createPortal(
    <div
      className="find-replace__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        ref={dialogRef}
        className="find-replace"
        role="dialog"
        aria-modal="true"
        aria-labelledby="find-replace-title"
        aria-busy={busy || undefined}
        tabIndex={-1}
      >
        <header className="find-replace__head">
          <h2 id="find-replace-title" title={t('find_replace.title')}>
            <Icon name="search" size={15} />
            <span className="find-replace__title">{t('find_replace.title')}</span>
          </h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <form className="find-replace__form" onSubmit={event => { event.preventDefault(); void submit('replace'); }}>
          <div className="find-replace__body">
            <div className="find-replace__top">
              <div className="find-replace__fields">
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
                    aria-invalid={needleInvalid || undefined}
                    aria-describedby={liveError ? 'find-replace-error' : undefined}
                    onChange={event => update('needle', event.target.value)}
                    onKeyDown={event => {
                      if (!isSubmitEnter(event)) return;
                      event.preventDefault();
                      void submit('find');
                    }}
                  />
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
                    aria-invalid={replacementInvalid || undefined}
                    aria-describedby={liveError ? 'find-replace-error' : undefined}
                    onChange={event => update('replacement', event.target.value)}
                    onKeyDown={event => {
                      if (!isSubmitEnter(event)) return;
                      event.preventDefault();
                      void submit('replace');
                    }}
                  />
                </div>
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
              </div>
            </div>
            <div className="find-replace__results-row">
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
                />
                <span>{t('find_replace.list_results')}</span>
              </label>
              <span className="find-replace__rule" aria-hidden="true" />
            </div>
            {liveError ? <p id="find-replace-error" className="find-replace__error" role="alert">{liveError}</p> : null}
            {reportRefusal ? <p id="find-replace-refusal" className="find-replace__error" role="alert">{reportRefusal}</p> : null}
            {submitError ? <p id="find-replace-submit-error" className="find-replace__error" role="alert">{submitError}</p> : null}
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
              <span className="find-replace__actions-spacer" />
              <Button
                size="xs"
                type="button"
                disabled
                title={t('find_replace.replace_one.pending')}
              >
                {t('find_replace.replace_one_action')}
              </Button>
              <Button
                size="xs"
                type="submit"
                disabled={busy || replaceLine === null || replaceRefusal !== null}
                title={replaceTitle}
              >
                {t('find_replace.replace_action')}
              </Button>
              <Button
                size="xs"
                type="button"
                disabled={busy || reportLine === null || reportRefusal !== null}
                title={findTitle}
                aria-describedby={reportRefusal ? 'find-replace-refusal' : undefined}
                onClick={() => { void submit('find'); }}
              >
                {t('find_replace.find_action')}
              </Button>
              <Button size="xs" type="button" onClick={onClose}>
                {t('find_replace.done_action')}
              </Button>
              <Button
                size="xs"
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
              </fieldset>
            </div>
          </div>
        </form>
      </section>
    </div>,
    document.body,
  );
}
