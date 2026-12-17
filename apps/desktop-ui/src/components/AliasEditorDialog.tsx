// AutoCAD-style Alias Editor dialog (bare ALIASEDIT).
//
// Reads the durable runtime alias rows from `cad_status.runtimeAliases[]` and
// dispatches the real typed commands `ALIASEDIT ADD <alias> <target>` and
// `ALIASEDIT REMOVE <alias>`. The host persists the validated runtime set
// through its preference document (never acad.pgp), consults it before shipped
// aliases, and keeps shipped aliases read-only with essential commands
// unshadowable. This dialog only stages the local draft and never invents a
// configuration file editor.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { commandAliases, commandCatalog } from '../commands/commands.ts';
import {
  aliasAddCommand,
  aliasEditorRows,
  aliasNameErrorKey,
  aliasRemoveCommand,
  aliasTargetErrorKey,
} from '../cad/alias-editor.ts';
import type { CadRuntimeAlias } from '../cad/cad-status.ts';
import './alias-editor.css';

export interface AliasEditorDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function AliasEditorDialog({ onClose }: AliasEditorDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const rows = useMemo(() => aliasEditorRows(shell.status), [shell.status?.runtimeAliases]);
  const initial = rows[0] ?? null;
  const [selected, setSelected] = useState<string | null>(initial?.alias ?? null);
  const [draftingNew, setDraftingNew] = useState(false);
  const [alias, setAlias] = useState(initial?.alias ?? '');
  const [target, setTarget] = useState(initial?.command ?? '');
  const [confirmRemove, setConfirmRemove] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const pendingRef = useRef<string | null>(null);
  const aliasRef = useRef<HTMLInputElement | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  const selectedRow = rows.find(row => row.alias === selected) ?? null;

  const shippedAliases = useMemo(() => {
    const set = new Set<string>();
    for (const row of shell.commandAliases as readonly { alias?: unknown }[]) {
      if (typeof row?.alias === 'string' && row.alias.trim() !== '') set.add(row.alias.trim().toUpperCase());
    }
    for (const row of commandAliases()) set.add(row.alias.trim().toUpperCase());
    return [...set];
  }, [shell.commandAliases]);

  const knownTargets = useMemo(() => {
    const set = new Set<string>();
    for (const name of commandCatalog()) set.add(name.trim().toUpperCase());
    for (const row of shell.commandAliases as readonly { alias?: unknown; target?: unknown; command?: unknown }[]) {
      if (typeof row?.alias === 'string') set.add(row.alias.trim().toUpperCase());
      if (typeof row?.target === 'string') set.add(row.target.trim().toUpperCase());
      if (typeof row?.command === 'string') set.add(row.command.trim().toUpperCase());
    }
    for (const row of commandAliases()) {
      set.add(row.alias.trim().toUpperCase());
      set.add(row.target.trim().toUpperCase());
    }
    set.delete('');
    return [...set];
  }, [shell.commandAliases]);

  useEffect(() => {
    const pending = pendingRef.current;
    const pendingRow = pending === null
      ? undefined
      : rows.find(row => row.alias.toUpperCase() === pending.toUpperCase());
    if (pendingRow) {
      pendingRef.current = null;
      setDraftingNew(false);
      setSelected(pendingRow.alias);
      setAlias(pendingRow.alias);
      setTarget(pendingRow.command);
      return;
    }
    if (draftingNew) return;
    if (selected !== null && rows.some(row => row.alias === selected)) return;
    const fallback = rows[0] ?? null;
    if (selected !== (fallback?.alias ?? null)) {
      setSelected(fallback?.alias ?? null);
      setAlias(fallback?.alias ?? '');
      setTarget(fallback?.command ?? '');
    }
  }, [rows, selected, draftingNew]);

  useEffect(() => {
    if (confirmRemove && selectedRow === null) setConfirmRemove(false);
  }, [confirmRemove, selectedRow]);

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

  function choose(row: CadRuntimeAlias) {
    setDraftingNew(false);
    setSelected(row.alias);
    setAlias(row.alias);
    setTarget(row.command);
    setConfirmRemove(false);
    setError(null);
  }

  function startNew() {
    setDraftingNew(true);
    setSelected(null);
    setAlias('');
    setTarget('');
    setConfirmRemove(false);
    setError(null);
    aliasRef.current?.focus?.({ preventScroll: true });
  }

  async function submitAdd(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const errorKey = aliasNameErrorKey(alias, rows, shippedAliases)
      ?? aliasTargetErrorKey(target, knownTargets);
    if (errorKey !== null) {
      setError(t(errorKey));
      return;
    }
    const line = aliasAddCommand(alias, target);
    if (line === null || busy) return;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(line);
      pendingRef.current = alias.trim().toUpperCase();
      setDraftingNew(false);
      setConfirmRemove(false);
    } catch (reason) {
      setError(t('alias_editor.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  async function confirmRemoveNow() {
    if (!selectedRow || busy) return;
    const line = aliasRemoveCommand(selectedRow.alias);
    if (line === null) {
      setError(t('alias_editor.error.alias_invalid'));
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(line);
      setConfirmRemove(false);
    } catch (reason) {
      setError(t('alias_editor.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  const disabled = busy || !hasDocument;

  return createPortal(
    <div
      className="alias-editor__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        className="alias-editor"
        role="dialog"
        aria-modal="true"
        aria-labelledby="alias-editor-heading"
        data-testid="alias-editor"
      >
        <header className="alias-editor__head">
          <h2 id="alias-editor-heading"><Icon name="terminal" size={15} />{t('alias_editor.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="alias-editor__body">
          <p className="alias-editor__hint">{t('alias_editor.hint')}</p>
          {!hasDocument ? (
            <p className="alias-editor__notice" role="status">{t('alias_editor.no_document')}</p>
          ) : (
            <div className="alias-editor__layout">
              <div className="alias-editor__left">
                <h3 className="alias-editor__section">{t('alias_editor.runtime')}</h3>
                {rows.length === 0 ? (
                  <p className="alias-editor__notice">{t('alias_editor.empty')}</p>
                ) : (
                  <ul className="alias-editor__list" role="list">
                    {rows.map(row => (
                      <li key={row.alias}>
                        <button
                          type="button"
                          className={['alias-editor__row', row.alias === selected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                          aria-pressed={row.alias === selected}
                          data-alias-name={row.alias}
                          disabled={disabled}
                          onClick={() => choose(row)}
                        >
                          <span className="alias-editor__row-name" title={row.alias}>{row.alias}</span>
                          <span className="alias-editor__row-arrow">→</span>
                          <span className="alias-editor__row-target" title={row.command}>{row.command}</span>
                        </button>
                      </li>
                    ))}
                  </ul>
                )}
                <div className="alias-editor__actions">
                  <Button
                    size="xs"
                    icon="plus"
                    iconSize={13}
                    disabled={disabled}
                    onClick={startNew}
                  >
                    {t('alias_editor.new')}
                  </Button>
                  <Button
                    size="xs"
                    icon="trash"
                    iconSize={13}
                    disabled={disabled || !selectedRow || draftingNew}
                    onClick={() => { setConfirmRemove(true); setError(null); }}
                  >
                    {t('alias_editor.remove')}
                  </Button>
                </div>
                {confirmRemove && selectedRow ? (
                  <div className="alias-editor__confirm" role="alert">
                    <span>{t('alias_editor.delete_confirm', { alias: selectedRow.alias })}</span>
                    <Button
                      size="xs"
                      variant="solid"
                      icon="trash"
                      iconSize={13}
                      disabled={busy}
                      onClick={() => { void confirmRemoveNow(); }}
                    >
                      {t('alias_editor.remove')}
                    </Button>
                    <Button size="xs" disabled={busy} onClick={() => setConfirmRemove(false)}>
                      {t('dialog.options.cancel')}
                    </Button>
                  </div>
                ) : null}
                <form className="alias-editor__inline" onSubmit={event => { void submitAdd(event); }}>
                  <h4 className="alias-editor__inline-title">{t('alias_editor.form_title')}</h4>
                  <label className="alias-editor__field">
                    <span>{t('alias_editor.alias')}</span>
                    <input
                      id="alias-editor-alias"
                      ref={aliasRef}
                      type="text"
                      value={alias}
                      autoComplete="off"
                      spellCheck={false}
                      disabled={disabled}
                      onChange={event => { setAlias(event.target.value); setError(null); }}
                    />
                  </label>
                  <label className="alias-editor__field">
                    <span>{t('alias_editor.target')}</span>
                    <input
                      id="alias-editor-target"
                      type="text"
                      value={target}
                      autoComplete="off"
                      spellCheck={false}
                      disabled={disabled}
                      onChange={event => { setTarget(event.target.value); setError(null); }}
                    />
                  </label>
                  <div className="alias-editor__inline-actions">
                    <Button type="submit" variant="solid" size="xs" icon="check" iconSize={13} disabled={disabled}>
                      {t('alias_editor.add')}
                    </Button>
                  </div>
                </form>
              </div>
              <div className="alias-editor__right">
                <div className="alias-editor__card">
                  <h3 className="alias-editor__card-title">{t('alias_editor.selected_section')}</h3>
                  {selectedRow ? (
                    <>
                      <p className="alias-editor__alias-name" title={selectedRow.alias}>{selectedRow.alias}</p>
                      <dl className="alias-editor__details">
                        <dt>{t('alias_editor.target_label')}</dt>
                        <dd>{selectedRow.command}</dd>
                      </dl>
                    </>
                  ) : (
                    <p className="alias-editor__notice">{t('alias_editor.empty')}</p>
                  )}
                </div>
                <div className="alias-editor__card">
                  <h3 className="alias-editor__card-title">{t('alias_editor.resolution_section')}</h3>
                  <p className="alias-editor__note">{t('alias_editor.note_runtime')}</p>
                  <p className="alias-editor__note">{t('alias_editor.note_removal')}</p>
                </div>
              </div>
            </div>
          )}
          {error !== null ? <p className="alias-editor__error" role="alert">{error}</p> : null}
        </div>
        <footer className="alias-editor__footer">
          <Button onClick={onClose}>{t('dialog.options.close')}</Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
