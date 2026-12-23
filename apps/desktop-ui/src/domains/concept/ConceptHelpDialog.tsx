// The Help Center window: a fixed overlay with a category sidebar, a searchable
// list of the real concept tools and the selected tool's details. The entries
// come from the real toolbar/menu commands; the shortcut column follows the
// live override store. Run Tool goes through the shell's one command funnel and
// disabled buttons carry a neutral title.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import {
  closeConceptHelpDialog,
  conceptHelpDialogCommand,
  conceptHelpDialogOpen,
  subscribeConceptHelpDialog,
} from './help-dialog.ts';
import {
  CONCEPT_HELP_CATEGORIES,
  CONCEPT_HELP_ENTRIES,
  conceptHelpEntryShortcut,
  conceptHelpRunBlock,
  filterConceptHelpEntries,
  helpEntryNavigation,
} from './help.ts';
import type { ConceptHelpCategoryId, ConceptHelpEntry, ConceptHelpRunBlock } from './help.ts';
import {
  shortcutOverridesSnapshot,
  subscribeConceptShortcuts,
} from './shortcut-overrides.ts';
import './concept-help.css';

function blockTitle(block: ConceptHelpRunBlock, t: (key: string) => string): string | undefined {
  if (block === 'busy') return t('linux.busy');
  if (block === 'no_document') return t('concept.help.run_no_document');
  if (block === 'unavailable') return t('concept.help.run_unavailable');
  return undefined;
}

function HelpWindow() {
  const { t } = useI18n();
  const shell = useShell();
  const requestedCommand = useSyncExternalStore(
    subscribeConceptHelpDialog,
    conceptHelpDialogCommand,
    conceptHelpDialogCommand,
  );
  const [category, setCategory] = useState<ConceptHelpCategoryId>('all');
  const [query, setQuery] = useState('');
  const [selectedCommand, setSelectedCommand] = useState<string | null>(
    () => conceptHelpDialogCommand(),
  );
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const searchRef = useRef<HTMLInputElement>(null);
  const categoryRefs = useRef<Partial<Record<ConceptHelpCategoryId, HTMLButtonElement | null>>>({});
  const rowRefs = useRef<Map<string, HTMLButtonElement>>(new Map());
  const requestedRef = useRef<string | null>(requestedCommand);
  const busyRef = useRef(busy);
  busyRef.current = busy;
  const overrides = useSyncExternalStore(
    subscribeConceptShortcuts,
    shortcutOverridesSnapshot,
    shortcutOverridesSnapshot,
  );
  const rows = filterConceptHelpEntries(
    CONCEPT_HELP_ENTRIES,
    category,
    query,
    overrides,
    t,
  );
  const visibleCommands = rows.map(entry => entry.command);
  const selected: ConceptHelpEntry | null = rows.find(entry => entry.command === selectedCommand)
    ?? rows[0]
    ?? null;
  const selectedShortcut = selected === null
    ? null
    : conceptHelpEntryShortcut(selected.command, overrides);
  const selectedRowCommand = selected === null ? null : selected.command;
  const shellBusy = busy || shell.pending;
  const block = selected === null
    ? null
    : conceptHelpRunBlock(
      selected.command,
      shell.canCommand(selected.command),
      shellBusy,
      shell.documentOpen,
    );

  // A deep link accepted while the window is already open replaces the
  // selection and clears any category/search restriction.
  useEffect(() => {
    if (requestedCommand === requestedRef.current) return;
    requestedRef.current = requestedCommand;
    setCategory('all');
    setQuery('');
    setError(null);
    setSelectedCommand(requestedCommand);
  }, [requestedCommand]);

  useEffect(() => {
    const previous = document.activeElement;
    searchRef.current?.focus();
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing || busyRef.current) return;
      event.preventDefault();
      event.stopPropagation();
      closeConceptHelpDialog();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => {
      window.removeEventListener('keydown', onKeyDown, true);
      if (previous instanceof HTMLElement && previous.isConnected) previous.focus();
    };
  }, []);

  // Scroll the deep-linked tool into view without taking focus from the search
  // field; user searches and category changes keep their existing selection.
  useEffect(() => {
    if (
      requestedCommand === null
      || selectedRowCommand === null
      || selectedRowCommand !== requestedCommand
    ) {
      return;
    }
    rowRefs.current.get(selectedRowCommand)?.scrollIntoView?.({ block: 'nearest' });
  }, [requestedCommand, selectedRowCommand]);

  function chooseCategory(id: ConceptHelpCategoryId): void {
    setCategory(id);
    setError(null);
  }

  function focusCategory(index: number): void {
    const count = CONCEPT_HELP_CATEGORIES.length;
    const next = CONCEPT_HELP_CATEGORIES[(index + count) % count];
    chooseCategory(next.id);
    categoryRefs.current[next.id]?.focus();
  }

  function onCategoryKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, index: number): void {
    if (event.key === 'ArrowDown' || event.key === 'ArrowRight') {
      event.preventDefault();
      focusCategory(index + 1);
    } else if (event.key === 'ArrowUp' || event.key === 'ArrowLeft') {
      event.preventDefault();
      focusCategory(index - 1);
    } else if (event.key === 'Home') {
      event.preventDefault();
      focusCategory(0);
    } else if (event.key === 'End') {
      event.preventDefault();
      focusCategory(CONCEPT_HELP_CATEGORIES.length - 1);
    }
  }

  // ArrowUp/ArrowDown/Home/End move focus between the visible help entries
  // with edge clamping; Enter/Space stay native button clicks. Modified keys
  // and IME composition are left to the browser and the other controls.
  function entryKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, command: string): void {
    if (
      event.nativeEvent.isComposing
      || event.keyCode === 229
      || event.altKey
      || event.ctrlKey
      || event.metaKey
      || event.shiftKey
    ) {
      return;
    }
    // Navigate only the rows that really exist and can take focus, so a
    // disabled or detached row is skipped instead of becoming a dead target.
    const focusableCommands = visibleCommands.filter(candidate => {
      const node = rowRefs.current.get(candidate);
      return node !== undefined && node.isConnected && !node.disabled;
    });
    const navigation = helpEntryNavigation(focusableCommands, command, event.key);
    if (!navigation.handled) return;
    event.preventDefault();
    event.stopPropagation();
    if (navigation.target === null) return;
    const next = rowRefs.current.get(navigation.target);
    if (next !== undefined && next.isConnected && !next.disabled) next.focus();
  }

  function selectEntry(entry: ConceptHelpEntry): void {
    setSelectedCommand(entry.command);
    setError(null);
  }

  async function runSelected(): Promise<void> {
    if (selected === null) return;
    const command = selected.command;
    if (conceptHelpRunBlock(
      command,
      shell.canCommand(command),
      busy || shell.pending,
      shell.documentOpen,
    ) !== null) return;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(command);
    } catch (reason) {
      setError(t('concept.help.run_failed', {
        reason: reason instanceof Error ? reason.message : String(reason ?? ''),
      }));
      setBusy(false);
      return;
    }
    setBusy(false);
    closeConceptHelpDialog();
  }

  return (
    <div
      className="concept-help-layer"
      onPointerDown={event => {
        if (event.target === event.currentTarget && !busy) closeConceptHelpDialog();
      }}
    >
      <section
        className="concept-help"
        role="dialog"
        aria-modal="true"
        aria-labelledby="concept-help-title"
      >
        <header className="concept-help__titlebar">
          <span className="concept-help__title-icon" aria-hidden="true">
            <Icon name="info" size={16} />
          </span>
          <h2 id="concept-help-title" className="concept-help__title">
            {t('concept.tool.help_center')}
          </h2>
          <button
            type="button"
            className="concept-help__close-x"
            aria-label={t('concept.help.close')}
            title={t('concept.help.close')}
            onClick={closeConceptHelpDialog}
          >
            <Icon name="close" size={14} />
          </button>
        </header>
        <div className="concept-help__body">
          <nav className="concept-help__categories" aria-label={t('concept.help.categories')}>
            {CONCEPT_HELP_CATEGORIES.map((entry, index) => {
              const active = entry.id === category;
              return (
                <button
                  key={entry.id}
                  ref={node => { categoryRefs.current[entry.id] = node; }}
                  type="button"
                  className={`concept-help__category${active ? ' is-active' : ''}`}
                  aria-current={active ? 'page' : undefined}
                  onClick={() => chooseCategory(entry.id)}
                  onKeyDown={event => onCategoryKeyDown(event, index)}
                >
                  {t(entry.labelKey)}
                </button>
              );
            })}
          </nav>
          <div className="concept-help__main">
            <div className="concept-help__search">
              <span className="concept-help__search-icon" aria-hidden="true">
                <Icon name="search" size={13} />
              </span>
              <input
                ref={searchRef}
                type="search"
                className="concept-help__search-input"
                aria-label={t('concept.help.search_label')}
                placeholder={t('concept.help.search_placeholder')}
                value={query}
                onChange={event => setQuery(event.target.value)}
              />
            </div>
            <div className="concept-help__workspace">
              <div className="concept-help__results">
                <ul className="concept-help__list" aria-label={t('concept.help.results')}>
                  {rows.length === 0 ? (
                    <li className="concept-help__empty" role="status">
                      {t('concept.help.empty')}
                    </li>
                  ) : rows.map(entry => {
                    const shortcut = conceptHelpEntryShortcut(entry.command, overrides);
                    const isSelected = selected !== null && selected.command === entry.command;
                    return (
                      <li key={entry.command}>
                        <button
                          ref={node => {
                            if (node === null) rowRefs.current.delete(entry.command);
                            else rowRefs.current.set(entry.command, node);
                          }}
                          type="button"
                          data-help-entry={entry.command}
                          className={`concept-help__row${isSelected ? ' is-selected' : ''}`}
                          aria-pressed={isSelected}
                          onClick={() => selectEntry(entry)}
                          onKeyDown={event => entryKeyDown(event, entry.command)}
                        >
                          <span className="concept-help__row-icon" aria-hidden="true">
                            <Icon name={entry.icon} size={15} />
                          </span>
                          <span className="concept-help__row-label">{t(entry.labelKey)}</span>
                          {shortcut === null ? null : (
                            <span className="concept-help__row-key">{shortcut}</span>
                          )}
                        </button>
                      </li>
                    );
                  })}
                </ul>
              </div>
              <section
                className="concept-help__detail"
                aria-label={t('concept.help.detail')}
                aria-live="polite"
              >
                {selected === null ? (
                  <p className="concept-help__detail-empty" role="status">
                    {t('concept.help.select_tool')}
                  </p>
                ) : (
                  <>
                    <h3 className="concept-help__detail-title">{t(selected.labelKey)}</h3>
                    <p className="concept-help__hint">
                      {selected.hintKey === null
                        ? t('concept.help.no_hint')
                        : t(selected.hintKey)}
                    </p>
                    <dl className="concept-help__facts">
                      <div className="concept-help__fact">
                        <dt>{t('concept.help.shortcut')}</dt>
                        <dd>{selectedShortcut ?? t('concept.help.shortcut_none')}</dd>
                      </div>
                      <div className="concept-help__fact">
                        <dt>{t('concept.help.command')}</dt>
                        <dd>
                          <code className="concept-help__command">{selected.command}</code>
                        </dd>
                      </div>
                    </dl>
                    {error === null ? null : (
                      <p className="concept-help__error" role="alert">{error}</p>
                    )}
                    <button
                      type="button"
                      className="concept-help__run"
                      disabled={block !== null}
                      title={block === null ? undefined : blockTitle(block, t)}
                      aria-busy={busy || undefined}
                      onClick={() => { void runSelected(); }}
                    >
                      {t('concept.help.run')}
                    </button>
                  </>
                )}
              </section>
            </div>
          </div>
        </div>
        <footer className="concept-help__footer">
          <span>{t('concept.help.subtitle')}</span>
        </footer>
      </section>
    </div>
  );
}

/** The concept Help Center window; mounted by the dialog host. */
export function ConceptHelpDialog() {
  const open = useSyncExternalStore(
    subscribeConceptHelpDialog,
    conceptHelpDialogOpen,
    conceptHelpDialogOpen,
  );
  if (!open) return null;
  return <HelpWindow />;
}
