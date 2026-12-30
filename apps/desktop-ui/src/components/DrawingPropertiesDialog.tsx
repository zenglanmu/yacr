// AutoCAD Drawing Properties dialog (bare DWGPROPS).
//
// Official 2024 structure: General / Summary / Statistics / Custom tabs with
// OK / Cancel / Help at the bottom. Summary (Title, Subject, Author, Keywords,
// Comments) and Custom are backed by the real host metadata
// (`cad_status.documentProperties`) and written through the existing
// `DWGPROPS <FIELD> <text>` / `DWGPROPS CUSTOM <name> <value>` grammar. General
// (OS file metadata) and Statistics (TDCREATE/TDUPDATE/LOGINNAME/TDINDWG) have
// no host data, so every official label renders as a disabled read-only
// placeholder explicitly marked `Not modelled` — no file name, size or
// timestamp is invented. Hyperlink base is likewise disabled + pending.
//
// Add... opens the separate `Add Custom Property` dialog (unique name, optional
// value); Delete removes the selected row; both stage local changes that OK
// writes through the one real plan. Each changed field is one command/revision;
// the host remains the authority for length bounds and refusals.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { AddCustomPropertyDialog } from './AddCustomPropertyDialog.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  DRAWING_PROPERTY_FIELDS,
  DRAWING_PROPERTY_GENERAL_ATTRIBUTES,
  DRAWING_PROPERTY_GENERAL_FIELDS,
  DRAWING_PROPERTY_STATISTICS_FIELDS,
  DRAWING_PROPERTY_SUMMARY_PENDING_FIELDS,
  DRAWING_PROPERTY_TABS,
  customPropertyCommand,
  drawingPropertiesPlan,
  drawingPropertiesSnapshot,
  drawingPropertyFieldKey,
  drawingPropertyLabelKey,
  drawingPropertyTabLabelKey,
} from '../properties/drawing-properties.ts';
import type {
  DrawingCustomProperty,
  DrawingPropertyField,
  DrawingPropertyFields,
  DrawingPropertyTab,
} from '../properties/drawing-properties.ts';
import './drawing-properties.css';

export interface DrawingPropertiesDialogProps {
  readonly onClose: () => void;
}

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function DrawingPropertiesDialog({ onClose }: DrawingPropertiesDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const current = useMemo(() => drawingPropertiesSnapshot(shell.status), [shell.status?.documentProperties]);
  const initial = useRef(current).current;
  const firstRef = useRef<HTMLInputElement | null>(null);
  const dialogRef = useRef<HTMLElement | null>(null);
  const addButtonRef = useRef<HTMLButtonElement | null>(null);
  const previousFocusRef = useRef<HTMLElement | null>(null);
  const addWasOpenRef = useRef(false);
  const [tab, setTab] = useState<DrawingPropertyTab>('summary');
  const [fields, setFields] = useState<DrawingPropertyFields>(() => ({ ...initial.fields }));
  const [customValues, setCustomValues] = useState<Record<string, string>>({});
  const [removed, setRemoved] = useState<string[]>([]);
  const [added, setAdded] = useState<DrawingCustomProperty[]>([]);
  const [selectedCustom, setSelectedCustom] = useState<string | null>(null);
  const [addOpen, setAddOpen] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  useEffect(() => {
    previousFocusRef.current = document.activeElement instanceof HTMLElement
      ? document.activeElement
      : null;
    ((hasDocument ? firstRef.current : null) ?? dialogRef.current)?.focus?.({ preventScroll: true });
    return () => {
      const target = previousFocusRef.current;
      previousFocusRef.current = null;
      if (target && document.contains(target) && typeof target.focus === 'function') {
        try {
          target.focus({ preventScroll: true });
        } catch {
          // The opener may have unmounted with the dialog owner.
        }
      }
    };
  }, []);

  useEffect(() => {
    if (hasDocument) firstRef.current?.focus?.({ preventScroll: true });
  }, [hasDocument]);

  useEffect(() => {
    if (addOpen) {
      addWasOpenRef.current = true;
      return;
    }
    if (!addWasOpenRef.current) return;
    addWasOpenRef.current = false;
    const target = addButtonRef.current;
    if (target && document.contains(target) && !target.disabled) {
      try {
        target.focus({ preventScroll: true });
      } catch {
        // Focus is best-effort when the owner is going away.
      }
    }
  }, [addOpen]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key === 'Escape') {
        if (busy) return;
        event.preventDefault();
        event.stopPropagation();
        if (addOpen) {
          setAddOpen(false);
          setError(null);
          return;
        }
        onClose();
        return;
      }
      if (event.key !== 'Tab') return;
      const node = addOpen
        ? document.querySelector<HTMLElement>('[data-testid="add-custom-property"]')
        : dialogRef.current;
      if (!node) return;
      const focusable = Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))
        .filter(element => element.getClientRects().length > 0);
      if (focusable.length === 0) {
        event.preventDefault();
        event.stopPropagation();
        node.focus();
        return;
      }
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      const active = document.activeElement;
      const inside = active !== null && node.contains(active);
      if (event.shiftKey && (!inside || active === first)) {
        event.preventDefault();
        event.stopPropagation();
        last.focus();
      } else if (!event.shiftKey && (!inside || active === last)) {
        event.preventDefault();
        event.stopPropagation();
        first.focus();
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [addOpen, busy, onClose]);

  const visibleCustom = current.custom.filter(row => !removed.includes(row.name));
  const existingCustomNames = [
    ...visibleCustom.map(row => row.name),
    ...added.map(row => row.name),
  ];

  function updateField(field: DrawingPropertyField, value: string) {
    setFields(previous => ({ ...previous, [field]: value }));
    setError(null);
  }

  function addCustomProperty(name: string, value: string) {
    if (customPropertyCommand(name, value) === null) {
      setError(t('drawing_properties.error.quotes'));
      return;
    }
    setAdded(previous => [...previous, { name, value }]);
    setSelectedCustom(name);
    setAddOpen(false);
    setError(null);
  }

  function deleteSelectedCustom() {
    if (selectedCustom === null) return;
    const name = selectedCustom;
    if (added.some(row => row.name === name)) {
      setAdded(previous => previous.filter(row => row.name !== name));
    } else if (visibleCustom.some(row => row.name === name)) {
      setRemoved(previous => previous.includes(name) ? previous : [...previous, name]);
    }
    setSelectedCustom(null);
    setError(null);
  }

  function onTabKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, currentTab: DrawingPropertyTab) {
    const count = DRAWING_PROPERTY_TABS.length;
    const index = DRAWING_PROPERTY_TABS.indexOf(currentTab);
    let nextIndex = index;
    if (event.key === 'ArrowRight') nextIndex = (index + 1) % count;
    else if (event.key === 'ArrowLeft') nextIndex = (index - 1 + count) % count;
    else if (event.key === 'Home') nextIndex = 0;
    else if (event.key === 'End') nextIndex = count - 1;
    else return;
    event.preventDefault();
    const next = DRAWING_PROPERTY_TABS[nextIndex];
    setTab(next);
    document.getElementById(`drawing-properties-tab-${next}`)?.focus?.();
  }

  async function submit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!hasDocument || busy) return;
    const plan = drawingPropertiesPlan(current, {
      fields,
      customValues,
      added,
      removed,
    });
    if (plan.errorKey !== null) {
      setError(t(plan.errorKey));
      return;
    }
    if (plan.lines.length === 0) {
      onClose();
      return;
    }
    setBusy(true);
    setError(null);
    try {
      for (const line of plan.lines) {
        await shell.submitCommand(line);
      }
      onClose();
    } catch (reason) {
      setError(t('drawing_properties.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  const disabled = busy || !hasDocument;
  const pendingPlaceholder = t('drawing_properties.not_modelled');

  function placeholderInput(prefix: string, field: string, describedBy: string | undefined) {
    return (
      <input
        id={`drawing-properties-${prefix}-${field}`}
        className="drawing-properties__control"
        type="text"
        value=""
        placeholder={pendingPlaceholder}
        readOnly
        disabled
        data-pending="true"
        title={pendingPlaceholder}
        aria-describedby={describedBy}
      />
    );
  }

  return createPortal(
    <>
      <div
        className="drawing-properties__backdrop"
        onPointerDown={event => {
          if (event.target === event.currentTarget && !busy) onClose();
        }}
      >
        <section
          ref={dialogRef}
          className="drawing-properties"
          role="dialog"
          aria-modal="true"
          aria-labelledby="drawing-properties-heading"
          aria-describedby={error !== null
            ? 'drawing-properties-hint drawing-properties-error'
            : 'drawing-properties-hint'}
          data-testid="drawing-properties"
          tabIndex={-1}
        >
          <header className="drawing-properties__head">
            <h2 id="drawing-properties-heading"><Icon name="properties" size={15} />{t('drawing_properties.title')}</h2>
            <IconButton icon="close" size="xs" label={t('dialog.options.close')} disabled={busy} onClick={onClose} />
          </header>
          <form className="drawing-properties__form" onSubmit={event => { void submit(event); }}>
            <div className="drawing-properties__tabs" role="tablist" aria-label={t('drawing_properties.tabs_label')}>
              {DRAWING_PROPERTY_TABS.map(entry => {
                const selected = tab === entry;
                return (
                  <button
                    key={entry}
                    id={`drawing-properties-tab-${entry}`}
                    type="button"
                    role="tab"
                    aria-selected={selected}
                    aria-controls={`drawing-properties-panel-${entry}`}
                    tabIndex={selected ? 0 : -1}
                    className={['drawing-properties__tab', selected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                    onClick={() => setTab(entry)}
                    onKeyDown={event => onTabKeyDown(event, entry)}
                  >
                    {t(drawingPropertyTabLabelKey(entry))}
                  </button>
                );
              })}
            </div>
            <div className="drawing-properties__body">
              <p id="drawing-properties-hint" className="drawing-properties__hint">{t('drawing_properties.hint')}</p>
              {hasDocument ? null : (
                <p className="drawing-properties__notice" role="status">{t('drawing_properties.no_document')}</p>
              )}

              <div
                id="drawing-properties-panel-general"
                role="tabpanel"
                aria-labelledby="drawing-properties-tab-general"
                hidden={tab !== 'general'}
                className="drawing-properties__panel"
              >
                <p id="drawing-properties-general-pending" className="drawing-properties__pending" data-pending="true">
                  {t('drawing_properties.general_pending')}
                </p>
                <div className="drawing-properties__grid">
                  {DRAWING_PROPERTY_GENERAL_FIELDS.map(field => (
                    <React.Fragment key={field}>
                      <label className="drawing-properties__label" htmlFor={`drawing-properties-general-${field}`}>
                        {t(drawingPropertyLabelKey(field))}
                      </label>
                      {placeholderInput('general', field, 'drawing-properties-general-pending')}
                    </React.Fragment>
                  ))}
                  <span className="drawing-properties__label">{t(drawingPropertyLabelKey('attributes'))}</span>
                  <div className="drawing-properties__attributes" data-pending="true">
                    {DRAWING_PROPERTY_GENERAL_ATTRIBUTES.map(attribute => (
                      <label key={attribute} className="drawing-properties__check">
                        <input
                          type="checkbox"
                          checked={false}
                          readOnly
                          disabled
                          data-pending="true"
                          aria-describedby="drawing-properties-general-pending"
                        />
                        <span>{t(drawingPropertyLabelKey(attribute))}</span>
                      </label>
                    ))}
                  </div>
                </div>
              </div>

              <div
                id="drawing-properties-panel-summary"
                role="tabpanel"
                aria-labelledby="drawing-properties-tab-summary"
                hidden={tab !== 'summary'}
                className="drawing-properties__panel"
              >
                <div className="drawing-properties__grid">
                  {DRAWING_PROPERTY_FIELDS.map((field, index) => (
                    <React.Fragment key={field}>
                      <label className="drawing-properties__label" htmlFor={`drawing-properties-${field}`}>
                        {t(drawingPropertyFieldKey(field))}
                      </label>
                      {field === 'comments' ? (
                        <textarea
                          id={`drawing-properties-${field}`}
                          className="drawing-properties__control"
                          rows={2}
                          value={fields[field]}
                          disabled={disabled}
                          onChange={event => updateField(field, event.target.value)}
                        />
                      ) : (
                        <input
                          id={`drawing-properties-${field}`}
                          ref={index === 0 ? firstRef : undefined}
                          className="drawing-properties__control"
                          type="text"
                          value={fields[field]}
                          autoComplete="off"
                          spellCheck={false}
                          disabled={disabled}
                          onChange={event => updateField(field, event.target.value)}
                        />
                      )}
                    </React.Fragment>
                  ))}
                  {DRAWING_PROPERTY_SUMMARY_PENDING_FIELDS.map(field => (
                    <React.Fragment key={field}>
                      <label className="drawing-properties__label" htmlFor={`drawing-properties-summary-${field}`}>
                        {t(drawingPropertyLabelKey(field))}
                      </label>
                      {placeholderInput('summary', field, 'drawing-properties-hyperlink-pending')}
                    </React.Fragment>
                  ))}
                </div>
                <p id="drawing-properties-hyperlink-pending" className="drawing-properties__pending" data-pending="true">
                  {t('drawing_properties.hyperlink_pending')}
                </p>
              </div>

              <div
                id="drawing-properties-panel-statistics"
                role="tabpanel"
                aria-labelledby="drawing-properties-tab-statistics"
                hidden={tab !== 'statistics'}
                className="drawing-properties__panel"
              >
                <p id="drawing-properties-statistics-pending" className="drawing-properties__pending" data-pending="true">
                  {t('drawing_properties.statistics_pending')}
                </p>
                <div className="drawing-properties__grid">
                  {DRAWING_PROPERTY_STATISTICS_FIELDS.map(field => (
                    <React.Fragment key={field}>
                      <label className="drawing-properties__label" htmlFor={`drawing-properties-statistics-${field}`}>
                        {t(drawingPropertyLabelKey(field))}
                      </label>
                      {placeholderInput('statistics', field, 'drawing-properties-statistics-pending')}
                    </React.Fragment>
                  ))}
                </div>
              </div>

              <div
                id="drawing-properties-panel-custom"
                role="tabpanel"
                aria-labelledby="drawing-properties-tab-custom"
                hidden={tab !== 'custom'}
                className="drawing-properties__panel"
              >
                <div className="drawing-properties__custom-layout">
                  <div className="drawing-properties__custom-main">
                    {visibleCustom.length === 0 && added.length === 0 ? (
                      <p className="drawing-properties__empty">{t('drawing_properties.custom.empty')}</p>
                    ) : (
                      <>
                        <div className="drawing-properties__custom-head" aria-hidden="true">
                          <span>{t('drawing_properties.custom.name')}</span>
                          <span>{t('drawing_properties.custom.value')}</span>
                        </div>
                        <ul className="drawing-properties__custom-list" role="list" aria-label={t('drawing_properties.custom')}>
                          {visibleCustom.map(row => {
                            const isSelected = selectedCustom === row.name;
                            return (
                              <li
                                key={row.name}
                                className={['drawing-properties__custom-row', isSelected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                                data-selected={isSelected ? 'true' : undefined}
                              >
                                <button
                                  type="button"
                                  className="drawing-properties__custom-pick"
                                  aria-pressed={isSelected}
                                  data-custom-name={row.name}
                                  disabled={disabled}
                                  onClick={() => { setSelectedCustom(row.name); setError(null); }}
                                >
                                  <span className="drawing-properties__custom-name" title={row.name}>{row.name}</span>
                                </button>
                                <input
                                  className="drawing-properties__control"
                                  type="text"
                                  value={customValues[row.name] ?? row.value}
                                  aria-label={`${row.name} — ${t('drawing_properties.custom.value')}`}
                                  autoComplete="off"
                                  spellCheck={false}
                                  disabled={disabled}
                                  onFocus={() => setSelectedCustom(row.name)}
                                  onChange={event => {
                                    setCustomValues(previous => ({ ...previous, [row.name]: event.target.value }));
                                    setSelectedCustom(row.name);
                                    setError(null);
                                  }}
                                />
                              </li>
                            );
                          })}
                          {added.map(row => {
                            const isSelected = selectedCustom === row.name;
                            return (
                              <li
                                key={`added:${row.name}`}
                                className={['drawing-properties__custom-row', isSelected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                                data-selected={isSelected ? 'true' : undefined}
                              >
                                <button
                                  type="button"
                                  className="drawing-properties__custom-pick"
                                  aria-pressed={isSelected}
                                  data-custom-name={row.name}
                                  disabled={disabled}
                                  onClick={() => { setSelectedCustom(row.name); setError(null); }}
                                >
                                  <span className="drawing-properties__custom-name" title={row.name}>{row.name}</span>
                                </button>
                                <span className="drawing-properties__control drawing-properties__control--readonly">{row.value}</span>
                              </li>
                            );
                          })}
                        </ul>
                      </>
                    )}
                  </div>
                  <div className="drawing-properties__custom-actions">
                    <Button
                      ref={addButtonRef}
                      size="xs"
                      icon="plus"
                      iconSize={13}
                      disabled={disabled}
                      onClick={() => { setAddOpen(true); setError(null); }}
                    >
                      {t('drawing_properties.custom.add')}
                    </Button>
                    <Button
                      size="xs"
                      icon="trash"
                      iconSize={13}
                      disabled={disabled || selectedCustom === null}
                      onClick={deleteSelectedCustom}
                    >
                      {t('drawing_properties.custom.delete')}
                    </Button>
                  </div>
                </div>
              </div>

              {error !== null ? <p id="drawing-properties-error" className="drawing-properties__error" role="alert">{error}</p> : null}
            </div>
            <footer className="drawing-properties__footer">
              <Button
                disabled
                data-pending="true"
                title={t('dialog.options.help_pending')}
                aria-describedby="drawing-properties-help-pending"
              >
                {t('dialog.options.help')}
              </Button>
              <span id="drawing-properties-help-pending" className="sr-only">{t('dialog.options.help_pending')}</span>
              <span className="drawing-properties__spacer" />
              <Button disabled={busy} onClick={onClose}>{t('dialog.options.cancel')}</Button>
              <Button
                type="submit"
                variant="solid"
                icon="check"
                iconSize={14}
                disabled={disabled}
                aria-busy={busy || undefined}
              >
                {t('dialog.options.ok')}
              </Button>
            </footer>
          </form>
        </section>
      </div>
      {addOpen ? (
        <AddCustomPropertyDialog
          existingNames={existingCustomNames}
          onAdd={addCustomProperty}
          onClose={() => { setAddOpen(false); setError(null); }}
        />
      ) : null}
    </>,
    document.body,
  );
}
