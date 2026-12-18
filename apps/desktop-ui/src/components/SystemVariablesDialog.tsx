// AutoCAD-style System Variables dialog (bare SYSVDLG).
//
// Reads the closed modelled SETVAR set from `cad_status.systemVariables[]` with
// live values + kinds (or explicit absent reasons) and the session-only
// SYSVARMONITOR watch flag, then edits through the real `SYSVDLG <name> <value>`
// command and toggles watching through `SYSVARMONITOR ADD|REMOVE <name>`. The
// host owns validation and every write; variables outside the modelled set and
// `.svf` files are not faked here.
import React, { useEffect, useMemo, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  filterSystemVariables,
  systemVariableMetadata,
  systemVariableRows,
  systemVariableReferenceSavedInKey,
  systemVariableSavedInKey,
  watchedSystemVariableRows,
  systemVariableSetCommand,
  systemVariableValueErrorKey,
  systemVariableWatchCommand,
} from '../cad/system-variables.ts';
import './system-variables.css';

export interface SystemVariablesDialogProps {
  readonly onClose: () => void;
  /** Open as the System Variable Monitor surface, defaulting to watched rows. */
  readonly monitor?: boolean;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function SystemVariablesDialog({ onClose, monitor = false }: SystemVariablesDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const rows = useMemo(() => systemVariableRows(shell.status), [shell.status?.systemVariables]);
  const [query, setQuery] = useState('');
  const [watchedOnly, setWatchedOnly] = useState(monitor);
  const candidates = useMemo(
    () => (watchedOnly ? watchedSystemVariableRows(rows) : rows),
    [rows, watchedOnly],
  );
  const filtered = useMemo(
    () => filterSystemVariables(candidates, query, t),
    [candidates, query, t],
  );
  const [selected, setSelected] = useState<string | null>(() => {
    const list = systemVariableRows(shell.status);
    const scoped = monitor ? watchedSystemVariableRows(list) : list;
    return scoped.find(row => row.name === 'PDMODE')?.name
      ?? scoped[0]?.name
      ?? list.find(row => row.name === 'PDMODE')?.name
      ?? list[0]?.name
      ?? null;
  });
  const [draft, setDraft] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;
  const selectedRow = rows.find(row => row.name === selected) ?? null;
  const metadata = selectedRow ? systemVariableMetadata(selectedRow.name) : null;

  useEffect(() => {
    if (selected !== null && rows.some(row => row.name === selected)) {
      if (watchedOnly && selectedRow !== null && !selectedRow.watched) {
        const first = rows.find(row => row.watched);
        if (first) setSelected(first.name);
      }
      return;
    }
    const fallback = (watchedOnly ? rows.find(row => row.watched) : rows[0])?.name ?? null;
    if (selected !== fallback) setSelected(fallback);
  }, [rows, selected, selectedRow, watchedOnly]);

  useEffect(() => {
    setDraft(null);
    setError(null);
  }, [selected]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  async function apply(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedRow || busy) return;
    const errorKey = systemVariableValueErrorKey(draft ?? '');
    if (errorKey !== null) {
      setError(t(errorKey));
      return;
    }
    const line = systemVariableSetCommand(selectedRow.name, draft);
    if (line === null) return;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(line);
      setDraft(null);
    } catch (reason) {
      setError(t('system_variables.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  async function toggleWatch() {
    if (!selectedRow || busy) return;
    const line = systemVariableWatchCommand(selectedRow.name, selectedRow.watched);
    if (line === null) return;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(line);
    } catch (reason) {
      setError(t('system_variables.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  const activeValue = draft ?? selectedRow?.value ?? '';
  const disabled = busy || !hasDocument || selectedRow === null;

  return createPortal(
    <div
      className="sysvar__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        className="sysvar"
        role="dialog"
        aria-modal="true"
        aria-labelledby="sysvar-heading"
        data-testid={monitor ? 'system-variable-monitor' : 'system-variables'}
      >
        <header className="sysvar__head">
          <h2 id="sysvar-heading">
            <Icon name="settings" size={15} />
            {t(monitor ? 'system_variable_monitor.title' : 'system_variables.title')}
          </h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="sysvar__body">
          <p className="sysvar__hint">
            {t(monitor ? 'system_variable_monitor.hint' : 'system_variables.hint')}
          </p>
          {!hasDocument ? (
            <p className="sysvar__notice" role="status">{t('system_variables.no_document')}</p>
          ) : rows.length === 0 ? (
            <p className="sysvar__notice" role="status">{t('system_variables.empty')}</p>
          ) : (
            <div className="sysvar__layout">
              <div className="sysvar__left">
                <h3 className="sysvar__section">
                  {t('system_variables.variables')}
                  <span className="sysvar__count">{filtered.length}/{rows.length}</span>
                </h3>
                <label className="sysvar__filter">
                  <span>{t('system_variables.filter')}</span>
                  <input
                    id="sysvar-filter"
                    type="text"
                    value={query}
                    placeholder={t('system_variables.filter_placeholder')}
                    autoComplete="off"
                    spellCheck={false}
                    disabled={busy}
                    onChange={event => setQuery(event.target.value)}
                  />
                </label>
                <label className="sysvar__check">
                  <input
                    id="sysvar-watched-only"
                    type="checkbox"
                    checked={watchedOnly}
                    disabled={busy}
                    onChange={event => setWatchedOnly(event.target.checked)}
                  />
                  <span>{t('system_variables.watched_only')}</span>
                </label>
                {candidates.length === 0 ? (
                  <p className="sysvar__notice">
                    {t(monitor ? 'system_variable_monitor.no_watched' : 'system_variables.empty')}
                  </p>
                ) : filtered.length === 0 ? (
                  <p className="sysvar__notice">{t('system_variables.no_match')}</p>
                ) : (
                  <ul className="sysvar__list" role="list">
                    {filtered.map(row => (
                      <li key={row.name}>
                        <button
                          type="button"
                          className={['sysvar__row', row.name === selected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                          aria-pressed={row.name === selected}
                          aria-current={row.name === selected ? 'true' : undefined}
                          data-sysvar-name={row.name}
                          disabled={busy}
                          onClick={() => setSelected(row.name)}
                        >
                          <span className="sysvar__row-name" title={row.name}>{row.name}</span>
                          <span className="sysvar__row-value" title={row.value ?? row.absent ?? ''}>
                            {row.value ?? t('system_variables.not_stored')}
                          </span>
                          {row.watched ? (
                            <span className="sysvar__badge">{t('system_variables.watched')}</span>
                          ) : null}
                        </button>
                      </li>
                    ))}
                  </ul>
                )}
              </div>
              <div className="sysvar__right">
                {selectedRow ? (
                  <>
                    <div className="sysvar__card">
                      <h3 className="sysvar__card-title">{t('system_variables.selected_section')}</h3>
                      <p className="sysvar__var-name" title={selectedRow.name}>{selectedRow.name}</p>
                      <dl className="sysvar__details">
                        <dt>{t('system_variables.kind')}</dt><dd>{selectedRow.kind ?? '—'}</dd>
                        <dt>{t('system_variables.value')}</dt><dd>{selectedRow.value ?? '—'}</dd>
                        <dt>{t('system_variables.initial_value')}</dt>
                        <dd data-sysvar-meta="initial" title={t('system_variables.reference_note')}>
                          {metadata?.initial ?? '—'}
                        </dd>
                        <dt>{t('system_variables.saved_in')}</dt>
                        <dd data-sysvar-meta="saved-in">
                          {metadata === null
                            ? '—'
                            : metadata.referenceSavedIn !== null
                              ? t('system_variables.saved_in_with_reference', {
                                  build: t(systemVariableSavedInKey(metadata.savedIn)),
                                  reference: t(
                                    systemVariableReferenceSavedInKey(metadata.referenceSavedIn),
                                  ),
                                })
                              : t(systemVariableSavedInKey(metadata.savedIn))}
                        </dd>
                      </dl>
                      <div className="sysvar__description" data-sysvar-meta="description">
                        <span className="sysvar__description-label">
                          {t('system_variables.description')}
                        </span>
                        <p className="sysvar__description-text">
                          {metadata === null ? '—' : t(metadata.descriptionKey)}
                        </p>
                      </div>
                      <p className="sysvar__reference-note">
                        {t('system_variables.reference_note')}
                      </p>
                      {selectedRow.absent !== null ? (
                        <p className="sysvar__warning">
                          {t('system_variables.absent_detail', { reason: selectedRow.absent })}
                        </p>
                      ) : null}
                      <div className="sysvar__watch-actions">
                        <Button
                          size="xs"
                          icon={selectedRow.watched ? 'eyeOff' : 'eye'}
                          iconSize={13}
                          disabled={disabled}
                          onClick={() => { void toggleWatch(); }}
                        >
                          {t(selectedRow.watched ? 'system_variables.unwatch' : 'system_variables.watch')}
                        </Button>
                      </div>
                      <p className="sysvar__note">{t('system_variables.monitor_note')}</p>
                    </div>
                    <form className="sysvar__card" onSubmit={event => { void apply(event); }}>
                      <h3 className="sysvar__card-title">{t('system_variables.edit_section')}</h3>
                      <label className="sysvar__field">
                        <span>{t('system_variables.value_label')}</span>
                        <input
                          id="sysvar-value"
                          type="text"
                          value={activeValue}
                          autoComplete="off"
                          spellCheck={false}
                          disabled={disabled}
                          onChange={event => { setDraft(event.target.value); setError(null); }}
                        />
                      </label>
                      <div className="sysvar__inline-actions">
                        <Button
                          size="xs"
                          disabled={disabled || draft === null}
                          onClick={() => { setDraft(null); setError(null); }}
                        >
                          {t('system_variables.reset')}
                        </Button>
                        <Button
                          type="submit"
                          variant="solid"
                          size="xs"
                          icon="check"
                          iconSize={13}
                          disabled={disabled || draft === null}
                        >
                          {t('system_variables.apply')}
                        </Button>
                      </div>
                    </form>
                  </>
                ) : (
                  <p className="sysvar__notice">{t('system_variables.empty')}</p>
                )}
              </div>
            </div>
          )}
          {error !== null ? <p className="sysvar__error" role="alert">{error}</p> : null}
        </div>
        <footer className="sysvar__footer">
          <Button onClick={onClose}>{t('dialog.options.close')}</Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
