// AutoCAD Drawing Properties dialog (bare DWGPROPS).
//
// Reads `cad_status.documentProperties` (the drawing header's stored metadata)
// and writes changed fields through the existing `DWGPROPS <FIELD> <text>` /
// `DWGPROPS CUSTOM <name> <value>` command grammar. Each changed field is one
// command/revision; the host remains the authority for length bounds and
// refusals. Local validation only rejects the client-shaped errors the host
// tokenizer cannot express (quotes/control characters, empty/duplicate custom
// names).
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  DRAWING_PROPERTY_FIELDS,
  customPropertyCommand,
  customPropertyNameErrorKey,
  drawingPropertiesPlan,
  drawingPropertiesSnapshot,
  drawingPropertyFieldKey,
} from '../properties/drawing-properties.ts';
import type {
  DrawingCustomProperty,
  DrawingPropertyField,
  DrawingPropertyFields,
} from '../properties/drawing-properties.ts';
import './drawing-properties.css';

export interface DrawingPropertiesDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function DrawingPropertiesDialog({ onClose }: DrawingPropertiesDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const current = useMemo(() => drawingPropertiesSnapshot(shell.status), [shell.status?.documentProperties]);
  const initial = useRef(current).current;
  const firstRef = useRef<HTMLInputElement | null>(null);
  const [fields, setFields] = useState<DrawingPropertyFields>(() => ({ ...initial.fields }));
  const [customValues, setCustomValues] = useState<Record<string, string>>({});
  const [removed, setRemoved] = useState<string[]>([]);
  const [added, setAdded] = useState<DrawingCustomProperty[]>([]);
  const [newName, setNewName] = useState('');
  const [newValue, setNewValue] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  useEffect(() => {
    if (hasDocument) firstRef.current?.focus?.({ preventScroll: true });
  }, [hasDocument]);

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

  const visibleCustom = current.custom.filter(row => !removed.includes(row.name));

  function updateField(field: DrawingPropertyField, value: string) {
    setFields(previous => ({ ...previous, [field]: value }));
    setError(null);
  }

  function addCustomProperty() {
    const existing = [
      ...visibleCustom.map(row => row.name),
      ...added.map(row => row.name),
    ];
    const nameError = customPropertyNameErrorKey(newName, existing);
    if (nameError !== null) {
      setError(t(nameError));
      return;
    }
    if (customPropertyCommand(newName, newValue) === null) {
      setError(t('drawing_properties.error.quotes'));
      return;
    }
    setAdded(previous => [...previous, { name: newName.trim(), value: newValue.trim() }]);
    setNewName('');
    setNewValue('');
    setError(null);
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

  return createPortal(
    <div
      className="drawing-properties__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section className="drawing-properties" role="dialog" aria-modal="true" aria-labelledby="drawing-properties-heading">
        <header className="drawing-properties__head">
          <h2 id="drawing-properties-heading"><Icon name="properties" size={15} />{t('drawing_properties.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <form className="drawing-properties__form" onSubmit={event => { void submit(event); }}>
          <div className="drawing-properties__body">
            <p className="drawing-properties__hint">{t('drawing_properties.hint')}</p>
            {hasDocument ? null : (
              <p className="drawing-properties__notice" role="status">{t('drawing_properties.no_document')}</p>
            )}
            <h3 className="drawing-properties__section">{t('drawing_properties.summary')}</h3>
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
            </div>

            <h3 className="drawing-properties__section">{t('drawing_properties.custom')}</h3>
            {visibleCustom.length === 0 && added.length === 0 ? (
              <p className="drawing-properties__empty">{t('drawing_properties.custom.empty')}</p>
            ) : (
              <ul className="drawing-properties__custom-list" role="list">
                {visibleCustom.map(row => (
                  <li key={row.name} className="drawing-properties__custom-row">
                    <span className="drawing-properties__custom-name" title={row.name}>{row.name}</span>
                    <input
                      className="drawing-properties__control"
                      type="text"
                      value={customValues[row.name] ?? row.value}
                      aria-label={`${row.name} — ${t('drawing_properties.custom.value')}`}
                      autoComplete="off"
                      spellCheck={false}
                      disabled={disabled}
                      onChange={event => {
                        setCustomValues(previous => ({ ...previous, [row.name]: event.target.value }));
                        setError(null);
                      }}
                    />
                    <IconButton
                      icon="trash"
                      size="xs"
                      label={t('drawing_properties.custom.remove')}
                      disabled={disabled}
                      onClick={() => {
                        setRemoved(previous => previous.includes(row.name) ? previous : [...previous, row.name]);
                        setError(null);
                      }}
                    />
                  </li>
                ))}
                {added.map(row => (
                  <li key={`added:${row.name}`} className="drawing-properties__custom-row">
                    <span className="drawing-properties__custom-name" title={row.name}>{row.name}</span>
                    <span className="drawing-properties__control">{row.value}</span>
                    <IconButton
                      icon="close"
                      size="xs"
                      label={t('drawing_properties.custom.remove')}
                      disabled={disabled}
                      onClick={() => setAdded(previous => previous.filter(item => item.name !== row.name))}
                    />
                  </li>
                ))}
              </ul>
            )}
            <div className="drawing-properties__custom-add">
              <input
                className="drawing-properties__control"
                type="text"
                value={newName}
                placeholder={t('drawing_properties.custom.name')}
                aria-label={t('drawing_properties.custom.name')}
                autoComplete="off"
                spellCheck={false}
                disabled={disabled}
                onChange={event => { setNewName(event.target.value); setError(null); }}
              />
              <input
                className="drawing-properties__control"
                type="text"
                value={newValue}
                placeholder={t('drawing_properties.custom.value')}
                aria-label={t('drawing_properties.custom.value')}
                autoComplete="off"
                spellCheck={false}
                disabled={disabled}
                onChange={event => { setNewValue(event.target.value); setError(null); }}
              />
              <Button
                size="xs"
                icon="plus"
                iconSize={13}
                disabled={disabled}
                onClick={addCustomProperty}
              >
                {t('drawing_properties.custom.add')}
              </Button>
            </div>
            {error !== null ? <p className="drawing-properties__error" role="alert">{error}</p> : null}
          </div>
          <footer className="drawing-properties__footer">
            <Button onClick={onClose}>{t('dialog.options.cancel')}</Button>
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
    </div>,
    document.body,
  );
}
