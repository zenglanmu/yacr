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
import { ACI_INPUT, ACI_LABEL, CLEAR_SELECT, COUNT, COUNT_ID, FIELD_ID, FOOT_NOTE, FORMAT_GROUP, FORMAT_SHELL, FormatToggleButton, FormatToolbar, HINT, HINT_ID, HISTORY_GROUP, NOTICE_ID, PLAIN_SHELL, PLAIN_TEXT, PlainView, SUMMARY, SUMMARY_GRID, SUMMARY_LABEL, SUMMARY_NOTE, SUMMARY_TITLE, SUMMARY_VALUE, TOP_ROW, VIEW_ROW } from "./field-id.tsx";
import type { FormatToggleProps, FormatToolbarProps, PlainViewProps, TextEditDialogProps } from "./field-id.tsx";
import { TextEditDialog } from "./text-edit.tsx";
export { TextEditDialog } from "./text-edit.tsx";
