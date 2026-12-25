// Customize Heads-Up View Toolbar dialog.
//
// The floating heads-up toolbar's right-click menu offers one "Customize…" row,
// which opens this modal. It lists all 13 real toolbar rows (hidden ones
// included) in the persisted toolbar order, with a checkbox each: checked means
// the row is shown on the floating toolbar. The label and glyph come from the
// real `MECHANICAL_HEADSUP_ITEMS` row, so the dialog adds no feature and no
// second list. Every change applies immediately through the hidden-row store
// and the toolbar updates on the next publication; the last visible row's
// checkbox is disabled because the store refuses to hide it, so the toolbar can
// never become empty.
//
// A hidden row is also a drag source: dragging it from the dialog and dropping
// it on the floating `.sw-headsup` toolbar shows the row again through the same
// hidden-row store, the inverse of dragging a row out of the toolbar. Visible
// rows are not drag sources, the dialog never reorders rows, and the drop is
// accepted only when the hidden real row lands on the measured toolbar rect.
// Hiding a row keeps its position in the toolbar order, so showing it again
// restores the same place.
//
// Nothing here is a document property, a CAD command, IPC or stored value. The
// dialog is portalled to `document.body` so it sits above the floating toolbar
// and dropdowns; Escape, the backdrop and the close button dismiss it, and
// focus returns to the element that opened it when it unmounts.
import { useEffect, useRef, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { IconButton } from '../../components/primitives.tsx';
import { headsupOrderedItems } from './headsup.ts';
import { headsupOrderSnapshot, subscribeHeadsUpOrder } from './headsup-order-store.ts';
import {
  headsupHiddenSnapshot,
  setHeadsUpItemVisible,
  subscribeHeadsUpHidden,
} from './headsup-hidden-store.ts';
import { headsupDragPoint } from './headsup-drag-out.ts';
import { headsupDragInId } from './headsup-drag-in.ts';
import './mechanical-headsup-customize.css';

export interface HeadsUpCustomizeDialogProps {
  /** Close / Escape / backdrop: dismiss the dialog; visibility edits stay. */
  readonly onClose: () => void;
}

export function HeadsUpCustomizeDialog({ onClose }: HeadsUpCustomizeDialogProps) {
  const { t } = useI18n();
  const orderSnapshot = useSyncExternalStore(
    subscribeHeadsUpOrder,
    headsupOrderSnapshot,
    headsupOrderSnapshot,
  );
  const hiddenSnapshot = useSyncExternalStore(
    subscribeHeadsUpHidden,
    headsupHiddenSnapshot,
    headsupHiddenSnapshot,
  );
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const previousFocus = useRef<Element | null>(null);
  const dragSourceIdRef = useRef<string | null>(null);
  const dragPointRef = useRef<{ readonly x: number; readonly y: number } | null>(null);
  const suppressClickUntil = useRef(0);
  const orderedItems = headsupOrderedItems(orderSnapshot.order);
  const hiddenIds = hiddenSnapshot.hiddenIds;
  const visibleCount = orderedItems.filter(item => !hiddenIds.has(item.id)).length;

  // Move focus into the dialog once on mount; hand it back to whatever owned
  // it before on unmount when that element is still on the page.
  useEffect(() => {
    previousFocus.current = document.activeElement;
    dialogRef.current?.focus?.({ preventScroll: true });
    return () => {
      const previous = previousFocus.current;
      if (previous instanceof HTMLElement && previous.isConnected) previous.focus({ preventScroll: true });
    };
  }, []);

  // Escape closes the dialog and owns the key while it is open, so the shell
  // does not also cancel a tool behind it.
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

  return createPortal(
    <div
      className="sw-headsup-customize__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
      onDragOver={event => {
        if (dragSourceIdRef.current === null) return;
        event.preventDefault();
        event.dataTransfer.dropEffect = 'move';
        dragPointRef.current = headsupDragPoint(event.clientX, event.clientY);
      }}
      onDrop={event => {
        const sourceId = dragSourceIdRef.current;
        if (sourceId === null) return;
        event.preventDefault();
        const transferred = event.dataTransfer.getData('text/plain');
        const point = headsupDragPoint(event.clientX, event.clientY) ?? dragPointRef.current;
        const toolbar = document.querySelector('.sw-headsup');
        const rect = toolbar !== null ? toolbar.getBoundingClientRect() : null;
        const id = headsupDragInId({
          sourceId: transferred !== '' ? transferred : sourceId,
          hiddenIds: headsupHiddenSnapshot().hiddenIds,
          point,
          toolbarRect: rect === null
            ? null
            : { left: rect.left, top: rect.top, right: rect.right, bottom: rect.bottom },
        });
        if (id !== null) setHeadsUpItemVisible(id, true);
        dragSourceIdRef.current = null;
        dragPointRef.current = null;
        suppressClickUntil.current = Date.now() + 150;
      }}
    >
      <div
        ref={dialogRef}
        className="sw-headsup-customize"
        role="dialog"
        aria-modal="true"
        aria-labelledby="headsup-customize-title"
        tabIndex={-1}
        data-testid="headsup-customize-dialog"
      >
        <header className="sw-headsup-customize__head">
          <h2 id="headsup-customize-title">{t('mechanical.headsup.customize_title')}</h2>
          <IconButton icon="close" size="xs" label={t('layers.close')} onClick={onClose} />
        </header>
        <ul className="sw-headsup-customize__list">
          {orderedItems.map(item => {
            const checked = !hiddenIds.has(item.id);
            const isHidden = !checked;
            const disabled = checked && visibleCount <= 1;
            const checkboxId = `headsup-customize-${item.id}`;
            return (
              <li
                key={item.id}
                className="sw-headsup-customize__row"
                data-headsup-id={item.id}
                draggable={isHidden}
                onClick={event => {
                  if (Date.now() >= suppressClickUntil.current) return;
                  event.preventDefault();
                  event.stopPropagation();
                }}
                onDragStart={event => {
                  if (!isHidden) return;
                  event.dataTransfer.effectAllowed = 'move';
                  event.dataTransfer.setData('text/plain', item.id);
                  dragSourceIdRef.current = item.id;
                  dragPointRef.current = null;
                  suppressClickUntil.current = Number.POSITIVE_INFINITY;
                }}
                onDragEnd={() => {
                  dragSourceIdRef.current = null;
                  dragPointRef.current = null;
                  suppressClickUntil.current = Date.now() + 150;
                }}
              >
                <label className="sw-headsup-customize__check" htmlFor={checkboxId}>
                  <input
                    id={checkboxId}
                    type="checkbox"
                    checked={checked}
                    disabled={disabled}
                    onChange={event => {
                      if (Date.now() < suppressClickUntil.current) {
                        suppressClickUntil.current = 0;
                        return;
                      }
                      setHeadsUpItemVisible(item.id, event.target.checked);
                    }}
                  />
                  <Icon name={item.icon} size={15} className="sw-headsup-customize__icon" />
                  <span>{t(item.labelKey)}</span>
                </label>
              </li>
            );
          })}
        </ul>
      </div>
    </div>,
    document.body,
  );
}
