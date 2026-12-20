// TextEditDialog: the modal editor for one text entity's raw DXF string
// (ADR 0021 D4). Rendered inside `PopupOverlay` for `kind: 'textEdit'`; the
// overlay chrome owns the title, the close button and Escape.
//
// The payload is the host's: `text` is the entity's stored string **verbatim**
// (MTEXT markup included — `\P`, braces, `\W…;` — because that is what the file
// holds and what the host will write back) and `multiline` says whether the
// source class accepts line breaks. This component never converts between `\n`
// and `\P`: the host owns that mapping, per source class.
//
// **Two views of that one string** (`showPlain`). "Raw markup" is the editor and
// stays exactly what it was: a controlled textarea over the stored string, the
// only surface where the person types. "Plain text" is a read-only selectable
// textarea of the same draft decoded through `cad/text-format.ts` into the text
// the drawing draws, plus a read-only summary of the values the markup declares
// (font, height, colour, decorations, stacks, paragraphs and the codes the host
// reports as not fully applied). Switching views costs the draft nothing — the
// draft is this component's state and the plain view is derived from it.
//
// **Selection formatting.** Bold, Italic, Underline, Overline, Strikethrough,
// Color (ACI or true colour from the shared chooser) and the Clear menu
// (character, paragraph or all formatting) act on the real selection of
// whichever view is active: the plain selection is
// mapped back to raw tokens, and a raw selection is mapped through the same
// source map (`cad/text-format-map.ts`). The result rewrites the draft through
// the one `commitDraft` path (still bounded by the 1024-character limit) and
// keeps the plain text identical; the only host write remains the dialog's
// Apply (`cad_set_selected_text`). No selection, single-line TEXT, malformed
// markup and ranges that cut a control code/escape/stack/opaque token or a
// surrogate pair are refused by name; the buttons stay disabled. The plain
// textarea has no `onChange`: typing and editing remain in Raw markup. Clear
// offers three real scopes: Character removes the six character attributes,
// Paragraph removes supported paragraph-property codes (`\p...;`) from the
// paragraphs the selection touches while keeping unsupported codes opaque, and
// All removes both. Font family, height, width factor, oblique angle, line
// alignment, text and paragraph breaks stay untouched by all three.
//
// **Local edit history.** Typing and formatting both land in one session-local
// Undo/Redo history over the raw draft (content and formatting together). It is
// not the drawing's undo stack: nothing is sent to the host, and closing the
// dialog discards it. Ctrl+Z / Ctrl+Y (and Ctrl+Shift+Z) are handled only on
// the two draft surfaces, never in the ACI field, and an IME composition owns
// every key it reports. An open dialog starts with an empty history; typing
// bursts and an IME composition coalesce, formatting is its own step, and the
// past is bounded.
//
// Keyboard rules (see `textEditKeyAction`), deliberately different per mode:
//
//   * multiline (a source class that stores MTEXT markup) — `Enter` inserts a
//     line break, `Ctrl+Enter` / `Cmd+Enter` applies;
//   * single-line (TEXT) — `Enter` applies, mirroring the command line;
//     `Shift+Enter` inserts nothing, because the host refuses a newline for
//     TEXT and offering one would only earn a refusal after the fact;
//   * an IME composition never submits, in either mode.
//
// Escape and Close live in `PopupOverlay` (one owner for the overlay's one
// accelerator); this file only reports what to close. Neither a host refusal nor
// a failed close may cost the user their draft: the draft is local state, and
// the only path that closes the overlay is a **successful** Apply.
//
// Styling note: `style.css` is not part of this change. The field reuses the
// shared `.commandline__input` tokens and the box metrics come from
// `popup-layout.ts`, next to the other dialogs'.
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

const FIELD_ID = 'cad-textedit-field';
const HINT_ID = 'cad-textedit-hint';
const COUNT_ID = 'cad-textedit-count';
const NOTICE_ID = 'cad-textedit-notice';

const FOOT_NOTE = Object.freeze({
  margin: '0 auto 0 0',
  overflow: 'hidden',
  textOverflow: 'ellipsis',
  whiteSpace: 'nowrap',
});

// `--text-dim`, not `--text-muted`: the pixel review measured the hint's
// anti-aliased core at ~4.0:1 at this size. The stronger secondary token reads
// 6.9:1 against the card (against 5.4:1 for the muted one), so 11px copy clears
// 4.5:1 even after the rasteriser blends it, and it matches the token the rest
// of the app uses for secondary text.
const HINT = Object.freeze({ margin: 0, color: 'var(--text-dim)', fontSize: 11, lineHeight: 1.4 });
const COUNT = Object.freeze({
  margin: 0,
  marginLeft: 'auto',
  color: 'var(--text-dim)',
  lineHeight: 1.4,
  fontVariantNumeric: 'tabular-nums',
  whiteSpace: 'nowrap',
});

// The view switch sits above the field, left-aligned with the body's content
// edge. It is two toggle buttons rather than a tab strip: the two views are one
// string seen two ways, and `aria-pressed` says which reading is on screen
// without implying two panels with their own state.
const VIEW_ROW = Object.freeze({
  display: 'flex',
  gap: 6,
  alignItems: 'center',
  flexWrap: 'wrap',
  minWidth: 0,
});
const TOP_ROW = Object.freeze({
  display: 'flex',
  gap: 6,
  alignItems: 'center',
  flexWrap: 'wrap',
  minWidth: 0,
});
const HISTORY_GROUP = Object.freeze({
  display: 'flex',
  gap: 6,
  alignItems: 'center',
  marginLeft: 'auto',
  minWidth: 0,
});

// The plain view's text box mirrors the field's box (same token, same mono-free
// reading face: this half is prose, not markup) but scrolls instead of growing,
// so the summary under it keeps its place.
const PLAIN_SHELL = Object.freeze({
  flex: '1 1 auto',
  display: 'flex',
  flexDirection: 'column',
  gap: 10,
  minHeight: 0,
  minWidth: 0,
});
const PLAIN_TEXT = Object.freeze({
  flex: '1 1 auto',
  width: '100%',
  boxSizing: 'border-box',
  minHeight: 96,
  maxHeight: 220,
  overflow: 'auto',
  padding: '6px 8px',
  border: '1px solid var(--line-soft)',
  borderRadius: 'var(--radius)',
  background: 'var(--field)',
  color: 'var(--text)',
  fontSize: 12,
  lineHeight: 1.5,
  whiteSpace: 'pre-wrap',
  overflowWrap: 'anywhere',
  resize: 'none',
  fontFamily: 'inherit',
});
const SUMMARY = Object.freeze({
  flex: '0 0 auto',
  display: 'flex',
  flexDirection: 'column',
  gap: 4,
  paddingTop: 8,
  borderTop: '1px solid var(--line-soft)',
});
const SUMMARY_TITLE = Object.freeze({ margin: 0, fontSize: 11, fontWeight: 600 });
const SUMMARY_GRID = Object.freeze({
  margin: 0,
  display: 'grid',
  gridTemplateColumns: 'max-content 1fr',
  columnGap: 10,
  rowGap: 2,
  fontSize: 11,
});
const SUMMARY_LABEL = Object.freeze({ margin: 0 });
const SUMMARY_VALUE = Object.freeze({ margin: 0, overflowWrap: 'anywhere' });
const SUMMARY_NOTE = Object.freeze({ margin: 0, fontSize: 11, lineHeight: 1.4 });
const FORMAT_SHELL = Object.freeze({
  display: 'flex',
  flexDirection: 'column',
  gap: 4,
  minWidth: 0,
});
const FORMAT_GROUP = Object.freeze({
  display: 'flex',
  gap: 6,
  alignItems: 'center',
  flexWrap: 'wrap',
  minWidth: 0,
});
const ACI_LABEL = Object.freeze({ margin: 0, fontSize: 11 });
const ACI_INPUT = Object.freeze({
  width: 56,
  padding: '3px 4px',
  border: '1px solid var(--line-soft)',
  borderRadius: 'var(--radius)',
  background: 'var(--field)',
  color: 'var(--text)',
  fontSize: 12,
});
const CLEAR_SELECT = Object.freeze({
  padding: '3px 4px',
  border: '1px solid var(--line-soft)',
  borderRadius: 'var(--radius)',
  background: 'var(--field)',
  color: 'var(--text)',
  fontSize: 12,
});

/**
 * The read-only half of the dialog.
 *
 * Nothing here types or writes: the textarea only reports its selection, and
 * the draft writer stays `commitDraft`, so the plain view can never become a
 * second editor. `plain.rows` are already translated (see
 * `textFormatSummaryRows`), which keeps this component a renderer and the
 * mapping testable without a renderer.
 */
interface PlainViewProps {
  readonly plain: MtextPlainView;
  readonly textareaRef: React.RefObject<HTMLTextAreaElement | null>;
  readonly onSelect: React.ReactEventHandler<HTMLTextAreaElement>;
  readonly onKeyDown: React.KeyboardEventHandler<HTMLTextAreaElement>;
}

function PlainView({ plain, textareaRef, onSelect, onKeyDown }: PlainViewProps) {
  const { t } = useI18n();
  const text = plain.paragraphs.map(line => line.join('')).join('\n');
  return (
    <div style={PLAIN_SHELL}>
      <textarea
        ref={textareaRef}
        style={PLAIN_TEXT}
        data-testid="textedit-plain"
        aria-label={t(TEXT_FORMAT_KEYS.viewPlain)}
        value={text}
        rows={8}
        readOnly
        autoFocus
        spellCheck={false}
        autoComplete="off"
        onSelect={onSelect}
        onKeyDown={onKeyDown}
      />
      <div style={SUMMARY}>
        <p style={SUMMARY_TITLE}>{t(TEXT_FORMAT_KEYS.summary)}</p>
        <dl style={SUMMARY_GRID}>
          {plain.rows.map(row => (
            <React.Fragment key={row.id}>
              <dt style={SUMMARY_LABEL}>{t(row.labelKey)}</dt>
              <dd style={SUMMARY_VALUE}>{row.value}</dd>
            </React.Fragment>
          ))}
        </dl>
        <p style={SUMMARY_NOTE}>{t(TEXT_FORMAT_KEYS.note)}</p>
      </div>
    </div>
  );
}

interface FormatToggleProps {
  readonly label: string;
  readonly state: MtextFormatButtonState;
  readonly disabled: boolean;
  readonly hint: string;
  readonly onClick: () => void;
}

/**
 * One formatting toggle: a boolean `aria-pressed` for on/off and the ARIA
 * `mixed` state (with a visible "Mixed" tag) when the selection disagrees.
 */
function FormatToggleButton({ label, state, disabled, hint, onClick }: FormatToggleProps) {
  const { t } = useI18n();
  const toggleProps = state === 'mixed'
    ? { 'aria-pressed': 'mixed' as const, className: 'is-mixed' }
    : { pressed: state === 'on' };
  return (
    <Button
      size="sm"
      disabled={disabled}
      title={hint}
      onClick={onClick}
      trailing={state === 'mixed' ? t(TEXT_FORMAT_DIALOG_KEYS.mixed) : undefined}
      {...toggleProps}
    >
      {label}
    </Button>
  );
}

interface FormatToolbarProps {
  readonly state: MtextFormatSelectionState;
  readonly busy: boolean;
  readonly aciText: string;
  readonly onAciText: (value: string) => void;
  readonly color: MtextColor | null;
  readonly onPickColor: (color: MtextColor) => void;
  readonly onFormat: (change: MtextFormatSelectionChange) => void;
}

function FormatToolbar({ state, busy, aciText, onAciText, color, onPickColor, onFormat }: FormatToolbarProps) {
  const { t } = useI18n();
  const disabled = busy || !state.ready;
  const hint = t(state.hintKey, state.hintParams);
  const colorHint = color === null ? t(TEXT_FORMAT_DIALOG_KEYS.blockInvalidColor) : hint;
  return (
    <div style={FORMAT_SHELL}>
      <div style={FORMAT_GROUP} role="group" aria-label={t(TEXT_FORMAT_DIALOG_KEYS.group)}>
        <FormatToggleButton
          label={t(TEXT_FORMAT_DIALOG_KEYS.bold)}
          state={state.states.bold}
          disabled={disabled}
          hint={hint}
          onClick={() => onFormat({ kind: 'toggle-emphasis', attr: 'bold' })}
        />
        <FormatToggleButton
          label={t(TEXT_FORMAT_DIALOG_KEYS.italic)}
          state={state.states.italic}
          disabled={disabled}
          hint={hint}
          onClick={() => onFormat({ kind: 'toggle-emphasis', attr: 'italic' })}
        />
        <FormatToggleButton
          label={t(TEXT_FORMAT_DIALOG_KEYS.underline)}
          state={state.states.underline}
          disabled={disabled}
          hint={hint}
          onClick={() => onFormat({ kind: 'toggle-emphasis', attr: 'underline' })}
        />
        <FormatToggleButton
          label={t(TEXT_FORMAT_DIALOG_KEYS.overline)}
          state={state.states.overline}
          disabled={disabled}
          hint={hint}
          onClick={() => onFormat({ kind: 'toggle-emphasis', attr: 'overline' })}
        />
        <FormatToggleButton
          label={t(TEXT_FORMAT_DIALOG_KEYS.strike)}
          state={state.states.strike}
          disabled={disabled}
          hint={hint}
          onClick={() => onFormat({ kind: 'toggle-emphasis', attr: 'strike' })}
        />
        <FormatToggleButton
          label={t(TEXT_FORMAT_DIALOG_KEYS.color)}
          state={state.states.color}
          disabled={disabled || color === null}
          hint={colorHint}
          onClick={() => {
            if (color === null) return;
            onFormat({ kind: 'toggle-color', color });
          }}
        />
        <ColorField
          value={mtextColorWire(color)}
          label={t(TEXT_FORMAT_DIALOG_KEYS.colorPicker)}
          symbols={MTEXT_COLOR_SYMBOLS}
          custom={mtextColorPayload}
          busy={disabled}
          onPick={picked => {
            const next = mtextColorFromWire(picked);
            if (next) onPickColor(next);
          }}
        >
          <span style={ACI_LABEL}>{t(TEXT_FORMAT_DIALOG_KEYS.aci)}</span>
          <input
            type="number"
            min={0}
            max={256}
            step={1}
            inputMode="numeric"
            style={ACI_INPUT}
            value={aciText}
            aria-label={t(TEXT_FORMAT_DIALOG_KEYS.aciLabel)}
            data-testid="textedit-format-aci"
            onChange={event => onAciText(event.target.value)}
          />
        </ColorField>
        <select
          style={CLEAR_SELECT}
          disabled={disabled}
          value=""
          title={t(TEXT_FORMAT_DIALOG_KEYS.clearHint)}
          aria-label={t(TEXT_FORMAT_DIALOG_KEYS.clear)}
          data-testid="textedit-format-clear"
          onChange={event => {
            const scope = event.currentTarget.value;
            event.currentTarget.value = '';
            if (scope === 'character') onFormat({ kind: 'clear' });
            else if (scope === 'paragraph') onFormat({ kind: 'clear-paragraph' });
            else if (scope === 'all') onFormat({ kind: 'clear-all' });
          }}
        >
          <option value="">{t(TEXT_FORMAT_DIALOG_KEYS.clear)}</option>
          <option value="character">{t(TEXT_FORMAT_DIALOG_KEYS.clearCharacter)}</option>
          <option value="paragraph">{t(TEXT_FORMAT_DIALOG_KEYS.clearParagraph)}</option>
          <option value="all">{t(TEXT_FORMAT_DIALOG_KEYS.clearAll)}</option>
        </select>
      </div>
      <p style={HINT} data-testid="textedit-format-hint">{hint}</p>
    </div>
  );
}

/** The text-edit modal for one entity's raw string, rendered inside the overlay. */
interface TextEditDialogProps {
  readonly view: Extract<PopupView, { kind: 'textEdit' }>;
  readonly onClose: () => void;
  /** A failed close, shown in the footer; empty when there is none. */
  readonly closeFailure: string;
}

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
