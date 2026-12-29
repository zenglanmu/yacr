// Popup layer contract (ADR 0021 D1/D2, WP3), UI half.
//
// Since WP3 a popup is an in-DOM overlay in the single UI tree. The host owns
// the state (`cad_status.popup`) and the additive `cad_open_popup` payload; this
// suite locks:
//   * the payload parser's rejection rules (tag mismatch/malformed content =>
//     explicit unknown state, never an editor with invented content);
//   * the about/textEdit/options views;
//   * the overlay's persistent chrome (title + close) outside the body
//     boundary, so Close and Escape stay reachable when the body fails;
//   * Escape / Close both go through `cad_close_popup`, and a failed close is
//     reported rather than silently swallowed;
//   * `App` always renders the shell and mounts the overlay from
//     `cad_status.popup`; the shell's global Escape stands down while open;
//   * the File-tab entry is a shell action that asks for `cad_open_popup`;
//   * every popup catalog key is declared once and resolves in both locales.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule, readShellSource } from './helpers.ts';
import {
  aboutVersionText,
  closePopup,
  openPopup,
  POPUP_BLANK,
  POPUP_CLOSE_COMMAND,
  POPUP_KEYS,
  POPUP_KINDS,
  POPUP_OPEN_COMMAND,
  popupPayload,
  popupView,
  textEditPayload,
} from '../src/popup/popup.ts';
import { createTranslator } from '../src/i18n.ts';
import {
  CLOSE_GLYPH_INSET,
  CLOSE_INSET,
  DIALOG_BODY,
  DIALOG_CARD,
  DIALOG_CONTENT,
  DIALOG_FOOT,
  DIALOG_HEAD,
  DIALOG_INSET,
  DIALOG_TITLE,
  HEADER_GLYPH_INSET,
  HEADER_INSET,
  POPUP_CARD_SIZE,
} from '../src/popup/popup-layout.ts';
import { RIBBON_TABS } from '../src/ribbon/ribbon-model.ts';
import { ABOUT_PAYLOAD, EN, RIBBON_LITERAL, TEXT_PAYLOAD, T_EN, T_ZH, ZH, recordingInvoke } from "./implemented-kinds.ts";
