// The concept profile's Components tray body.
//
// The list is the drawing's real block-definition projection: `cad_status.blocks`
// supplies every name and member count, the search box only filters that list in
// the chrome (it never writes the drawing), and a command is sent only for a
// named row. The five actions are the ordinary typed selectors:
//   * Insert (the row button, double-click, or Enter/Space on the focused row)
//     -> `INSERT <name>` through the shell command funnel;
//   * Create from selection -> `BLOCK <name>` through the shell command funnel;
//   * Make unique -> `MAKEUNIQUE` through the shell command funnel;
//   * Replace selected -> `REPLACECOMPONENT <name>` through the existing
//     `cad_command` call so the host's own refusal sentence can be shown;
//   * Explode -> `EXPLODE` through the shell command funnel.
// No thumbnail, collection or row is invented: an unnamed definition keeps a
// neutral preview and disables its command, and the rendered list stays capped
// at 12 rows while the counts report what the status actually holds.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { blocksOf } from '../../cad/cad-status.ts';
import { selectionCount } from '../../cad/selection-wire.ts';
import { invoke } from '../../host/invoke.ts';
import {
  componentActionGates,
  componentDefineCommand,
  componentExplodeCommand,
  componentMakeUniqueCommand,
  componentMonogram,
  componentPanelRows,
  componentReplaceCommand,
  componentRowInsertCommand,
} from './components.ts';
import { componentRowFocusByKey } from './components-row-focus.ts';
import './concept-components.css';

/** The host's own sentence for a non-ack answer, never a re-worded refusal. */
function refusalText(answer: unknown, command: string): string {
  if (answer && typeof answer === 'object') {
    const record = answer as Record<string, unknown>;
    for (const key of ['error', 'reason', 'message']) {
      const value = record[key];
      if (typeof value === 'string' && value !== '') return value;
    }
  }
  return command;
}

export function ComponentsPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const [name, setName] = useState('');
  const [query, setQuery] = useState('');
  const [insertError, setInsertError] = useState('');
  const [replaceError, setReplaceError] = useState('');
  const [explodeError, setExplodeError] = useState('');
  const documentLabel = shell.status?.documentLabel ?? null;
  const documentRef = useRef<string | null>(documentLabel);
  documentRef.current = documentLabel;
  const blocks = blocksOf(shell.status);
  const selected = selectionCount(shell.status?.selection);
  const listing = useMemo(() => componentPanelRows(blocks, query), [blocks, query]);

  // A document switch clears only the local draft and error text; the block
  // table, selection, gates and the command funnel stay untouched. The first
  // mount runs the same reset against already-empty state, which is a no-op.
  useEffect(() => {
    setName('');
    setQuery('');
    setInsertError('');
    setReplaceError('');
    setExplodeError('');
  }, [documentLabel]);

  if (documentLabel === null) {
    return <p className="concept-panel__hint">{t('concept.components.no_document')}</p>;
  }

  const defineCommand = componentDefineCommand(name);
  const gates = componentActionGates({
    insertCommandAvailable: shell.canCommand('INSERT') && !shell.loading,
    defineCommandAvailable: shell.canCommand('BLOCK'),
    makeUniqueCommandAvailable: shell.canCommand('MAKEUNIQUE'),
    replaceCommandAvailable: shell.canCommand('REPLACECOMPONENT'),
    explodeCommandAvailable: shell.canCommand('EXPLODE'),
    selected,
    hasName: defineCommand !== null,
  });
  const unavailable = t('concept.components.unavailable');
  const trimmedQuery = query.trim();

  const createHint = selected === 0
    ? t('concept.components.create_no_selection')
    : defineCommand === null
      ? t('concept.components.name_required')
      : !gates.canCreate
        ? unavailable
        : undefined;
  const makeUniqueHint = selected === 0
    ? t('concept.components.make_unique_no_selection')
    : !gates.canMakeUnique
      ? unavailable
      : undefined;
  const explodeHint = selected === 0
    ? t('concept.components.explode_no_selection')
    : !gates.canExplode
      ? unavailable
      : undefined;

  /** The one Insert path for the row button, row double-click and row keys. */
  const insertComponent = (command: string | null) => {
    if (command === null || !gates.canInsert) return;
    setInsertError('');
    const documentAtStart = documentRef.current;
    void shell.submitCommand(command).catch((reason: unknown) => {
      if (documentRef.current !== documentAtStart) return;
      setInsertError(reason instanceof Error ? reason.message : String(reason));
    });
  };

  const explodeSelected = () => {
    if (!gates.canExplode) return;
    setExplodeError('');
    const documentAtStart = documentRef.current;
    void shell.submitCommand(componentExplodeCommand()).catch((reason: unknown) => {
      if (documentRef.current !== documentAtStart) return;
      setExplodeError(reason instanceof Error ? reason.message : String(reason));
    });
  };

  const replaceSelected = async (command: string | null) => {
    const documentAtStart = documentRef.current;
    setReplaceError('');
    if (command === null) {
      setReplaceError(t('concept.components.replace_invalid'));
      return;
    }
    try {
      const answer = await invoke('cad_command', { command });
      if (documentRef.current !== documentAtStart) return;
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(refusalText(answer, command));
      }
    } catch (reason: unknown) {
      if (documentRef.current !== documentAtStart) return;
      setReplaceError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  // Arrow Up/Down/Home/End move focus between the painted component rows; the
  // currently rendered, focusable rows are read from the DOM at key time, so
  // search filtering and rows without Insert stay out. Enter/Space, IME,
  // modifier chords and inner row buttons keep their own behavior.
  const navigateRow = (event: React.KeyboardEvent<HTMLLIElement>): boolean => {
    if (event.defaultPrevented || event.target !== event.currentTarget) return false;
    const scope = event.currentTarget.closest('.concept-components__list');
    const rows = scope === null
      ? []
      : Array.from(scope.querySelectorAll<HTMLElement>('.concept-components__row'));
    const handled = componentRowFocusByKey(
      rows,
      Number(event.currentTarget.dataset.componentRow),
      event.key,
      event.nativeEvent.isComposing || event.keyCode === 229,
      { ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey },
    );
    if (!handled) return false;
    event.preventDefault();
    event.stopPropagation();
    return true;
  };

  return (
    <div className="concept-components">
      <div className="concept-components__collection">
        <span className="concept-components__preview" aria-hidden="true">
          <Icon name="view" size={22} />
        </span>
        <span className="concept-components__collectionText">
          <span className="concept-components__collectionName">
            {t('concept.components.in_model')}
          </span>
          <span className="concept-components__collectionCount">
            {t('concept.components.count', { count: listing.total })}
          </span>
        </span>
      </div>

      <p className="concept-components__hint">
        {t('concept.components.hint')} {t('concept.components.row_nav_hint')}
      </p>

      <div className="concept-components__toolbar" role="search" aria-label={t('concept.components.search')}>
        <span className="concept-components__toolbarLabel">{t('concept.components.in_model')}</span>
        <span className="concept-components__search">
          <Icon name="search" size={14} />
          <input
            type="search"
            className="concept-components__searchInput"
            value={query}
            placeholder={t('concept.components.search')}
            aria-label={t('concept.components.search')}
            autoComplete="off"
            spellCheck={false}
            onChange={event => setQuery(event.currentTarget.value)}
          />
          {query !== '' ? (
            <button
              type="button"
              className="concept-components__searchClear"
              title={t('concept.components.search_clear')}
              aria-label={t('concept.components.search_clear')}
              onClick={() => setQuery('')}
            >
              <Icon name="close" size={11} />
            </button>
          ) : null}
        </span>
      </div>

      {selected === 0 ? (
        <p className="concept-components__note">{t('concept.components.replace_no_selection')}</p>
      ) : (
        <p className="concept-components__selection">
          {t('concept.components.selection_count', { count: selected })}
        </p>
      )}
      <p className="concept-components__hint">{t('concept.components.replace_hint')}</p>
      {insertError !== '' ? (
        <p className="concept-components__note" role="alert">
          {t('concept.components.insert_failed', { reason: insertError })}
        </p>
      ) : null}
      {replaceError !== '' ? (
        <p className="concept-components__note" role="alert">{replaceError}</p>
      ) : null}

      {listing.total === 0 ? (
        <p className="concept-components__empty">{t('concept.components.empty')}</p>
      ) : listing.matched === 0 ? (
        <p className="concept-components__empty" role="status">
          {t('concept.components.search_empty', { query: trimmedQuery })}
        </p>
      ) : (
        <ul className="concept-components__list" aria-label={t('concept.components.in_model')}>
          {listing.rows.map((block, index) => {
            const displayName = block.name ?? t('concept.components.unnamed');
            const monogram = componentMonogram(block.name);
            const insertCommand = componentRowInsertCommand(block.name, {
              insertCommandAvailable: gates.canInsert,
              loading: shell.loading,
            });
            const replaceCommand = componentReplaceCommand(block.name);
            const insertDisabled = insertCommand === null;
            const replaceDisabled = replaceCommand === null || !gates.canReplace;
            const insertTitle = insertDisabled
              ? unavailable
              : t('concept.components.insert');
            const rowTitle = insertDisabled
              ? undefined
              : t('concept.components.double_click_hint');
            const replaceTitle = !replaceDisabled
              ? t('concept.components.replace')
              : replaceCommand === null
                ? unavailable
                : selected === 0
                  ? t('concept.components.replace_no_selection')
                  : unavailable;
            return (
              <li
                key={`${block.name ?? 'unnamed'}-${index}`}
                className="concept-components__row"
                data-component-row={index}
                title={rowTitle}
                tabIndex={insertDisabled ? undefined : 0}
                onDoubleClick={event => {
                  const target = event.target as HTMLElement | null;
                  if (target !== null && typeof target.closest === 'function' && target.closest('button') !== null) {
                    return;
                  }
                  insertComponent(insertCommand);
                }}
                onKeyDown={event => {
                  if (event.target !== event.currentTarget) return;
                  if (navigateRow(event)) return;
                  if (event.key !== 'Enter' && event.key !== ' ') return;
                  if (event.repeat) return;
                  event.preventDefault();
                  insertComponent(insertCommand);
                }}
              >
                <span className="concept-components__thumb" aria-hidden="true">
                  {monogram === '' ? <Icon name="view" size={18} /> : monogram}
                </span>
                <span className="concept-components__rowMain">
                  <span className="concept-components__rowName" title={displayName}>
                    {displayName}
                  </span>
                  <span className="concept-components__rowMeta">
                    {t('concept.components.members', { count: block.memberCount })}
                  </span>
                  <span className="concept-components__rowActions">
                    <button
                      type="button"
                      className="concept-components__action"
                      title={insertTitle}
                      disabled={insertDisabled}
                      onClick={() => insertComponent(insertCommand)}
                      onDoubleClick={event => event.stopPropagation()}
                    >
                      {t('concept.components.insert')}
                    </button>
                    <button
                      type="button"
                      className="concept-components__action"
                      title={replaceTitle}
                      disabled={replaceDisabled}
                      onClick={() => {
                        void replaceSelected(replaceCommand);
                      }}
                      onDoubleClick={event => event.stopPropagation()}
                    >
                      {t('concept.components.replace')}
                    </button>
                  </span>
                </span>
              </li>
            );
          })}
        </ul>
      )}
      {listing.truncated ? (
        <p className="concept-components__note">
          {t('concept.components.limit_hint', { shown: listing.rows.length, total: listing.matched })}
        </p>
      ) : null}

      <section className="concept-components__section">
        <p className="concept-components__sectionTitle">{t('concept.components.create_group')}</p>
        <div className="concept-components__create">
          <input
            type="text"
            className="concept-components__nameInput"
            value={name}
            placeholder={t('concept.components.name')}
            aria-label={t('concept.components.name')}
            onChange={event => setName(event.currentTarget.value)}
          />
          <button
            type="button"
            className="concept-components__action"
            title={createHint}
            disabled={!gates.canCreate}
            onClick={() => {
              if (defineCommand !== null) {
                shell.runCommand(defineCommand);
                setName('');
              }
            }}
          >
            {t('concept.components.create')}
          </button>
        </div>
        {selected === 0 ? (
          <p className="concept-components__note">{t('concept.components.create_no_selection')}</p>
        ) : null}
      </section>

      <section className="concept-components__section">
        <button
          type="button"
          className="concept-components__action"
          title={makeUniqueHint}
          disabled={!gates.canMakeUnique}
          onClick={() => shell.runCommand(componentMakeUniqueCommand())}
        >
          {t('concept.components.make_unique')}
        </button>
        <p className="concept-components__hint">{t('concept.components.make_unique_hint')}</p>
        {selected === 0 ? (
          <p className="concept-components__note">{t('concept.components.make_unique_no_selection')}</p>
        ) : null}
      </section>

      <section className="concept-components__section">
        <button
          type="button"
          className="concept-components__action"
          title={explodeHint}
          disabled={!gates.canExplode}
          onClick={explodeSelected}
        >
          {t('concept.components.explode')}
        </button>
        <p className="concept-components__hint">{t('concept.components.explode_hint')}</p>
        {selected === 0 ? (
          <p className="concept-components__note">{t('concept.components.explode_no_selection')}</p>
        ) : null}
        {explodeError !== '' ? (
          <p className="concept-components__note" role="alert">
            {t('concept.components.explode_failed', { reason: explodeError })}
          </p>
        ) : null}
      </section>
    </div>
  );
}
