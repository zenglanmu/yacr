// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// AutoCAD-style Alias Editor dialog (bare ALIASEDIT).
//
// Official 2024 structure: `Command Aliases` and `Shell Commands` tabs with
// Add / Remove / Edit / Confirm changes and OK / Apply / Close / Help. Only
// `Command Aliases` has a host model: the durable runtime alias rows from
// `cad_status.runtimeAliases[]`, written through the real typed commands
// `ALIASEDIT ADD <alias> <target>` and `ALIASEDIT REMOVE <alias>`. The host
// persists the validated set in its preference document (never acad.pgp),
// consults it before shipped aliases and keeps shipped aliases read-only with
// essential commands unshadowable. `Shell Commands` (DOS alias + command +
// prompt) has no host model and renders disabled `Not modelled` placeholders.
//
// Edit: the host has no rename/patch form, so an edit is REMOVE old alias then
// ADD new alias/target (two real writes, in that order), restoring the old row
// if the ADD fails after the REMOVE committed. Confirm changes (a session-local
// checkbox, default on) gates Remove and Edit. Every Add/Remove/Edit writes
// immediately, so Close only closes the dialog (and the visible note says so);
// OK commits a pending form draft then closes, Apply commits it and stays.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { commandAliases, commandCatalog } from '../commands/commands.ts';
import {
  ALIAS_EDITOR_SHELL_FIELDS,
  ALIAS_EDITOR_TABS,
  aliasAddCommand,
  aliasEditPlan,
  aliasEditorRows,
  aliasEditorTabLabelKey,
  aliasNameErrorKey,
  aliasRemoveCommand,
  aliasTargetErrorKey,
} from '../cad/alias-editor.ts';
import type { AliasEditPlan, AliasEditorTab } from '../cad/alias-editor.ts';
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
  const [tab, setTab] = useState<AliasEditorTab>('command_aliases');
  const [selected, setSelected] = useState<string | null>(initial?.alias ?? null);
  const [mode, setMode] = useState<'add' | 'edit'>('add');
  const [editingAlias, setEditingAlias] = useState<string | null>(null);
  const [alias, setAlias] = useState('');
  const [target, setTarget] = useState('');
  const [confirmChanges, setConfirmChanges] = useState(true);
  const [confirmRemove, setConfirmRemove] = useState(false);
  const [confirmEdit, setConfirmEdit] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const pendingRef = useRef<string | null>(null);
  const closeOnSuccessRef = useRef(false);
  const aliasRef = useRef<HTMLInputElement | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  const selectedRow = rows.find(row => row.alias === selected) ?? null;
  const editingRow = editingAlias === null
    ? null
    : rows.find(row => row.alias === editingAlias) ?? null;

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
      setSelected(pendingRow.alias);
      setMode('add');
      setEditingAlias(null);
      setAlias('');
      setTarget('');
      setConfirmEdit(false);
      return;
    }
    if (selected !== null && rows.some(row => row.alias === selected)) {
      if (mode === 'edit' && (editingAlias === null || !rows.some(row => row.alias === editingAlias))) {
        setMode('add');
        setEditingAlias(null);
        setAlias('');
        setTarget('');
        setConfirmEdit(false);
        setConfirmRemove(false);
      }
      return;
    }
    const fallback = rows[0] ?? null;
    setSelected(fallback?.alias ?? null);
    if (mode === 'edit') {
      setMode('add');
      setEditingAlias(null);
      setAlias('');
      setTarget('');
      setConfirmEdit(false);
    }
    setConfirmRemove(false);
  }, [rows, selected, mode, editingAlias]);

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

  const editPlanPreview = mode === 'edit' && editingRow !== null
    ? aliasEditPlan(editingRow, { alias, target }, rows, shippedAliases, knownTargets)
    : null;
  const hasDraft = mode === 'edit'
    ? (editPlanPreview !== null ? editPlanPreview.changed : alias.trim() !== '' || target.trim() !== '')
    : alias.trim() !== '' || target.trim() !== '';
  const disabled = busy || !hasDocument;

  function choose(row: CadRuntimeAlias) {
    setSelected(row.alias);
    setConfirmRemove(false);
    setConfirmEdit(false);
    setError(null);
    if (mode === 'edit') {
      setEditingAlias(row.alias);
      setAlias(row.alias);
      setTarget(row.command);
    }
  }

  function startAdd() {
    setMode('add');
    setEditingAlias(null);
    setAlias('');
    setTarget('');
    setConfirmRemove(false);
    setConfirmEdit(false);
    setError(null);
    aliasRef.current?.focus?.({ preventScroll: true });
  }

  function startEdit() {
    if (!selectedRow || busy) return;
    setMode('edit');
    setEditingAlias(selectedRow.alias);
    setAlias(selectedRow.alias);
    setTarget(selectedRow.command);
    setConfirmRemove(false);
    setConfirmEdit(false);
    setError(null);
    aliasRef.current?.focus?.({ preventScroll: true });
  }

  function toggleConfirmChanges(checked: boolean) {
    setConfirmChanges(checked);
    if (!checked) {
      setConfirmRemove(false);
      setConfirmEdit(false);
    }
  }

  function onTabKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, currentTab: AliasEditorTab) {
    const count = ALIAS_EDITOR_TABS.length;
    const index = ALIAS_EDITOR_TABS.indexOf(currentTab);
    let nextIndex = index;
    if (event.key === 'ArrowRight') nextIndex = (index + 1) % count;
    else if (event.key === 'ArrowLeft') nextIndex = (index - 1 + count) % count;
    else if (event.key === 'Home') nextIndex = 0;
    else if (event.key === 'End') nextIndex = count - 1;
    else return;
    event.preventDefault();
    const next = ALIAS_EDITOR_TABS[nextIndex];
    setTab(next);
    document.getElementById(`alias-editor-tab-${next}`)?.focus?.();
  }

  async function executeAdd(line: string, closeOnSuccess: boolean) {
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(line);
      pendingRef.current = alias.trim().toUpperCase();
      setMode('add');
      setEditingAlias(null);
      setAlias('');
      setTarget('');
      setConfirmRemove(false);
      setConfirmEdit(false);
      if (closeOnSuccess) onClose();
    } catch (reason) {
      setError(t('alias_editor.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  async function executeEdit(plan: AliasEditPlan, currentRow: CadRuntimeAlias, closeOnSuccess: boolean) {
    if (plan.lines.length < 2) return;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(plan.lines[0]);
    } catch (reason) {
      setBusy(false);
      setConfirmEdit(false);
      setError(t('alias_editor.error.failed', { reason: reasonText(reason) }));
      return;
    }
    try {
      await shell.submitCommand(plan.lines[1]);
    } catch (reason) {
      let rollbackFailed = false;
      let rollbackReason = '';
      if (plan.restoreLine !== null) {
        try {
          await shell.submitCommand(plan.restoreLine);
        } catch (restoreError) {
          rollbackFailed = true;
          rollbackReason = reasonText(restoreError);
        }
      } else {
        rollbackFailed = true;
      }
      setBusy(false);
      setConfirmEdit(false);
      if (rollbackFailed) {
        setError(t('alias_editor.error.edit_partial', {
          old: currentRow.alias,
          next: plan.nextAlias,
          reason: rollbackReason.length > 0
            ? `${reasonText(reason)}; ${rollbackReason}`
            : reasonText(reason),
        }));
      } else {
        setError(t('alias_editor.error.edit_rolled_back', { reason: reasonText(reason) }));
      }
      return;
    }
    pendingRef.current = plan.nextAlias;
    setMode('add');
    setEditingAlias(null);
    setAlias('');
    setTarget('');
    setConfirmEdit(false);
    setConfirmRemove(false);
    setBusy(false);
    if (closeOnSuccess) onClose();
  }

  function requestSubmit(closeOnSuccess: boolean) {
    if (busy) return;
    setError(null);
    if (mode === 'add') {
      const errorKey = aliasNameErrorKey(alias, rows, shippedAliases)
        ?? aliasTargetErrorKey(target, knownTargets);
      if (errorKey !== null) {
        setError(t(errorKey));
        return;
      }
      const line = aliasAddCommand(alias, target);
      if (line === null) return;
      void executeAdd(line, closeOnSuccess);
      return;
    }
    if (editingRow === null) {
      setError(t('alias_editor.error.edit_missing'));
      return;
    }
    const plan = aliasEditPlan(editingRow, { alias, target }, rows, shippedAliases, knownTargets);
    if (plan.errorKey !== null) {
      setError(t(plan.errorKey));
      return;
    }
    if (!plan.changed) {
      setError(t('alias_editor.error.no_changes'));
      return;
    }
    if (confirmChanges) {
      closeOnSuccessRef.current = closeOnSuccess;
      setConfirmEdit(true);
      return;
    }
    void executeEdit(plan, editingRow, closeOnSuccess);
  }

  async function confirmEditNow() {
    if (busy || editingRow === null) return;
    const plan = aliasEditPlan(editingRow, { alias, target }, rows, shippedAliases, knownTargets);
    if (plan.errorKey !== null) {
      setError(t(plan.errorKey));
      setConfirmEdit(false);
      return;
    }
    if (!plan.changed) {
      setError(t('alias_editor.error.no_changes'));
      setConfirmEdit(false);
      return;
    }
    await executeEdit(plan, editingRow, closeOnSuccessRef.current);
  }

  async function removeNow() {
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
      if (mode === 'edit' && editingAlias === selectedRow.alias) {
        setMode('add');
        setEditingAlias(null);
        setAlias('');
        setTarget('');
        setConfirmEdit(false);
      }
    } catch (reason) {
      setError(t('alias_editor.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  function requestRemove() {
    if (!selectedRow || busy) return;
    setError(null);
    if (confirmChanges) {
      setConfirmEdit(false);
      setConfirmRemove(true);
      return;
    }
    void removeNow();
  }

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
          <div className="alias-editor__tabs" role="tablist" aria-label={t('alias_editor.tabs_label')}>
            {ALIAS_EDITOR_TABS.map(entry => {
              const active = tab === entry;
              return (
                <button
                  key={entry}
                  id={`alias-editor-tab-${entry}`}
                  type="button"
                  role="tab"
                  aria-selected={active}
                  aria-controls={`alias-editor-panel-${entry}`}
                  tabIndex={active ? 0 : -1}
                  className={['alias-editor__tab', active ? 'is-selected' : ''].filter(Boolean).join(' ')}
                  onClick={() => setTab(entry)}
                  onKeyDown={event => onTabKeyDown(event, entry)}
                >
                  {t(aliasEditorTabLabelKey(entry))}
                </button>
              );
            })}
          </div>

          <div
            id="alias-editor-panel-command_aliases"
            role="tabpanel"
            aria-labelledby="alias-editor-tab-command_aliases"
            hidden={tab !== 'command_aliases'}
            className="alias-editor__panel"
          >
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
                      onClick={startAdd}
                    >
                      {t('alias_editor.new')}
                    </Button>
                    <Button
                      size="xs"
                      icon="trash"
                      iconSize={13}
                      disabled={disabled || !selectedRow || confirmEdit}
                      onClick={requestRemove}
                    >
                      {t('alias_editor.remove')}
                    </Button>
                    <Button
                      size="xs"
                      icon="pencil"
                      iconSize={13}
                      disabled={disabled || !selectedRow || confirmRemove}
                      onClick={startEdit}
                    >
                      {t('alias_editor.edit')}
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
                        onClick={() => { void removeNow(); }}
                      >
                        {t('alias_editor.remove')}
                      </Button>
                      <Button size="xs" disabled={busy} onClick={() => setConfirmRemove(false)}>
                        {t('dialog.options.cancel')}
                      </Button>
                    </div>
                  ) : null}
                  <form
                    className="alias-editor__inline"
                    onSubmit={event => { event.preventDefault(); requestSubmit(false); }}
                  >
                    <h4 className="alias-editor__inline-title">
                      {mode === 'edit' && editingRow
                        ? t('alias_editor.edit_form_title', { alias: editingRow.alias })
                        : t('alias_editor.form_title')}
                    </h4>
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
                    {confirmEdit && editingRow && editPlanPreview ? (
                      <div className="alias-editor__confirm" role="alert">
                        <span>
                          {t('alias_editor.edit_confirm', {
                            oldAlias: editingRow.alias,
                            newAlias: editPlanPreview.nextAlias,
                            target: target.trim().toUpperCase(),
                          })}
                        </span>
                        <Button
                          size="xs"
                          variant="solid"
                          icon="check"
                          iconSize={13}
                          disabled={busy}
                          onClick={() => { void confirmEditNow(); }}
                        >
                          {t('alias_editor.edit_confirm_action')}
                        </Button>
                        <Button size="xs" disabled={busy} onClick={() => setConfirmEdit(false)}>
                          {t('dialog.options.cancel')}
                        </Button>
                      </div>
                    ) : null}
                    <div className="alias-editor__inline-actions">
                      <Button
                        type="submit"
                        variant="solid"
                        size="xs"
                        icon="check"
                        iconSize={13}
                        disabled={disabled || !hasDraft}
                      >
                        {mode === 'edit' ? t('alias_editor.edit_submit') : t('alias_editor.add')}
                      </Button>
                      <Button size="xs" disabled={busy} onClick={startAdd}>
                        {t('dialog.options.cancel')}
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
                    <p className="alias-editor__note">{t('alias_editor.note_edit')}</p>
                    <p className="alias-editor__note">{t('alias_editor.note_immediate')}</p>
                  </div>
                </div>
              </div>
            )}
          </div>

          <div
            id="alias-editor-panel-shell_commands"
            role="tabpanel"
            aria-labelledby="alias-editor-tab-shell_commands"
            hidden={tab !== 'shell_commands'}
            className="alias-editor__panel"
          >
            <p id="alias-editor-shell-pending" className="alias-editor__pending" data-pending="true">
              {t('alias_editor.shell_pending')}
            </p>
            <div className="alias-editor__shell-fields" data-pending="true">
              {ALIAS_EDITOR_SHELL_FIELDS.map(field => (
                <label key={field.id} className="alias-editor__field">
                  <span>{t(field.labelKey)}</span>
                  <input
                    id={`alias-editor-shell-${field.id}`}
                    type="text"
                    value=""
                    placeholder={t('alias_editor.not_modelled')}
                    readOnly
                    disabled
                    data-pending="true"
                    aria-describedby="alias-editor-shell-pending"
                  />
                </label>
              ))}
              <div className="alias-editor__actions">
                <Button size="xs" disabled data-pending="true" title={t('alias_editor.shell_pending')}>
                  {t('alias_editor.new')}
                </Button>
                <Button size="xs" disabled data-pending="true" title={t('alias_editor.shell_pending')}>
                  {t('alias_editor.remove')}
                </Button>
                <Button size="xs" disabled data-pending="true" title={t('alias_editor.shell_pending')}>
                  {t('alias_editor.edit')}
                </Button>
              </div>
            </div>
          </div>

          {error !== null ? <p className="alias-editor__error" role="alert">{error}</p> : null}
        </div>
        <footer className="alias-editor__footer">
          <Button
            disabled
            data-pending="true"
            title={t('dialog.options.help_pending')}
            aria-describedby="alias-editor-help-pending"
          >
            {t('dialog.options.help')}
          </Button>
          <span id="alias-editor-help-pending" className="sr-only">{t('dialog.options.help_pending')}</span>
          <label className="alias-editor__confirm-toggle">
            <input
              type="checkbox"
              checked={confirmChanges}
              disabled={busy}
              onChange={event => toggleConfirmChanges(event.target.checked)}
            />
            <span>{t('alias_editor.confirm_changes')}</span>
          </label>
          <span className="alias-editor__spacer" />
          <Button onClick={onClose}>{t('dialog.options.close')}</Button>
          <Button
            disabled={disabled || !hasDraft || confirmEdit || confirmRemove}
            onClick={() => requestSubmit(false)}
          >
            {t('dialog.options.apply')}
          </Button>
          <Button
            variant="solid"
            icon="check"
            iconSize={14}
            disabled={disabled || confirmEdit || confirmRemove}
            aria-busy={busy || undefined}
            onClick={() => { if (hasDraft) requestSubmit(true); else onClose(); }}
          >
            {t('dialog.options.ok')}
          </Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
