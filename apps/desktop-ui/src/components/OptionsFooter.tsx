// The Options dialog's footer, split out of `OptionsDialog.tsx` so that file
// stays under the code-file ceiling: the one failure/note line, then Apply / OK /
// Cancel. Every button is the dialog's own staged-settings action; nothing here
// writes or closes on its own except the Plugins-tab OK that has no draft to send.
import React from 'react';
import { Button } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { OPTIONS_KEYS } from '../options/options.ts';
import {
  DIALOG_FOOT,
  OPTIONS_FOOT_ERROR,
  OPTIONS_FOOT_NOTE,
  OPTIONS_UNIT,
} from '../popup/popup-layout.ts';

export interface OptionsFooterProps {
  /** The one sentence above the buttons, already worded. */
  readonly failure: { readonly code?: string; readonly text: string } | null;
  readonly pluginsTab: boolean;
  readonly dirtyCount: number;
  readonly busy: boolean;
  /** Whether a settings snapshot is loaded and a draft exists. */
  readonly ready: boolean;
  readonly hasLocalErrors: boolean;
  readonly onClose: () => void;
  readonly onApply: () => void;
  readonly onCommit: (after: 'apply' | 'close') => void;
}

export function OptionsFooter({
  failure,
  pluginsTab,
  dirtyCount,
  busy,
  ready,
  hasLocalErrors,
  onClose,
  onApply,
  onCommit,
}: OptionsFooterProps) {
  const { t } = useI18n();
  return (
    <>
  <footer style={DIALOG_FOOT}>
    {failure ? (
      <p
        className="palette__error"
        role="alert"
        title={failure.code}
        style={OPTIONS_FOOT_ERROR}
      >
        {failure.text}
      </p>
    ) : pluginsTab && dirtyCount === 0 ? (
      // Plugin changes are already saved on the host; with no staged
      // settings edits the only pending fact is the next launch. A staged
      // edit from another tab still shows its count below, so switching to
      // this tab can never hide unapplied work.
      <p style={OPTIONS_FOOT_NOTE}>{t('plugins.restartShort')}</p>
    ) : (
      <p style={OPTIONS_FOOT_NOTE}>
        {dirtyCount > 0
          ? t(OPTIONS_KEYS.changed, { count: dirtyCount })
          : t(OPTIONS_KEYS.noChanges)}
      </p>
    )}
    {busy ? <span style={OPTIONS_UNIT}>{t(OPTIONS_KEYS.saving)}</span> : null}
    <Button onClick={onClose}>{t(OPTIONS_KEYS.cancel)}</Button>
    <Button
      icon="check"
      iconSize={14}
      // Apply stays the global staged-settings action. On the Plugins tab
      // it is disabled only because no settings draft is dirty; it is never
      // repurposed to apply plugin changes (those are already saved).
      disabled={!ready || busy || dirtyCount === 0 || hasLocalErrors}
      aria-busy={busy || undefined}
      onClick={onApply}
    >
      {t(OPTIONS_KEYS.apply)}
    </Button>
    <Button
      variant="solid"
      // OK keeps closing when the settings snapshot could not be read: the
      // Plugins tab is usable on its own and must not trap the dialog open.
      disabled={busy || (!pluginsTab && !ready)}
      aria-busy={busy || undefined}
      onClick={() => {
        // The Plugins tab is usable while `cad_settings` is still loading or
        // failed; `commit` would return early with no draft and leave the
        // dialog open forever, so that case closes directly.
        if (pluginsTab && !ready) {
          onClose();
          return;
        }
        onCommit('close');
      }}
    >
      {t(OPTIONS_KEYS.ok)}
    </Button>
  </footer>
    </>
  );
}
