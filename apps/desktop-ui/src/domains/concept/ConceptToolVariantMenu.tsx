// The split-button caret and variant list for the concept tool chrome.
//
// The official Getting Started toolbar offers a dropdown beside a few tools
// (Line -> Freehand, Arc -> the other arc constructions, Rectangle -> Rotated
// Rectangle). Each list is the item's own `variants` array from `toolbar.ts`,
// so a row exists only when the host already admits its command: no Lasso row
// appears on Select while this build has no Lasso selection tool.
//
// This is the same overlay pattern as the CAD shortcut menu (`ContextMenu`):
// one fixed-position node measured and placed with `placeContextMenu`, focus on
// the menu root, `aria-activedescendant` over the enabled rows, and the shared
// `nextEnabledIndex`/`edgeEnabledIndex` movement rules. Dispatch is the shared
// `runItem` path — a variant click reaches the host exactly like the main
// button, never through a second command gate or a direct invoke.
import React, { useEffect, useLayoutEffect, useRef, useState } from 'react';
import type { RefObject } from 'react';
import { Icon } from '../../icons.tsx';
import type { IconName } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import type { RibbonItem } from '../../ribbon/ribbon-model.ts';
import { itemLabel } from '../../ribbon/ribbon-model.ts';
import { itemEnabled, runItem, unavailable } from '../../components/Ribbon.tsx';
import {
  edgeEnabledIndex,
  nextEnabledIndex,
  placeContextMenu,
} from '../../commands/context-menu.ts';
import type { MenuPlacement } from '../../commands/context-menu.ts';

/** Stable id for one row, safe for `aria-activedescendant`. */
function rowId(item: RibbonItem, index: number): string {
  return `concept-variant-${item.id.replace(/[^A-Za-z0-9_-]/g, '-')}-${index}`;
}

interface ConceptVariantMenuProps {
  readonly item: RibbonItem;
  /** Viewport CSS px: the caret's left edge and its bottom edge plus 2px. */
  readonly anchor: { readonly x: number; readonly y: number };
  readonly triggerRef: RefObject<HTMLButtonElement | null>;
  readonly onClose: (restoreFocus: boolean) => void;
}

function ConceptVariantMenu({ item, anchor, triggerRef, onClose }: ConceptVariantMenuProps) {
  const { t } = useI18n();
  const shell = useShell();
  const rootRef = useRef<HTMLDivElement | null>(null);
  const onCloseRef = useRef(onClose);
  onCloseRef.current = onClose;
  const [placed, setPlaced] = useState<MenuPlacement | null>(null);
  const [activeIndex, setActiveIndex] = useState(-1);
  const variants = item.variants ?? [];
  const rows = variants.map(variant => ({ enabled: itemEnabled(shell, variant) }));

  // Measure before the first visible paint and place with the shared
  // flip-then-clamp rule, exactly like the shortcut menu.
  useLayoutEffect(() => {
    const node = rootRef.current;
    if (!node) return;
    const rect = node.getBoundingClientRect();
    setPlaced(placeContextMenu({
      anchor,
      size: { width: rect.width, height: rect.height },
      viewport: { width: window.innerWidth, height: window.innerHeight },
    }));
  }, [anchor]);

  useEffect(() => {
    rootRef.current?.focus?.({ preventScroll: true });
  }, []);

  // Escape belongs to the popover while it is open: capture phase keeps the
  // shell's tool-cancel Escape from firing for the same press.
  useEffect(() => {
    const onWindowKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      onCloseRef.current(true);
    };
    window.addEventListener('keydown', onWindowKeyDown, true);
    return () => window.removeEventListener('keydown', onWindowKeyDown, true);
  }, []);

  useEffect(() => {
    const dismiss = () => onCloseRef.current(false);
    const onPointerDown = (event: PointerEvent) => {
      const target = event.target instanceof Node ? event.target : null;
      if (rootRef.current?.contains(target) === true) return;
      // The caret itself owns the toggle: its click closes the menu instead of
      // the outside press closing it and the click reopening it.
      if (triggerRef.current?.contains(target) === true) return;
      onCloseRef.current(false);
    };
    document.addEventListener('pointerdown', onPointerDown, true);
    window.addEventListener('blur', dismiss);
    window.addEventListener('resize', dismiss);
    window.addEventListener('scroll', dismiss, true);
    return () => {
      document.removeEventListener('pointerdown', onPointerDown, true);
      window.removeEventListener('blur', dismiss);
      window.removeEventListener('resize', dismiss);
      window.removeEventListener('scroll', dismiss, true);
    };
  }, [triggerRef]);

  const activate = (index: number) => {
    const variant = variants[index];
    if (!variant || rows[index]?.enabled !== true) return;
    runItem(shell, variant);
    onClose(true);
  };

  const onKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      onClose(true);
      return;
    }
    if (event.key === 'Tab') {
      onClose(false);
      return;
    }
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      const next = nextEnabledIndex(rows, activeIndex, event.key === 'ArrowDown' ? 1 : -1);
      if (next >= 0) setActiveIndex(next);
      return;
    }
    if (event.key === 'Home' || event.key === 'End') {
      event.preventDefault();
      const edge = edgeEnabledIndex(rows, event.key === 'Home' ? 'first' : 'last');
      if (edge >= 0) setActiveIndex(edge);
      return;
    }
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      if (activeIndex >= 0) activate(activeIndex);
    }
  };

  return (
    <div
      ref={rootRef}
      className={['concept-variant-menu', placed ? '' : 'is-unplaced'].filter(Boolean).join(' ')}
      role="menu"
      tabIndex={-1}
      aria-label={t('ribbon.variants', { name: itemLabel(t, item) })}
      aria-activedescendant={activeIndex >= 0 ? rowId(item, activeIndex) : undefined}
      style={{ left: `${placed?.left ?? 0}px`, top: `${placed?.top ?? 0}px` }}
      data-tool-variants={item.id}
      onKeyDown={onKeyDown}
    >
      {variants.map((variant, index) => {
        const enabled = rows[index]?.enabled === true;
        return (
          <button
            key={variant.id}
            id={rowId(item, index)}
            type="button"
            role="menuitem"
            tabIndex={-1}
            className={[
              'concept-variant-menu__item',
              index === activeIndex ? 'is-active' : '',
              enabled ? '' : 'is-disabled',
            ].filter(Boolean).join(' ')}
            aria-disabled={enabled ? undefined : 'true'}
            disabled={!enabled}
            title={enabled
              ? (variant.hintKey ? t(variant.hintKey) : undefined)
              : unavailable(t, variant, shell)}
            onMouseEnter={() => setActiveIndex(index)}
            onClick={() => activate(index)}
          >
            <Icon name={(variant.icon ?? item.icon) as IconName} size={15} />
            <span>{itemLabel(t, variant)}</span>
          </button>
        );
      })}
    </div>
  );
}

export interface ConceptVariantButtonProps {
  readonly item: RibbonItem;
  readonly className: string;
  readonly iconSize?: number;
  /** The toolbar preference: `false` drops the title but keeps the aria name. */
  readonly tooltips?: boolean;
}

/**
 * The dropdown caret beside a tool button. Rendered only when the item has
 * variants (the caller checks), so a button with no alternatives never shows a
 * dead arrow.
 */
export function ConceptVariantButton({ item, className, iconSize = 10, tooltips = true }: ConceptVariantButtonProps) {
  const { t } = useI18n();
  const triggerRef = useRef<HTMLButtonElement | null>(null);
  const [anchor, setAnchor] = useState<{ readonly x: number; readonly y: number } | null>(null);
  const open = anchor !== null;
  const openMenu = () => {
    const rect = triggerRef.current?.getBoundingClientRect();
    if (!rect) return;
    setAnchor({ x: rect.left, y: rect.bottom + 2 });
  };
  return (
    <>
      <button
        ref={triggerRef}
        type="button"
        className={className}
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={t('ribbon.variants', { name: itemLabel(t, item) })}
        title={tooltips ? t('ribbon.variants', { name: itemLabel(t, item) }) : undefined}
        onClick={() => { if (open) setAnchor(null); else openMenu(); }}
        onKeyDown={event => {
          if (!open && event.key === 'ArrowDown') {
            event.preventDefault();
            openMenu();
          }
        }}
      >
        <Icon name="chevronDown" size={iconSize} />
      </button>
      {anchor ? (
        <ConceptVariantMenu
          item={item}
          anchor={anchor}
          triggerRef={triggerRef}
          onClose={restoreFocus => {
            setAnchor(null);
            if (restoreFocus) triggerRef.current?.focus?.({ preventScroll: true });
          }}
        />
      ) : null}
    </>
  );
}
