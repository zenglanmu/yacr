// The Options dialog's shape: the tab rail, the settings grid and the plugin
// list styles. Shared metrics come from the dialog module.
import type { CSSProperties } from 'react';
import { DIALOG_INSET } from './popup-layout-dialog.ts';

// --- Options dialog -------------------------------------------------------
// AutoCAD's Options shape: a left tab rail and one content column, both inside
// the same card, header and footer rhythm as the other dialogs. The card size
// is UI-owned ([`POPUP_CARD_SIZE`]); these constants are the dialog's own
// content arithmetic.
//
// Arithmetic for a 720px window: 156px rail + 1px rule + 2 x 16px inset leaves
// 531px of content; the 148px label column plus a 12px gap leaves 371px for the
// control column, which fits the longest unit row and a `#rrggbb` field at 12px
// mono without horizontal scrolling.
export const OPTIONS_WIDTH = 720;
export const OPTIONS_HEIGHT = 560;
export const OPTIONS_RAIL_WIDTH = 156;

/** Body: the rail and the content column sit side by side, no outer padding. */
export const OPTIONS_BODY: CSSProperties = Object.freeze({
  flex: '1 1 auto',
  minHeight: 0,
  minWidth: 0,
  display: 'flex',
  overflow: 'hidden',
});

/** The tab rail: a fixed column on the deepest chrome surface. */
export const OPTIONS_RAIL: CSSProperties = Object.freeze({
  flex: '0 0 auto',
  width: OPTIONS_RAIL_WIDTH,
  minWidth: 0,
  minHeight: 0,
  display: 'flex',
  flexDirection: 'column',
  gap: 2,
  padding: '12px 8px',
  overflow: 'auto',
  background: 'var(--chrome-3)',
  borderRight: '1px solid var(--line-soft)',
});

/** One rail tab. Shape comes from `.ui-button` (hover + focus-visible); this
 * only makes it a full-width, left-aligned rail entry. */
export const OPTIONS_TAB: CSSProperties = Object.freeze({
  width: '100%',
  minWidth: 0,
  height: 28,
  justifyContent: 'flex-start',
  gap: 8,
  padding: '0 9px',
});

/** The selected tab: raised to the card surface plus a 2px accent edge. */
export const OPTIONS_TAB_ACTIVE: CSSProperties = Object.freeze({
  background: 'var(--chrome-2)',
  color: 'var(--text)',
  boxShadow: 'inset 2px 0 0 var(--accent)',
});

/** The content column: same 16px edge as the header and the footer actions. */
export const OPTIONS_CONTENT: CSSProperties = Object.freeze({
  flex: '1 1 auto',
  minWidth: 0,
  minHeight: 0,
  overflow: 'auto',
  overscrollBehavior: 'contain',
  display: 'flex',
  flexDirection: 'column',
  padding: `16px ${DIALOG_INSET}px 18px`,
});

/** One settings row: label column, control column, help under the control. */
export const OPTIONS_ROW: CSSProperties = Object.freeze({
  display: 'grid',
  // A label column that stays readable on a narrow desktop dialog without
  // squeezing the control column into an unusable sliver.
  gridTemplateColumns: 'minmax(120px, 28%) minmax(0, 1fr)',
  alignItems: 'start',
  gap: '3px 12px',
  minWidth: 0,
  padding: '9px 0',
});

/** Hairline between rows: `--line`, not `--line-soft`, so it stays a whisper. */
export const OPTIONS_ROW_RULE: CSSProperties = Object.freeze({ borderTop: '1px solid var(--line)' });

export const OPTIONS_LABEL: CSSProperties = Object.freeze({
  display: 'flex',
  alignItems: 'center',
  minWidth: 0,
  minHeight: 24,
  fontSize: 12,
  lineHeight: 1.3,
  overflowWrap: 'anywhere',
  color: 'var(--text)',
});

export const OPTIONS_LABEL_INVALID: CSSProperties = Object.freeze({ color: 'var(--danger)' });

/** Help copy uses `--text-dim`, the token the rest of the app uses for secondary
 * text (6.9:1 on the card), not the weaker muted step. */
export const OPTIONS_HELP: CSSProperties = Object.freeze({
  margin: 0,
  minWidth: 0,
  fontSize: 11,
  lineHeight: 1.45,
  overflowWrap: 'anywhere',
  color: 'var(--text-dim)',
});

export const OPTIONS_HELP_INVALID: CSSProperties = Object.freeze({ color: 'var(--danger)' });

/** One line control: field surface, mono 12px (values are machine-shaped). */
export const OPTIONS_FIELD: CSSProperties = Object.freeze({
  height: 24,
  padding: '0 8px',
  minWidth: 0,
  background: 'var(--field)',
  color: 'var(--text)',
  border: '1px solid var(--line-soft)',
  borderRadius: 'var(--radius)',
  fontFamily: 'var(--font-mono)',
  fontSize: 12,
});

/** Visible focus ring (inside the border box, no layout shift). */
export const OPTIONS_FIELD_FOCUS: CSSProperties = Object.freeze({
  borderColor: 'var(--focus)',
  boxShadow: 'inset 0 0 0 1px var(--focus)',
  outline: 'none',
});

/** A value the client already knows the server will refuse. */
export const OPTIONS_FIELD_INVALID: CSSProperties = Object.freeze({ borderColor: 'var(--danger)' });

/** Control row: the editor, its unit suffix and (for colours) the swatch. */
export const OPTIONS_CONTROL: CSSProperties = Object.freeze({
  display: 'flex',
  alignItems: 'center',
  flexWrap: 'wrap',
  gap: 8,
  minWidth: 0,
});

export const OPTIONS_UNIT: CSSProperties = Object.freeze({
  flex: '0 0 auto',
  fontSize: 11,
  color: 'var(--text-muted)',
  fontVariantNumeric: 'tabular-nums',
});

export const OPTIONS_SWATCH: CSSProperties = Object.freeze({
  flex: '0 0 auto',
  width: 22,
  height: 22,
  borderRadius: 2,
  border: '1px solid var(--line-soft)',
  background: 'var(--field)',
});

/** The read-only fonts directory: a field-shaped well, not an editable box. */
export const OPTIONS_WELL: CSSProperties = Object.freeze({
  ...OPTIONS_FIELD,
  display: 'flex',
  alignItems: 'center',
  overflow: 'hidden',
  whiteSpace: 'nowrap',
  textOverflow: 'ellipsis',
  color: 'var(--text-dim)',
});

export const OPTIONS_BADGE: CSSProperties = Object.freeze({
  flex: '0 0 auto',
  display: 'inline-flex',
  alignItems: 'center',
  height: 18,
  padding: '0 6px',
  border: '1px solid var(--line-soft)',
  borderRadius: 999,
  fontSize: 10.5,
  letterSpacing: '.2px',
  color: 'var(--text-muted)',
});

export const OPTIONS_CHECKBOX: CSSProperties = Object.freeze({
  width: 14,
  height: 14,
  margin: 0,
  accentColor: 'var(--accent)',
});

/** Footer staging note (left of the button row), ellipsized like the editors'. */
export const OPTIONS_FOOT_NOTE: CSSProperties = Object.freeze({
  margin: '0 auto 0 0',
  minWidth: 0,
  overflow: 'hidden',
  textOverflow: 'ellipsis',
  whiteSpace: 'nowrap',
  fontSize: 11,
  color: 'var(--text-dim)',
});

/**
 * The footer refusal band. Unlike the staging note it must be readable in full,
 * so it wraps to two lines at most instead of ellipsizing the one sentence that
 * explains what the host refused.
 */
export const OPTIONS_FOOT_ERROR: CSSProperties = Object.freeze({
  margin: '0 auto 0 0',
  minWidth: 0,
  maxWidth: '52ch',
  fontSize: 11,
  lineHeight: 1.45,
  overflowWrap: 'anywhere',
  color: 'var(--danger)',
});

/** The centred loading / load-failure block. */
export const OPTIONS_STATE: CSSProperties = Object.freeze({
  margin: 'auto',
  display: 'flex',
  flexDirection: 'column',
  alignItems: 'center',
  gap: 10,
  minWidth: 0,
  maxWidth: '46ch',
  textAlign: 'center',
});

// --- Plugins tab ----------------------------------------------------------
// The Plugins tab is a list, not the settings grid: the 148px label column has
// nothing to name, so every row spends the whole 499px content width on the
// plugin's identity and its own actions. The state pill is the only right-aligned
// element on the first line, which makes active / restart-required / invalid read
// as one column down the list.
//
// Rows keep a 2-line shape (name + identity; actions) at 12/10.5px. A 560px card
// leaves ~420px above the footer, enough for four plugins plus the install strip
// and the last-pass block without scrolling; beyond that the content column's own
// `overflow: auto` takes over.

/** One section's uppercase caption ("Active decoder", "Last vendor pass"). */
export const OPTIONS_SECTION_LABEL: CSSProperties = Object.freeze({
  margin: 0,
  fontSize: 10.5,
  letterSpacing: '.5px',
  textTransform: 'uppercase',
  color: 'var(--text-muted)',
});

/** The plugin rows: one sheet, hairline between rows, no per-row boxes. */
export const OPTIONS_PLUGIN_LIST: CSSProperties = Object.freeze({
  margin: 0,
  padding: 0,
  listStyle: 'none',
  border: '1px solid var(--line-soft)',
  borderRadius: 'var(--radius)',
  overflow: 'hidden',
});

/** One row: radio, identity block, actions. */
export const OPTIONS_PLUGIN_ROW: CSSProperties = Object.freeze({
  display: 'grid',
  gridTemplateColumns: 'auto minmax(0, 1fr) auto',
  alignItems: 'start',
  gap: '0 9px',
  padding: '8px 10px',
});

/** Hairline between rows (never before the first). */
export const OPTIONS_PLUGIN_ROW_RULE: CSSProperties = Object.freeze({
  borderTop: '1px solid var(--line)',
});

export const OPTIONS_PLUGIN_NAME: CSSProperties = Object.freeze({
  display: 'flex',
  alignItems: 'center',
  gap: 6,
  minWidth: 0,
  minHeight: 18,
  fontSize: 12,
  lineHeight: 1.35,
  color: 'var(--text)',
});

/** The name is the radio's label; it ellipsizes rather than widening the row. */
export const OPTIONS_PLUGIN_NAME_TEXT: CSSProperties = Object.freeze({
  overflow: 'hidden',
  textOverflow: 'ellipsis',
  whiteSpace: 'nowrap',
  cursor: 'pointer',
});

/** Identity line: mono, quiet, one wrapping run of `id · version · ABI`. */
export const OPTIONS_PLUGIN_META: CSSProperties = Object.freeze({
  display: 'flex',
  flexWrap: 'wrap',
  gap: '0 10px',
  minWidth: 0,
  fontFamily: 'var(--font-mono)',
  fontSize: 10.5,
  lineHeight: 1.45,
  color: 'var(--text-muted)',
});

/** The value half of one identity pair, one step brighter than its label. */
export const OPTIONS_PLUGIN_META_VALUE: CSSProperties = Object.freeze({
  color: 'var(--text-dim)',
  overflowWrap: 'anywhere',
});

export const OPTIONS_PLUGIN_ACTIONS: CSSProperties = Object.freeze({
  display: 'flex',
  flexDirection: 'column',
  alignItems: 'flex-end',
  gap: 4,
  paddingTop: 1,
});

export const OPTIONS_PLUGIN_BUTTONS: CSSProperties = Object.freeze({
  display: 'flex',
  alignItems: 'center',
  gap: 4,
});

/** A state pill: the shared badge shape, tinted per state (see the variants). */
export const OPTIONS_PILL: CSSProperties = Object.freeze({
  display: 'inline-flex',
  alignItems: 'center',
  height: 18,
  padding: '0 6px',
  border: '1px solid var(--line-soft)',
  borderRadius: 999,
  fontSize: 10.5,
  letterSpacing: '.2px',
  whiteSpace: 'nowrap',
  color: 'var(--text-muted)',
});

export const OPTIONS_PILL_ACTIVE: CSSProperties = Object.freeze({
  color: 'var(--ok)',
  borderColor: 'var(--ok)',
});

export const OPTIONS_PILL_PENDING: CSSProperties = Object.freeze({
  color: 'var(--accent-text)',
  borderColor: 'var(--accent-text)',
});

export const OPTIONS_PILL_INVALID: CSSProperties = Object.freeze({
  color: 'var(--danger)',
  borderColor: 'var(--danger)',
});

/** The persistent restart banner: an accent edge, never a red error. */
export const OPTIONS_BANNER: CSSProperties = Object.freeze({
  display: 'flex',
  alignItems: 'flex-start',
  gap: 8,
  padding: '8px 10px',
  background: 'var(--field)',
  border: '1px solid var(--line-soft)',
  borderLeft: '2px solid var(--accent)',
  borderRadius: 'var(--radius)',
});

export const OPTIONS_BANNER_TEXT: CSSProperties = Object.freeze({
  margin: 0,
  fontSize: 11,
  lineHeight: 1.45,
  color: 'var(--text-dim)',
});

/** An inline confirmation (install, uninstall): one sentence, then the buttons. */
export const OPTIONS_CONFIRM: CSSProperties = Object.freeze({
  display: 'flex',
  alignItems: 'center',
  flexWrap: 'wrap',
  gap: 8,
  marginTop: 6,
  padding: '7px 8px',
  border: '1px solid var(--line-soft)',
  borderRadius: 'var(--radius)',
  background: 'var(--field)',
});

export const OPTIONS_CONFIRM_TEXT: CSSProperties = Object.freeze({
  margin: 0,
  flex: '1 1 180px',
  minWidth: 0,
  fontSize: 11,
  lineHeight: 1.45,
  color: 'var(--text-dim)',
});

/** The last-pass block: monospace because every line can be a machine message. */
export const OPTIONS_DIAGNOSTICS: CSSProperties = Object.freeze({
  margin: 0,
  padding: '8px 10px',
  border: '1px solid var(--line)',
  borderRadius: 'var(--radius)',
  fontFamily: 'var(--font-mono)',
  fontSize: 10.5,
  lineHeight: 1.5,
  color: 'var(--text-dim)',
  overflowWrap: 'anywhere',
});

export const OPTIONS_DIAGNOSTICS_LIST: CSSProperties = Object.freeze({
  margin: '4px 0 0',
  padding: 0,
  listStyle: 'none',
  display: 'flex',
  flexDirection: 'column',
  gap: 2,
});
