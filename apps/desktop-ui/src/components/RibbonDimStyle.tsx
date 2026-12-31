// The Annotate > Dimension panel's Dimension Style drop-down.
//
// The host's `cad_status.dimStyle` (current style name) and
// `cad_status.dimStyles[]` (stored rows) are the only data source: the trigger names the host's current
// style and the portalled popover lists every stored row. Choosing a non-current
// row sends the real `DIMSTYLE SET <name>` line through the shared command
// funnel (`dimStyleSetCommand` rejects quotes/control characters); the trigger
// never keeps a local mirror and re-reads `cad_status` after the host echoes the
// change. Without a drawing or stored styles the control renders nothing.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { useI18n, useShell } from '../context.ts';
import { dimStyleGalleryView, galleryMenuPlacement } from '../ribbon/gallery.ts';
import type { DimStyleGalleryRow } from '../ribbon/gallery.ts';
import { dimStyleSetCommand } from '../properties/dimension-style.ts';

export interface RibbonDimStyleProps {
  /** Whether the shared ribbon popover state addresses this gallery. */
  readonly open: boolean;
  readonly onToggle: () => void;
  readonly onClose: () => void;
}

export function RibbonDimStyle({ open, onToggle, onClose }: RibbonDimStyleProps) {
  const { t } = useI18n();
  const shell = useShell();
  const triggerRef = useRef<HTMLButtonElement | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);
  const [place, setPlace] = useState<ReturnType<typeof galleryMenuPlacement> | null>(null);

  useEffect(() => {
    if (!open) {
      setPlace(null);
      return undefined;
    }
    const placeMenu = () => {
      const rect = triggerRef.current?.getBoundingClientRect?.();
      if (!rect) return;
      setPlace(galleryMenuPlacement({
        anchor: { left: rect.left, bottom: rect.bottom },
        preferredWidth: 200,
        viewport: { width: window.innerWidth, height: window.innerHeight },
      }));
    };
    placeMenu();
    window.addEventListener('resize', placeMenu);
    return () => window.removeEventListener('resize', placeMenu);
  }, [open]);

  useEffect(() => {
    if (!open || !place) return undefined;
    const frame = typeof requestAnimationFrame === 'function'
      ? requestAnimationFrame(() => {
        const menu = menuRef.current;
        const current = menu?.querySelector<HTMLButtonElement>('[data-dim-style-current="true"]');
        const first = menu?.querySelector<HTMLButtonElement>('.ribbon-dstyle__row:not(:disabled)');
        ((current && !current.disabled ? current : null) ?? first)?.focus?.({ preventScroll: true });
      })
      : 0;
    return () => { if (frame) cancelAnimationFrame(frame); };
  }, [open, place]);

  const view = dimStyleGalleryView(shell.status);
  if (view === null) return null;

  const closeAndFocus = () => {
    onClose();
    triggerRef.current?.focus?.({ preventScroll: true });
  };

  const moveFocus = (step: number | 'first' | 'last') => {
    const menu = menuRef.current;
    if (!menu) return;
    const buttons = Array.from(menu.querySelectorAll<HTMLButtonElement>('.ribbon-dstyle__row:not(:disabled)'));
    if (buttons.length === 0) return;
    const activeIndex = buttons.indexOf(document.activeElement as HTMLButtonElement);
    const next = step === 'first' ? 0
      : step === 'last' ? buttons.length - 1
        : (activeIndex + step + buttons.length) % buttons.length;
    buttons[next]?.focus?.({ preventScroll: true });
  };

  const pick = (row: DimStyleGalleryRow) => {
    const command = dimStyleSetCommand(row.name);
    if (command === null) return;
    // Selecting the current row only closes the list; a non-current row goes
    // through the one command funnel and the host's next `cad_status` echoes it.
    if (!row.current) void shell.submitCommand(command);
    closeAndFocus();
  };

  return (
    <div className={['ribbon-dstyle', open ? 'is-open' : ''].filter(Boolean).join(' ')}>
      <button
        ref={triggerRef}
        type="button"
        className="ribbon-dstyle__trigger"
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={t('ribbon.current_dim_style.current', { style: view.current })}
        title={`${view.current} — ${t('ribbon.current_dim_style')} — ${t('ribbon.current_dim_style.hint')}`}
        onClick={onToggle}
      >
        <Icon name="dimlinear" size={14} />
        <span className="ribbon-dstyle__name">{view.current}</span>
        <Icon name="chevronDown" size={12} />
      </button>
      {open && place ? createPortal(
        <div
          ref={menuRef}
          className="ribbon-gallery__menu ribbon-dstyle__menu"
          role="menu"
          aria-label={t('ribbon.current_dim_style.list')}
          style={{ left: `${place.left}px`, top: `${place.top}px`, width: `${place.width}px`, maxHeight: `${place.maxHeight}px` }}
          onKeyDown={event => {
            if (event.nativeEvent.isComposing || event.keyCode === 229) return;
            if (event.key === 'ArrowDown' || event.key === 'ArrowRight') { event.preventDefault(); moveFocus(1); }
            else if (event.key === 'ArrowUp' || event.key === 'ArrowLeft') { event.preventDefault(); moveFocus(-1); }
            else if (event.key === 'Home') { event.preventDefault(); moveFocus('first'); }
            else if (event.key === 'End') { event.preventDefault(); moveFocus('last'); }
            else if (event.key === 'Escape' || event.key === 'Tab') {
              event.preventDefault();
              event.stopPropagation();
              closeAndFocus();
            }
          }}
        >
          {view.rows.map(row => {
            const command = dimStyleSetCommand(row.name);
            const enabled = row.selectable && command !== null;
            return (
              <button
                key={row.name}
                type="button"
                role="menuitemradio"
                aria-checked={row.current}
                data-dim-style={row.name}
                data-dim-style-current={row.current ? 'true' : undefined}
                className={['ribbon-gallery__row', 'ribbon-dstyle__row', row.current ? 'is-current' : ''].filter(Boolean).join(' ')}
                disabled={!enabled}
                title={enabled
                  ? row.name
                  : `${row.name} — ${t('dim_style.error.invalid_name')}`}
                onClick={() => {
                  if (command === null) return;
                  pick(row);
                }}
              >
                <span className="ribbon-gallery__row-name">{row.name}</span>
                {row.current ? <Icon name="check" size={12} className="ribbon-gallery__check" /> : null}
              </button>
            );
          })}
        </div>,
        document.body,
      ) : null}
    </div>
  );
}
