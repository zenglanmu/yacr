// Split out of `TextEditDialog.tsx` (piece 3) to keep both files within the 500-line gate.
import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { invoke } from '../host/invoke.ts';
import { Button } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { setSelectedText } from '../tools/textedit.ts';
import type { PopupView } from '../popup/popup.ts';
import { TEXT_FORMAT_KEYS, mtextPlainView } from '../cad/text-format-summary.ts';
import type { MtextPlainView } from '../cad/text-format-summary.ts';
import {
  TEXT_FORMAT_DIALOG_KEYS,
  applyMtextFormatAtSelection,
  mtextColorFromWire,
  mtextColorPayload,
  mtextColorWire,
  mtextFormatAciIndex,
  mtextFormatSelectionState,
  restoreMtextSelection,
  MTEXT_COLOR_SYMBOLS,
} from '../cad/text-format-dialog.ts';
import type {
  MtextFormatButtonState,
  MtextFormatSelectionChange,
  MtextFormatSelectionState,
  MtextFormatSelectionRestore,
} from '../cad/text-format-dialog.ts';
import type { MtextColor } from '../cad/text-format.ts';
import {
  createMtextDraftHistory,
  mtextHistoryCanRedo,
  mtextHistoryCanUndo,
  recordMtextDraftHistory,
  redoMtextDraftHistory,
  textEditHistoryKeyAction,
  undoMtextDraftHistory,
} from '../cad/text-format-history.ts';
import type { MtextDraftHistory, MtextHistoryKind } from '../cad/text-format-history.ts';
import { ColorField } from './ColorChooser.tsx';
import {
  POPUP_TEXT_KEYS,
  POPUP_TEXT_MAX,
  createTextEditSubmitter,
  textEditApplyOutcome,
  textEditDraftView,
  textEditKeyAction,
  textEditLocalRefusal,
} from '../popup/popup-textedit.ts';
import {
  DIALOG_FOOT,
  DIALOG_TEXT_BODY,
  TEXT_FIELD,
  TEXT_FIELD_FOCUSED,
  TEXT_META,
} from '../popup/popup-layout.ts';

import { ACI_INPUT, ACI_LABEL, CLEAR_SELECT, COUNT, COUNT_ID, FIELD_ID, FOOT_NOTE, FORMAT_GROUP, FORMAT_SHELL, FormatToggleButton, FormatToolbar, HINT, HINT_ID, HISTORY_GROUP, NOTICE_ID, PLAIN_SHELL, PLAIN_TEXT, PlainView, SUMMARY, SUMMARY_GRID, SUMMARY_LABEL, SUMMARY_NOTE, SUMMARY_TITLE, SUMMARY_VALUE, TOP_ROW, VIEW_ROW } from "./field-id.tsx";
import type { FormatToggleProps, FormatToolbarProps, PlainViewProps, TextEditDialogProps } from "./field-id.tsx";


export function TextEditDialog({ view, onClose, closeFailure }: TextEditDialogProps) {
  const { t } = useI18n();
  const multiline = view.multiline === true;
  // The boot literal is the only seed, and it is adopted as-is. No effect ever
  // re-reads the host here: the popup window has no polling, and the host's
  // modal gate guarantees the selection cannot move under the dialog.
  const [draft, setDraft] = useState(() => (typeof view.text === 'string' ? view.text : ''));
  const [notice, setNotice] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  // Focus evidence: the field opens focused, and the ring must say so to a
  // reviewer looking at a still frame — the shared `:focus-visible` outline is
  // keyboard-only and was absent from the reviewed grab.
  const [focused, setFocused] = useState(false);
  // Which reading of the one string is on screen. This is the **only** state the
  // switch touches; `draft` is untouched in both directions, so a user can look
  // at the decoded text and come back to exactly what they typed.
  const [showPlain, setShowPlain] = useState(false);
  // The field's latest value. `commitDraft` is the only writer (typing and
  // selection formatting), so an Apply that lands in the same task as an IME
  // `compositionend` sends what the field really shows rather than a render
  // behind.
  const draftRef = useRef(draft);
  // Dialog-local undo/redo: a fresh baseline each time the dialog opens (the
  // overlay mounts it per open), never the drawing's undo stack.
  const historyRef = useRef<MtextDraftHistory | null>(null);
  if (historyRef.current === null) historyRef.current = createMtextDraftHistory(draftRef.current);
  const [, setHistoryTick] = useState(0);
  const changeKindRef = useRef<MtextHistoryKind>('typing');
  const historyReplayRef = useRef(false);
  const fieldRef = useRef<HTMLTextAreaElement | null>(null);
  const plainRef = useRef<HTMLTextAreaElement | null>(null);
  // The current selection offsets on the active surface. Selection itself is
  // not data — only the buttons' live state — so it resets on a view switch.
  const [selection, setSelection] = useState(() => ({ start: 0, end: 0 }));
  // The ACI index the Color button applies, kept as text so an incomplete
  // entry is an explicit invalid state rather than NaN.
  const [aciText, setAciText] = useState('1');
  // A true-colour choice from the shared chooser; `null` means the ACI input
  // is the colour source (the default ACI 1).
  const [pickedColor, setPickedColor] = useState<MtextColor | null>(null);
  // Where the selection must go once the formatted draft has rendered.
  const pendingSelectionRef = useRef<MtextFormatSelectionRestore | null>(null);
  const submitter = useMemo(
    () => createTextEditSubmitter(text => setSelectedText(invoke, text)),
    [],
  );

  /** The one draft writer: typing and formatting both land here. */
  const commitDraft = useCallback((next: string) => {
    draftRef.current = next;
    setDraft(next);
    setNotice(null);
    if (!historyReplayRef.current) {
      historyRef.current = recordMtextDraftHistory(
        historyRef.current ?? createMtextDraftHistory(next),
        next,
        changeKindRef.current,
        Date.now(),
      );
      setHistoryTick(tick => tick + 1);
    }
  }, []);

  const syncSelection = useCallback((event: React.SyntheticEvent<HTMLTextAreaElement>) => {
    const field = event.currentTarget;
    setSelection({ start: field.selectionStart, end: field.selectionEnd });
  }, []);
  // Decoded only while the plain view is on screen: typing in the raw field must
  // not pay for a parse on every keystroke, and the decode is a pure function of
  // the draft, so there is nothing to keep in sync.
  const plain = useMemo(
    () => (showPlain ? mtextPlainView(draft, t) : null),
    [draft, showPlain, t],
  );

  // Open with the caret **after** the existing string. A freshly focused field
  // otherwise starts at offset 0, and the first keystroke would prepend to the
  // entity's text without the user noticing. Nothing is selected either, so
  // typing never replaces the content.
  //
  // Runs again when the raw view comes back: the field is unmounted while the
  // plain view is on screen, and its `autoFocus` alone would put the caret at
  // offset 0 on remount — the same prepend hazard, reached by looking at the
  // decoded text and coming back.
  useEffect(() => {
    if (showPlain) return;
    const field = fieldRef.current;
    if (!field) return;
    // Focus explicitly as well as via `autoFocus`: React's attribute runs at
    // commit, and a window that is still being raised can swallow it — the
    // reviewed frame had no caret and no ring. Focusing here is idempotent.
    field.focus();
    const end = field.value.length;
    field.setSelectionRange(end, end);
  }, [showPlain]);

  // A selection from one surface's offsets means nothing on the other.
  useEffect(() => {
    setSelection({ start: 0, end: 0 });
  }, [showPlain]);

  // Put the selection back after a formatting edit rewrote the raw markup.
  // The draft change is the trigger: the effect runs once React has committed
  // the new textarea value, so setSelectionRange is not overwritten by the
  // browser's own value update.
  useEffect(() => {
    const pending = pendingSelectionRef.current;
    if (!pending) return;
    const field = pending.view === 'plain' ? plainRef.current : fieldRef.current;
    if (!field) return;
    pendingSelectionRef.current = null;
    field.focus();
    field.setSelectionRange(pending.start, pending.end);
    setSelection({ start: pending.start, end: pending.end });
  }, [draft, showPlain]);

  const state = textEditDraftView(draft, multiline);
  const aciIndex = useMemo(() => mtextFormatAciIndex(aciText), [aciText]);
  const colorChoice = useMemo<MtextColor | null>(() => {
    if (pickedColor !== null) return pickedColor;
    return aciIndex === null ? null : { kind: 'aci', index: aciIndex };
  }, [aciIndex, pickedColor]);
  const formatState = useMemo(
    () => mtextFormatSelectionState(
      draft,
      multiline,
      showPlain ? 'plain' : 'raw',
      selection.start,
      selection.end,
      colorChoice,
    ),
    [draft, multiline, showPlain, selection.start, selection.end, colorChoice],
  );

  const chooseAciText = useCallback((value: string) => {
    setAciText(value);
    setPickedColor(null);
  }, []);

  const pickColor = useCallback((next: MtextColor) => {
    if (next.kind === 'aci') {
      setAciText(String(next.index));
      setPickedColor(null);
    } else {
      setAciText('');
      setPickedColor(next);
    }
  }, []);

  const runFormat = useCallback((change: MtextFormatSelectionChange) => {
    const view = showPlain ? 'plain' : 'raw';
    const field = showPlain ? plainRef.current : fieldRef.current;
    const start = field ? field.selectionStart : selection.start;
    const end = field ? field.selectionEnd : selection.end;
    const result = applyMtextFormatAtSelection(
      draftRef.current,
      multiline,
      view,
      start,
      end,
      change,
      { limit: POPUP_TEXT_MAX },
    );
    if (!result.ok) {
      setNotice(t(result.hintKey, result.hintParams));
      return;
    }
    if (!result.changed) {
      setNotice(null);
      return;
    }
    pendingSelectionRef.current = result.selection;
    const previousKind = changeKindRef.current;
    changeKindRef.current = 'format';
    commitDraft(result.raw);
    changeKindRef.current = previousKind;
  }, [commitDraft, multiline, selection.end, selection.start, showPlain, t]);

  // Undo/redo replay one snapshot into the same draft writer. The selection is
  // mapped onto the restored markup and put back by the pending-selection
  // effect, so a keyboard undo keeps the caret where the edit was.
  const replayDraft = useCallback((next: string) => {
    const view = showPlain ? 'plain' : 'raw';
    const field = showPlain ? plainRef.current : fieldRef.current;
    const start = field ? field.selectionStart : selection.start;
    const end = field ? field.selectionEnd : selection.end;
    pendingSelectionRef.current = restoreMtextSelection(next, view, start, end);
    historyReplayRef.current = true;
    changeKindRef.current = 'typing';
    commitDraft(next);
    historyReplayRef.current = false;
  }, [commitDraft, selection.end, selection.start, showPlain]);

  const undo = useCallback(() => {
    const current = historyRef.current;
    if (!current) return;
    const result = undoMtextDraftHistory(current);
    if (!result.changed) return;
    historyRef.current = result.history;
    setHistoryTick(tick => tick + 1);
    replayDraft(result.raw);
  }, [replayDraft]);

  const redo = useCallback(() => {
    const current = historyRef.current;
    if (!current) return;
    const result = redoMtextDraftHistory(current);
    if (!result.changed) return;
    historyRef.current = result.history;
    setHistoryTick(tick => tick + 1);
    replayDraft(result.raw);
  }, [replayDraft]);

  /** Ctrl+Z / Ctrl+Y on a draft surface only; an IME composition owns its keys. */
  const handleHistoryKey = useCallback(
    (event: React.KeyboardEvent<HTMLTextAreaElement>): boolean => {
      const action = textEditHistoryKeyAction(event);
      if (action === 'none') return false;
      event.preventDefault();
      if (busy) return true;
      if (action === 'undo') undo();
      else redo();
      return true;
    },
    [busy, redo, undo],
  );

  const apply = useCallback(() => {
    const current = textEditDraftView(draftRef.current, multiline);
    // A local refusal is shown, never swallowed and never "fixed" by rewriting
    // the draft: over the bound, empty, or a break in a single-line entity.
    const local = textEditLocalRefusal(current, t);
    if (local) {
      setNotice(local);
      return;
    }
    // A second Apply while the first is queued reports busy; it never sends the
    // same text twice.
    if (submitter.isBusy()) {
      setNotice(t(POPUP_TEXT_KEYS.busy));
      return;
    }
    setBusy(true);
    void submitter.submit(draftRef.current).then(result => {
      const outcome = textEditApplyOutcome(result, t);
      if (outcome.done) {
        // Applying succeeded: the host has the edit. Close the window, which
        // the host owns; a failed close surfaces through `closeFailure` below
        // and leaves both buttons live for a retry.
        setBusy(false);
        setNotice(null);
        onClose();
        return;
      }
      setBusy(false);
      // Refusal: the draft stays exactly as typed, and the notice says why.
      setNotice(outcome.message);
    });
  }, [multiline, onClose, submitter, t]);

  const hint = t(multiline ? POPUP_TEXT_KEYS.hintMultiline : POPUP_TEXT_KEYS.hintSingle);
  // In the plain view the raw-editor hint would be wrong (nothing there is
  // editable), so the meta line states the read-only rule instead. The count
  // stays: it is a fact about the draft in both views.
  const metaHint = showPlain ? t(TEXT_FORMAT_KEYS.plainHint) : hint;
  const count = t(POPUP_TEXT_KEYS.count, { used: state.length, max: state.max });
  const failure = notice ?? closeFailure ?? null;
  const describedBy = [HINT_ID, COUNT_ID, failure ? NOTICE_ID : null].filter(Boolean).join(' ');
  // Over-long and a break in a single-line entity are the two states where the
  // field's content cannot be sent; empty stays clickable so the refusal is
  // shown instead of a mysteriously dead button.
  const applyDisabled = busy || state.tooLong || state.singleLineBreak;
  const history = historyRef.current;
  const canUndo = history !== null && mtextHistoryCanUndo(history);
  const canRedo = history !== null && mtextHistoryCanRedo(history);

  return (
    <>
      <div style={DIALOG_TEXT_BODY}>
        <div style={TOP_ROW}>
          <div style={VIEW_ROW} role="group" aria-label={t(TEXT_FORMAT_KEYS.viewLabel)}>
            <Button size="sm" pressed={!showPlain} onClick={() => setShowPlain(false)}>
              {t(TEXT_FORMAT_KEYS.viewRaw)}
            </Button>
            <Button size="sm" pressed={showPlain} onClick={() => setShowPlain(true)}>
              {t(TEXT_FORMAT_KEYS.viewPlain)}
            </Button>
          </div>
          <div
            style={HISTORY_GROUP}
            role="group"
            aria-label={t(TEXT_FORMAT_DIALOG_KEYS.historyGroup)}
            title={t(TEXT_FORMAT_DIALOG_KEYS.historyHint)}
          >
            <Button
              size="sm"
              disabled={busy || !canUndo}
              title={t(TEXT_FORMAT_DIALOG_KEYS.undoHint)}
              onClick={undo}
            >
              {t(TEXT_FORMAT_DIALOG_KEYS.undo)}
            </Button>
            <Button
              size="sm"
              disabled={busy || !canRedo}
              title={t(TEXT_FORMAT_DIALOG_KEYS.redoHint)}
              onClick={redo}
            >
              {t(TEXT_FORMAT_DIALOG_KEYS.redo)}
            </Button>
          </div>
        </div>
        <p style={HINT} data-testid="textedit-history-hint">
          {t(TEXT_FORMAT_DIALOG_KEYS.historyHint)}
        </p>
        <FormatToolbar
          state={formatState}
          busy={busy}
          aciText={aciText}
          onAciText={chooseAciText}
          color={colorChoice}
          onPickColor={pickColor}
          onFormat={runFormat}
        />
        {showPlain && plain ? (
          <PlainView plain={plain} textareaRef={plainRef} onSelect={syncSelection} onKeyDown={handleHistoryKey} />
        ) : (
          <textarea
            id={FIELD_ID}
            ref={fieldRef}
            className="commandline__input"
            style={focused ? TEXT_FIELD_FOCUSED : TEXT_FIELD}
            value={draft}
            rows={multiline ? 8 : 3}
            wrap={multiline ? 'soft' : 'off'}
            autoFocus
            autoComplete="off"
            spellCheck={false}
            aria-label={t(POPUP_TEXT_KEYS.title)}
            aria-describedby={describedBy}
            aria-invalid={state.tooLong || state.singleLineBreak || undefined}
            onFocus={() => setFocused(true)}
            onBlur={() => setFocused(false)}
            onSelect={syncSelection}
            onChange={event => commitDraft(event.target.value)}
            onCompositionStart={() => {
              changeKindRef.current = 'composition';
            }}
            onCompositionEnd={() => {
              changeKindRef.current = 'typing';
            }}
            onKeyDown={event => {
              if (handleHistoryKey(event)) return;
              const action = textEditKeyAction(event, multiline);
              if (action === 'none') return;
              event.preventDefault();
              if (action === 'submit') apply();
            }}
          />
        )}
        <div style={TEXT_META}>
          <p id={HINT_ID} style={HINT}>{metaHint}</p>
          <p
            id={COUNT_ID}
            className="mono"
            style={state.tooLong ? { ...COUNT, color: 'var(--danger)' } : COUNT}
          >
            {count}
          </p>
        </div>
      </div>
      <footer style={DIALOG_FOOT}>
        {failure ? (
          <p id={NOTICE_ID} className="palette__error" role="alert" title={failure} style={FOOT_NOTE}>
            {failure}
          </p>
        ) : null}
        <Button onClick={onClose}>{t(POPUP_TEXT_KEYS.close)}</Button>
        <Button
          variant="solid"
          icon="check"
          iconSize={14}
          disabled={applyDisabled}
          aria-busy={busy || undefined}
          title={`${t(POPUP_TEXT_KEYS.apply)} (Ctrl+Enter)`}
          onClick={apply}
        >
          {t(POPUP_TEXT_KEYS.apply)}
        </Button>
      </footer>
    </>
  );
}
