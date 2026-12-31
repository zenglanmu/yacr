// The Annotate > Text panel's Text Style drop-down, text height field and Find
// text box.
//
// The host's `cad_status.currentProperties` is the only data source: `textStyle`
// names the current style (`SETVAR TEXTSTYLE`), `textStyleOptions` lists the
// drawing's real style-table rows, and `textHeight` is the session `TEXTSIZE`
// value. Choosing a style sends `SETVAR TEXTSTYLE <name>`; committing the height
// sends `SETVAR TEXTSIZE <positive decimal>`; pressing Enter in Find text sends
// the real `FIND <needle>` router line. No control keeps a local mirror of the
// host value: the trigger and height field re-read `cad_status` after the host
// echoes the change, and without a document or projected data the whole control
// renders nothing.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  galleryMenuPlacement,
  textHeightSetCommand,
  textHeightText,
  textStyleGalleryView,
  textStyleSetCommand,
} from '../ribbon/gallery.ts';
import type { TextStyleGalleryRow } from '../ribbon/gallery.ts';
import { findCommand } from '../search/find-replace.ts';

export interface RibbonTextStyleProps {
  /** Whether the shared ribbon popover state addresses this gallery. */
  readonly open: boolean;
  readonly onToggle: () => void;
  readonly onClose: () => void;
}

export function RibbonTextStyle({ open, onToggle, onClose }: RibbonTextStyleProps) {
  const { t } = useI18n();
  const shell = useShell();
  const triggerRef = useRef<HTMLButtonElement | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);
  const [place, setPlace] = useState<ReturnType<typeof galleryMenuPlacement> | null>(null);
  const [heightDraft, setHeightDraft] = useState<string | null>(null);
  const [findText, setFindText] = useState('');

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
        const current = menu?.querySelector<HTMLButtonElement>('[data-text-style-current="true"]');
        const first = menu?.querySelector<HTMLButtonElement>('.ribbon-tstyle__row:not(:disabled)');
        ((current && !current.disabled ? current : null) ?? first)?.focus?.({ preventScroll: true });
      })
      : 0;
    return () => { if (frame) cancelAnimationFrame(frame); };
  }, [open, place]);

  const view = textStyleGalleryView(shell.status);
  if (view === null) return null;

  const props = (shell.status?.currentProperties ?? null) as {
    readonly textHeight?: unknown;
  } | null;
  const heightText = textHeightText(props?.textHeight);

  const closeAndFocus = () => {
    onClose();
    triggerRef.current?.focus?.({ preventScroll: true });
  };

  const moveFocus = (step: number | 'first' | 'last') => {
    const menu = menuRef.current;
    if (!menu) return;
    const buttons = Array.from(menu.querySelectorAll<HTMLButtonElement>('.ribbon-tstyle__row:not(:disabled)'));
    if (buttons.length === 0) return;
    const activeIndex = buttons.indexOf(document.activeElement as HTMLButtonElement);
    const next = step === 'first' ? 0
      : step === 'last' ? buttons.length - 1
        : (activeIndex + step + buttons.length) % buttons.length;
    buttons[next]?.focus?.({ preventScroll: true });
  };

  const pick = (row: TextStyleGalleryRow) => {
    const command = textStyleSetCommand(row.name);
    if (command === null) return;
    // Selecting the current row only closes the list; any other row goes through
    // the one command funnel and the host's next `cad_status` echoes the token.
    if (!row.current) void shell.submitCommand(command);
    closeAndFocus();
  };

  const submitHeight = () => {
    if (heightDraft === null) return;
    const draft = heightDraft;
    setHeightDraft(null);
    const command = textHeightSetCommand(draft);
    if (command !== null) void shell.submitCommand(command);
  };

  const submitFind = () => {
    const line = findCommand(findText);
    if (line === null) return;
    if (!shell.canCommand(line)) return;
    void shell.submitCommand(line);
  };

  return (
    <div className={['ribbon-tstyle', open ? 'is-open' : ''].filter(Boolean).join(' ')}>
      <button
        ref={triggerRef}
        type="button"
        className="ribbon-tstyle__trigger"
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={t('ribbon.current_text_style.current', { style: view.current })}
        title={`${view.current} — ${t('ribbon.current_text_style')} — ${t('ribbon.current_text_style.hint')}`}
        onClick={onToggle}
      >
        <Icon name="text" size={12} />
        <span className="ribbon-tstyle__name">{view.current}</span>
        <Icon name="chevronDown" size={11} />
      </button>
      {open && place ? createPortal(
        <div
          ref={menuRef}
          className="ribbon-gallery__menu ribbon-tstyle__menu"
          role="menu"
          aria-label={t('ribbon.current_text_style.list')}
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
            const command = textStyleSetCommand(row.name);
            const enabled = row.selectable && command !== null;
            return (
              <button
                key={row.name}
                type="button"
                role="menuitemradio"
                aria-checked={row.current}
                data-text-style={row.name}
                data-text-style-current={row.current ? 'true' : undefined}
                className={['ribbon-gallery__row', 'ribbon-tstyle__row', row.current ? 'is-current' : ''].filter(Boolean).join(' ')}
                disabled={!enabled}
                title={enabled
                  ? row.name
                  : `${row.name} — ${t('ribbon.current_text_style.invalid_name')}`}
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
      <input
        className="ribbon-tstyle__input"
        type="text"
        aria-label={t('ribbon.find_text')}
        title={t('ribbon.find_text.hint')}
        placeholder={t('ribbon.find_text')}
        value={findText}
        autoComplete="off"
        spellCheck={false}
        onChange={event => setFindText(event.target.value)}
        onKeyDown={event => {
          if (event.nativeEvent.isComposing || event.keyCode === 229) return;
          if (event.key === 'Enter') { event.preventDefault(); submitFind(); }
          else if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); setFindText(''); }
        }}
      />
      {heightText.length > 0 ? (
        <input
          className="ribbon-tstyle__input ribbon-tstyle__height"
          type="text"
          inputMode="decimal"
          aria-label={t('ribbon.text_height')}
          title={t('ribbon.text_height.hint')}
          value={heightDraft ?? heightText}
          autoComplete="off"
          spellCheck={false}
          onChange={event => setHeightDraft(event.target.value)}
          onKeyDown={event => {
            if (event.nativeEvent.isComposing || event.keyCode === 229) return;
            if (event.key === 'Enter') { event.preventDefault(); submitHeight(); }
            else if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); setHeightDraft(null); }
          }}
          onBlur={submitHeight}
        />
      ) : null}
    </div>
  );
}
