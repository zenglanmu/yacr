// The Help Center window: a fixed overlay with a category sidebar, a searchable
// list of the real concept tools and the selected tool's details. The entries
// come from the real toolbar/menu commands; the shortcut column follows the
// live override store. Run Tool goes through the shell's one command funnel and
// disabled buttons carry a neutral title. The shared state, store reads,
// effects and actions live in `useConceptHelpDialog.ts`; this module renders
// the window from that single state owner and hosts the open flag.
import { useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import { closeConceptHelpDialog, conceptHelpDialogOpen, subscribeConceptHelpDialog } from './help-dialog.ts';
import { CONCEPT_HELP_CATEGORIES, conceptHelpEntryShortcut } from './help.ts';
import type { ConceptHelpRunBlock } from './help.ts';
import { useConceptHelpDialog } from './useConceptHelpDialog.ts';
import './concept-help.css';

function blockTitle(block: ConceptHelpRunBlock, t: (key: string) => string): string | undefined {
  if (block === 'busy') return t('linux.busy');
  if (block === 'no_document') return t('concept.help.run_no_document');
  if (block === 'unavailable') return t('concept.help.run_unavailable');
  return undefined;
}

function HelpWindow() {
  const {
    t,
    category,
    query,
    setQuery,
    error,
    busy,
    searchRef,
    categoryRefs,
    rowRefs,
    overrides,
    rows,
    selected,
    selectedShortcut,
    block,
    chooseCategory,
    onCategoryKeyDown,
    entryKeyDown,
    selectEntry,
    runSelected,
  } = useConceptHelpDialog();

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
