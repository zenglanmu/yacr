// Named Views manager (AutoCAD's bare VIEW dialog).
//
// Reads the document's named views from `cad_status.views[]` (the host's
// `tables/views.json` projection) and dispatches the existing argument commands:
// NEWVIEW <name> saves the current display, VIEW RESTORE <name> restores a view,
// and VIEW DELETE <name> removes one after an inline confirm. The host remains
// the authority for duplicate names, the cap and every restoration refusal; the
// dialog only validates the client-shaped empty/control/WINDOW-prefixed name.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { viewsOf } from '../cad/cad-status.ts';
import {
  namedViewDeleteCommand,
  namedViewNameErrorKey,
  namedViewRestoreCommand,
  namedViewSaveCommand,
  namedViewSpaceKey,
} from '../cad/named-views.ts';
import './named-views.css';

export interface NamedViewsDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function NamedViewsDialog({ onClose }: NamedViewsDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const views = viewsOf(shell.status);
  const nameRef = useRef<HTMLInputElement | null>(null);
  const [draft, setDraft] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [confirmDelete, setConfirmDelete] = useState<string | null>(null);

  useEffect(() => {
    nameRef.current?.focus?.({ preventScroll: true });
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

  // A row that disappears (another client or a delete) must not keep an inline
  // confirmation alive for a name that no longer exists.
  useEffect(() => {
    if (confirmDelete !== null && !views.some(view => view.name === confirmDelete)) {
      setConfirmDelete(null);
    }
  }, [views, confirmDelete]);

  async function run(line: string | null, closeAfter: boolean): Promise<void> {
    if (line === null || busy) return;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(line);
      if (closeAfter) onClose();
    } catch (reason) {
      setError(t('named_views.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  async function submitSave(event: React.FormEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    const errorKey = namedViewNameErrorKey(draft);
    if (errorKey !== null) {
      setError(t(errorKey));
      return;
    }
    const line = namedViewSaveCommand(draft);
    if (busy || line === null) return;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(line);
      setDraft('');
    } catch (reason) {
      setError(t('named_views.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  return createPortal(
    <div
      className="named-views__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section className="named-views" role="dialog" aria-modal="true" aria-labelledby="named-views-title">
        <header className="named-views__head">
          <h2 id="named-views-title"><Icon name="view" size={15} />{t('draw.kind.view')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <form className="named-views__form" onSubmit={event => { void submitSave(event); }}>
          <div className="named-views__body">
            <p className="named-views__hint">{t('named_views.hint')}</p>
            <div className="named-views__save">
              <label className="named-views__field" htmlFor="named-views-name">
                <span className="named-views__label">{t('named_views.name_label')}</span>
                <input
                  id="named-views-name"
                  ref={nameRef}
                  className="named-views__control"
                  type="text"
                  value={draft}
                  placeholder={t('named_views.name_placeholder')}
                  autoComplete="off"
                  spellCheck={false}
                  disabled={busy}
                  aria-invalid={error !== null || undefined}
                  onChange={event => { setDraft(event.target.value); setError(null); }}
                />
              </label>
              <Button
                type="submit"
                variant="solid"
                size="sm"
                icon="save"
                iconSize={14}
                disabled={busy}
                aria-busy={busy || undefined}
              >
                {t('named_views.save')}
              </Button>
            </div>
            {views.length === 0 ? (
              <p className="named-views__empty">{t('named_views.empty')}</p>
            ) : (
              <ul className="named-views__list" role="list">
                {views.map(view => (
                  <li key={view.name} className="named-views__row">
                    <span className="named-views__name" title={view.name}>{view.name}</span>
                    <span className="named-views__badge">
                      {t(view.is3d ? 'named_views.kind.3d' : 'named_views.kind.2d')}
                    </span>
                    <span className="named-views__badge is-muted">{t(namedViewSpaceKey(view.space))}</span>
                    <span className="named-views__actions">
                      <Button
                        size="xs"
                        icon="view"
                        iconSize={13}
                        disabled={busy}
                        onClick={() => { void run(namedViewRestoreCommand(view.name), true); }}
                      >
                        {t('named_views.restore')}
                      </Button>
                      <Button
                        size="xs"
                        icon="trash"
                        iconSize={13}
                        disabled={busy}
                        onClick={() => setConfirmDelete(view.name)}
                      >
                        {t('named_views.delete')}
                      </Button>
                    </span>
                  </li>
                ))}
              </ul>
            )}
            {confirmDelete !== null ? (
              <div className="named-views__confirm" role="alert">
                <span>{t('named_views.delete_confirm', { name: confirmDelete })}</span>
                <Button
                  size="xs"
                  variant="solid"
                  icon="trash"
                  iconSize={13}
                  disabled={busy}
                  onClick={() => {
                    const target = confirmDelete;
                    setConfirmDelete(null);
                    void run(namedViewDeleteCommand(target), false);
                  }}
                >
                  {t('named_views.delete')}
                </Button>
                <Button size="xs" onClick={() => setConfirmDelete(null)}>
                  {t('dialog.options.cancel')}
                </Button>
              </div>
            ) : null}
            {error !== null ? <p className="named-views__error" role="alert">{error}</p> : null}
          </div>
          <footer className="named-views__footer">
            <Button onClick={onClose}>{t('dialog.options.close')}</Button>
          </footer>
        </form>
      </section>
    </div>,
    document.body,
  );
}
