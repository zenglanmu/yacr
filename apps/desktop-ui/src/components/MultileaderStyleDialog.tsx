// AutoCAD Multileader Style Manager (bare MLEADERSTYLE).
//
// Reads the stored `cad_status.mleaderStyles[]` rows and dispatches the existing
// MLEADERSTYLE argument commands (SET / NEW / RENAME / DELETE / MODIFY). The
// host remains the authority for names, ranges, Standard/in-use protection and
// the non-retroactive snapshot rule; this dialog only owns its selection,
// local draft and client-shaped validation.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  MLEADER_STYLE_FIELDS,
  MLEADER_STYLE_SELECT_FIELDS,
  currentMLeaderStyle,
  mleaderStyleDeleteCommand,
  mleaderStyleDraft,
  mleaderStyleFieldErrorKey,
  mleaderStyleIsStandard,
  mleaderStyleModifyCommand,
  mleaderStyleModifyPlan,
  mleaderStyleNameErrorKey,
  mleaderStyleNewCommand,
  mleaderStyleOptionKey,
  mleaderStyleRenameCommand,
  mleaderStyleRows,
  mleaderStyleSetCommand,
} from '../properties/mleader-style.ts';
import type { MLeaderStyleDraft, MLeaderStyleField } from '../properties/mleader-style.ts';
import { textStyleRows } from '../properties/text-style.ts';
import './mleader-style.css';

export interface MultileaderStyleDialogProps {
  readonly onClose: () => void;
}

type InlineMode = 'none' | 'new' | 'rename' | 'delete';

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function MultileaderStyleDialog({ onClose }: MultileaderStyleDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const styles = useMemo(() => mleaderStyleRows(shell.status), [shell.status?.mleaderStyles]);
  const current = useMemo(() => currentMLeaderStyle(styles), [styles]);
  const [selected, setSelected] = useState<string | null>(current?.name ?? styles[0]?.name ?? null);
  const [draft, setDraft] = useState<MLeaderStyleDraft | null>(null);
  const [mode, setMode] = useState<InlineMode>('none');
  const [newName, setNewName] = useState('');
  const [newBase, setNewBase] = useState('');
  const [renameName, setRenameName] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const pendingRef = useRef<string | null>(null);
  const newNameRef = useRef<HTMLInputElement | null>(null);
  const renameNameRef = useRef<HTMLInputElement | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  const selectedStyle = styles.find(style => style.name === selected) ?? null;
  const draftValues = draft ?? (selectedStyle ? mleaderStyleDraft(selectedStyle) : null);
  const plan = selectedStyle && draftValues ? mleaderStyleModifyPlan(selectedStyle, draftValues) : null;
  const textStyleOptions = useMemo(() => {
    const names = textStyleRows(shell.status).map(style => style.name);
    const current = selectedStyle?.textStyleName;
    if (typeof current === 'string' && current.trim() !== '' && !names.includes(current)) {
      names.unshift(current);
    }
    return names;
  }, [shell.status?.textStyles, selectedStyle?.textStyleName]);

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
    const fallback = current?.name ?? styles[0]?.name ?? null;
    if (selected !== fallback) setSelected(fallback);
  }, [styles, selected, current?.name]);

  useEffect(() => {
    setDraft(null);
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
      setError(t('mleader_style.error.invalid_name'));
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
      setError(t('mleader_style.error.failed', { reason: reasonText(reason) }));
      return false;
    } finally {
      setBusy(false);
    }
  }

  function openNew() {
    setNewBase(selectedStyle?.name ?? current?.name ?? styles[0]?.name ?? '');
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

  function openDelete() {
    if (!selectedStyle || mleaderStyleIsStandard(selectedStyle.name)) return;
    setMode('delete');
    setError(null);
  }

  async function submitNew(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const nameError = mleaderStyleNameErrorKey(newName, styles.map(style => style.name));
    if (nameError !== null) {
      setError(t(nameError));
      return;
    }
    const name = newName.trim();
    const line = mleaderStyleNewCommand(name, newBase || null);
    await run(line, name);
  }

  async function submitRename(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedStyle) return;
    const nameError = mleaderStyleNameErrorKey(renameName, styles.map(style => style.name), selectedStyle.name);
    if (nameError !== null) {
      setError(t(nameError));
      return;
    }
    const next = renameName.trim();
    if (next === selectedStyle.name) {
      setMode('none');
      return;
    }
    const line = mleaderStyleRenameCommand(selectedStyle.name, next);
    await run(line, next);
  }

  async function confirmDelete() {
    if (!selectedStyle || mleaderStyleIsStandard(selectedStyle.name)) return;
    await run(mleaderStyleDeleteCommand(selectedStyle.name), null);
  }

  async function setCurrent() {
    if (!selectedStyle || selectedStyle.current) return;
    await run(mleaderStyleSetCommand(selectedStyle.name));
  }

  async function submitModify(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedStyle || !plan || !plan.changed || plan.errorKey !== null) return;
    const line = mleaderStyleModifyCommand(selectedStyle.name, plan.assignments);
    if (line === null) {
      setError(t('mleader_style.error.invalid_name'));
      return;
    }
    if (await run(line)) setDraft(null);
  }

  function updateField(field: MLeaderStyleField, value: string) {
    if (!selectedStyle) return;
    setDraft(previous => ({ ...(previous ?? mleaderStyleDraft(selectedStyle)), [field]: value }));
    setError(null);
  }

  const disabled = busy || !hasDocument;

  return createPortal(
    <div
      className="mleader-style__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        className="mleader-style"
        role="dialog"
        aria-modal="true"
        aria-labelledby="mleader-style-heading"
        data-testid="multileader-style"
      >
        <header className="mleader-style__head">
          <h2 id="mleader-style-heading"><Icon name="mleader" size={15} />{t('mleader_style.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="mleader-style__body">
          <p className="mleader-style__hint">{t('mleader_style.hint')}</p>
          {!hasDocument ? (
            <p className="mleader-style__notice" role="status">{t('mleader_style.no_document')}</p>
          ) : styles.length === 0 ? (
            <p className="mleader-style__notice" role="status">{t('mleader_style.empty')}</p>
          ) : (
            <div className="mleader-style__layout">
              <div className="mleader-style__left">
                <h3 className="mleader-style__section">{t('mleader_style.styles')}</h3>
                <ul className="mleader-style__list" role="list">
                  {styles.map(style => (
                    <li key={style.name}>
                      <button
                        type="button"
                        className={['mleader-style__row', style.name === selected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                        aria-pressed={style.name === selected}
                        aria-current={style.current ? 'true' : undefined}
                        data-style-name={style.name}
                        disabled={disabled}
                        onClick={() => setSelected(style.name)}
                      >
                        <span className="mleader-style__row-name" title={style.name}>{style.name}</span>
                        {style.current ? <span className="mleader-style__badge">{t('mleader_style.current')}</span> : null}
                      </button>
                    </li>
                  ))}
                </ul>
                <div className="mleader-style__actions">
                  <Button
                    size="xs"
                    icon="check"
                    iconSize={13}
                    disabled={disabled || !selectedStyle || selectedStyle.current}
                    onClick={() => { void setCurrent(); }}
                  >
                    {t('mleader_style.set_current')}
                  </Button>
                  <Button size="xs" icon="plus" iconSize={13} disabled={disabled || styles.length === 0} onClick={openNew}>
                    {t('mleader_style.new')}
                  </Button>
                  <Button size="xs" icon="pencil" iconSize={13} disabled={disabled || !selectedStyle} onClick={openRename}>
                    {t('mleader_style.rename')}
                  </Button>
                  <Button
                    size="xs"
                    icon="trash"
                    iconSize={13}
                    disabled={disabled || !selectedStyle || mleaderStyleIsStandard(selectedStyle?.name)}
                    title={mleaderStyleIsStandard(selectedStyle?.name) ? t('mleader_style.standard_undeletable') : undefined}
                    onClick={openDelete}
                  >
                    {t('mleader_style.delete')}
                  </Button>
                </div>
                {mode === 'new' ? (
                  <form className="mleader-style__inline" onSubmit={event => { void submitNew(event); }}>
                    <label className="mleader-style__inline-field">
                      <span>{t('mleader_style.new_name')}</span>
                      <input
                        id="mleader-style-new-name"
                        ref={newNameRef}
                        type="text"
                        value={newName}
                        autoComplete="off"
                        spellCheck={false}
                        disabled={busy}
                        onChange={event => { setNewName(event.target.value); setError(null); }}
                      />
                    </label>
                    <label className="mleader-style__inline-field">
                      <span>{t('mleader_style.base_style')}</span>
                      <select
                        id="mleader-style-new-base"
                        value={newBase}
                        disabled={busy}
                        onChange={event => setNewBase(event.target.value)}
                      >
                        {styles.map(style => (
                          <option key={style.name} value={style.name}>{style.name}</option>
                        ))}
                      </select>
                    </label>
                    <div className="mleader-style__inline-actions">
                      <Button type="submit" variant="solid" size="xs" disabled={busy}>{t('mleader_style.create')}</Button>
                      <Button size="xs" disabled={busy} onClick={() => setMode('none')}>{t('tool.cancel')}</Button>
                    </div>
                  </form>
                ) : null}
                {mode === 'rename' && selectedStyle ? (
                  <form className="mleader-style__inline" onSubmit={event => { void submitRename(event); }}>
                    <label className="mleader-style__inline-field">
                      <span>{t('mleader_style.rename_name')}</span>
                      <input
                        id="mleader-style-rename-name"
                        ref={renameNameRef}
                        type="text"
                        value={renameName}
                        autoComplete="off"
                        spellCheck={false}
                        disabled={busy}
                        onChange={event => { setRenameName(event.target.value); setError(null); }}
                      />
                    </label>
                    <div className="mleader-style__inline-actions">
                      <Button type="submit" variant="solid" size="xs" disabled={busy}>{t('mleader_style.apply_rename')}</Button>
                      <Button size="xs" disabled={busy} onClick={() => setMode('none')}>{t('tool.cancel')}</Button>
                    </div>
                  </form>
                ) : null}
                {mode === 'delete' && selectedStyle ? (
                  <div className="mleader-style__confirm" role="alert">
                    <span>{t('mleader_style.delete_confirm', { name: selectedStyle.name })}</span>
                    <Button
                      size="xs"
                      variant="solid"
                      icon="trash"
                      iconSize={13}
                      disabled={busy}
                      onClick={() => { void confirmDelete(); }}
                    >
                      {t('mleader_style.delete')}
                    </Button>
                    <Button size="xs" disabled={busy} onClick={() => setMode('none')}>
                      {t('dialog.options.cancel')}
                    </Button>
                  </div>
                ) : null}
              </div>
              <div className="mleader-style__right">
                {selectedStyle && draftValues && plan ? (
                  <>
                    <div className="mleader-style__detail-head">
                      <h3 className="mleader-style__section" title={selectedStyle.name}>{selectedStyle.name}</h3>
                      {selectedStyle.current ? <span className="mleader-style__badge">{t('mleader_style.current')}</span> : null}
                    </div>
                    <form className="mleader-style__form" onSubmit={event => { void submitModify(event); }}>
                      <div className="mleader-style__fields">
                        {MLEADER_STYLE_FIELDS.map(field => {
                          const selectSpec = MLEADER_STYLE_SELECT_FIELDS.find(spec => spec.key === field);
                          const fieldError = mleaderStyleFieldErrorKey(field, draftValues[field]);
                          return (
                            <label
                              key={field}
                              className={['mleader-style__field', fieldError !== null ? 'is-invalid' : ''].filter(Boolean).join(' ')}
                            >
                              <span>{t(`mleader_style.field.${field}`)}</span>
                              {field === 'textStyleName' ? (
                                <select
                                  id="mleader-style-textStyleName"
                                  value={draftValues.textStyleName}
                                  disabled={disabled}
                                  onChange={event => updateField(field, event.target.value)}
                                >
                                  {textStyleOptions.map(name => (
                                    <option key={name} value={name}>{name}</option>
                                  ))}
                                </select>
                              ) : selectSpec ? (
                                <select
                                  id={`mleader-style-${field}`}
                                  value={draftValues[field]}
                                  disabled={disabled}
                                  onChange={event => updateField(field, event.target.value)}
                                >
                                  {selectSpec.options.map(value => (
                                    <option key={value} value={value}>{t(mleaderStyleOptionKey(selectSpec.key, value))}</option>
                                  ))}
                                </select>
                              ) : (
                                <input
                                  id={`mleader-style-${field}`}
                                  type="text"
                                  inputMode={field === 'leftAttachment' ? 'numeric' : 'decimal'}
                                  value={draftValues[field]}
                                  autoComplete="off"
                                  spellCheck={false}
                                  disabled={disabled}
                                  aria-invalid={fieldError !== null || undefined}
                                  onChange={event => updateField(field, event.target.value)}
                                />
                              )}
                            </label>
                          );
                        })}
                      </div>
                      {plan.errorKey !== null ? (
                        <p className="mleader-style__error" role="alert">{t(plan.errorKey)}</p>
                      ) : null}
                      <div className="mleader-style__modify-actions">
                        <Button
                          size="xs"
                          disabled={disabled || draft === null}
                          onClick={() => { setDraft(null); setError(null); }}
                        >
                          {t('mleader_style.reset')}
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
                          {t('mleader_style.apply')}
                        </Button>
                      </div>
                    </form>
                  </>
                ) : (
                  <p className="mleader-style__notice">{t('mleader_style.empty')}</p>
                )}
              </div>
            </div>
          )}
          {error !== null ? <p className="mleader-style__error" role="alert">{error}</p> : null}
        </div>
        <footer className="mleader-style__footer">
          <Button onClick={onClose}>{t('dialog.options.close')}</Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
