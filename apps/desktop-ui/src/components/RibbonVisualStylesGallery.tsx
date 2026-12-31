// The View > Visualize panel's Visual Styles gallery (AutoCAD's style cards).
//
// The trigger names the host's current `cad_status.visualStyle`; the popover
// is a two-column card grid portalled to the viewport (the same pattern as the
// layer gallery). Live cards send their exact `VSCURRENT` line through the
// normal command funnel; reference styles this build does not implement stay
// disabled with the pending sentence and never pretend to apply a style.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { useI18n, useShell } from '../context.ts';
import { DOCUMENT_SCOPED_COMMANDS } from '../commands/gating.ts';
import { NO_DOCUMENT_KEY, unavailableReasonKey } from '../commands/commands.ts';
import {
  VISUAL_STYLE_CARDS,
  activeVisualStyleCard,
  visualStyleRaw,
} from '../ribbon/visual-styles-gallery.ts';
import type { VisualStyleCard, VisualStylePreview } from '../ribbon/visual-styles-gallery.ts';
import { galleryMenuPlacement } from '../ribbon/gallery.ts';

export interface RibbonVisualStylesGalleryProps {
  readonly open: boolean;
  readonly onToggle: () => void;
  readonly onClose: () => void;
}

/** The axonometric cube preview; CSS picks stroked vs filled per style. */
export function StylePreview({ preview }: { readonly preview: VisualStylePreview }) {
  return (
    <svg className={`ribbon-vstyle__preview is-${preview}`} viewBox="0 0 64 44" aria-hidden="true">
      <polygon className="ribbon-vstyle__face ribbon-vstyle__face--top" points="32,4 50,13 32,22 14,13" />
      <polygon className="ribbon-vstyle__face ribbon-vstyle__face--left" points="14,13 32,22 32,40 14,31" />
      <polygon className="ribbon-vstyle__face ribbon-vstyle__face--right" points="50,13 32,22 32,40 50,31" />
    </svg>
  );
}

export function RibbonVisualStylesGallery({ open, onToggle, onClose }: RibbonVisualStylesGalleryProps) {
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
      const rect = triggerRef.current?.getBoundingClientRect();
      if (!rect) return;
      setPlace(galleryMenuPlacement({
        anchor: { left: rect.left, bottom: rect.bottom },
        preferredWidth: 300,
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
        const current = menu?.querySelector<HTMLButtonElement>('[data-visual-style-current="true"]');
        const first = menu?.querySelector<HTMLButtonElement>('.ribbon-vstyle__card:not(:disabled)');
        ((current && !current.disabled ? current : null) ?? first)?.focus?.({ preventScroll: true });
      })
      : 0;
    return () => { if (frame) cancelAnimationFrame(frame); };
  }, [open, place]);

  const raw = visualStyleRaw(shell.status?.visualStyle);
  const active = activeVisualStyleCard(shell.status?.visualStyle);
  const triggerName = active ? t(active.labelKey) : (raw ?? t('view.gallery.visual_styles.none'));
  const triggerLabel = raw
    ? t('view.gallery.visual_styles.current', { style: triggerName })
    : t('view.gallery.visual_styles');

  function enabled(card: VisualStyleCard): boolean {
    return card.kind === 'live' && shell.canCommand(card.command);
  }

  function reason(card: VisualStyleCard): string | undefined {
    if (card.kind === 'pending') return t(card.pendingKey, { style: t(card.labelKey) });
    if (enabled(card)) return undefined;
    if (DOCUMENT_SCOPED_COMMANDS.includes(card.command) && shell.status && !shell.loading && !shell.documentOpen) {
      return t(NO_DOCUMENT_KEY, { command: t(card.labelKey) });
    }
    return t(unavailableReasonKey(card.command, { status: shell.status, pending: shell.pending }), {
      command: t(card.labelKey),
    });
  }

  function moveFocus(step: number | 'first' | 'last') {
    const menu = menuRef.current;
    if (!menu) return;
    const buttons = Array.from(menu.querySelectorAll<HTMLButtonElement>('.ribbon-vstyle__card:not(:disabled)'));
    if (buttons.length === 0) return;
    const activeIndex = buttons.indexOf(document.activeElement as HTMLButtonElement);
    const next = step === 'first' ? 0
      : step === 'last' ? buttons.length - 1
        : (activeIndex + step + buttons.length) % buttons.length;
    buttons[next]?.focus({ preventScroll: true });
  }

  function closeAndFocus() {
    onClose();
    triggerRef.current?.focus?.({ preventScroll: true });
  }

  return (
    <div className={['ribbon-vstyle', open ? 'is-open' : ''].filter(Boolean).join(' ')}>
      <button
        ref={triggerRef}
        type="button"
        className="ribbon-vstyle__trigger"
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={triggerLabel}
        title={raw
          ? `${triggerName} — ${t('view.gallery.visual_styles')} — ${t('view.gallery.visual_styles.hint')}`
          : `${t('view.gallery.visual_styles')} — ${t('view.gallery.visual_styles.hint')}`}
        onClick={onToggle}
      >
        <StylePreview preview={active?.preview ?? 'wireframe'} />
        <span className="ribbon-vstyle__name">{triggerName}</span>
        <Icon name="chevronDown" size={12} />
      </button>
      {open && place ? createPortal(
        <div
          ref={menuRef}
          className="ribbon-gallery__menu ribbon-vstyle__menu"
          role="menu"
          aria-label={t('view.gallery.visual_styles.list')}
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
          {VISUAL_STYLE_CARDS.map(card => {
            const isActive = active?.id === card.id;
            const isEnabled = enabled(card);
            return (
              <button
                key={card.id}
                type="button"
                role="menuitemradio"
                aria-checked={isActive}
                data-visual-style={card.id}
                data-visual-style-current={isActive ? 'true' : undefined}
                className={[
                  'ribbon-vstyle__card',
                  isActive ? 'is-current' : '',
                  card.kind === 'pending' ? 'is-pending' : '',
                ].filter(Boolean).join(' ')}
                disabled={!isEnabled}
                aria-label={t(card.labelKey)}
                title={reason(card)}
                onClick={() => {
                  if (!isEnabled || card.kind !== 'live') return;
                  shell.runCommand(card.command);
                  closeAndFocus();
                }}
              >
                <StylePreview preview={card.preview} />
                <span className="ribbon-vstyle__card-label">{t(card.labelKey)}</span>
                {isActive ? <Icon name="check" size={12} className="ribbon-vstyle__check" /> : null}
                {card.kind === 'pending' ? (
                  <span className="ribbon-vstyle__badge">{t('command.badge.unwired')}</span>
                ) : null}
              </button>
            );
          })}
        </div>,
        document.body,
      ) : null}
    </div>
  );
}
