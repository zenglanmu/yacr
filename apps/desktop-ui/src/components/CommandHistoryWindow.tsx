// The F2 command history text window: a read-only view of the session's command
// log, opened and closed by the shell's `history` shortcut (F2).
//
// There is **no second history model**. The window renders `commandWindowRows`
// — the same fold of the typed record (`shell.historyEntries`: commands and
// refusal sentences, oldest first) and the host echo (`cad_status.commandLog`)
// the command line's expanded history and the TEXTSCR text screen use — through
// the shared plain-text serializer (`commandWindowText`, the Copy action's
// format). A row one of those surfaces shows is a row this window shows, in the
// same order, with user-typed text never translated.
//
// Opening/closing state is chrome-local (`shell.commandHistoryOpen`): unlike
// TEXTSCR there is no host wire or session command behind F2. Escape and the
// close button both clear that one flag; the focus effect puts the keyboard in
// the scrolling `<pre>` and returns it to the element that had it (or the
// command line) when the window unmounts. The `<pre>` is not editable, so text
// stays selectable/copyable, and the window's own handler pages it with
// PageUp/PageDown/Home/End.
import React, { useEffect, useMemo, useRef } from 'react';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { commandWindowRows } from '../commands/command-window.ts';
import { commandWindowText } from '../commands/history-copy.ts';
import { commandHistoryScrollTarget } from '../commands/history-window-scroll.ts';
import { useHistoryCopy } from '../commands/use-history-copy.ts';

/** The focusables the modal window keeps Tab inside (its close button and pre). */
const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

export function CommandHistoryWindow() {
  const { t } = useI18n();
  const shell = useShell();
  const rootRef = useRef<HTMLElement | null>(null);
  const bodyRef = useRef<HTMLPreElement | null>(null);
  const restoreRef = useRef<HTMLElement | null>(null);
  const closeRef = useRef<() => void>(() => {});
  const popupOpenRef = useRef(false);
  const historyCopy = useHistoryCopy();

  const close = () => shell.setCommandHistoryOpen(false);
  closeRef.current = close;
  popupOpenRef.current = shell.popupOpen;

  const logEntries = shell.status?.commandLog;
  const units = shell.status?.units ?? null;
  const unitsSignature = units === null ? '' : JSON.stringify(units);
  const logSignature = Array.isArray(logEntries) && logEntries.length > 0
    ? `${logEntries.length}:${logEntries[logEntries.length - 1]?.sequence}`
    : '';
  // Fold only when the two sources change: the status poll hands over a fresh
  // array at 4 Hz, and re-folding a long log on every poll would be wasted work.
  const rows = useMemo(
    () => commandWindowRows(shell.historyEntries, logEntries ?? [], t, units),
    // `logEntries`/`units` are covered by their signatures; see `TextScreen.tsx`.
    [logSignature, unitsSignature, shell.historyEntries, t],
  );
  const body = useMemo(() => commandWindowText(rows, t), [rows, t]);

  useEffect(() => {
    const active = document.activeElement;
    restoreRef.current = active instanceof HTMLElement && active !== document.body ? active : null;
    const target = bodyRef.current ?? rootRef.current;
    target?.focus({ preventScroll: true });
    return () => {
      const restore = restoreRef.current;
      restoreRef.current = null;
      if (restore !== null && document.contains(restore) && typeof restore.focus === 'function') {
        try {
          restore.focus({ preventScroll: true });
          return;
        } catch {
          // The node may have unmounted with its owner; fall through to the line.
        }
      }
      const fallback = document.querySelector<HTMLElement>('.commandline__input')
        ?? document.querySelector<HTMLElement>('.native-input');
      fallback?.focus?.({ preventScroll: true });
    };
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key !== 'Escape' || event.defaultPrevented) return;
      if (popupOpenRef.current) return;
      // A host popup or another aria-modal dialog above this window owns the
      // Escape press; this window stays behind it instead of closing first.
      const root = rootRef.current;
      const anotherModal = root !== null
        && Array.from(document.querySelectorAll('[aria-modal="true"]'))
          .some(element => element !== root);
      if (anotherModal) return;
      // Capture phase: the text window is the top reading surface, so Escape
      // closes it instead of reaching the shell's generic Escape branch (which
      // would close palettes underneath). F2 is deliberately not claimed here:
      // the shell's own branch toggles the same flag.
      event.preventDefault();
      event.stopPropagation();
      closeRef.current();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, []);

  // A long log opens at its newest line and follows new rows while it stays open.
  useEffect(() => {
    const bodyNode = bodyRef.current;
    if (bodyNode !== null) bodyNode.scrollTop = bodyNode.scrollHeight;
  }, [body]);

  const onKeyDown = (event: React.KeyboardEvent<HTMLElement>) => {
    if (event.defaultPrevented) return;
    if (event.nativeEvent.isComposing || event.keyCode === 229) return;
    if (event.key === 'Tab') {
      // The window declares `aria-modal`, so Tab stays inside it: the only
      // focusables are the close button and the read-only body.
      const root = rootRef.current;
      if (root === null) return;
      const focusable = Array.from(root.querySelectorAll<HTMLElement>(FOCUSABLE))
        .filter(element => element.getClientRects().length > 0);
      if (focusable.length === 0) {
        event.preventDefault();
        root.focus({ preventScroll: true });
        return;
      }
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      const active = document.activeElement;
      const inside = active !== null && root.contains(active);
      if (event.shiftKey && (!inside || active === first)) {
        event.preventDefault();
        last.focus({ preventScroll: true });
        return;
      }
      if (!event.shiftKey && (!inside || active === last)) {
        event.preventDefault();
        first.focus({ preventScroll: true });
      }
      return;
    }
    if (event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return;
    const bodyNode = bodyRef.current;
    if (bodyNode === null) return;
    const next = commandHistoryScrollTarget(event.key, {
      scrollTop: bodyNode.scrollTop,
      scrollHeight: bodyNode.scrollHeight,
      clientHeight: bodyNode.clientHeight,
    });
    if (next === null) return;
    event.preventDefault();
    event.stopPropagation();
    bodyNode.scrollTop = next;
  };

  return (
    <section
      ref={rootRef}
      className="text-screen command-history-window"
      role="dialog"
      aria-modal="true"
      aria-label={t('command.history')}
      tabIndex={-1}
      onKeyDown={onKeyDown}
    >
      <header className="text-screen__head">
        <span className="text-screen__title">
          <Icon name="terminal" size={14} />
          {t('command.history')}
        </span>
        <IconButton
          icon="close"
          size="xs"
          label={t('command.history_window.close')}
          onClick={close}
        />
      </header>
      {rows.length === 0 ? (
        <p className="text-screen__empty" role="status">{t('command.history_empty')}</p>
      ) : (
        <pre
          ref={bodyRef}
          className="text-screen__body"
          tabIndex={0}
          role="document"
          aria-label={t('command.history')}
        >{body}</pre>
      )}
      <footer className="text-screen__foot">
        <span className="text-screen__hint">{t('command.history_window.hint')}</span>
        {/* One live region for the copy outcome; it stays mounted and empty
            between copies, so "Copied" / "Copy failed" is spoken only when it
            happens and the window's text itself never changes. */}
        <span
          className={[
            'history-panel__status',
            historyCopy.status === 'failed' ? 'is-failed' : '',
            historyCopy.status === 'copied' ? 'is-copied' : '',
          ].filter(Boolean).join(' ')}
          role="status"
        >
          {historyCopy.status === null
            ? ''
            : t(historyCopy.status === 'failed' ? 'command.history.copy_failed' : 'command.history.copied')}
        </span>
        <Button
          variant="ghost"
          size="sm"
          icon="copy"
          iconSize={13}
          disabled={rows.length === 0}
          title={t('command.history.copy')}
          onClick={() => historyCopy.copy(body)}
        >
          {t('command.history.copy_all')}
        </Button>
      </footer>
    </section>
  );
}
