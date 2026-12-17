// AutoCAD Dimension Style Manager (bare DIMSTYLE).
//
// Reads the stored `cad_status.dimStyles[]` rows and dispatches the existing
// DIMSTYLE argument commands (SET / NEW / RENAME / DELETE / MODIFY). The host
// remains the authority for name rules, ranges, Standard/in-use protection and
// the non-retroactive snapshot rule; this dialog only owns its selection, local
// draft and client-shaped validation.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  DIM_STYLE_BOOLEAN_FIELDS,
  DIM_STYLE_FIELDS,
  DIM_STYLE_TEXT_VERTICAL_OPTIONS,
  currentDimensionStyle,
  dimensionStyleRows,
  dimStyleDeleteCommand,
  dimStyleDraft,
  dimStyleFieldErrorKey,
  dimStyleIsStandard,
  dimStyleModifyCommand,
  dimStyleModifyPlan,
  dimStyleNameErrorKey,
  dimStyleNewCommand,
  dimStyleRenameCommand,
  dimStyleSetCommand,
} from '../properties/dimension-style.ts';
import type { DimStyleDraft, DimStyleField } from '../properties/dimension-style.ts';
import { textStyleRows } from '../properties/text-style.ts';
import './dimension-style.css';

export interface DimensionStyleDialogProps {
  readonly onClose: () => void;
}

type InlineMode = 'none' | 'new' | 'rename' | 'delete';

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function DimensionStyleDialog({ onClose }: DimensionStyleDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const styles = useMemo(() => dimensionStyleRows(shell.status), [shell.status?.dimStyles]);
  const current = useMemo(() => currentDimensionStyle(styles), [styles]);
  const [selected, setSelected] = useState<string | null>(current?.name ?? styles[0]?.name ?? null);
  const [draft, setDraft] = useState<DimStyleDraft | null>(null);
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
  const draftValues = draft ?? (selectedStyle ? dimStyleDraft(selectedStyle) : null);
  const plan = selectedStyle && draftValues ? dimStyleModifyPlan(selectedStyle, draftValues) : null;
  const textStyleOptions = useMemo(() => {
    const names = textStyleRows(shell.status).map(style => style.name);
    const current = selectedStyle?.textStyleName;
    if (typeof current === 'string' && current.trim() !== '' && !names.includes(current)) {
      names.unshift(current);
    }
    return names;
  }, [shell.status?.textStyles, selectedStyle?.textStyleName]);

  // Keep the selection valid, preferring a just-created/renamed style as soon
  // as the host's next status carries it.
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
      setError(t('dim_style.error.invalid_name'));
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
      setError(t('dim_style.error.failed', { reason: reasonText(reason) }));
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
    if (!selectedStyle || dimStyleIsStandard(selectedStyle.name)) return;
    setMode('delete');
    setError(null);
  }

  async function submitNew(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const nameError = dimStyleNameErrorKey(newName, styles.map(style => style.name));
    if (nameError !== null) {
      setError(t(nameError));
      return;
    }
    const name = newName.trim();
    const line = dimStyleNewCommand(name, newBase || null);
    await run(line, name);
  }

  async function submitRename(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedStyle) return;
    const nameError = dimStyleNameErrorKey(renameName, styles.map(style => style.name), selectedStyle.name);
    if (nameError !== null) {
      setError(t(nameError));
      return;
    }
    const next = renameName.trim();
    if (next === selectedStyle.name) {
      setMode('none');
      return;
    }
    const line = dimStyleRenameCommand(selectedStyle.name, next);
    await run(line, next);
  }

  async function confirmDelete() {
    if (!selectedStyle || dimStyleIsStandard(selectedStyle.name)) return;
    await run(dimStyleDeleteCommand(selectedStyle.name), null);
  }

  async function setCurrent() {
    if (!selectedStyle || selectedStyle.current) return;
    await run(dimStyleSetCommand(selectedStyle.name));
  }

  async function submitModify(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedStyle || !plan || !plan.changed || plan.errorKey !== null) return;
    const line = dimStyleModifyCommand(selectedStyle.name, plan.assignments);
    if (line === null) {
      setError(t('dim_style.error.invalid_name'));
      return;
    }
    if (await run(line)) setDraft(null);
  }

  function updateField(field: DimStyleField, value: string) {
    if (!selectedStyle) return;
    setDraft(previous => ({ ...(previous ?? dimStyleDraft(selectedStyle)), [field]: value }));
    setError(null);
  }

  const disabled = busy || !hasDocument;

  return createPortal(
    <div
      className="dim-style__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        className="dim-style"
        role="dialog"
        aria-modal="true"
        aria-labelledby="dim-style-heading"
        data-testid="dimension-style"
      >
        <header className="dim-style__head">
          <h2 id="dim-style-heading"><Icon name="dimlinear" size={15} />{t('dim_style.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="dim-style__body">
          <p className="dim-style__hint">{t('dim_style.hint')}</p>
          {!hasDocument ? (
            <p className="dim-style__notice" role="status">{t('dim_style.no_document')}</p>
          ) : styles.length === 0 ? (
            <p className="dim-style__notice" role="status">{t('dim_style.empty')}</p>
          ) : (
            <div className="dim-style__layout">
              <div className="dim-style__left">
                <h3 className="dim-style__section">{t('dim_style.styles')}</h3>
                <ul className="dim-style__list" role="list">
                  {styles.map(style => (
                    <li key={style.name}>
                      <button
                        type="button"
                        className={['dim-style__row', style.name === selected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                        aria-pressed={style.name === selected}
                        aria-current={style.current ? 'true' : undefined}
                        data-style-name={style.name}
                        disabled={disabled}
                        onClick={() => setSelected(style.name)}
                      >
                        <span className="dim-style__row-name" title={style.name}>{style.name}</span>
                        {style.current ? <span className="dim-style__badge">{t('dim_style.current')}</span> : null}
                      </button>
                    </li>
                  ))}
                </ul>
                <div className="dim-style__actions">
                  <Button
                    size="xs"
                    icon="check"
                    iconSize={13}
                    disabled={disabled || !selectedStyle || selectedStyle.current}
                    onClick={() => { void setCurrent(); }}
                  >
                    {t('dim_style.set_current')}
                  </Button>
                  <Button size="xs" icon="plus" iconSize={13} disabled={disabled || styles.length === 0} onClick={openNew}>
                    {t('dim_style.new')}
                  </Button>
                  <Button size="xs" icon="pencil" iconSize={13} disabled={disabled || !selectedStyle} onClick={openRename}>
                    {t('dim_style.rename')}
                  </Button>
                  <Button
                    size="xs"
                    icon="trash"
                    iconSize={13}
                    disabled={disabled || !selectedStyle || dimStyleIsStandard(selectedStyle?.name)}
                    title={dimStyleIsStandard(selectedStyle?.name) ? t('dim_style.standard_undeletable') : undefined}
                    onClick={openDelete}
                  >
                    {t('dim_style.delete')}
                  </Button>
                </div>
                {mode === 'new' ? (
                  <form className="dim-style__inline" onSubmit={event => { void submitNew(event); }}>
                    <label className="dim-style__inline-field">
                      <span>{t('dim_style.new_name')}</span>
                      <input
                        id="dim-style-new-name"
                        ref={newNameRef}
                        type="text"
                        value={newName}
                        autoComplete="off"
                        spellCheck={false}
                        disabled={busy}
                        onChange={event => { setNewName(event.target.value); setError(null); }}
                      />
                    </label>
                    <label className="dim-style__inline-field">
                      <span>{t('dim_style.base_style')}</span>
                      <select
                        id="dim-style-new-base"
                        value={newBase}
                        disabled={busy}
                        onChange={event => setNewBase(event.target.value)}
                      >
                        {styles.map(style => (
                          <option key={style.name} value={style.name}>{style.name}</option>
                        ))}
                      </select>
                    </label>
                    <div className="dim-style__inline-actions">
                      <Button type="submit" variant="solid" size="xs" disabled={busy}>{t('dim_style.create')}</Button>
                      <Button size="xs" disabled={busy} onClick={() => setMode('none')}>{t('tool.cancel')}</Button>
                    </div>
                  </form>
                ) : null}
                {mode === 'rename' && selectedStyle ? (
                  <form className="dim-style__inline" onSubmit={event => { void submitRename(event); }}>
                    <label className="dim-style__inline-field">
                      <span>{t('dim_style.rename_name')}</span>
                      <input
                        id="dim-style-rename-name"
                        ref={renameNameRef}
                        type="text"
                        value={renameName}
                        autoComplete="off"
                        spellCheck={false}
                        disabled={busy}
                        onChange={event => { setRenameName(event.target.value); setError(null); }}
                      />
                    </label>
                    <div className="dim-style__inline-actions">
                      <Button type="submit" variant="solid" size="xs" disabled={busy}>{t('dim_style.apply_rename')}</Button>
                      <Button size="xs" disabled={busy} onClick={() => setMode('none')}>{t('tool.cancel')}</Button>
                    </div>
                  </form>
                ) : null}
                {mode === 'delete' && selectedStyle ? (
                  <div className="dim-style__confirm" role="alert">
                    <span>{t('dim_style.delete_confirm', { name: selectedStyle.name })}</span>
                    <Button
                      size="xs"
                      variant="solid"
                      icon="trash"
                      iconSize={13}
                      disabled={busy}
                      onClick={() => { void confirmDelete(); }}
                    >
                      {t('dim_style.delete')}
                    </Button>
                    <Button size="xs" disabled={busy} onClick={() => setMode('none')}>
                      {t('dialog.options.cancel')}
                    </Button>
                  </div>
                ) : null}
              </div>
              <div className="dim-style__right">
                {selectedStyle && draftValues && plan ? (
                  <>
                    <div className="dim-style__detail-head">
                      <h3 className="dim-style__section" title={selectedStyle.name}>{selectedStyle.name}</h3>
                      {selectedStyle.current ? <span className="dim-style__badge">{t('dim_style.current')}</span> : null}
                    </div>
                    <form className="dim-style__form" onSubmit={event => { void submitModify(event); }}>
                      <div className="dim-style__fields">
                        {DIM_STYLE_FIELDS.map(field => {
                          const fieldError = dimStyleFieldErrorKey(field.key, draftValues[field.key]);
                          return (
                            <label
                              key={field.key}
                              className={['dim-style__field', fieldError !== null ? 'is-invalid' : ''].filter(Boolean).join(' ')}
                            >
                              <span>{t(`dim_style.field.${field.key}`)}</span>
                              <input
                                id={`dim-style-${field.key}`}
                                type="text"
                                inputMode={field.kind === 'integer' ? 'numeric' : 'decimal'}
                                value={draftValues[field.key]}
                                autoComplete="off"
                                spellCheck={false}
                                disabled={disabled}
                                aria-invalid={fieldError !== null || undefined}
                                onChange={event => updateField(field.key, event.target.value)}
                              />
                            </label>
                          );
                        })}
                        <label className="dim-style__field">
                          <span>{t('dim_style.field.textVertical')}</span>
                          <select
                            id="dim-style-textVertical"
                            value={draftValues.textVertical}
                            disabled={disabled}
                            onChange={event => updateField('textVertical', event.target.value)}
                          >
                            {DIM_STYLE_TEXT_VERTICAL_OPTIONS.map(value => (
                              <option key={value} value={value}>{t(`dim_style.text_vertical.${value}`)}</option>
                            ))}
                          </select>
                        </label>
                        <label className="dim-style__field">
                          <span>{t('dim_style.field.textStyleName')}</span>
                          <select
                            id="dim-style-textStyleName"
                            value={draftValues.textStyleName}
                            disabled={disabled}
                            onChange={event => updateField('textStyleName', event.target.value)}
                          >
                            {textStyleOptions.map(name => (
                              <option key={name} value={name}>{name}</option>
                            ))}
                          </select>
                        </label>
                        <label className="dim-style__field">
                          <span>{t('dim_style.field.postfix')}</span>
                          <input
                            id="dim-style-postfix"
                            type="text"
                            value={draftValues.postfix}
                            autoComplete="off"
                            spellCheck={false}
                            disabled={disabled}
                            onChange={event => updateField('postfix', event.target.value)}
                          />
                        </label>
                      </div>
                      <div className="dim-style__checks">
                        {DIM_STYLE_BOOLEAN_FIELDS.map(spec => (
                          <label key={spec.key} className="dim-style__check">
                            <input
                              id={`dim-style-${spec.key}`}
                              type="checkbox"
                              checked={draftValues[spec.key] === 'true'}
                              disabled={disabled}
                              onChange={event => updateField(spec.key, event.target.checked ? 'true' : 'false')}
                            />
                            <span>{t(`dim_style.field.${spec.key}`)}</span>
                          </label>
                        ))}
                      </div>
                      {plan.errorKey !== null ? (
                        <p className="dim-style__error" role="alert">{t(plan.errorKey)}</p>
                      ) : null}
                      <div className="dim-style__modify-actions">
                        <Button
                          size="xs"
                          disabled={disabled || draft === null}
                          onClick={() => { setDraft(null); setError(null); }}
                        >
                          {t('dim_style.reset')}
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
                          {t('dim_style.apply')}
                        </Button>
                      </div>
                    </form>
                  </>
                ) : (
                  <p className="dim-style__notice">{t('dim_style.empty')}</p>
                )}
              </div>
            </div>
          )}
          {error !== null ? <p className="dim-style__error" role="alert">{error}</p> : null}
        </div>
        <footer className="dim-style__footer">
          <Button onClick={onClose}>{t('dialog.options.close')}</Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
