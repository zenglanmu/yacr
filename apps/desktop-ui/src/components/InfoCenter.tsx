// Title-bar InfoCenter: AutoCAD's top-right command search box.
//
// The box is a real search over the same command catalog, host alias table and
// rendered domain the command line uses (`filterCommandSuggestions`), not a
// decorative field. Typing opens a capped LISTBOX below the field; each row is
// either runnable through the shared `shell.runCommand` funnel (supported and
// admitted right now) or an honestly disabled row with its shared reason key in
// the tooltip. Keyboard focus stays in the combobox input while ArrowUp/Down
// walk enabled rows, Enter runs the chosen/first enabled row, Escape closes and
// clears without also cancelling a tool, and Tab/outside pointerdown/window
// blur/resize close the popover. The field is hidden on the compact layout by
// the title bar (and by its own CSS guard) because the 30px title row has no
// room for it; the read-only viewer keeps it because the viewer vocabulary is
// still searchable.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { Icon } from '../icons.tsx';
import type { IconName } from '../icons.tsx';
import { useI18n, useShell } from '../context.ts';
import { useRenderedDomain } from '../domains/ui/use-domain.ts';
import { filterCommandSuggestions } from '../commands/command-suggestions.ts';
import type { CommandAlias } from '../commands/command-aliases.ts';
import {
  INFO_CENTER_LIMIT,
  firstEnabledInfoCenterIndex,
  infoCenterEnterIndex,
  infoCenterRows,
  stepInfoCenterIndex,
} from '../commands/infocenter.ts';
import type { InfoCenterRow } from '../commands/infocenter.ts';
import './infocenter.css';

const LIST_ID = 'infocenter-results';

/** Stable DOM id for the title-bar search input (Shift+S focuses it). */
export const INFO_CENTER_SEARCH_INPUT_ID = 'infocenter-search-input';

/**
 * Move focus (and select any current text) into the title-bar search input.
 *
 * Safe outside a DOM and when the field is absent, disabled or not rendered
 * (for example the compact layout hides it): returns `false` and does nothing
 * instead of throwing.
 */
export function focusInfoCenterSearch(): boolean {
  if (typeof document === 'undefined') return false;
  try {
    const node = document.getElementById(INFO_CENTER_SEARCH_INPUT_ID);
    if (node === null) return false;
    const input = node as HTMLInputElement;
    if (typeof input.focus !== 'function') return false;
    if (input.disabled === true || input.hidden === true) return false;
    if (typeof input.getClientRects === 'function' && input.getClientRects().length === 0) {
      return false;
    }
    input.focus();
    if (typeof input.select === 'function') input.select();
    return true;
  } catch {
    return false;
  }
}

export interface InfoCenterProps {
  /** Told when the popover opens/closes so the title row can lift its stacking context. */
  readonly onOpenChange?: (open: boolean) => void;
}

export function InfoCenter({ onOpenChange }: InfoCenterProps = {}) {
  const { t } = useI18n();
  const shell = useShell();
  const domain = useRenderedDomain(shell.status);
  const rootRef = useRef<HTMLDivElement | null>(null);
  const inputRef = useRef<HTMLInputElement | null>(null);
  const listRef = useRef<HTMLDivElement | null>(null);
  const [query, setQuery] = useState('');
  const [open, setOpen] = useState(false);
  const [highlight, setHighlight] = useState(-1);

  const hasQuery = query.trim().length > 0;
  const panelOpen = open && hasQuery;

  const suggestions = useMemo(
    () => (hasQuery
      ? filterCommandSuggestions(query, {
        history: shell.history,
        aliases: shell.commandAliases as readonly CommandAlias[],
        domain,
        limit: INFO_CENTER_LIMIT,
      })
      : []),
    [query, hasQuery, shell.history, shell.commandAliases, domain],
  );

  const rows = useMemo(
    () => infoCenterRows(suggestions, shell.canCommand, {
      status: shell.status,
      pending: shell.pending,
      domain,
    }),
    [suggestions, shell.canCommand, shell.status, shell.pending, domain],
  );

  // The title row lifts above ribbon/workspace only while the popover is open.
  useEffect(() => {
    onOpenChange?.(panelOpen);
  }, [panelOpen, onOpenChange]);
  useEffect(() => () => {
    onOpenChange?.(false);
  }, [onOpenChange]);

  // Every fresh query starts on the first runnable row (or no highlight when
  // every match is disabled), so Enter immediately runs the expected result.
  useEffect(() => {
    setHighlight(panelOpen ? firstEnabledInfoCenterIndex(rows) : -1);
  }, [panelOpen, suggestions]);

  const activeId = panelOpen && highlight >= 0 && highlight < rows.length
    ? `${LIST_ID}-${highlight}`
    : undefined;

  // Keep the highlighted row inside the scrolling popover.
  useEffect(() => {
    if (!panelOpen || highlight < 0) return;
    const node = listRef.current?.querySelector<HTMLElement>(`[data-index="${highlight}"]`);
    node?.scrollIntoView({ block: 'nearest' });
  }, [panelOpen, highlight]);

  // Close on an outside press without consuming it, and whenever the window
  // loses focus or reflows.
  useEffect(() => {
    if (!panelOpen) return;
    const onPointerDown = (event: PointerEvent) => {
      const root = rootRef.current;
      if (root && event.target instanceof Node && root.contains(event.target)) return;
      setOpen(false);
    };
    const onWindowBlur = () => setOpen(false);
    const onResize = () => setOpen(false);
    document.addEventListener('pointerdown', onPointerDown);
    window.addEventListener('blur', onWindowBlur);
    window.addEventListener('resize', onResize);
    return () => {
      document.removeEventListener('pointerdown', onPointerDown);
      window.removeEventListener('blur', onWindowBlur);
      window.removeEventListener('resize', onResize);
    };
  }, [panelOpen]);

  function closeAndClear() {
    setOpen(false);
    setHighlight(-1);
    setQuery('');
  }

  function run(row: InfoCenterRow | undefined) {
    if (!row || !row.enabled) return;
    shell.runCommand(row.target);
    closeAndClear();
    inputRef.current?.blur();
  }

  function onChange(next: string) {
    setQuery(next);
    setOpen(next.trim().length > 0);
  }

  function onKeyDown(event: React.KeyboardEvent<HTMLInputElement>) {
    if (event.nativeEvent.isComposing) return;
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      if (!panelOpen || rows.length === 0) return;
      event.preventDefault();
      const delta = event.key === 'ArrowDown' ? 1 : -1;
      setHighlight(current => stepInfoCenterIndex(rows, current, delta));
      return;
    }
    if (event.key === 'Enter') {
      if (!hasQuery) return;
      event.preventDefault();
      const index = infoCenterEnterIndex(rows, panelOpen ? highlight : -1);
      if (index >= 0) {
        run(rows[index]);
        return;
      }
      // No runnable row: keep the typed query and show the honest empty or
      // disabled state in the panel instead of running anything.
      setOpen(true);
      setHighlight(-1);
      return;
    }
    if (event.key === 'Escape') {
      if (!panelOpen && query === '') return;
      // The popover owns this Escape; the shell must not also send CANCEL.
      event.preventDefault();
      event.stopPropagation();
      closeAndClear();
      inputRef.current?.blur();
      return;
    }
    if (event.key === 'Tab' && panelOpen) {
      setOpen(false);
    }
  }

  function onWrapperBlur(event: React.FocusEvent<HTMLDivElement>) {
    const next = event.relatedTarget as Node | null;
    if (next && event.currentTarget.contains(next)) return;
    setOpen(false);
  }

  return (
    <div
      ref={rootRef}
      className={['infocenter', panelOpen ? 'is-open' : ''].filter(Boolean).join(' ')}
      role="search"
      aria-label={t('infocenter.search_label')}
      onBlur={onWrapperBlur}
    >
      <div className="infocenter__field">
        <span className="infocenter__icon" aria-hidden="true">
          <Icon name="search" size={13} />
        </span>
        <input
          ref={inputRef}
          id={INFO_CENTER_SEARCH_INPUT_ID}
          className="infocenter__input"
          type="text"
          role="combobox"
          aria-label={t('infocenter.search_label')}
          aria-expanded={panelOpen}
          aria-controls={LIST_ID}
          aria-activedescendant={activeId}
          aria-autocomplete="list"
          aria-haspopup="listbox"
          autoComplete="off"
          spellCheck={false}
          placeholder={t('infocenter.search_placeholder')}
          value={query}
          onChange={event => onChange(event.target.value)}
          onFocus={() => { if (query.trim().length > 0) setOpen(true); }}
          onKeyDown={onKeyDown}
        />
        {query === '' ? null : (
          <button
            type="button"
            className="infocenter__clear"
            aria-label={t('infocenter.clear')}
            title={t('infocenter.clear')}
            onMouseDown={event => event.preventDefault()}
            onClick={() => {
              closeAndClear();
              inputRef.current?.focus();
            }}
          >
            <Icon name="close" size={12} />
          </button>
        )}
      </div>

      {panelOpen ? (
        <div
          ref={listRef}
          id={LIST_ID}
          className="infocenter__panel"
          role="listbox"
          aria-label={t('infocenter.results')}
        >
          {rows.length === 0 ? (
            <div className="infocenter__empty" role="status">{t('infocenter.no_results')}</div>
          ) : rows.map((row, index) => {
            const suggestion = row.suggestion;
            const label = suggestion.labelKey ? t(suggestion.labelKey) : suggestion.id;
            const reason = row.reasonKey ? t(row.reasonKey, { command: suggestion.id }) : '';
            const active = index === highlight;
            return (
              <button
                key={`${suggestion.id}-${index}`}
                type="button"
                role="option"
                id={`${LIST_ID}-${index}`}
                data-index={index}
                aria-selected={active}
                className={[
                  'infocenter__row',
                  active ? 'is-active' : '',
                  row.enabled ? 'is-supported' : 'is-disabled',
                ].filter(Boolean).join(' ')}
                disabled={!row.enabled}
                title={row.enabled ? label : `${label} — ${reason}`}
                onMouseEnter={() => { if (row.enabled) setHighlight(index); }}
                onMouseDown={event => event.preventDefault()}
                onClick={() => run(row)}
              >
                <Icon name={suggestion.icon as IconName} size={14} className="infocenter__row-icon" />
                <span className="infocenter__id">{suggestion.id}</span>
                {suggestion.target ? (
                  <span className="infocenter__target">{`→ ${suggestion.target}`}</span>
                ) : null}
                <span className="infocenter__label">{label}</span>
                {row.enabled ? null : <span className="sr-only">{` — ${reason}`}</span>}
              </button>
            );
          })}
        </div>
      ) : null}
    </div>
  );
}
