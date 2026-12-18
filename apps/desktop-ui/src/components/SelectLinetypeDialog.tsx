// The reference Select Linetype dialog for the layers palette's Linetype cell.
//
// The list is the drawing's own linetype table as the host reports it through
// `cad_status.currentProperties.linetypeOptions`, minus the `ByLayer`/`ByBlock`
// symbols the layer grammar refuses (`layerLinetypeOptions`). The official
// Appearance and Description columns stay visible, but the host carries neither
// pattern previews nor descriptions, so each cell shows a dash and the note
// says why — no pattern or description is fabricated.
//
// OK writes the selected table name through the row's existing property-write
// callback (`cad_set_layer_property` key `linetype`); the dialog closes and the
// palette's own store read-back remains the authority. `Load...` opens the
// nested Load or Reload Linetypes dialog (that dialog's `.lin` controls are
// disabled pending because this build parses no `.lin` library); `Help` stays
// disabled with pending copy because no Help viewer is wired. The dialog is
// portalled to `document.body` (the floating palette has a transform animation
// and clips fixed children); Escape and a backdrop press cancel, the selected
// (or first) row takes initial focus, and the caller restores focus to the
// trigger cell. While the nested dialog is open, Escape closes only the topmost
// surface and focus returns to `Load...`.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Button } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import type { CadCurrentProperties } from '../cad/cad-status-types.ts';
import { layerLinetypeOptions } from '../layers/layer-attributes.ts';
import { LoadLinetypesDialog } from './LoadLinetypesDialog.tsx';
import './layer-attribute-dialogs.css';

export interface SelectLinetypeDialogProps {
  /** The layer the dialog addresses (reported as `data-layer`). */
  readonly layerName: string;
  /** The layer's current stored linetype, verbatim from the host. */
  readonly current: string;
  /** A write is in flight: selection and OK are unavailable. */
  readonly busy: boolean;
  /** OK: the chosen linetype table name (the layer grammar's own spelling). */
  readonly onCommit: (value: string) => void;
  /** Cancel, Escape or a backdrop press. */
  readonly onClose: () => void;
}

const NONE = '\u2014';

export function SelectLinetypeDialog({
  layerName,
  current,
  busy,
  onCommit,
  onClose,
}: SelectLinetypeDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const currentProps = (shell.status?.currentProperties ?? null) as CadCurrentProperties | null;
  const options = layerLinetypeOptions(currentProps?.linetypeOptions);
  const currentListed = current !== '' && options.includes(current);
  const [selected, setSelected] = useState<string | null>(() => (currentListed ? current : null));
  const rowRefs = useRef(new Map<string, HTMLButtonElement>());
  const cancelRef = useRef<HTMLButtonElement | null>(null);
  const loadRef = useRef<HTMLButtonElement | null>(null);
  const focusedOnce = useRef(false);
  const [loadOpen, setLoadOpen] = useState(false);
  const loadReturnFocus = useRef(false);

  // A host refresh while the dialog is open can drop an option; a selection
  // the list no longer offers is cleared instead of kept invisibly.
  useEffect(() => {
    if (selected !== null && options.includes(selected)) return;
    setSelected(currentListed ? current : null);
  }, [options, selected, currentListed]);

  // Initial focus: the current row when it is offered, else the first row, else
  // Cancel (the only enabled footer button when the list is empty).
  useEffect(() => {
    if (focusedOnce.current) return;
    focusedOnce.current = true;
    const firstRow = rowRefs.current.values().next().value as HTMLButtonElement | undefined;
    const target = (selected !== null ? rowRefs.current.get(selected) : undefined)
      ?? firstRow
      ?? cancelRef.current;
    target?.focus?.({ preventScroll: true });
  }, [selected]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      // The nested Load or Reload Linetypes dialog owns Escape while it is
      // open; only the topmost surface closes.
      if (loadOpen) return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [loadOpen, onClose]);

  // Closing the nested dialog hands the keyboard back to the Load... button
  // that opened it (after the topmost modal has unmounted).
  useEffect(() => {
    if (loadOpen) {
      loadReturnFocus.current = true;
      return;
    }
    if (!loadReturnFocus.current) return;
    loadReturnFocus.current = false;
    loadRef.current?.focus?.({ preventScroll: true });
  }, [loadOpen]);

  const commit = () => {
    if (busy || selected === null) return;
    onCommit(selected);
  };

  return createPortal(
    <>
      <div
        className="layer-attr-dialog__backdrop"
        onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
        onClick={event => event.stopPropagation()}
        onContextMenu={event => event.stopPropagation()}
        onKeyDown={event => event.stopPropagation()}
      >
        <section
          className="layer-attr-dialog layer-linetype-dialog"
          data-layer={layerName}
          role="dialog"
          aria-modal="true"
          aria-labelledby="select-linetype-title"
          aria-describedby="select-linetype-columns-note"
        >
        <header className="layer-attr-dialog__head">
          <h2 id="select-linetype-title">{t('layers.linetype_dialog.title')}</h2>
        </header>
        <div className="layer-attr-dialog__body">
          <p className="layer-attr-dialog__label">{t('layers.linetype_dialog.loaded')}</p>
          <div className="layer-linetype-dialog__columns" aria-hidden="true">
            <span>{t('layers.linetype_dialog.column.linetype')}</span>
            <span>{t('layers.linetype_dialog.column.appearance')}</span>
            <span>{t('layers.linetype_dialog.column.description')}</span>
          </div>
          {options.length === 0 ? (
            <div className="layer-linetype-dialog__list is-empty">
              <p className="layer-attr-dialog__empty">{t('layers.linetype_dialog.empty')}</p>
            </div>
          ) : (
            <div
              className="layer-linetype-dialog__list"
              role="group"
              aria-label={t('layers.linetype_dialog.loaded')}
            >
              {options.map(name => {
                const active = selected === name;
                return (
                  <button
                    key={name}
                    ref={node => {
                      if (node) rowRefs.current.set(name, node);
                      else rowRefs.current.delete(name);
                    }}
                    type="button"
                    className={['layer-linetype-dialog__row', active ? 'is-selected' : ''].filter(Boolean).join(' ')}
                    aria-pressed={active}
                    title={name}
                    disabled={busy}
                    onClick={() => setSelected(name)}
                    onDoubleClick={() => { if (!busy) onCommit(name); }}
                  >
                    <span className="layer-linetype-dialog__name">{name}</span>
                    <span className="layer-linetype-dialog__appearance" aria-hidden="true">{NONE}</span>
                    <span className="layer-linetype-dialog__description" aria-hidden="true">{NONE}</span>
                  </button>
                );
              })}
            </div>
          )}
          <p id="select-linetype-columns-note" className="layer-attr-dialog__note">
            {t('layers.linetype_dialog.columns_hint')}
          </p>
          {current !== '' && !currentListed ? (
            <p className="layer-attr-dialog__note">
              {t('layers.linetype_dialog.current_missing', { value: current })}
            </p>
          ) : null}
          <p id="select-linetype-pending-note" className="layer-attr-dialog__note">
            {t('layers.linetype_dialog.pending_note')}
          </p>
        </div>
        <footer className="layer-attr-dialog__footer">
          <Button
            variant="ghost"
            size="sm"
            disabled={selected === null || busy}
            onClick={commit}
          >
            {t('dialog.options.ok')}
          </Button>
          <Button variant="ghost" size="sm" ref={cancelRef} onClick={onClose}>
            {t('dialog.options.cancel')}
          </Button>
          <Button
            variant="ghost"
            size="sm"
            ref={loadRef}
            aria-haspopup="dialog"
            aria-expanded={loadOpen}
            onClick={() => setLoadOpen(true)}
          >
            {t('layers.linetype_dialog.load')}
          </Button>
          <Button
            variant="ghost"
            size="sm"
            disabled
            title={t('layers.attribute_dialog.help_pending')}
            aria-describedby="select-linetype-pending-note"
          >
            {t('layers.attribute_dialog.help')}
          </Button>
        </footer>
        </section>
      </div>
      {loadOpen ? (
        <LoadLinetypesDialog onClose={() => setLoadOpen(false)} />
      ) : null}
    </>,
    document.body,
  );
}
