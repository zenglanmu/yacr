// ContextMenu: the CAD right-click shortcut menu (AutoCAD's most-used surface).
//
// One in-DOM overlay in this same React tree — no second Tauri window, no
// portal: the menu is `position: fixed`, and no ancestor of the shell creates a
// containing block, so it paints above the CAD partition rect on both carriers
// (`native-below` composites the surface *under* the webview, `dom-canvas` paints
// inside this document). It deliberately has **no backdrop**: a press anywhere
// else still lands on whatever is underneath (the CAD partition forwards it to
// the host exactly as before), which is also what dismisses the menu.
//
// Keyboard model (the reason the menu takes focus on open): Arrow keys move over
// the *enabled* items only, Home/End jump, Enter/Space run, Escape and Tab close
// and hand the keyboard back. The listener is installed in the capture phase so
// the menu owns Escape while it is open: the shell's own Escape (a tool's cancel)
// never fires for the same press. Pointer: hover highlights, click runs, a press
// outside / window blur / resize / scroll dismisses.
import React, { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { useI18n } from '../context.ts';
import { Icon } from '../icons.tsx';
import {
  edgeEnabledIndex,
  menuItems,
  nextEnabledIndex,
  placeContextMenu,
} from '../commands/context-menu.ts';
import type { ContextMenuModel, ContextMenuItem, MenuPlacement } from '../commands/context-menu.ts';

const ITEM_ID_PREFIX = 'cad-context-item-';
/** Bare modifier keys are not chords; pressing one leaves the menu open. */
const MODIFIER_KEYS: ReadonlySet<string> = new Set(['Alt', 'AltGraph', 'Control', 'Meta', 'OS']);

/** What the app hands the open shortcut menu. */
interface ContextMenuProps {
  /** The pure model from `buildContextMenu`. */
  readonly menu: ContextMenuModel | null;
  /** The press, in viewport CSS px (the app converts the partition point). */
  readonly anchor: { readonly x: number; readonly y: number };
  /**
   * Optional header rendered before the menu sections (the mechanical selection
   * context toolbar). When omitted the menu DOM, keyboard model and ARIA are
   * unchanged. Header buttons are not menu items: they have no ids that
   * `aria-activedescendant` can address, so the menu's active item never lands
   * on them.
   */
  readonly leading?: React.ReactNode;
  /** An activated item; the app closes the menu and dispatches it. */
  readonly onRun: (item: ContextMenuItem) => void;
  /** `restoreFocus` is `true` when the keyboard left the menu (Escape/Tab). */
  readonly onDismiss: (options: { readonly restoreFocus?: boolean }) => void;
}

/**
 * @param menu      the pure model from `buildContextMenu`
 * @param anchor    `{x, y}` in viewport CSS px (the app converts the hook's
 *                  partition-relative point with the partition rect)
 * @param onRun     receives the item; the app closes the menu and dispatches
 * @param onDismiss receives `{restoreFocus}`: `true` when the keyboard left the
 *                  menu (Escape/Tab) and focus must go back to the drawing area
 */
export function ContextMenu({ menu, anchor, leading, onRun, onDismiss }: ContextMenuProps) {
  const { t } = useI18n();
  const rootRef = useRef<HTMLDivElement | null>(null);
  // `null` until the menu has been measured: the first paint is invisible, so
  // the menu never flashes at an unclamped position.
  const [placed, setPlaced] = useState<MenuPlacement | null>(null);
  const [activeIndex, setActiveIndex] = useState(-1);
  const items = useMemo(() => menuItems(menu), [menu]);
  const indexById = useMemo(
    () => new Map(items.map((item, index) => [item.id, index])),
    [items],
  );
  const activeId = items[activeIndex]?.id ? `${ITEM_ID_PREFIX}${items[activeIndex].id}` : undefined;
  // A replaced menu (another row or phase opened over the same mounted overlay)
  // starts with no active row: a stale index could land on an unrelated or
  // disabled item. Only a real row/enabled change resets it, so a parent
  // re-render carrying an equivalent model keeps the keyboard position.
  const itemStateKey = items
    .map(item => `${item.id}:${item.enabled ? '1' : '0'}`)
    .join('|');

  // Measure once per open (and again if a locale/label/header change resizes
  // it), then place it inside the window with `placeContextMenu`'s
  // flip-then-clamp rule.
  useLayoutEffect(() => {
    const node = rootRef.current;
    if (!node) return;
    const rect = node.getBoundingClientRect();
    setPlaced(placeContextMenu({
      anchor,
      size: { width: rect.width, height: rect.height },
      viewport: { width: window.innerWidth, height: window.innerHeight },
    }));
  }, [anchor, items, leading, t]);

  // The menu owns the keyboard while it is open; the root is the focused node
  // (items are driven by `aria-activedescendant`, so focus never leaves it and
  // no item can be tabbed out of order).
  useEffect(() => {
    rootRef.current?.focus?.({ preventScroll: true });
  }, []);

  useEffect(() => {
    setActiveIndex(-1);
  }, [itemStateKey]);

  // A long menu scrolls inside itself; keyboard navigation must keep the
  // active row visible instead of moving the highlight below the fold.
  useEffect(() => {
    if (!activeId || typeof document === 'undefined') return;
    document.getElementById(activeId)?.scrollIntoView({ block: 'nearest' });
  }, [activeId]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      // An IME composition owns its keys (Enter/Escape included).
      if (event.isComposing || event.keyCode === 229) return;
      const key = event.key;
      const target = event.target;
      // A header popup (Quick Configurations / Quick Mates) owns its keys while
      // focus is inside it; it is not the menu's item list.
      if (
        target instanceof Element
        && target.closest('[data-context-menu-child]') !== null
      ) return;
      const close = () => {
        event.preventDefault();
        event.stopPropagation();
        onDismiss({ restoreFocus: true });
      };
      if (key === 'Escape' || key === 'Tab') {
        close();
        return;
      }
      // A chord with Ctrl/Alt/Meta belongs to the shell/browser shortcut table,
      // not to the menu: close without preventing or stopping the key so the
      // chord still reaches its real handler. A bare modifier press is not a
      // chord and leaves the menu open.
      if (
        (event.ctrlKey || event.altKey || event.metaKey)
        && !MODIFIER_KEYS.has(key)
      ) {
        onDismiss({ restoreFocus: true });
        return;
      }
      // A header toolbar is real interactive content. Enter/Space on a focused
      // header button belongs to that button, not to the menu's active item, so
      // those keys are left to native activation while the menu still owns
      // Escape/Tab and arrow navigation.
      if (
        (key === 'Enter' || key === ' ' || key === 'Spacebar')
        && target instanceof Element
        && target.closest('[data-context-menu-leading]') !== null
      ) return;
      if (key === 'ArrowDown' || key === 'ArrowUp') {
        event.preventDefault();
        event.stopPropagation();
        setActiveIndex(index => nextEnabledIndex(items, index, key === 'ArrowDown' ? 1 : -1));
        return;
      }
      if (key === 'Home' || key === 'End') {
        event.preventDefault();
        event.stopPropagation();
        setActiveIndex(edgeEnabledIndex(items, key === 'Home' ? 'first' : 'last'));
        return;
      }
      if (key === 'Enter' || key === ' ' || key === 'Spacebar') {
        event.preventDefault();
        event.stopPropagation();
        const item = items[activeIndex];
        if (item?.enabled === true) onRun(item);
      }
    };
    // Capture phase: this is what keeps the shell's Escape (tool cancel) from
    // also firing on the press that closes the menu.
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [items, activeIndex, onDismiss, onRun]);

  // Everything that moves the anchor or takes the window away closes the menu.
  // A press outside is not prevented: it reaches the partition (or the field)
  // underneath, so a drag or a click still does what it would have done.
  useEffect(() => {
    const dismiss = () => onDismiss({ restoreFocus: false });
    const contains = (target: EventTarget | null): boolean => {
      const root = rootRef.current;
      if (!root || !target || typeof target !== 'object') return false;
      if (root.contains(target as Node)) return true;
      // A header toolbar may open its own popup (Quick Configurations) in a
      // portal outside this root; a press in that popup still belongs to the
      // open menu and must not dismiss the menu before its click runs.
      return target instanceof Element
        && target.closest('[data-context-menu-child]') !== null;
    };
    const onPointerDown = (event: PointerEvent) => { if (!contains(event.target)) dismiss(); };
    // A long menu scrolls inside itself (`max-height`), and that scroll must not
    // dismiss it; a scroll of anything else moves the page out from under it.
    const onScroll = (event: Event) => { if (!contains(event.target)) dismiss(); };
    document.addEventListener('pointerdown', onPointerDown, true);
    window.addEventListener('blur', dismiss);
    window.addEventListener('resize', dismiss);
    window.addEventListener('scroll', onScroll, true);
    return () => {
      document.removeEventListener('pointerdown', onPointerDown, true);
      window.removeEventListener('blur', dismiss);
      window.removeEventListener('resize', dismiss);
      window.removeEventListener('scroll', onScroll, true);
    };
  }, [onDismiss]);

  const sections = menu?.sections ?? [];

  return (
    <div
      ref={rootRef}
      className={['context-menu', placed ? '' : 'is-unplaced'].filter(Boolean).join(' ')}
      role="menu"
      aria-label={menu?.ariaLabelKey ? t(menu.ariaLabelKey) : undefined}
      tabIndex={-1}
      aria-activedescendant={activeId}
      style={{ left: `${placed?.left ?? 0}px`, top: `${placed?.top ?? 0}px` }}
      data-yacr-context-menu="cad"
    >
      {leading !== undefined && leading !== null ? (
        <>
          <div className="context-menu__leading" data-context-menu-leading="">
            {leading}
          </div>
          {sections.length > 0 ? <div className="context-menu__separator" role="separator" /> : null}
        </>
      ) : null}
      {sections.map((section, sectionIndex) => (
        <React.Fragment key={section.id}>
          {sectionIndex > 0 ? <div className="context-menu__separator" role="separator" /> : null}
          {section.items.map(item => {
            const index = indexById.get(item.id) ?? -1;
            const disabled = item.enabled !== true;
            // A pending item names why it cannot run, in the same catalog the
            // label comes from; the disabled button shows that sentence as its
            // tooltip instead of silently offering a dead press.
            const pending = item.pendingKey ? t(item.pendingKey) : undefined;
            return (
              <button
                key={item.id}
                id={`${ITEM_ID_PREFIX}${item.id}`}
                type="button"
                role={item.checked === undefined ? 'menuitem' : 'menuitemcheckbox'}
                aria-checked={item.checked === undefined ? undefined : item.checked}
                tabIndex={-1}
                className={[
                  'context-menu__item',
                  item.checked !== undefined ? 'has-check' : '',
                  disabled ? 'is-disabled' : '',
                  index === activeIndex ? 'is-active' : '',
                ].filter(Boolean).join(' ')}
                aria-disabled={disabled ? 'true' : undefined}
                title={pending}
                data-pending-key={item.pendingKey}
                onMouseEnter={() => { if (!disabled) setActiveIndex(index); }}
                onClick={() => { if (!disabled) onRun(item); }}
              >
                {item.checked === undefined ? null : (
                  <span className="context-menu__check" aria-hidden="true">{item.checked ? '✓' : ''}</span>
                )}
                {/* Optional leading glyph: rows without one keep the exact text
                    layout they had, so the shared menu gains no empty icon cell. */}
                {item.icon ? <Icon name={item.icon} size={14} className="context-menu__icon" /> : null}
                <span className="context-menu__label">{item.label ?? t(item.key)}</span>
                {/* The repeat item names the command it would repeat: the name is
                    the machine identifier every other affordance already shows. */}
                {item.id === 'repeat.last' && item.command ? (
                  <span className="context-menu__command" title={item.command}>{item.command}</span>
                ) : null}
              </button>
            );
          })}
        </React.Fragment>
      ))}
    </div>
  );
}
