// The Plugins tab's DOM ids and style constants, split out of
// `OptionsPlugins.tsx` so that file stays under the code-file ceiling. Pure data:
// no component and no behaviour lives here.
import type { CSSProperties } from 'react';
import { OPTIONS_BADGE, OPTIONS_CONFIRM } from '../popup/popup-layout.ts';

/** The one radio group (one decoder at a time). */
export const DECODER_GROUP = 'options-plugin-decoder';

/** The file input is driven by the visible install button. */
export const FILE_INPUT_ID = 'options-plugin-file';

export const INTRO_ID = 'options-plugins-intro';
export const INSTALL_HINT_ID = 'options-plugin-install-hint';
export const INSTALL_FILE_ID = 'options-plugin-install-file';
export const INSTALL_WARNING_ID = 'options-plugin-install-warning';

/** The user-plugin badge is the only accented badge; built-in keeps the neutral one. */
export const USER_BADGE: CSSProperties = Object.freeze({
  ...OPTIONS_BADGE,
  color: 'var(--accent-text)',
  borderColor: 'var(--accent-text)',
});

export const RADIO: CSSProperties = Object.freeze({
  width: 14,
  height: 14,
  margin: '2px 0 0',
  accentColor: 'var(--accent)',
});

/** The install panel: the shared confirmation box, stacked. */
export const INSTALL_PANEL: CSSProperties = Object.freeze({
  ...OPTIONS_CONFIRM,
  marginTop: 0,
  flexDirection: 'column',
  alignItems: 'stretch',
  gap: 8,
});

/** The refusal band: same box, danger edge. */
export const REFUSAL: CSSProperties = Object.freeze({
  ...INSTALL_PANEL,
  borderColor: 'var(--danger)',
});

export const FILE_NAME: CSSProperties = Object.freeze({
  margin: 0,
  fontFamily: 'var(--font-mono)',
  fontSize: 12,
  lineHeight: 1.4,
  color: 'var(--text)',
  overflow: 'hidden',
  textOverflow: 'ellipsis',
  whiteSpace: 'nowrap',
});

/** The title/intro rows of the tab. */
export const ROOT: CSSProperties = Object.freeze({
  display: 'flex',
  flexDirection: 'column',
  gap: 10,
  minWidth: 0,
});

export const INSTALL_ROW: CSSProperties = Object.freeze({
  display: 'flex',
  alignItems: 'center',
  gap: 8,
  flexWrap: 'wrap',
});

export const EMPTY: CSSProperties = Object.freeze({
  margin: 0,
  padding: '10px 12px',
  border: '1px dashed var(--line-soft)',
  borderRadius: 'var(--radius)',
  fontSize: 11,
  lineHeight: 1.5,
  color: 'var(--text-muted)',
  textAlign: 'center',
});

/** The mono line under a diagnostics list ("Plugin scan"). */
export const DIAGNOSTICS_LABEL: CSSProperties = Object.freeze({
  margin: '7px 0 0',
  fontFamily: 'var(--font-ui)',
  fontSize: 10.5,
  letterSpacing: '.4px',
  textTransform: 'uppercase',
  color: 'var(--text-muted)',
});
