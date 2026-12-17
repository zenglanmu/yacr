// Find and Replace Text: AutoCAD's text-search dialog over the host FIND line.
//
// Builds either `FIND <needle>` (report) or `FIND <needle> => <replacement>`
// (replace in one transaction, empty replacement deletes) and submits it through
// the shared command funnel. The host owns matching, case/block inclusion flags
// (FINDMATCH/FINDINCLUDE) and every refusal; this dialog only refuses client
// shape mistakes (empty needle, `=>` inside the needle, control characters).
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
  findReplaceErrorKey,
  replaceAllCommand,
} from '../search/find-replace.ts';
import type { FindReplaceDraft } from '../search/find-replace.ts';
import './find-replace.css';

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

  return createPortal(
    <div
      className="find-replace__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section className="find-replace" role="dialog" aria-modal="true" aria-labelledby="find-replace-title">
        <header className="find-replace__head">
          <h2 id="find-replace-title"><Icon name="search" size={15} />{t('draw.kind.find')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <form className="find-replace__form" onSubmit={event => { event.preventDefault(); void submit('replace'); }}>
          <div className="find-replace__body">
            <p id="find-replace-hint" className="find-replace__hint">{t('find_replace.hint')}</p>
            <div className="find-replace__row">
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
            <div className="find-replace__row">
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
            {liveError ? <p className="find-replace__error" role="alert">{liveError}</p> : null}
            {reportRefusal ? <p className="find-replace__error" role="alert">{reportRefusal}</p> : null}
            {submitError ? <p className="find-replace__error" role="alert">{submitError}</p> : null}
          </div>
          <footer className="find-replace__footer">
            <Button onClick={onClose}>{t('dialog.options.close')}</Button>
            <Button
              icon="search"
              iconSize={14}
              disabled={busy || reportLine === null || reportRefusal !== null}
              title={reportRefusal ?? undefined}
              onClick={() => { void submit('find'); }}
            >
              {t('find_replace.find_action')}
            </Button>
            <Button
              type="submit"
              variant="solid"
              icon="check"
              iconSize={14}
              disabled={busy || replaceLine === null || replaceRefusal !== null}
              title={replaceRefusal ?? undefined}
            >
              {t('find_replace.replace_action')}
            </Button>
          </footer>
        </form>
      </section>
    </div>,
    document.body,
  );
}
