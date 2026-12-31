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

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

function trapTabKey(event: KeyboardEvent, node: HTMLElement | null): void {
  if (node === null) return;
  const focusable = Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))
    .filter(element => element.getClientRects().length > 0);
  const first = focusable[0];
  if (first === undefined) {
    event.preventDefault();
    event.stopPropagation();
    node.focus();
    return;
  }
  const last = focusable[focusable.length - 1] ?? first;
  const active = document.activeElement;
  const inside = active !== null && active !== node && node.contains(active);
  if (event.shiftKey && (!inside || active === first)) {
    event.preventDefault();
    event.stopPropagation();
    last.focus({ preventScroll: true });
  } else if (!event.shiftKey && (!inside || active === last)) {
    event.preventDefault();
    event.stopPropagation();
    first.focus({ preventScroll: true });
  }
}

export function LayerStatesFileDialog({
  mode,
  busy,
  error,
  onSubmit,
  onClose,
}: LayerStatesFileDialogProps) {
  const { t } = useI18n();
  const dialogRef = useRef<HTMLElement | null>(null);
  const pathRef = useRef<HTMLInputElement | null>(null);
  const [pathDraft, setPathDraft] = useState('');
  const [replaceExisting, setReplaceExisting] = useState(false);
  useEffect(() => {
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    pathRef.current?.focus?.();
    return () => {
      if (previous === null || !document.contains(previous)) return;
      try {
        previous.focus({ preventScroll: true });
      } catch {
        // The opener may have unmounted with its owner.
      }
    };
  }, []);
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key === 'Tab') {
        trapTabKey(event, dialogRef.current);
        return;
      }
      if (event.key !== 'Escape') return;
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
        ref={dialogRef}
        className="layer-states__sub"
        role="dialog"
        aria-modal="true"
        aria-labelledby="layer-states-file-title"
        aria-busy={busy || undefined}
        tabIndex={-1}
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
          {busy ? <p className="layer-states__busy" role="status">{t('layers.states.busy')}</p> : null}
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
