// The mobile command bar: the bottom component, hidden until it is asked for.
//
// It replaces the desktop command line **and** the status bar. The bar holds the
// same field (through the shared controller and `CommandField`), a send button
// for the on-screen keyboard's own Enter-less habits, and the suggestion/history
// lists — which open upward as one bounded sheet so the drawing above stays
// visible.
//
// It is **not mounted by default** (`layout/mobile-commandbar.ts`): the compact
// layout renders it only while the floating trigger asked for it, or while a
// must-see condition holds (a text step, a plugin prompt, a host failure, the open
// history sheet). Unmounting rather than hiding is deliberate — a closed bar takes
// no height from the drawing, and its absolute sheet/echo cannot leak — and the
// field is a fresh mount for every reveal, so the text step's "focus the field"
// effect runs at the moment it is finally on screen.
//
// Why a sheet and not the desktop's inline lists: the bar is the last thing on
// the screen, so an inline list would have nowhere to go but over the drawing,
// and the drawing is the point. The sheet is capped at 45dvh
// (`mobile-commandbar.css`) and the history is capped at `MOBILE_HISTORY_ROWS`
// entries, so it can never grow into a second screen; it scrolls inside itself.
// The desktop panel opens upward for the same reason, which is why both
// presentations pop over the drawing and neither reflows the shell.
//
// **No refusal line under the field.** A refused command is reported once, in the
// history (the red row of the same sheet, above this bar). One surface, one
// sentence. The host's own error banner below is a different thing and stays: it
// reports host failures (a failed canvas module, a failed poll), not a refusal
// the command line produced.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { Icon } from '../icons.tsx';
import type { IconName } from '../icons.tsx';
import { IconButton } from './primitives.tsx';
import { CommandField } from './CommandField.tsx';
import { ContextMenu } from './ContextMenu.tsx';
import { useI18n, useShell } from '../context.ts';
import { useCommandLine } from '../commands/use-command-line.ts';
import { usePluginEcho } from '../commands/use-plugin-echo.ts';
import { PROMPT_KEYWORDS_LABEL_KEY } from '../commands/plugin-prompt.ts';
import { COMMAND_SUGGESTIONS_ID, mobileHistoryRows } from '../commands/command-line-model.ts';
import { unavailableReasonKey } from '../commands/commands.ts';
import { commandHistoryText, isHistoryCopyChord } from '../commands/history-copy.ts';
import { useHistoryCopy } from '../commands/use-history-copy.ts';
import { historySurfaceReading } from '../history-copy-surface.ts';
import { isTextEntryTarget } from '../defaults.ts';
import type { ContextMenuItem, ContextMenuModel } from '../commands/context-menu.ts';
import { releaseFocusOnOutsidePress } from '../focus-release.ts';
import type { FocusReleaseRoot } from '../focus-release.ts';
import { statusBannerText } from '../host/notice.ts';
import { reportError } from '../errors/error-report.ts';

/** The open history sheet's right-click menu: where it sits, and the row it hit. */
interface HistoryMenuState {
  readonly x: number;
  readonly y: number;
  readonly index: number | null;
}

/**
 * The bar's DOM id: the floating trigger's `aria-controls` names it. The bar is
 * mounted only while it is revealed, so the id exists exactly when the trigger
 * reports `aria-expanded="true"`.
 */
export const MOBILE_COMMAND_BAR_ID = 'cad-mobile-commandbar';

export function MobileCommandBar() {
  const { t } = useI18n();
  const shell = useShell();
  const line = useCommandLine();
  const rootRef = useRef<HTMLDivElement | null>(null);
  // Read once: the hand-off effect depends on the boolean, not on the controller
  // object it is rebuilt into on every render.
  const focused = line.focused;
  // Memoized on the log's identity: the effect below depends on this array, and
  // `mobileHistoryRows` returns a new list on every call.
  const historyRows = useMemo(() => mobileHistoryRows(shell.historyEntries), [shell.historyEntries]);
  // The prompt answer is not a command draft, so the history sheet never opens
  // over a pending prompt: the sheet would offer commands into an answer line.
  const showHistory = shell.historyOpen && !line.textMode && !line.promptMode;
  // The plugin echo: the same bounded strip the docked region shows, in the one
  // overlay this bar opens upward (see `mobile-commandbar.css`).
  const echo = usePluginEcho();
  // The full current prompt, in the overlay: a phone row cannot hold a CIRCLE/
  // HATCH sentence or a plugin question without squeezing the field, and a
  // bounded panel above the bar shows it without reflowing the drawing. It is the
  // same controller value the desktop prompt row renders, so the two carriers
  // cannot show different sentences.
  const promptMessage = line.promptLine;
  const promptError = line.promptError;
  const showEcho = !showHistory && !line.listOpen
    && (promptMessage !== null || echo.length > 0 || promptError !== null);

  // Copy state shared with the docked panel. The serialized text is the sheet's
  // own visible order — newest first — never the array's storage order.
  const copy = useHistoryCopy();
  const copyText = copy.copy;
  const sheetRef = useRef<HTMLDivElement | null>(null);
  const copyButtonRef = useRef<HTMLButtonElement | null>(null);
  const hovered = useRef(false);
  const [copyMenu, setCopyMenu] = useState<HistoryMenuState | null>(null);
  const menuIndex = copyMenu?.index ?? null;
  const menuEntry = menuIndex !== null ? historyRows[menuIndex] ?? null : null;

  function copyAll() {
    copyText(commandHistoryText(historyRows));
  }

  function runCopyMenu(item: ContextMenuItem) {
    setCopyMenu(null);
    if (item.id === 'history.copy_entry') {
      // The sheet renders entries only (no attached output), so the entry's own
      // text is the whole per-row copy.
      if (menuEntry !== null) copyText(commandHistoryText([menuEntry]));
      return;
    }
    copyAll();
  }

  function openCopyMenu(event: React.MouseEvent<HTMLDivElement>) {
    if (!showHistory) return;
    event.preventDefault();
    const target = event.target as Element | null;
    const holder = target !== null && typeof target.closest === 'function'
      ? target.closest('[data-history-index]')
      : null;
    const raw = holder !== null ? holder.getAttribute('data-history-index') : null;
    const index = raw !== null && /^\d+$/.test(raw) ? Number(raw) : null;
    setCopyMenu({ x: event.clientX, y: event.clientY, index });
  }

  // Ctrl+C / Cmd+C on a hardware keyboard while the sheet is the reading surface
  // (focus or a selection inside it). The same non-interception rule as the
  // desktop panel: a focused text field keeps native copy, and a press the sheet
  // does not own reaches the shell's COPYCLIP path untouched.
  useEffect(() => {
    if (!showHistory) {
      // A closed sheet is not a reading surface, and its menu must close with it.
      hovered.current = false;
      setCopyMenu(null);
      return undefined;
    }
    const onKeyDown = (event: KeyboardEvent) => {
      if (!isHistoryCopyChord(event)) return;
      if (isTextEntryTarget(event.target) || isTextEntryTarget(document.activeElement)) return;
      const reading = historySurfaceReading(sheetRef.current);
      // The open menu belongs to this sheet, so Ctrl+C there is still a history
      // copy rather than COPYCLIP.
      const menuOpen = copyMenu !== null;
      if (!menuOpen && !hovered.current && !reading.focused && !reading.selectionInside) return;
      event.preventDefault();
      event.stopPropagation();
      copyText(reading.selectedText !== '' ? reading.selectedText : commandHistoryText(historyRows));
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [showHistory, copyMenu, copyText, historyRows]);

  const menuModel = useMemo<ContextMenuModel>(() => ({
    sections: [{
      id: 'history-copy',
      items: [
        { id: 'history.copy_entry', key: 'command.history.copy_entry', command: null, enabled: menuEntry !== null },
        { id: 'history.copy_all', key: 'command.history.copy_all', command: null, enabled: historyRows.length > 0 },
      ],
    }],
  }), [menuEntry, historyRows.length]);

  // The same outside-press hand-off the docked field installs: a press on the
  // drawing must blur the field **before** it reaches `.native-input`, or the
  // suspended pointer lane drops the press that was meant to refocus the CAD
  // surface. The bar's own controls (including the sheet) are inside the root, so
  // they keep the keyboard.
  useEffect(() => {
    if (!focused) return undefined;
    const input = line.inputRef.current;
    return releaseFocusOnOutsidePress(rootRef.current as unknown as FocusReleaseRoot | null, () => input?.blur());
  }, [focused]);

  // The start hint is its own strip: with no drawing on screen and no host
  // failure to report, the bar says what to do first instead of leaving an empty
  // slot. A command-line refusal is not its business — that lives in the history
  // sheet, so the hint is not suppressed by one.
  const showHint = !shell.documentVisible && !shell.loading && !shell.displayedError;
  // Same banner mapping as the desktop status bar: the known GPU-fallback token
  // reads as one short sentence, and the raw host string stays in `title`.
  const bannerText = shell.displayedError ? statusBannerText(shell.displayedError, t) : '';

  return (
    // `is-open` is a statement of fact, not a toggle: this component is mounted
    // only while the reveal rule has it on screen, and the class is what makes the
    // bar reserve the floating trigger's column (`mobile-commandbar.css`).
    <div ref={rootRef} id={MOBILE_COMMAND_BAR_ID} className="mobile-commandbar is-open app-region">
      {line.listOpen || showHistory ? (
        <div
          className="mobile-sheet"
          ref={sheetRef}
          onPointerEnter={() => { hovered.current = true; }}
          onPointerLeave={() => { hovered.current = false; }}
          onContextMenu={openCopyMenu}
        >
          <div className="mobile-sheet__head">
            <span>{showHistory ? t('command.history') : t('command.category.commands')}</span>
            <div className="mobile-sheet__actions">
              {showHistory ? (
                <>
                  {/* The same live region as the docked panel: the outcome of a
                      copy by button, long-press menu or hardware chord. */}
                  <span
                    className={[
                      'mobile-sheet__status',
                      copy.status === 'failed' ? 'is-failed' : '',
                      copy.status === 'copied' ? 'is-copied' : '',
                    ].filter(Boolean).join(' ')}
                    role="status"
                  >
                    {copy.status === null
                      ? ''
                      : t(copy.status === 'failed' ? 'command.history.copy_failed' : 'command.history.copied')}
                  </span>
                  <IconButton
                    ref={copyButtonRef}
                    icon="copy"
                    size="sm"
                    label={t('command.history.copy')}
                    title={`${t('command.history.copy')} (Ctrl+C)`}
                    disabled={historyRows.length === 0}
                    onClick={copyAll}
                  />
                  <IconButton
                    icon="clearSelection"
                    size="sm"
                    label={t('command.clear_history')}
                    disabled={shell.historyEntries.length === 0}
                    onClick={shell.clearHistory}
                  />
                </>
              ) : null}
              <IconButton
                icon="close"
                size="sm"
                label={t('mobile.close')}
                onClick={() => (showHistory ? shell.setHistoryOpen(false) : line.inputRef.current?.blur())}
              />
            </div>
          </div>
          {showHistory ? (
            historyRows.length === 0 ? (
              <div className="mobile-sheet__empty">{t('command.history_empty')}</div>
            ) : (
              // The same log the docked panel renders, newest first and capped: a
              // command row recalls into the field, a refusal row is red text and
              // not a control (`.is-error`, styled in `mobile-commandbar.css`).
              <ol className="mobile-sheet__rows mobile-sheet__list" aria-label={t('command.history')}>
                {historyRows.map((entry, index) => (
                  <li key={`${entry.kind}-${index}`} data-history-index={index}>
                    {entry.kind === 'command' ? (
                      <button
                        type="button"
                        className="mobile-sheet__row"
                        onClick={() => { line.choose(entry.text); shell.setHistoryOpen(false); }}
                      >
                        {entry.text}
                      </button>
                    ) : (
                      <p className="mobile-sheet__row is-error">{entry.text}</p>
                    )}
                  </li>
                ))}
              </ol>
            )
          ) : line.suggestions.length === 0 ? (
            <div className="mobile-sheet__empty">{t('command.no_matches')}</div>
          ) : (
            <div className="mobile-sheet__rows" role="listbox" id={COMMAND_SUGGESTIONS_ID} aria-label={t('command.completions')}>
              {line.suggestions.map((suggestion, index) => (
                <button
                  key={suggestion.id}
                  type="button"
                  role="option"
                  id={line.optionId(suggestion)}
                  tabIndex={-1}
                  aria-selected={index === line.highlight}
                  className={['completion', index === line.highlight ? 'is-highlight' : '', suggestion.supported ? 'is-supported' : ''].filter(Boolean).join(' ')}
                  onMouseEnter={() => line.setHighlight(index)}
                  onMouseDown={event => event.preventDefault()}
                  onClick={() => line.choose(suggestion.id)}
                  title={suggestion.supported ? undefined : t(suggestion.reasonKey ?? unavailableReasonKey(suggestion.id), { command: suggestion.id })}
                >
                  <Icon name={suggestion.icon as IconName} size={18} />
                  <span className="completion__id">{suggestion.id}</span>
                  <span className="completion__label">{suggestion.target ?? t(suggestion.labelKey ?? '')}</span>
                  {suggestion.supported ? null : <em className="completion__badge">{t('command.badge.unwired')}</em>}
                </button>
              ))}
            </div>
          )}
        </div>
      ) : null}
      {showEcho ? (
        // The mobile echo: the pending prompt's own sentence in full, its keyword
        // chips, its invalid-input sentence, and the plugin's `writeMessage`
        // lines. One bounded overlay above the bar, so a prompt never reflows the
        // drawing; it yields to the suggestion/history sheet, which owns this
        // space.
        <div className="mobile-echo" role="log" aria-label={t('command.plugin_echo.label')}>
          {promptMessage !== null ? (
            <p className="mobile-echo__prompt" data-tool-prompt="" title={promptMessage}>{promptMessage}</p>
          ) : null}
          {line.promptKeywords.length > 0 ? (
            <div className="mobile-echo__keywords" role="group" aria-label={t(PROMPT_KEYWORDS_LABEL_KEY)}>
              {line.promptKeywords.map(keyword => (
                <button
                  key={keyword}
                  type="button"
                  className="mobile-echo__keyword"
                  onMouseDown={event => event.preventDefault()}
                  onClick={() => line.chooseKeyword(keyword)}
                >
                  {keyword}
                </button>
              ))}
            </div>
          ) : null}
          {promptError !== null ? <p className="mobile-echo__error" role="status">{promptError}</p> : null}
          {echo.map((message, index) => (
            <p key={`plugin-message-${index}`} className="mobile-echo__line">{message}</p>
          ))}
        </div>
      ) : null}
      {showHint ? <p className="mobile-commandbar__hint">{t('start.hint')}</p> : null}
      <div className="mobile-commandbar__row">
        <Icon name={line.textMode ? 'text' : 'terminal'} size={16} className="mobile-commandbar__prompt" />
        <CommandField id="cad-command" className="mobile-commandbar__input" line={line} enterKeyHint="send" />
        {line.textMode || line.promptMode ? null : (
          // The history toggle for this presentation: same state, same log, same
          // name ("history"). It opens the sheet above the bar and nothing else.
          <IconButton
            icon="terminal"
            label={t('command.toggle_history')}
            pressed={shell.historyOpen}
            onClick={() => shell.setHistoryOpen(!shell.historyOpen)}
          />
        )}
        <IconButton
          icon="chevronRight"
          variant="solid"
          label={t('mobile.send')}
          disabled={line.disabled || !line.canSubmit}
          onClick={line.submit}
        />
      </div>
      {shell.displayedError ? (
        // One compact line like the desktop status bar: the sentence stays on a
        // single ellipsized line, the text button opens the copyable error
        // dialog, and the adjacent close control dismisses this banner until a
        // different sentence arrives.
        <div className="mobile-commandbar__errorbar">
          <button
            type="button"
            className="mobile-commandbar__message error"
            role="alert"
            title={shell.displayedError}
            aria-label={t('error.status.open')}
            onClick={() => reportError({ kind: 'host', message: shell.displayedError, detail: shell.displayedError })}
          >
            <Icon name="alert" size={13} />
            <span>{bannerText}</span>
          </button>
          <IconButton
            icon="close"
            label={t('error.status.dismiss')}
            onClick={shell.dismissError}
          />
        </div>
      ) : null}
      {copyMenu !== null ? (
        // Reuses the shortcut-menu overlay: fixed at the press, keyboard-driven,
        // dismissed by Escape/Tab, an outside press, blur, resize or scroll.
        <ContextMenu
          menu={menuModel}
          anchor={{ x: copyMenu.x, y: copyMenu.y }}
          onRun={runCopyMenu}
          onDismiss={({ restoreFocus }) => {
            setCopyMenu(null);
            if (restoreFocus) copyButtonRef.current?.focus();
          }}
        />
      ) : null}
    </div>
  );
}
