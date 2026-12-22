// Small naming dialog opened by the Layer States Manager for New, Update and
// Rename. It only collects the name/description; the manager keeps the real
// `LAYERSTATE SAVE|UPDATE|RENAME` write and read-back confirmation.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';

export type LayerStateNamingMode = 'new' | 'update' | 'rename';

export interface LayerStateNamingDialogProps {
  readonly mode: LayerStateNamingMode;
  /** Rename: the old name; Update: the selected state name shown read-only. */
  readonly subjectName?: string;
  readonly initialName?: string;
  readonly initialDescription?: string;
  readonly busy: boolean;
  readonly error: string | null;
  /** Receives the trimmed name and the description for New/Update. */
  readonly onSubmit: (name: string, description: string) => Promise<void> | void;
  readonly onClose: () => void;
}

function titleKey(mode: LayerStateNamingMode): string {
  if (mode === 'new') return 'layers.states.new_title';
  if (mode === 'update') return 'layers.states.update_title';
  return 'layers.states.rename_title';
}

export function LayerStateNamingDialog({
  mode,
  subjectName,
  initialName,
  initialDescription,
  busy,
  error,
  onSubmit,
  onClose,
}: LayerStateNamingDialogProps) {
  const { t } = useI18n();
  const nameRef = useRef<HTMLInputElement | null>(null);
  const descriptionRef = useRef<HTMLInputElement | null>(null);
  const [name, setName] = useState(
    mode === 'rename' ? (initialName ?? subjectName ?? '') : (initialName ?? ''),
  );
  const [description, setDescription] = useState(initialDescription ?? '');
  useEffect(() => {
    if (mode === 'update') {
      descriptionRef.current?.focus?.();
      return;
    }
    nameRef.current?.focus?.();
    if (mode === 'rename') nameRef.current?.select?.();
  }, [mode]);
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      if (!busy) onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [busy, onClose]);
  const trimmedName = name.trim();
  const canSubmit = !busy && (
    mode === 'rename'
      ? trimmedName !== '' && trimmedName !== subjectName
      : mode === 'new'
        ? trimmedName !== ''
        : true
  );
  async function submit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!canSubmit) return;
    try {
      if (mode === 'rename') await onSubmit(trimmedName, '');
      else if (mode === 'new') await onSubmit(trimmedName, description);
      else await onSubmit(subjectName ?? '', description);
    } catch {
      // The manager owns the error surface; keep this dialog open for retry.
    }
  }
  return createPortal(
    <div
      className="layer-states__sub-backdrop"
      onPointerDown={event => {
        if (event.target === event.currentTarget && !busy) onClose();
      }}
    >
      <section
        className="layer-states__sub"
        role="dialog"
        aria-modal="true"
        aria-labelledby="layer-state-naming-title"
      >
        <header className="layer-states__head">
          <h2 id="layer-state-naming-title">
            <Icon name="layers" size={15} />{t(titleKey(mode))}
          </h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('layers.states.close')}
            disabled={busy}
            onClick={onClose}
          />
        </header>
        <form className="layer-states__sub-body" onSubmit={submit}>
          {mode === 'update' ? (
            <div className="layer-states__sub-field">
              <span className="layer-states__name-label">{t('layers.states.name_label')}</span>
              <p className="layer-states__row-name">{subjectName ?? ''}</p>
            </div>
          ) : null}
          {mode === 'new' ? (
            <label className="layer-states__sub-field">
              <span className="layer-states__name-label">{t('layers.states.name_label')}</span>
              <input
                id="layer-states-name"
                ref={nameRef}
                className="layer-states__name"
                type="text"
                value={name}
                placeholder={t('layers.states.new_placeholder')}
                autoComplete="off"
                spellCheck={false}
                disabled={busy}
                onChange={event => setName(event.target.value)}
              />
            </label>
          ) : null}
          {mode === 'rename' ? (
            <label className="layer-states__sub-field">
              <span className="layer-states__name-label">
                {t('layers.states.rename_label', { name: subjectName ?? '' })}
              </span>
              <input
                id="layer-states-rename"
                ref={nameRef}
                className="layer-states__name"
                type="text"
                value={name}
                autoComplete="off"
                spellCheck={false}
                disabled={busy}
                onChange={event => setName(event.target.value)}
              />
            </label>
          ) : null}
          {mode !== 'rename' ? (
            <label className="layer-states__sub-field">
              <span className="layer-states__name-label">{t('layers.states.description_label')}</span>
              <input
                id="layer-states-description"
                ref={descriptionRef}
                className="layer-states__name"
                type="text"
                value={description}
                placeholder={t('layers.states.description_placeholder')}
                autoComplete="off"
                spellCheck={false}
                disabled={busy}
                onChange={event => setDescription(event.target.value)}
              />
            </label>
          ) : null}
          {error ? <p className="layer-states__error" role="alert">{error}</p> : null}
          <div className="layer-states__sub-actions">
            <Button
              type="submit"
              variant="solid"
              size="xs"
              disabled={!canSubmit}
            >
              {t('layers.states.ok')}
            </Button>
            <Button
              type="button"
              variant="ghost"
              size="xs"
              disabled={busy}
              onClick={onClose}
            >
              {t('tool.cancel')}
            </Button>
          </div>
        </form>
      </section>
    </div>,
    document.body,
  );
}
