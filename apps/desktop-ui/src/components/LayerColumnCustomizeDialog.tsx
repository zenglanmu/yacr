// Customize Layer Columns dialog: AutoCAD 2024's Layer Properties Manager
// column-label shortcut menu → Customize.
//
// The dialog edits a **draft** of the local column view only: the checkboxes
// choose which modelled columns are displayed and Move Up / Move Down change
// their order. OK applies the draft to the palette's local state (visibility +
// order); Cancel, Escape and the backdrop discard it. Nothing here touches the
// drawing's layer table, the host or any persisted setting — columns are a
// session view like search, filtering and sorting. Help is not implemented in
// this build, so its button is disabled and says so instead of doing nothing.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import {
  isLayerColumnVisible,
  layerColumnSpec,
  moveLayerColumn,
  normalizeLayerColumnOrder,
  setAllLayerColumnsVisible,
  toggleLayerColumn,
} from '../layers/layer-columns.ts';
import type {
  LayerColumnKey,
  LayerColumnOrder,
  LayerColumnVisibility,
} from '../layers/layer-columns.ts';
import './layer-columns-dialog.css';

export interface LayerColumnCustomizeDialogProps {
  /** The palette's current column order (the draft starts from this). */
  readonly order: LayerColumnOrder;
  /** The palette's current column visibility (the draft starts from this). */
  readonly visibility: LayerColumnVisibility;
  /** OK: apply the draft (order + visibility) to the local view. */
  readonly onApply: (order: LayerColumnOrder, visibility: LayerColumnVisibility) => void;
  /** Cancel / Escape / backdrop / close button: discard the draft. */
  readonly onClose: () => void;
}

export function LayerColumnCustomizeDialog({
  order,
  visibility,
  onApply,
  onClose,
}: LayerColumnCustomizeDialogProps) {
  const { t } = useI18n();
  const [draftOrder, setDraftOrder] = useState<LayerColumnOrder>(() => normalizeLayerColumnOrder(order));
  const [draftVisibility, setDraftVisibility] = useState<LayerColumnVisibility>(() => ({ ...visibility }));
  const [selected, setSelected] = useState<LayerColumnKey>(() => normalizeLayerColumnOrder(order)[0]);
  const checkRefs = useRef(new Map<LayerColumnKey, HTMLInputElement>());

  // Initial focus lands on the first selectable column; the list is a plain
  // checkbox group, so Tab/Shift+Tab reach every row and its checkbox natively.
  useEffect(() => {
    checkRefs.current.get(selected)?.focus?.({ preventScroll: true });
    // Once, on mount: later focus changes belong to the user.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Escape discards the draft and closes; the dialog owns the key while open so
  // the shell does not also cancel a tool behind it.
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

  const selectedIndex = draftOrder.indexOf(selected);
  const canMoveUp = selectedIndex > 0;
  const canMoveDown = selectedIndex >= 0 && selectedIndex < draftOrder.length - 1;

  return createPortal(
    <div
      className="layer-columns__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        className="layer-columns"
        role="dialog"
        aria-modal="true"
        aria-labelledby="layer-columns-title"
        data-testid="layer-columns-dialog"
      >
        <header className="layer-columns__head">
          <h2 id="layer-columns-title">
            <Icon name="layers" size={15} />
            {t('layers.columns.customize_title')}
          </h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('layers.columns.cancel')}
            onClick={onClose}
          />
        </header>
        <div className="layer-columns__body">
          <p className="layer-columns__hint">{t('layers.columns.customize_hint')}</p>
          <div className="layer-columns__layout">
            <ul className="layer-columns__list" aria-label={t('layers.columns.customize_title')}>
              {draftOrder.map(key => {
                const column = layerColumnSpec(key);
                const checked = isLayerColumnVisible(draftVisibility, key);
                const rowId = `layer-column-check-${key}`;
                return (
                  <li
                    key={key}
                    className={['layer-columns__row', key === selected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                    data-column={key}
                    onClick={() => setSelected(key)}
                  >
                    <input
                      id={rowId}
                      ref={node => {
                        if (node) checkRefs.current.set(key, node);
                        else checkRefs.current.delete(key);
                      }}
                      type="checkbox"
                      checked={checked}
                      onChange={() => {
                        setSelected(key);
                        setDraftVisibility(current => toggleLayerColumn(current, key));
                      }}
                      onFocus={() => setSelected(key)}
                    />
                    <label className="layer-columns__row-label" htmlFor={rowId}>
                      {t(column.labelKey)}
                    </label>
                  </li>
                );
              })}
            </ul>
            <div className="layer-columns__side">
              <Button
                variant="ghost"
                size="xs"
                disabled={!canMoveUp}
                onClick={() => setDraftOrder(current => moveLayerColumn(current, selected, -1))}
              >
                {t('layers.columns.move_up')}
              </Button>
              <Button
                variant="ghost"
                size="xs"
                disabled={!canMoveDown}
                onClick={() => setDraftOrder(current => moveLayerColumn(current, selected, 1))}
              >
                {t('layers.columns.move_down')}
              </Button>
              <Button
                variant="ghost"
                size="xs"
                onClick={() => setDraftVisibility(setAllLayerColumnsVisible(true))}
              >
                {t('layers.columns.select_all')}
              </Button>
              <Button
                variant="ghost"
                size="xs"
                onClick={() => setDraftVisibility(setAllLayerColumnsVisible(false))}
              >
                {t('layers.columns.clear_all')}
              </Button>
            </div>
          </div>
          <p className="layer-columns__note">{t('layers.columns.session_only')}</p>
          <p className="layer-columns__note" id="layer-columns-help-note">{t('layers.columns.help_pending')}</p>
        </div>
        <footer className="layer-columns__footer">
          <Button
            variant="solid"
            size="xs"
            className="layer-columns__ok"
            onClick={() => onApply(draftOrder, draftVisibility)}
          >
            {t('layers.columns.ok')}
          </Button>
          <Button variant="ghost" size="xs" onClick={onClose}>
            {t('layers.columns.cancel')}
          </Button>
          <span className="layer-columns__spacer" />
          <Button
            variant="ghost"
            size="xs"
            disabled
            title={t('layers.columns.help_pending')}
            aria-describedby="layer-columns-help-note"
          >
            {t('layers.columns.help')}
          </Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
