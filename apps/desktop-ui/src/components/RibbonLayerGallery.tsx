// The Layers panel's current-layer gallery (AutoCAD's layer combo box): a
// trigger that names the drawing's current layer, and an in-band popover that
// lists the host's layers with their colour and state marks. Choosing a row
// calls the shared store's `setActive`, which sends `cad_set_active_layer` —
// the same host write the Layer Properties Manager's status cell makes — so
// the two surfaces always agree.
//
// The popover lives inside the fixed-height ribbon panel body as the shared
// `.ribbon-panel__menu` overlay: it scrolls internally and never grows the band
// or paints over the native CAD partition.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { useI18n, useShell } from '../context.ts';
import { layerSwatch } from '../layers/layer-attributes.ts';
import { layersPaletteMessage } from '../layers/layer-palette.ts';
import { sharedLayersStore } from '../layers/shared-store.ts';
import {
  currentGalleryLayer,
  galleryLayerMarks,
  galleryMenuPlacement,
  orderGalleryLayers,
} from '../ribbon/gallery.ts';

export interface RibbonLayerGalleryProps {
  /** Whether the shared ribbon popover state addresses this gallery. */
  readonly open: boolean;
  readonly onToggle: () => void;
  readonly onClose: () => void;
}

/** One row's swatch, painted from the host colour when it reported a usable one. */
function LayerSwatch({ layer }: { readonly layer: Parameters<typeof layerSwatch>[0] }) {
  const swatch = layerSwatch(layer);
  return (
    <span
      className={['ribbon-gallery__swatch', swatch.fromColor ? '' : 'is-tone'].filter(Boolean).join(' ')}
      style={{ background: swatch.color }}
      aria-hidden="true"
    />
  );
}

/** The small state marks a row (and the trigger) carries. */
function LayerMarks({ layer }: { readonly layer: Parameters<typeof galleryLayerMarks>[0] }) {
  const { t } = useI18n();
  const marks = galleryLayerMarks(layer);
  if (marks.length === 0) return null;
  return (
    <span className="ribbon-gallery__marks">
      {marks.map(mark => (
        <span key={mark.key} className="ribbon-gallery__mark" role="img" aria-label={t(mark.labelKey)} title={t(mark.labelKey)}>
          <Icon name={mark.icon} size={12} />
        </span>
      ))}
    </span>
  );
}

export function RibbonLayerGallery({ open, onToggle, onClose }: RibbonLayerGalleryProps) {
  const { t } = useI18n();
  const shell = useShell();
  const store = sharedLayersStore();
  const state = useSyncExternalStore(store.subscribe, store.getState);
  const [error, setError] = useState<string | null>(null);
  const triggerRef = useRef<HTMLButtonElement | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);
  const [place, setPlace] = useState<ReturnType<typeof galleryMenuPlacement> | null>(null);

  // Refresh on mount, on a document swap and on every open. The first mount can
  // happen before the host mirrors its session (`cad_waiting`), so the document
  // label is the honest "the host now has a drawing" trigger to re-read; the
  // store is shared with the palette, so later writes publish to both.
  const documentLabel = shell.documentLabel ?? null;
  useEffect(() => {
    void store.load();
  }, [store, documentLabel]);
  useEffect(() => {
    if (!open) {
      setError(null);
      setPlace(null);
      return undefined;
    }
    void store.load();
    // The popover is portalled to the viewport (like the QAT menu) so it floats
    // over the drawing with all rows and the manager entry visible. Its anchor
    // is the trigger's current box, re-read on resize.
    const placeMenu = () => {
      const rect = triggerRef.current?.getBoundingClientRect();
      if (!rect) return;
      setPlace(galleryMenuPlacement({
        anchor: { left: rect.left, bottom: rect.bottom },
        preferredWidth: 232,
        viewport: { width: window.innerWidth, height: window.innerHeight },
      }));
    };
    placeMenu();
    window.addEventListener('resize', placeMenu);
    return () => window.removeEventListener('resize', placeMenu);
  }, [open, store]);

  useEffect(() => {
    if (!open || !place) return undefined;
    const frame = typeof requestAnimationFrame === 'function'
      ? requestAnimationFrame(() => {
        const menu = menuRef.current;
        const current = menu?.querySelector<HTMLButtonElement>('[data-layer-current="true"]');
        const first = menu?.querySelector<HTMLButtonElement>(
          '.ribbon-gallery__row:not(:disabled), .ribbon-gallery__manager',
        );
        ((current && !current.disabled ? current : null) ?? first)?.focus?.({ preventScroll: true });
      })
      : 0;
    return () => { if (frame) cancelAnimationFrame(frame); };
  }, [open, place]);

  const current = currentGalleryLayer(state);
  const rows = orderGalleryLayers(state);
  const firstRead = state.phase === 'idle' || state.phase === 'loading';
  const triggerName = current?.name ?? (state.phase === 'empty' ? t('layers.empty') : t('layers.gallery.label'));
  const triggerLabel = current
    ? t('layers.gallery.current', { name: current.name })
    : t('layers.gallery.label');

  async function choose(name: string) {
    if (state.busy) return;
    setError(null);
    const ack = await store.setActive(name);
    if (ack.kind === 'ok') {
      closeAndFocus();
      return;
    }
    const reason = ack.kind === 'error' ? ack.reason : ack.kind;
    setError(layersPaletteMessage(t, null, { kind: 'mutation', reason }));
  }

  function moveFocus(step: number | 'first' | 'last') {
    const menu = menuRef.current;
    if (!menu) return;
    const buttons = Array.from(menu.querySelectorAll<HTMLButtonElement>(
      '.ribbon-gallery__row:not(:disabled), .ribbon-gallery__manager',
    ));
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
    <div className={['ribbon-gallery', open ? 'is-open' : ''].filter(Boolean).join(' ')}>
      <button
        ref={triggerRef}
        type="button"
        className="ribbon-gallery__trigger"
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={triggerLabel}
        title={current
          ? `${current.name} — ${t('layers.gallery.label')} — ${t('layers.gallery.hint')}`
          : `${t('layers.gallery.label')} — ${t('layers.gallery.hint')}`}
        onClick={onToggle}
      >
        {current ? <LayerSwatch layer={current} /> : <span className="ribbon-gallery__swatch is-empty" aria-hidden="true" />}
        <span className="ribbon-gallery__name">{triggerName}</span>
        {current ? <LayerMarks layer={current} /> : null}
        <Icon name="chevronDown" size={12} />
      </button>
      {open && place ? createPortal(
        <div
          ref={menuRef}
          className="ribbon-gallery__menu"
          role="menu"
          aria-label={t('layers.gallery.list')}
          style={{ left: `${place.left}px`, top: `${place.top}px`, width: `${place.width}px`, maxHeight: `${place.maxHeight}px` }}
          onKeyDown={event => {
            if (event.nativeEvent.isComposing || event.keyCode === 229) return;
            if (event.key === 'ArrowDown') { event.preventDefault(); moveFocus(1); }
            else if (event.key === 'ArrowUp') { event.preventDefault(); moveFocus(-1); }
            else if (event.key === 'Home') { event.preventDefault(); moveFocus('first'); }
            else if (event.key === 'End') { event.preventDefault(); moveFocus('last'); }
            else if (event.key === 'Escape' || event.key === 'Tab') {
              event.preventDefault();
              event.stopPropagation();
              closeAndFocus();
            }
          }}
        >
          {error ? <p className="ribbon-gallery__error" role="alert">{error}</p> : null}
          {firstRead ? (
            <p className="ribbon-gallery__note">{t('layers.gallery.loading')}</p>
          ) : state.phase === 'waiting' ? (
            <p className="ribbon-gallery__note">{t('host.poll_not_ready')}</p>
          ) : state.phase === 'empty' ? (
            <p className="ribbon-gallery__note">{t('layers.empty')}</p>
          ) : state.error && state.phase === 'error' ? (
            <p className="ribbon-gallery__note">{t('layers.read_failed', { reason: state.error.reason })}</p>
          ) : rows.length === 0 ? (
            <p className="ribbon-gallery__note">{t('layers.empty')}</p>
          ) : (
            rows.map(layer => {
              const isCurrent = current?.name === layer.name;
              return (
                <button
                  key={layer.name}
                  type="button"
                  role="menuitemradio"
                  aria-checked={isCurrent}
                  data-layer-current={isCurrent ? 'true' : undefined}
                  className={['ribbon-gallery__row', isCurrent ? 'is-current' : '', layer.visible ? '' : 'is-hidden'].filter(Boolean).join(' ')}
                  disabled={state.busy}
                  aria-label={layer.name}
                  title={layer.name}
                  onClick={() => { void choose(layer.name); }}
                >
                  <LayerSwatch layer={layer} />
                  <span className="ribbon-gallery__row-name">{layer.name}</span>
                  <LayerMarks layer={layer} />
                  {isCurrent ? <Icon name="check" size={13} className="ribbon-gallery__check" /> : null}
                </button>
              );
            })
          )}
          <button
            type="button"
            role="menuitem"
            className="ribbon-gallery__manager"
            onClick={() => {
              shell.runCommand('LAYER');
              closeAndFocus();
            }}
          >
            <Icon name="layers" size={13} />
            <span>{t('layers.manager_title')}</span>
          </button>
        </div>,
        document.body,
      ) : null}
    </div>
  );
}
