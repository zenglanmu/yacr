// Small `.las` path dialog opened by Import.../Export... in the Layer States
// Manager. The manager keeps the real `LAYERSTATE IMPORT|EXPORT` write, host
// status confirmation and read-back.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';

export interface LayerStatesFileDialogProps {
  readonly mode: 'import' | 'export';
  readonly busy: boolean;
  readonly error: string | null;
  readonly onSubmit: (path: string, replace: boolean) => Promise<void> | void;
  readonly onClose: () => void;
}

export function LayerStatesFileDialog({
  mode,
  busy,
  error,
  onSubmit,
  onClose,
}: LayerStatesFileDialogProps) {
  const { t } = useI18n();
  const pathRef = useRef<HTMLInputElement | null>(null);
  const [pathDraft, setPathDraft] = useState('');
  const [replaceExisting, setReplaceExisting] = useState(false);
  useEffect(() => { pathRef.current?.focus?.(); }, []);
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
  async function submit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy || pathDraft.trim() === '') return;
    try {
      await onSubmit(pathDraft, replaceExisting);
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
        aria-labelledby="layer-states-file-title"
      >
        <header className="layer-states__head">
          <h2 id="layer-states-file-title">
            <Icon name="layers" size={15} />
            {t(mode === 'export' ? 'layers.states.file_export_title' : 'layers.states.file_import_title')}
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
          <label className="layer-states__sub-field">
            <span className="layer-states__name-label">
              {t(mode === 'export' ? 'layers.states.export_path_label' : 'layers.states.import_path_label')}
            </span>
            <input
              id="layer-states-path"
              ref={pathRef}
              className="layer-states__name"
              type="text"
              value={pathDraft}
              placeholder={t('layers.states.path_placeholder')}
              autoComplete="off"
              spellCheck={false}
              disabled={busy}
              onChange={event => setPathDraft(event.target.value)}
            />
          </label>
          {mode === 'import' ? (
            <label className="layer-states__check">
              <input
                type="checkbox"
                checked={replaceExisting}
                disabled={busy}
                onChange={event => setReplaceExisting(event.target.checked)}
              />
              <span>{t('layers.states.replace_existing')}</span>
            </label>
          ) : null}
          {error ? <p className="layer-states__error" role="alert">{error}</p> : null}
          <div className="layer-states__sub-actions">
            <Button
              type="submit"
              variant="solid"
              size="xs"
              disabled={busy || pathDraft.trim() === ''}
            >
              {t(mode === 'export' ? 'layers.states.export_action' : 'layers.states.import_action')}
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
