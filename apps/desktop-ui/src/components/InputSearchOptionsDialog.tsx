// AutoCAD 2024's Input Search Options dialog (the command line's right-click
// `Input Search Options...` row and the bare `INPUTSEARCHOPTIONS` selector).
// It is the chrome surface `inputSearchOptions` in `chrome/surfaces.ts` and is
// mounted by `ChromeSurfaces`, never by the command line region itself.
//
// Layout follows the official 2024 screenshot: the AutoComplete and AutoCorrect
// groups on the left, the two search checkboxes and the suggestion delay time
// under them, `Search content at command line` with its Content Type list and
// up/down buttons on the right, and OK / Cancel / Help along the bottom.
//
// What this build can honestly make work is wired for real against the local
// preference store (`commands/input-search-options.ts`):
//
//   * `Enable AutoComplete` — gates the suggestion list;
//   * `Enable Mid-string search` — gates non-prefix matches in the suggestion
//     filter;
//   * `Suggestion list delay time` — how long the list waits after typing.
//
// Everything else (Sort suggestions, AutoCorrect, Search system variables,
// Separate commands and system variables, Search content at command line, the
// Content Type list and its arrow buttons, Help) is not modelled by this host.
// Those controls are shown at their official reference values, `disabled` with
// `data-pending`, and explained in the dialog — never a live checkbox that
// pretends to save something.
//
// `OK` validates the delay, saves the preferences and closes; `Cancel`, Escape
// and a backdrop press discard the draft and close. The dialog is portalled to
// `body`, owns the keyboard while open (capture-phase Escape), focuses the first
// active control on open and restores the previously focused element on close.
// Both entry points (a typed command keeps the field focused; the menu row
// focuses it before opening the surface) make that restore target the command
// input, so closing returns the keyboard to the command line.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import {
  INPUT_SEARCH_DELAY_MAX_MS,
  INPUT_SEARCH_DELAY_MIN_MS,
  parseSuggestionDelayInput,
} from '../commands/input-search-options.ts';
import type { InputSearchPreferences } from '../commands/input-search-options.ts';
import './input-search-options.css';

/** One row of the right-hand `Content Type` list (official 2024 order). */
export interface InputSearchContentType {
  readonly id: string;
  readonly labelKey: string;
}

export const INPUT_SEARCH_CONTENT_TYPES: readonly InputSearchContentType[] = Object.freeze([
  { id: 'block', labelKey: 'input_search.content.block' },
  { id: 'layer', labelKey: 'input_search.content.layer' },
  { id: 'hatch', labelKey: 'input_search.content.hatch' },
  { id: 'textStyle', labelKey: 'input_search.content.text_style' },
  { id: 'dimStyle', labelKey: 'input_search.content.dim_style' },
  { id: 'visualStyle', labelKey: 'input_search.content.visual_style' },
]);

/** The official reference value of `Remember corrections after N mistypes`. */
export const INPUT_SEARCH_REFERENCE_MISTYPES = 3;

export interface InputSearchOptionsDialogProps {
  /** The live preferences when the dialog opened (the draft starts here). */
  readonly preferences: InputSearchPreferences;
  /** OK with validated preferences: the caller saves them and closes. */
  readonly onApply: (next: InputSearchPreferences) => void;
  /** Cancel / Escape / backdrop: discard the draft and close. */
  readonly onClose: () => void;
}

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

export function InputSearchOptionsDialog({ preferences, onApply, onClose }: InputSearchOptionsDialogProps) {
  const { t } = useI18n();
  const [autoComplete, setAutoComplete] = useState(preferences.autoComplete);
  const [midString, setMidString] = useState(preferences.midStringSearch);
  const [delayText, setDelayText] = useState(String(preferences.suggestionDelayMs));
  const [error, setError] = useState<string | null>(null);
  const firstControlRef = useRef<HTMLInputElement | null>(null);
  const dialogRef = useRef<HTMLElement | null>(null);

  // Initial focus on the first live control; restore whatever had focus when
  // the dialog closes (the command line then focuses its input explicitly).
  useEffect(() => {
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    (firstControlRef.current ?? dialogRef.current)?.focus?.({ preventScroll: true });
    return () => {
      if (previous && document.contains(previous)) {
        try {
          previous.focus({ preventScroll: true });
        } catch {
          // The previous node may have unmounted with its owner.
        }
      }
    };
  }, []);

  // Escape closes the dialog and Tab stays inside it, never a tool behind it:
  // capture phase stops the shell's own Escape branch for the same press. An
  // IME owns its Escape.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        onClose();
        return;
      }
      if (event.key !== 'Tab') return;
      const node = dialogRef.current;
      if (!node) return;
      const focusable = Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))
        .filter(element => element.getClientRects().length > 0);
      if (focusable.length === 0) {
        event.preventDefault();
        event.stopPropagation();
        node.focus();
        return;
      }
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      const active = document.activeElement;
      const inside = active !== null && node.contains(active);
      if (event.shiftKey && (!inside || active === first)) {
        event.preventDefault();
        event.stopPropagation();
        last.focus();
      } else if (!event.shiftKey && (!inside || active === last)) {
        event.preventDefault();
        event.stopPropagation();
        first.focus();
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  function apply() {
    const delay = parseSuggestionDelayInput(delayText);
    if (delay === null) {
      setError(t('input_search.delay_invalid', {
        min: INPUT_SEARCH_DELAY_MIN_MS,
        max: INPUT_SEARCH_DELAY_MAX_MS,
      }));
      return;
    }
    setError(null);
    onApply({ autoComplete, midStringSearch: midString, suggestionDelayMs: delay });
  }

  return createPortal(
    <div
      className="input-search__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        ref={dialogRef}
        className="input-search"
        role="dialog"
        aria-modal="true"
        aria-labelledby="input-search-heading"
        aria-describedby="input-search-notes"
        tabIndex={-1}
        data-testid="input-search-options"
      >
        <header className="input-search__head">
          <h2 id="input-search-heading">{t('input_search.title')}</h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('dialog.options.close')}
            onClick={onClose}
          />
        </header>
        <div className="input-search__body">
          <div className="input-search__left">
            <fieldset className="input-search__group">
              <legend>{t('input_search.autocomplete')}</legend>
              <label className="input-search__check">
                <input
                  ref={firstControlRef}
                  type="checkbox"
                  checked={autoComplete}
                  onChange={event => setAutoComplete(event.target.checked)}
                />
                <span>{t('input_search.enable_autocomplete')}</span>
              </label>
              <label className="input-search__check is-indented">
                <input
                  type="checkbox"
                  checked={midString}
                  onChange={event => setMidString(event.target.checked)}
                />
                <span>{t('input_search.enable_mid_string')}</span>
              </label>
              <p className="input-search__subhead">{t('input_search.sort_suggestions')}</p>
              {/* Sort suggestions is not switchable in this build: the engine's
                  order (prefix, then usage frequency, then alphabetical) stays
                  as it was. The official reference choice is shown, disabled. */}
              <div
                className="input-search__pending"
                data-pending="true"
                title={t('input_search.pending_sort')}
              >
                <label className="input-search__check is-indented">
                  <input type="radio" name="input-search-sort" defaultChecked disabled />
                  <span>{t('input_search.sort_frequency')}</span>
                </label>
                <label className="input-search__check is-indented">
                  <input type="radio" name="input-search-sort" disabled />
                  <span>{t('input_search.sort_alphabetical')}</span>
                </label>
              </div>
            </fieldset>

            <fieldset
              className="input-search__group input-search__pending"
              data-pending="true"
              title={t('input_search.pending_autocorrect')}
            >
              <legend>{t('input_search.autocorrect')}</legend>
              <label className="input-search__check">
                <input type="checkbox" defaultChecked disabled />
                <span>{t('input_search.enable_autocorrect')}</span>
              </label>
              <label className="input-search__check is-indented">
                <input type="checkbox" defaultChecked disabled />
                <span>{t('input_search.remember_corrections', { count: INPUT_SEARCH_REFERENCE_MISTYPES })}</span>
              </label>
            </fieldset>

            <div
              className="input-search__pending"
              data-pending="true"
              title={t('input_search.pending_system_variables')}
            >
              <label className="input-search__check">
                <input type="checkbox" defaultChecked disabled />
                <span>{t('input_search.search_system_variables')}</span>
              </label>
              <label className="input-search__check is-indented">
                <input type="checkbox" defaultChecked disabled />
                <span>{t('input_search.separate_commands_variables')}</span>
              </label>
            </div>

            <label className="input-search__delay">
              <span>{t('input_search.suggestion_delay')}</span>
              <input
                className="input-search__number"
                type="text"
                inputMode="numeric"
                value={delayText}
                aria-invalid={error !== null ? true : undefined}
                aria-describedby={error !== null ? 'input-search-error' : undefined}
                onChange={event => { setDelayText(event.target.value); if (error !== null) setError(null); }}
              />
              <span>{t('input_search.milliseconds')}</span>
            </label>
            {error !== null ? (
              <p className="input-search__error" id="input-search-error" role="alert">{error}</p>
            ) : null}
          </div>

          <div className="input-search__right">
            <div
              className="input-search__pending"
              data-pending="true"
              title={t('input_search.pending_content')}
            >
              <label className="input-search__check">
                <input type="checkbox" defaultChecked disabled />
                <span>{t('input_search.search_content')}</span>
              </label>
            </div>
            <div className="input-search__content">
              <div className="input-search__content-head">{t('input_search.content_type')}</div>
              <ul className="input-search__content-list" aria-label={t('input_search.content_type')}>
                {INPUT_SEARCH_CONTENT_TYPES.map(item => (
                  <li key={item.id}>
                    <label className="input-search__check">
                      <input type="checkbox" defaultChecked disabled />
                      <span>{t(item.labelKey)}</span>
                    </label>
                  </li>
                ))}
              </ul>
              {/* The arrow buttons reorder the Content Type list in AutoCAD;
                  this build never searches those content types, so the list is
                  read-only and both buttons stay disabled. */}
              <div
                className="input-search__arrows"
                data-pending="true"
                title={t('input_search.pending_content')}
              >
                <button
                  type="button"
                  className="input-search__arrow"
                  aria-label={t('input_search.move_up')}
                  disabled
                >
                  <Icon name="chevronUp" size={12} />
                </button>
                <button
                  type="button"
                  className="input-search__arrow"
                  aria-label={t('input_search.move_down')}
                  disabled
                >
                  <Icon name="chevronDown" size={12} />
                </button>
              </div>
            </div>
          </div>
        </div>
        <div className="input-search__notes" id="input-search-notes">
          <p className="input-search__note">{t('input_search.local_note')}</p>
          <p className="input-search__pending-note" data-pending="true">{t('input_search.pending_note')}</p>
        </div>
        <footer className="input-search__foot">
          <Button size="xs" variant="solid" onClick={apply}>{t('input_search.ok')}</Button>
          <Button size="xs" onClick={onClose}>{t('input_search.cancel')}</Button>
          <Button size="xs" disabled title={t('input_search.pending_help')}>{t('input_search.help')}</Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
