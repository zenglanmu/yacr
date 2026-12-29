// Split out of `TextEditDialog.tsx` (piece 2) to keep both files within the 500-line gate.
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
export { ACI_INPUT, ACI_LABEL, CLEAR_SELECT, COUNT, COUNT_ID, FIELD_ID, FOOT_NOTE, FORMAT_GROUP, FORMAT_SHELL, FormatToggleButton, FormatToolbar, HINT, HINT_ID, HISTORY_GROUP, NOTICE_ID, PLAIN_SHELL, PLAIN_TEXT, PlainView, SUMMARY, SUMMARY_GRID, SUMMARY_LABEL, SUMMARY_NOTE, SUMMARY_TITLE, SUMMARY_VALUE, TOP_ROW, VIEW_ROW };
export type { FormatToggleProps, FormatToolbarProps, PlainViewProps, TextEditDialogProps };
