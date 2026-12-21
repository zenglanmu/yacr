// Confirmation for the Layer Properties Manager's real "Remove Viewport
// Overrides For" row action.
//
// The host command is `VPLAYER REMOVEOVERRIDES [ALL|<index>]`. It clears the
// **viewport override maps of every layer** in the chosen scope of the active
// paper layout (it cannot be limited to the right-clicked layer) and never
// touches the global layer table. The dialog states that real scope and shows
// the exact line each choice submits, so the broader clear is never hidden
// behind the per-row label.
import React, { useRef } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import { removeViewportOverridesCommand } from '../layers/layer-vp-actions.ts';
import './layer-vp-overrides.css';

export interface LayerViewportOverridesDialogProps {
  readonly layerName: string;
  readonly viewportIndex: number | null;
  readonly viewportCount: number;
  readonly busy: boolean;
  readonly onRemove: (scope: 'current' | 'all') => void;
  readonly onClose: () => void;
}

export function LayerViewportOverridesDialog({
  layerName,
  viewportIndex,
  viewportCount,
  busy,
  onRemove,
  onClose,
}: LayerViewportOverridesDialogProps) {
  const { t } = useI18n();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const cancelRef = useRef<HTMLButtonElement | null>(null);
  useConfirmDialogFocus({ dialog: dialogRef, initial: cancelRef }, onClose);
  const current = removeViewportOverridesCommand('current', viewportIndex);
  const all = removeViewportOverridesCommand('all', null);
  return createPortal(
    <div
      className="layer-vp-overrides__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="layer-vp-overrides"
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="layer-vp-overrides-heading"
        aria-describedby="layer-vp-overrides-message"
        tabIndex={-1}
      >
        <header className="layer-vp-overrides__head">
          <h2 id="layer-vp-overrides-heading">
            <Icon name="layers" size={14} />
            {t('layers.vp_overrides.title')}
          </h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="layer-vp-overrides__body">
          <p id="layer-vp-overrides-message" className="layer-vp-overrides__note">
            {t('layers.vp_overrides.message', { name: layerName })}
          </p>
          <p className="layer-vp-overrides__note">
            {t('layers.vp_overrides.layout_viewports', { count: viewportCount })}
          </p>
          <p className="layer-vp-overrides__scope" data-scope="current">
            <span>{t('layers.vp_overrides.current_scope')}</span>
            {current === null ? null : <code>{current}</code>}
          </p>
          <p className="layer-vp-overrides__scope" data-scope="all">
            <span>{t('layers.vp_overrides.all_scope')}</span>
            {all === null ? null : <code>{all}</code>}
          </p>
        </div>
        <footer className="layer-vp-overrides__foot">
          <button
            type="button"
            className="layer-vp-overrides__remove"
            data-scope="current"
            disabled={busy || current === null}
            onClick={() => onRemove('current')}
          >
            {t('layers.vp_overrides.current_action')}
          </button>
          <button
            type="button"
            className="layer-vp-overrides__remove"
            data-scope="all"
            disabled={busy || all === null}
            onClick={() => onRemove('all')}
          >
            {t('layers.vp_overrides.all_action')}
          </button>
          <button
            ref={cancelRef}
            type="button"
            className="layer-vp-overrides__cancel"
            onClick={onClose}
          >
            {t('layers.vp_overrides.cancel')}
          </button>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
