// AutoCAD Text Style Manager (bare STYLE).
//
// Reads the stored `cad_status.textStyles[]` rows and dispatches the existing
// STYLE argument commands (NEW / RENAME / DELETE / SET ... KEYS). The host
// remains the authority for names, in-use protection and every font-key rule;
// this build has no current text-style variable, so the dialog never pretends
// one exists and edits only the stored resource-key list.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  normalizeTextStyleKeys,
  textStyleDeleteCommand,
  textStyleKeyErrorKey,
  textStyleKeysCommand,
  textStyleModifyPlan,
  textStyleNameErrorKey,
  textStyleNewCommand,
  textStyleRenameCommand,
  textStyleRows,
} from '../properties/text-style.ts';
import type { CadTextStyleStatus } from '../cad/cad-status.ts';
import './text-style.css';

export interface TextStyleDialogProps {
  readonly onClose: () => void;
}

type InlineMode = 'none' | 'new' | 'rename' | 'delete';

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function TextStyleDialog({ onClose }: TextStyleDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const styles = useMemo(() => textStyleRows(shell.status), [shell.status?.textStyles]);
  const [selected, setSelected] = useState<string | null>(styles[0]?.name ?? null);
  const [draftKeys, setDraftKeys] = useState<string[] | null>(null);
  const [newKey, setNewKey] = useState('');
  const [mode, setMode] = useState<InlineMode>('none');
  const [newName, setNewName] = useState('');
  const [newBase, setNewBase] = useState('');
  const [renameName, setRenameName] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const pendingRef = useRef<string | null>(null);
  const newNameRef = useRef<HTMLInputElement | null>(null);
  const renameNameRef = useRef<HTMLInputElement | null>(null);
  const keyInputRef = useRef<HTMLInputElement | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  const selectedStyle: CadTextStyleStatus | null = styles.find(style => style.name === selected) ?? null;
  const currentKeys = selectedStyle ? normalizeTextStyleKeys(selectedStyle.resourceKeys) : [];
  const keys = draftKeys ?? currentKeys;
  const plan = selectedStyle ? textStyleModifyPlan(selectedStyle, keys) : null;

  useEffect(() => {
    const pending = pendingRef.current;
    const pendingStyle = pending === null
      ? undefined
      : styles.find(style => style.name.toLowerCase() === pending.toLowerCase());
    if (pendingStyle) {
      pendingRef.current = null;
      setSelected(pendingStyle.name);
      return;
    }
    if (selected !== null && styles.some(style => style.name === selected)) return;
    const fallback = styles[0]?.name ?? null;
    if (selected !== fallback) setSelected(fallback);
  }, [styles, selected]);

  useEffect(() => {
    setDraftKeys(null);
    setNewKey('');
    setMode('none');
    setError(null);
  }, [selected]);

  useEffect(() => {
    if (mode === 'new') newNameRef.current?.focus?.({ preventScroll: true });
    if (mode === 'rename') {
      renameNameRef.current?.focus?.({ preventScroll: true });
      renameNameRef.current?.select?.();
    }
  }, [mode]);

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

  async function run(line: string | null, pendingName: string | null = null): Promise<boolean> {
    if (line === null) {
      setError(t('text_style.error.invalid_name'));
      return false;
    }
    if (busy) return false;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(line);
      if (pendingName !== null) pendingRef.current = pendingName;
      setMode('none');
      return true;
    } catch (reason) {
      setError(t('text_style.error.failed', { reason: reasonText(reason) }));
      return false;
    } finally {
      setBusy(false);
    }
  }

  function openNew() {
    setNewBase(selectedStyle?.name ?? styles[0]?.name ?? '');
    setNewName('');
    setMode('new');
    setError(null);
  }

  function openRename() {
    if (!selectedStyle) return;
    setRenameName(selectedStyle.name);
    setMode('rename');
    setError(null);
  }

  async function submitNew(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const nameError = textStyleNameErrorKey(newName, styles.map(style => style.name));
    if (nameError !== null) {
      setError(t(nameError));
      return;
    }
    const name = newName.trim();
    await run(textStyleNewCommand(name, newBase || null), name);
  }

  async function submitRename(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedStyle) return;
    const nameError = textStyleNameErrorKey(renameName, styles.map(style => style.name), selectedStyle.name);
    if (nameError !== null) {
      setError(t(nameError));
      return;
    }
    const next = renameName.trim();
    if (next === selectedStyle.name) {
      setMode('none');
      return;
    }
    await run(textStyleRenameCommand(selectedStyle.name, next), next);
  }

  async function confirmDelete() {
    if (!selectedStyle) return;
    await run(textStyleDeleteCommand(selectedStyle.name), null);
  }

  function addKey() {
    if (!selectedStyle) return;
    const keyError = textStyleKeyErrorKey(newKey);
    if (keyError !== null) {
      setError(t(keyError));
      return;
    }
    const key = newKey.trim();
    if (keys.includes(key)) {
      setError(t('text_style.error.key_duplicate'));
      return;
    }
    setDraftKeys([...keys, key]);
    setNewKey('');
    setError(null);
  }

  function removeKey(key: string) {
    setDraftKeys(keys.filter(candidate => candidate !== key));
    setError(null);
  }

  async function submitKeys(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedStyle || !plan || !plan.changed || plan.errorKey !== null) return;
    const line = textStyleKeysCommand(selectedStyle.name, plan.keys);
    if (line === null) {
      setError(t('text_style.error.key_invalid'));
      return;
    }
    if (await run(line)) setDraftKeys(null);
  }

  const disabled = busy || !hasDocument;

  return createPortal(
    <div
      className="text-style__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        className="text-style"
        role="dialog"
        aria-modal="true"
        aria-labelledby="text-style-heading"
        data-testid="text-style"
      >
        <header className="text-style__head">
          <h2 id="text-style-heading"><Icon name="font" size={15} />{t('text_style.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="text-style__body">
          <p className="text-style__hint">{t('text_style.hint')}</p>
          {!hasDocument ? (
            <p className="text-style__notice" role="status">{t('text_style.no_document')}</p>
          ) : styles.length === 0 ? (
            <p className="text-style__notice" role="status">{t('text_style.empty')}</p>
          ) : (
            <div className="text-style__layout">
              <div className="text-style__left">
                <h3 className="text-style__section">{t('text_style.styles')}</h3>
                <ul className="text-style__list" role="list">
                  {styles.map(style => (
                    <li key={style.name}>
                      <button
                        type="button"
                        className={['text-style__row', style.name === selected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                        aria-pressed={style.name === selected}
                        data-style-name={style.name}
                        disabled={disabled}
                        onClick={() => setSelected(style.name)}
                      >
                        <span className="text-style__row-name" title={style.name}>{style.name}</span>
                        <span className="text-style__badge">{t('text_style.key_count', { count: style.resourceKeys.length })}</span>
                      </button>
                    </li>
                  ))}
                </ul>
                <div className="text-style__actions">
                  <Button size="xs" icon="plus" iconSize={13} disabled={disabled || styles.length === 0} onClick={openNew}>
                    {t('text_style.new')}
                  </Button>
                  <Button size="xs" icon="pencil" iconSize={13} disabled={disabled || !selectedStyle} onClick={openRename}>
                    {t('text_style.rename')}
                  </Button>
                  <Button size="xs" icon="trash" iconSize={13} disabled={disabled || !selectedStyle} onClick={() => { setMode('delete'); setError(null); }}>
                    {t('text_style.delete')}
                  </Button>
                </div>
                {mode === 'new' ? (
                  <form className="text-style__inline" onSubmit={event => { void submitNew(event); }}>
                    <label className="text-style__inline-field">
                      <span>{t('text_style.new_name')}</span>
                      <input
                        id="text-style-new-name"
                        ref={newNameRef}
                        type="text"
                        value={newName}
                        autoComplete="off"
                        spellCheck={false}
                        disabled={busy}
                        onChange={event => { setNewName(event.target.value); setError(null); }}
                      />
                    </label>
                    <label className="text-style__inline-field">
                      <span>{t('text_style.base_style')}</span>
                      <select
                        id="text-style-new-base"
                        value={newBase}
                        disabled={busy}
                        onChange={event => setNewBase(event.target.value)}
                      >
                        {styles.map(style => (
                          <option key={style.name} value={style.name}>{style.name}</option>
                        ))}
                      </select>
                    </label>
                    <div className="text-style__inline-actions">
                      <Button type="submit" variant="solid" size="xs" disabled={busy}>{t('text_style.create')}</Button>
                      <Button size="xs" disabled={busy} onClick={() => setMode('none')}>{t('tool.cancel')}</Button>
                    </div>
                  </form>
                ) : null}
                {mode === 'rename' && selectedStyle ? (
                  <form className="text-style__inline" onSubmit={event => { void submitRename(event); }}>
                    <label className="text-style__inline-field">
                      <span>{t('text_style.rename_name')}</span>
                      <input
                        id="text-style-rename-name"
                        ref={renameNameRef}
                        type="text"
                        value={renameName}
                        autoComplete="off"
                        spellCheck={false}
                        disabled={busy}
                        onChange={event => { setRenameName(event.target.value); setError(null); }}
                      />
                    </label>
                    <div className="text-style__inline-actions">
                      <Button type="submit" variant="solid" size="xs" disabled={busy}>{t('text_style.apply_rename')}</Button>
                      <Button size="xs" disabled={busy} onClick={() => setMode('none')}>{t('tool.cancel')}</Button>
                    </div>
                  </form>
                ) : null}
                {mode === 'delete' && selectedStyle ? (
                  <div className="text-style__confirm" role="alert">
                    <span>{t('text_style.delete_confirm', { name: selectedStyle.name })}</span>
                    <Button
                      size="xs"
                      variant="solid"
                      icon="trash"
                      iconSize={13}
                      disabled={busy}
                      onClick={() => { void confirmDelete(); }}
                    >
                      {t('text_style.delete')}
                    </Button>
                    <Button size="xs" disabled={busy} onClick={() => setMode('none')}>
                      {t('dialog.options.cancel')}
                    </Button>
                  </div>
                ) : null}
              </div>
              <div className="text-style__right">
                {selectedStyle && plan ? (
                  <>
                    <div className="text-style__detail-head">
                      <h3 className="text-style__section" title={selectedStyle.name}>{selectedStyle.name}</h3>
                    </div>
                    <form className="text-style__form" onSubmit={event => { void submitKeys(event); }}>
                      <h4 className="text-style__subhead">{t('text_style.resource_keys')}</h4>
                      {keys.length === 0 ? (
                        <p className="text-style__notice">{t('text_style.keys_empty')}</p>
                      ) : (
                        <ul className="text-style__keys" role="list">
                          {keys.map(key => (
                            <li key={key} className="text-style__key-row">
                              <code className="text-style__key" title={key}>{key}</code>
                              <IconButton
                                icon="close"
                                size="xs"
                                label={t('text_style.remove_key')}
                                disabled={disabled}
                                onClick={() => removeKey(key)}
                              />
                            </li>
                          ))}
                        </ul>
                      )}
                      <div className="text-style__key-add">
                        <input
                          id="text-style-new-key"
                          ref={keyInputRef}
                          className="text-style__key-input"
                          type="text"
                          value={newKey}
                          placeholder={t('text_style.key_placeholder')}
                          aria-label={t('text_style.key_placeholder')}
                          autoComplete="off"
                          spellCheck={false}
                          disabled={disabled}
                          onChange={event => { setNewKey(event.target.value); setError(null); }}
                          onKeyDown={event => {
                            if (event.key !== 'Enter' || event.nativeEvent.isComposing) return;
                            event.preventDefault();
                            addKey();
                          }}
                        />
                        <Button size="xs" icon="plus" iconSize={13} disabled={disabled} onClick={addKey}>
                          {t('text_style.add_key')}
                        </Button>
                      </div>
                      {plan.errorKey !== null ? (
                        <p className="text-style__error" role="alert">{t(plan.errorKey)}</p>
                      ) : null}
                      <div className="text-style__modify-actions">
                        <Button
                          size="xs"
                          disabled={disabled || draftKeys === null}
                          onClick={() => { setDraftKeys(null); setError(null); }}
                        >
                          {t('text_style.reset')}
                        </Button>
                        <Button
                          type="submit"
                          variant="solid"
                          size="xs"
                          icon="check"
                          iconSize={13}
                          disabled={disabled || !plan.changed || plan.errorKey !== null}
                          aria-busy={busy || undefined}
                        >
                          {t('text_style.apply')}
                        </Button>
                      </div>
                    </form>
                  </>
                ) : (
                  <p className="text-style__notice">{t('text_style.empty')}</p>
                )}
              </div>
            </div>
          )}
          {error !== null ? <p className="text-style__error" role="alert">{error}</p> : null}
        </div>
        <footer className="text-style__footer">
          <Button onClick={onClose}>{t('dialog.options.close')}</Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
