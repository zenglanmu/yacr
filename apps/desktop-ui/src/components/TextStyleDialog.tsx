// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Text Style dialog (bare STYLE).
//
// Layout follows the reference dialog: the title, the current text style, the
// Styles list with its filter and preview on the left, Font / Size / Effects
// groups with Set Current / New... / Delete / Rename... on the right, and
// Apply / Cancel / Help along the bottom. Font resource-key editing is a real
// extension kept in a collapsed panel inside the Font group so the main surface
// keeps the reference arrangement.
//
// Real host data: the style rows (`cad_status.textStyles[]`) with their extra
// fields, the session `TEXTSTYLE` token (`cad_status.currentProperties.textStyle`)
// and the typed STYLE commands (NEW / RENAME / DELETE / SET). `Set Current`
// submits the real `SETVAR TEXTSTYLE <name>` and reads the echoed token back; no
// local mirror is kept. The Font / Size / Effects controls edit the stored row:
// Apply sends one `STYLE SET <name> <field> <value> ...` line carrying every
// changed field plus the font resource keys, so the host records one transaction
// and one undo step. The Styles-list filter uses the host's real usage counts
// (and stays a pending disabled option on an older host without counts); only
// the preview stays an unmodelled placeholder (`data-pending`).
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  TEXT_STYLE_FIELD_GROUPS,
  TEXT_STYLE_LIST_FILTERS,
  TEXT_STYLE_PREVIEW_SAMPLE,
  filterTextStyleRows,
  normalizeTextStyleKeys,
  textStyleApplyPlan,
  textStyleCurrentName,
  textStyleDeleteCommand,
  textStyleDraft,
  textStyleDraftEdit,
  textStyleFieldChoices,
  textStyleFieldVisible,
  textStyleFontList,
  textStyleInitialName,
  textStyleIsCurrent,
  textStyleKeyErrorKey,
  textStyleListFilterPending,
  textStyleNameErrorKey,
  textStyleNewCommand,
  textStyleRenameCommand,
  textStyleRows,
  textStyleSelectValues,
  textStyleSetCurrentPlan,
} from '../properties/text-style.ts';
import type {
  TextStyleDraft,
  TextStyleFieldDescriptor,
  TextStyleFontList,
  TextStyleListFilterId,
} from '../properties/text-style.ts';
import type { CadTextStyleStatus } from '../cad/cad-status.ts';
import './text-style.css';

export interface TextStyleDialogProps {
  readonly onClose: () => void;
}

type InlineMode = 'none' | 'new' | 'rename' | 'delete';

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

/** Keep Tab inside the modal card; Shift+Tab from the first control wraps. */
function trapTabKey(event: KeyboardEvent, node: HTMLElement | null): void {
  if (node === null) return;
  const focusable = Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))
    .filter(element => element.getClientRects().length > 0);
  const first = focusable[0];
  if (first === undefined) {
    event.preventDefault();
    node.focus();
    return;
  }
  const last = focusable[focusable.length - 1] ?? first;
  const activeElement = document.activeElement;
  const inside = activeElement !== null && node.contains(activeElement);
  if (event.shiftKey && (!inside || activeElement === first)) {
    event.preventDefault();
    last.focus({ preventScroll: true });
  } else if (!event.shiftKey && (!inside || activeElement === last)) {
    event.preventDefault();
    first.focus({ preventScroll: true });
  }
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

/**
 * One editable field of the selected row.
 *
 * Text and number inputs are uncontrolled-until-edit: their value is the row's
 * stored value and every keystroke lands in the dialog's draft, which Apply turns
 * into a real `STYLE SET` pair. Nothing is written per keystroke.
 *
 * The class names are the dialog's existing grid/style hooks; they keep the
 * reference layout without touching the stylesheet.
 */
function FieldControl({
  field,
  draft,
  disabled,
  choices,
  onChange,
}: {
  readonly field: TextStyleFieldDescriptor;
  readonly draft: TextStyleDraft;
  readonly disabled: boolean;
  readonly choices: readonly string[] | null;
  readonly onChange: (id: keyof TextStyleDraft, value: string | boolean) => void;
}) {
  const { t } = useI18n();
  const label = t(field.labelKey);
  const inputId = `text-style-field-${field.id}`;
  const value = draft[field.id];
  // Matching the layout orientation is defined only for an annotative style;
  // the host refuses it otherwise, so the control is disabled rather than
  // offered and rejected. Use Big Font stays clickable: checking it reveals the
  // Big Font Name control, and the draft validator keeps Apply disabled until a
  // big-font name is entered (the command still sends BIGFONT before
  // USE_BIG_FONT).
  const dependencyKey = field.id === 'matchOrientation' && !draft.annotative
    ? 'text_style.error.match_orientation_requires_annotative'
    : null;
  const fieldDisabled = disabled || dependencyKey !== null;
  const title = dependencyKey === null ? label : t(dependencyKey);
  if (field.kind === 'checkbox') {
    return (
      <label className="text-style__pending-check" data-field={field.id} title={title}>
        <input
          id={inputId}
          type="checkbox"
          checked={value === true}
          disabled={fieldDisabled}
          aria-label={label}
          title={title}
          onChange={event => onChange(field.id, event.target.checked)}
        />
        <span>{label}</span>
      </label>
    );
  }
  if (choices !== null && choices.length > 0) {
    const current = String(value ?? '').trim();
    const options = textStyleSelectValues(current, choices);
    return (
      <label className="text-style__pending-field" data-field={field.id} data-font-source="host">
        <span className="text-style__field-label">{label}</span>
        <select
          id={inputId}
          className="text-style__pending-input"
          value={current}
          disabled={fieldDisabled}
          aria-label={label}
          title={current.length > 0 ? current : title}
          onChange={event => onChange(field.id, event.target.value)}
        >
          <option value="">{t('text_style.fonts.none')}</option>
          {options.map(choice => (
            <option key={choice} value={choice}>{choice}</option>
          ))}
        </select>
      </label>
    );
  }
  const text = String(value ?? '');
  return (
    <label className="text-style__pending-field" data-field={field.id}>
      <span className="text-style__field-label">{label}</span>
      <input
        id={inputId}
        className="text-style__pending-input"
        type="text"
        inputMode={field.kind === 'number' ? 'decimal' : 'text'}
        value={text}
        autoComplete="off"
        spellCheck={false}
        disabled={fieldDisabled}
        aria-label={label}
        title={text.length > 0 ? text : title}
        onChange={event => onChange(field.id, event.target.value)}
      />
    </label>
  );
}

export function TextStyleDialog({ onClose }: TextStyleDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const styles = useMemo(() => textStyleRows(shell.status), [shell.status?.textStyles]);
  const fontList: TextStyleFontList = useMemo(
    () => textStyleFontList(shell.status),
    [shell.status?.fonts],
  );
  const current = textStyleCurrentName(shell.status);
  const [selected, setSelected] = useState<string | null>(() => textStyleInitialName(styles, current));
  const [draftKeys, setDraftKeys] = useState<string[] | null>(null);
  const [draft, setDraft] = useState<TextStyleDraft | null>(null);
  const [newKey, setNewKey] = useState('');
  const [mode, setMode] = useState<InlineMode>('none');
  const [newName, setNewName] = useState('');
  const [newBase, setNewBase] = useState('');
  const [renameName, setRenameName] = useState('');
  const [listFilter, setListFilter] = useState<TextStyleListFilterId>('all');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const pendingRef = useRef<string | null>(null);
  const dialogRef = useRef<HTMLElement | null>(null);
  const newNameRef = useRef<HTMLInputElement | null>(null);
  const renameNameRef = useRef<HTMLInputElement | null>(null);
  const loading = shell.status?.loading === true;
  const hasDocument = Boolean(shell.status?.documentLabel) && !loading;

  const visibleStyles = useMemo(
    () => filterTextStyleRows(styles, listFilter),
    [styles, listFilter],
  );
  const inUseFilterPending = useMemo(
    () => textStyleListFilterPending('inUse', styles),
    [styles],
  );
  const selectedStyle: CadTextStyleStatus | null =
    visibleStyles.find(style => style.name === selected) ?? null;
  const currentKeys = selectedStyle ? normalizeTextStyleKeys(selectedStyle.resourceKeys) : [];
  const keys = draftKeys ?? currentKeys;
  // The draft opens at the row's stored values and is replaced when the
  // selection changes, so a switch never carries edits onto another style.
  const fields = draft ?? textStyleDraft(selectedStyle);
  const plan = selectedStyle ? textStyleApplyPlan(selectedStyle, fields, keys) : null;
  const currentPlan = textStyleSetCurrentPlan(selectedStyle?.name ?? null, current);

  // A write in flight keeps the dialog open: Apply/New/Rename/Delete and the
  // field controls are disabled while busy, so Escape, the backdrop and the
  // Close/Cancel buttons must not dismiss the dialog behind the same lock.
  function requestClose(): void {
    if (busy) return;
    onClose();
  }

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
    if (selected !== null && visibleStyles.some(style => style.name === selected)) return;
    const fallback = textStyleInitialName(visibleStyles, current);
    if (selected !== fallback) setSelected(fallback);
  }, [styles, visibleStyles, selected]);

  useEffect(() => {
    setDraftKeys(null);
    setDraft(null);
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
      if (previous && previous.isConnected && typeof previous.focus === 'function') {
        previous.focus({ preventScroll: true });
      }
    };
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing) return;
      if (event.key !== 'Escape') {
        if (event.key === 'Tab') trapTabKey(event, dialogRef.current);
        return;
      }
      if (event.defaultPrevented) return;
      event.preventDefault();
      event.stopPropagation();
      requestClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [busy, onClose]);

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
    setListFilter('all');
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

  function editField(id: keyof TextStyleDraft, value: string | boolean) {
    if (!selectedStyle) return;
    setDraft(previous => textStyleDraftEdit(previous ?? textStyleDraft(selectedStyle), id, value));
    setError(null);
  }

  /**
   * Apply every changed field plus the font resource keys as **one** `STYLE SET`
   * line, so the host records one transaction and one undo step.
   */
  async function applyChanges() {
    if (!selectedStyle || !plan || plan.errorKey !== null) return;
    if (!plan.changed || plan.command === null) return;
    if (await run(plan.command)) {
      setDraftKeys(null);
      setDraft(null);
    }
  }

  const disabled = busy || !hasDocument;
  const setCurrentTitle = busy
    ? t('linux.busy')
    : currentPlan.reasonKey !== null
      ? t(currentPlan.reasonKey)
      : (currentPlan.command ?? t('text_style.set_current'));
  const busyTitle = busy ? t('linux.busy') : undefined;
  const notReadyTitle = !hasDocument
    ? t(loading ? 'field.loading' : 'text_style.no_document')
    : undefined;

  const resourceKeysPanel = selectedStyle && plan ? (
    <details className="text-style__resources">
      <summary className="text-style__subhead">{t('text_style.resource_keys')}</summary>
      <div className="text-style__resources-body">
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
                  title={busy ? t('linux.busy') : t('text_style.remove_key')}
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
          <Button
            size="xs"
            icon="plus"
            iconSize={13}
            disabled={disabled}
            title={disabled ? busyTitle ?? notReadyTitle : undefined}
            onClick={addKey}
          >
            {t('text_style.add_key')}
          </Button>
        </div>
        <div className="text-style__modify-actions">
          <Button
            size="xs"
            disabled={disabled || (draftKeys === null && draft === null)}
            title={disabled || (draftKeys === null && draft === null) ? busyTitle ?? notReadyTitle : undefined}
            onClick={() => { setDraftKeys(null); setDraft(null); setError(null); }}
          >
            {t('text_style.reset')}
          </Button>
        </div>
      </div>
    </details>
  ) : (
    <p className="text-style__notice">{t('text_style.set_current.no_selection')}</p>
  );

  return createPortal(
    <div
      className="text-style__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}
    >
      <section
        ref={dialogRef}
        className="text-style"
        role="dialog"
        aria-modal="true"
        aria-labelledby="text-style-heading"
        aria-busy={busy || undefined}
        tabIndex={-1}
        data-testid="text-style"
      >
        <header className="text-style__head">
          <h2 id="text-style-heading"><Icon name="font" size={15} />{t('text_style.title')}</h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('dialog.options.close')}
            title={busy ? t('linux.busy') : t('dialog.options.close')}
            disabled={busy}
            onClick={requestClose}
          />
        </header>
        <div className="text-style__body">
          <p className="text-style__current" data-testid="text-style-current">
            {current !== null
              ? t('ribbon.current_text_style.current', { style: current })
              : t('text_style.current_unknown')}
          </p>
          {!hasDocument ? (
            <p className="text-style__notice" role="status">
              {t(loading ? 'field.loading' : 'text_style.no_document')}
            </p>
          ) : styles.length === 0 ? (
            <p className="text-style__notice" role="status">{t('text_style.empty')}</p>
          ) : (
            <div className="text-style__layout">
              <div className="text-style__left">
                <h3 className="text-style__section">{t('text_style.styles')}</h3>
                <ul className="text-style__list" role="list">
                  {visibleStyles.map(style => {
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
                        </button>
                      </li>
                    );
                  })}
                </ul>
                {visibleStyles.length === 0 && listFilter === 'inUse' && !inUseFilterPending ? (
                  <p className="text-style__notice" role="status">
                    {t('text_style.filter.in_use_empty')}
                  </p>
                ) : null}
                <label className="text-style__filter">
                  <select
                    id="text-style-filter"
                    value={listFilter}
                    disabled={disabled}
                    title={inUseFilterPending ? t('text_style.pending.filter') : undefined}
                    aria-label={t('text_style.filter.label')}
                    aria-describedby={inUseFilterPending ? 'text-style-filter-note' : undefined}
                    onChange={event => setListFilter(event.target.value as TextStyleListFilterId)}
                  >
                    {TEXT_STYLE_LIST_FILTERS.map(filter => {
                      const pending = textStyleListFilterPending(filter.id, styles);
                      return (
                        <option
                          key={filter.id}
                          value={filter.id}
                          disabled={pending}
                          data-pending={pending ? 'true' : undefined}
                        >
                          {t(filter.labelKey)}
                        </option>
                      );
                    })}
                  </select>
                </label>
                {inUseFilterPending ? (
                  <p
                    id="text-style-filter-note"
                    className="text-style__pending-note text-style__pending-note--tight"
                    data-pending="true"
                  >
                    {t('text_style.pending.filter')}
                  </p>
                ) : null}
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
                      <Button type="submit" variant="solid" size="xs" disabled={busy} title={busyTitle}>{t('text_style.create')}</Button>
                      <Button size="xs" disabled={busy} title={busyTitle} onClick={() => setMode('none')}>{t('tool.cancel')}</Button>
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
                      <Button type="submit" variant="solid" size="xs" disabled={busy} title={busyTitle}>{t('text_style.apply_rename')}</Button>
                      <Button size="xs" disabled={busy} title={busyTitle} onClick={() => setMode('none')}>{t('tool.cancel')}</Button>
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
                      title={busyTitle}
                      onClick={() => { void confirmDelete(); }}
                    >
                      {t('text_style.delete')}
                    </Button>
                    <Button size="xs" disabled={busy} title={busyTitle} onClick={() => setMode('none')}>
                      {t('dialog.options.cancel')}
                    </Button>
                  </div>
                ) : null}
                <div className="text-style__preview-block">
                  <div
                    className="text-style__preview"
                    role="img"
                    aria-label={t('text_style.preview')}
                  >
                    <span>{TEXT_STYLE_PREVIEW_SAMPLE}</span>
                  </div>
                </div>
              </div>
              <div className="text-style__right">
                <div className="text-style__groups">
                  {TEXT_STYLE_FIELD_GROUPS.map(group => (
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
                        {group.fields
                          .filter(field => textStyleFieldVisible(field, fields.useBigFont))
                          .map(field => (
                            <FieldControl
                              key={field.id}
                              field={field}
                              draft={fields}
                              disabled={disabled || !selectedStyle}
                              choices={field.kind === 'text'
                                ? textStyleFieldChoices(field.id, fontList)
                                : null}
                              onChange={editField}
                            />
                          ))}
                        {group.id === 'font' ? (
                          <>
                            <p
                              className="text-style__resource-note"
                              data-font-list={fontList.state}
                            >
                              {t(fontList.noteKey)}
                            </p>
                            {fontList.state === 'available' && fields.useBigFont
                              && fontList.bigFonts.length === 0 ? (
                              <p
                                className="text-style__resource-note"
                                data-font-list="big-font-fallback"
                              >
                                {t('text_style.fonts.note.big_font_fallback')}
                              </p>
                            ) : null}
                            {resourceKeysPanel}
                          </>
                        ) : null}
                      </div>
                    </section>
                  ))}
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
                    title={disabled ? busyTitle ?? notReadyTitle : undefined}
                    onClick={openNew}
                  >
                    {t('text_style.new')}
                  </Button>
                  <Button
                    size="sm"
                    disabled={disabled || !selectedStyle}
                    title={disabled || !selectedStyle ? busyTitle ?? (selectedStyle ? notReadyTitle : t('text_style.set_current.no_selection')) : undefined}
                    onClick={() => { setMode('delete'); setError(null); }}
                  >
                    {t('text_style.delete')}
                  </Button>
                  <Button
                    size="sm"
                    disabled={disabled || !selectedStyle}
                    title={disabled || !selectedStyle ? busyTitle ?? (selectedStyle ? notReadyTitle : t('text_style.set_current.no_selection')) : undefined}
                    onClick={openRename}
                  >
                    {t('text_style.rename')}
                  </Button>
                </div>
              </div>
            </div>
          )}
          {plan !== null && plan.errorKey !== null ? (
            <p className="text-style__error" role="alert">{t(plan.errorKey)}</p>
          ) : null}
          {error !== null ? <p className="text-style__error" role="alert">{error}</p> : null}
        </div>
        <footer className="text-style__footer">
          <Button
            variant="solid"
            size="sm"
            disabled={disabled || !selectedStyle || !plan || !plan.changed || plan.errorKey !== null}
            aria-busy={busy || undefined}
            title={busy
              ? t('linux.busy')
              : !hasDocument
                ? notReadyTitle
                : plan?.errorKey != null
                  ? t(plan.errorKey)
                  : undefined}
            onClick={() => { void applyChanges(); }}
          >
            {t('text_style.apply')}
          </Button>
          <Button size="sm" disabled={busy} title={busyTitle} onClick={requestClose}>
            {t('dialog.options.cancel')}
          </Button>
          <Button size="sm" disabled data-pending="true" title={t('text_style.pending.help')}>
            {t('text_style.help')}
          </Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
