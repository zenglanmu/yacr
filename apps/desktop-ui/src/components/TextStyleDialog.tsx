// Text Style dialog (bare STYLE).
//
// Layout follows the reference dialog: the title, the host's current text
// style, the Styles list with its filter and preview on the left, Font / Size /
// Effects groups with Set Current / New... / Delete on the right, and Apply /
// Cancel / Help along the bottom.
//
// Real host data: the style rows (`cad_status.textStyles[]`), the session
// `TEXTSTYLE` token (`cad_status.currentProperties.textStyle`) and the typed
// STYLE commands (NEW / RENAME / DELETE / SET ... KEYS). `Set Current` submits
// the real `SETVAR TEXTSTYLE <name>` and reads the echoed token back; no local
// mirror is kept. Font family/style, size, effects and preview have no host
// field, so they are disabled reference placeholders (`data-pending`) and are
// never written.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  TEXT_STYLE_PENDING_GROUPS,
  TEXT_STYLE_PREVIEW_SAMPLE,
  normalizeTextStyleKeys,
  textStyleCurrentName,
  textStyleDeleteCommand,
  textStyleInitialName,
  textStyleIsCurrent,
  textStyleKeyErrorKey,
  textStyleKeysCommand,
  textStyleModifyPlan,
  textStyleNameErrorKey,
  textStyleNewCommand,
  textStyleRenameCommand,
  textStyleRows,
  textStyleSetCurrentPlan,
} from '../properties/text-style.ts';
import type { TextStylePendingField } from '../properties/text-style.ts';
import type { CadTextStyleStatus } from '../cad/cad-status.ts';
import './text-style.css';

export interface TextStyleDialogProps {
  readonly onClose: () => void;
}

type InlineMode = 'none' | 'new' | 'rename' | 'delete';

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

/** One unmodelled reference control: disabled, `data-pending`, never written. */
function PendingControl({
  field,
  describedBy,
}: {
  readonly field: TextStylePendingField;
  readonly describedBy: string;
}) {
  const { t } = useI18n();
  const label = t(field.labelKey);
  const tip = t(field.pendingKey);
  const inputId = `text-style-pending-${field.id}`;
  if (field.control === 'checkbox') {
    return (
      <label className="text-style__pending-check" data-field={field.id} title={tip}>
        <input
          id={inputId}
          type="checkbox"
          checked={field.referenceChecked}
          readOnly
          disabled
          data-pending="true"
          title={tip}
          aria-label={label}
          aria-describedby={describedBy}
        />
        <span>{label}</span>
      </label>
    );
  }
  if (field.control === 'select') {
    return (
      <label className="text-style__pending-field" data-field={field.id} title={tip}>
        <span className="text-style__field-label">{label}</span>
        <select
          id={inputId}
          className="text-style__pending-input"
          defaultValue={field.reference ?? ''}
          disabled
          data-pending="true"
          title={tip}
          aria-label={label}
          aria-describedby={describedBy}
        >
          <option value={field.reference ?? ''}>{field.reference ?? ''}</option>
        </select>
      </label>
    );
  }
  return (
    <label className="text-style__pending-field" data-field={field.id} title={tip}>
      <span className="text-style__field-label">{label}</span>
      <input
        id={inputId}
        className="text-style__pending-input"
        type="text"
        value={field.reference ?? ''}
        readOnly
        disabled
        data-pending="true"
        title={tip}
        aria-label={label}
        aria-describedby={describedBy}
      />
    </label>
  );
}

export function TextStyleDialog({ onClose }: TextStyleDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const styles = useMemo(() => textStyleRows(shell.status), [shell.status?.textStyles]);
  const current = textStyleCurrentName(shell.status);
  const [selected, setSelected] = useState<string | null>(() => textStyleInitialName(styles, current));
  const [draftKeys, setDraftKeys] = useState<string[] | null>(null);
  const [newKey, setNewKey] = useState('');
  const [mode, setMode] = useState<InlineMode>('none');
  const [newName, setNewName] = useState('');
  const [newBase, setNewBase] = useState('');
  const [renameName, setRenameName] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const pendingRef = useRef<string | null>(null);
  const dialogRef = useRef<HTMLElement | null>(null);
  const newNameRef = useRef<HTMLInputElement | null>(null);
  const renameNameRef = useRef<HTMLInputElement | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  const selectedStyle: CadTextStyleStatus | null = styles.find(style => style.name === selected) ?? null;
  const currentKeys = selectedStyle ? normalizeTextStyleKeys(selectedStyle.resourceKeys) : [];
  const keys = draftKeys ?? currentKeys;
  const plan = selectedStyle ? textStyleModifyPlan(selectedStyle, keys) : null;
  const currentPlan = textStyleSetCurrentPlan(selectedStyle?.name ?? null, current);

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
    const fallback = textStyleInitialName(styles, current);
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

  // Initial focus lands on the selected style row (or the first live control);
  // closing restores whatever had focus when the dialog opened.
  useEffect(() => {
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    const root = dialogRef.current;
    const target = root?.querySelector<HTMLElement>('[data-autofocus="true"]:not(:disabled)')
      ?? root?.querySelector<HTMLElement>('[data-style-name]:not(:disabled)')
      ?? root?.querySelector<HTMLElement>('button:not(:disabled)');
    target?.focus?.({ preventScroll: true });
    return () => {
      if (previous && typeof previous.focus === 'function') previous.focus({ preventScroll: true });
    };
  }, []);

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

  async function setCurrent() {
    if (busy || !currentPlan.enabled || currentPlan.command === null) return;
    setBusy(true);
    setError(null);
    try {
      // The host validates the style table and echoes the new token through
      // `cad_status.currentProperties.textStyle`; nothing is mirrored locally.
      await shell.submitCommand(currentPlan.command);
    } catch (reason) {
      setError(t('text_style.error.failed', { reason: reasonText(reason) }));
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

  async function applyKeys() {
    if (!selectedStyle || !plan || !plan.changed || plan.errorKey !== null) return;
    const line = textStyleKeysCommand(selectedStyle.name, plan.keys);
    if (line === null) {
      setError(t('text_style.error.key_invalid'));
      return;
    }
    if (await run(line)) setDraftKeys(null);
  }

  const disabled = busy || !hasDocument;
  const setCurrentTitle = currentPlan.reasonKey !== null
    ? t(currentPlan.reasonKey)
    : (currentPlan.command ?? t('text_style.set_current'));

  const resourceKeysPanel = selectedStyle && plan ? (
    <div className="text-style__resources">
      <h4 className="text-style__subhead">{t('text_style.resource_keys')}</h4>
      <p className="text-style__resource-note">{t('text_style.resource_keys.note')}</p>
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
      </div>
    </div>
  ) : (
    <p className="text-style__notice">{t('text_style.empty')}</p>
  );

  return createPortal(
    <div
      className="text-style__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        ref={dialogRef}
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
          <p className="text-style__current" data-testid="text-style-current">
            {current !== null
              ? t('ribbon.current_text_style.current', { style: current })
              : t('text_style.current_unknown')}
          </p>
          <p className="text-style__hint">{t('text_style.hint')}</p>
          {!hasDocument ? (
            <p className="text-style__notice" role="status">{t('text_style.no_document')}</p>
          ) : styles.length === 0 ? (
            <p className="text-style__notice" role="status">{t('text_style.empty')}</p>
          ) : (
            <div className="text-style__layout">
              <div className="text-style__left">
                <div className="text-style__list-head">
                  <h3 className="text-style__section">{t('text_style.styles')}</h3>
                  <Button
                    size="xs"
                    icon="pencil"
                    iconSize={13}
                    disabled={disabled || !selectedStyle}
                    onClick={openRename}
                  >
                    {t('text_style.rename')}
                  </Button>
                </div>
                <ul className="text-style__list" role="list">
                  {styles.map(style => {
                    const isCurrent = textStyleIsCurrent(style.name, current);
                    return (
                      <li key={style.name}>
                        <button
                          type="button"
                          className={[
                            'text-style__row',
                            style.name === selected ? 'is-selected' : '',
                            isCurrent ? 'is-current' : '',
                          ].filter(Boolean).join(' ')}
                          aria-pressed={style.name === selected}
                          data-style-name={style.name}
                          data-current={isCurrent ? 'true' : undefined}
                          data-autofocus={style.name === selected ? 'true' : undefined}
                          disabled={disabled}
                          onClick={() => setSelected(style.name)}
                        >
                          <span className="text-style__row-name" title={style.name}>{style.name}</span>
                          {isCurrent ? (
                            <span className="text-style__current-badge">{t('text_style.current_badge')}</span>
                          ) : null}
                          <span className="text-style__badge">
                            {t('text_style.key_count', { count: style.resourceKeys.length })}
                          </span>
                        </button>
                      </li>
                    );
                  })}
                </ul>
                <label className="text-style__filter">
                  <select
                    id="text-style-filter"
                    defaultValue="all"
                    disabled
                    data-pending="true"
                    title={t('text_style.pending.filter')}
                    aria-label={t('text_style.filter.label')}
                    aria-describedby="text-style-filter-note"
                  >
                    <option value="all">{t('text_style.filter.all')}</option>
                  </select>
                </label>
                <p
                  id="text-style-filter-note"
                  className="text-style__pending-note text-style__pending-note--tight"
                  data-pending="true"
                >
                  {t('text_style.pending.filter')}
                </p>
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
                <div className="text-style__preview-block">
                  <div
                    className="text-style__preview"
                    role="img"
                    aria-label={t('text_style.preview')}
                    aria-describedby="text-style-preview-note"
                    data-pending="true"
                    title={t('text_style.preview.pending')}
                  >
                    <span>{TEXT_STYLE_PREVIEW_SAMPLE}</span>
                  </div>
                  <p
                    id="text-style-preview-note"
                    className="text-style__pending-note text-style__pending-note--tight"
                    data-pending="true"
                  >
                    {t('text_style.preview.pending')}
                  </p>
                </div>
              </div>
              <div className="text-style__right">
                <div className="text-style__groups">
                  {TEXT_STYLE_PENDING_GROUPS.map(group => (
                    <section
                      key={group.id}
                      className="text-style__group"
                      data-group={group.id}
                      aria-labelledby={`text-style-group-${group.id}`}
                    >
                      <h3 id={`text-style-group-${group.id}`} className="text-style__group-title">
                        {t(group.labelKey)}
                      </h3>
                      <div className="text-style__group-body" data-group-body={group.id}>
                        {group.fields.map(field => (
                          <PendingControl
                            key={field.id}
                            field={field}
                            describedBy="text-style-pending-note"
                          />
                        ))}
                        {group.id === 'font' ? resourceKeysPanel : null}
                      </div>
                    </section>
                  ))}
                  <p
                    id="text-style-pending-note"
                    className="text-style__pending-note"
                    data-pending="true"
                  >
                    {t('text_style.pending.note')}
                  </p>
                </div>
                <div className="text-style__side-buttons">
                  <Button
                    size="sm"
                    disabled={disabled || !currentPlan.enabled}
                    data-pending={current === null ? 'true' : undefined}
                    title={setCurrentTitle}
                    onClick={() => { void setCurrent(); }}
                  >
                    {t('text_style.set_current')}
                  </Button>
                  <Button
                    size="sm"
                    disabled={disabled || styles.length === 0}
                    onClick={openNew}
                  >
                    {t('text_style.new')}
                  </Button>
                  <Button
                    size="sm"
                    disabled={disabled || !selectedStyle}
                    onClick={() => { setMode('delete'); setError(null); }}
                  >
                    {t('text_style.delete')}
                  </Button>
                </div>
              </div>
            </div>
          )}
          {error !== null ? <p className="text-style__error" role="alert">{error}</p> : null}
        </div>
        <footer className="text-style__footer">
          <Button
            variant="solid"
            size="sm"
            disabled={disabled || !selectedStyle || !plan || !plan.changed || plan.errorKey !== null}
            aria-busy={busy || undefined}
            onClick={() => { void applyKeys(); }}
          >
            {t('text_style.apply')}
          </Button>
          <Button size="sm" onClick={onClose}>{t('dialog.options.cancel')}</Button>
          <Button size="sm" disabled data-pending="true" title={t('text_style.pending.help')}>
            {t('text_style.help')}
          </Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
