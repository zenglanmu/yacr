// QatCustomizeMenu: the Quick Access Toolbar's customise dropdown.
//
// AutoCAD puts a small chevron at the end of the QAT; pressing it drops a
// compact menu of real toolbar / ribbon / chrome toggles. Every row dispatches
// the existing owner of that state — no second toggle copy lives here:
//
//   * the toolbar row runs `TOOLBAR` / `-TOOLBAR HIDE` through the shared
//     command funnel (`shell.runCommand`), exactly like typing the word. The
//     trigger lives inside the QAT strip, so hiding the strip also hides this
//     trigger (AutoCAD behaves the same way); the restore path is the `TOOLBAR`
//     command on the command line, which the row's tooltip names.
//   * ribbon collapse/expand calls `shell.setRibbonCollapsed`.
//   * the command line toggle calls `shell.setCommandLineOpen`.
//   * clean screen calls the existing `shell.runAction('cleanScreen')` action
//     so the single toggling owner remains `shell-value.ts`.
//
// The menu itself is portalled to `document.body` and `position: fixed`, placed
// against the trigger's rect by `placeContextMenu`'s flip-then-clamp rule, so it
// paints above the ribbon/workspace without touching the 30px title row's box.
// Its keyboard model mirrors the shortcut menu: focus moves over enabled rows
// only, Escape/Tab close and restore the trigger's focus, and the capture-phase
// window listener owns Escape so the shell never also cancels an active tool.
import React, { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  edgeEnabledIndex,
  nextEnabledIndex,
  placeContextMenu,
} from '../commands/context-menu.ts';
import type { MenuPlacement } from '../commands/context-menu.ts';
import type { ComposingKeyEvent } from './key-events.ts';
import './qat-customize.css';

const MENU_ID = 'qat-customize-menu';
const ITEM_ID_PREFIX = 'qat-customize-item-';
const MENU_GAP = 4;

interface QatCustomizeItem {
  readonly id: string;
  readonly key: string;
  readonly kind: 'action' | 'toggle';
  readonly checked?: boolean;
  readonly enabled: boolean;
  readonly title?: string;
  readonly run: () => void;
}

interface QatCustomizeSection {
  readonly id: string;
  readonly items: readonly QatCustomizeItem[];
}

export function QatCustomizeMenu() {
  const { t } = useI18n();
  const shell = useShell();
  const triggerRef = useRef<HTMLButtonElement | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);
  const itemRefs = useRef<Array<HTMLButtonElement | null>>([]);
  const [open, setOpen] = useState(false);
  const [placed, setPlaced] = useState<MenuPlacement | null>(null);
  const [anchor, setAnchor] = useState<{ readonly left: number; readonly top: number; readonly bottom: number } | null>(null);
  const [activeIndex, setActiveIndex] = useState(-1);

  const sections = useMemo<readonly QatCustomizeSection[]>(() => {
    const available = !shell.viewerMode;
    return [
      {
        id: 'toolbar',
        items: [
          {
            id: 'toolbar',
            key: 'draw.kind.toolbar',
            kind: 'toggle',
            checked: shell.toolbarVisible,
            enabled: available,
            // Hiding the strip unmounts this trigger; `TOOLBAR` on the command
            // line is the way back, so the tooltip carries that restore token.
            title: `${t('draw.kind.toolbar')} (TOOLBAR)`,
            run: () => shell.runCommand(shell.toolbarVisible ? '-TOOLBAR HIDE' : 'TOOLBAR'),
          },
          {
            id: 'ribbon',
            key: shell.ribbonCollapsed ? 'ribbon.expand' : 'ribbon.collapse',
            kind: 'action',
            enabled: available,
            run: () => shell.setRibbonCollapsed(!shell.ribbonCollapsed),
          },
        ],
      },
      {
        id: 'chrome',
        items: [
          {
            id: 'command-line',
            key: 'status.command_line',
            kind: 'toggle',
            checked: shell.commandLineOpen,
            enabled: available,
            run: () => shell.setCommandLineOpen(!shell.commandLineOpen),
          },
          {
            id: 'clean-screen',
            key: 'status.clean_screen',
            kind: 'toggle',
            checked: shell.cleanScreen,
            enabled: available,
            run: () => shell.runAction('cleanScreen'),
          },
        ],
      },
    ];
  }, [
    t,
    shell.viewerMode,
    shell.toolbarVisible,
    shell.ribbonCollapsed,
    shell.commandLineOpen,
    shell.cleanScreen,
    shell.runCommand,
    shell.setRibbonCollapsed,
    shell.setCommandLineOpen,
    shell.runAction,
  ]);

  const items = useMemo(() => sections.flatMap(section => section.items), [sections]);
  const indexById = useMemo(
    () => new Map(items.map((item, index) => [item.id, index])),
    [items],
  );

  const closeMenu = useCallback((restoreFocus: boolean) => {
    setOpen(false);
    setPlaced(null);
    setActiveIndex(-1);
    if (restoreFocus) triggerRef.current?.focus?.({ preventScroll: true });
  }, []);

  const openMenu = useCallback((edge: 'first' | 'last') => {
    const rect = triggerRef.current?.getBoundingClientRect?.();
    if (!rect) return;
    setAnchor({ left: rect.left, top: rect.top, bottom: rect.bottom });
    setPlaced(null);
    setActiveIndex(edgeEnabledIndex(items, edge));
    setOpen(true);
  }, [items]);

  const activate = useCallback((item: QatCustomizeItem | undefined) => {
    if (!item || !item.enabled) return;
    closeMenu(true);
    item.run();
  }, [closeMenu]);

  // Measure once per open (and again when the shell state resizes labels), then
  // place below the trigger or flip above it when the viewport bottom is near.
  useLayoutEffect(() => {
    if (!open || !anchor) return;
    const node = menuRef.current;
    if (!node) return;
    const rect = node.getBoundingClientRect();
    const size = { width: rect.width, height: rect.height };
    const viewport = { width: window.innerWidth, height: window.innerHeight };
    const below = placeContextMenu({
      anchor: { x: anchor.left, y: anchor.bottom + MENU_GAP },
      size,
      viewport,
    });
    setPlaced(below.top < anchor.bottom
      ? placeContextMenu({
        anchor: { x: anchor.left, y: anchor.top - MENU_GAP - size.height },
        size,
        viewport,
      })
      : below);
  }, [open, anchor, items, t]);

  // Focus lands on the first enabled row (or the menu itself when every row is
  // unavailable). Later keyboard moves focus explicitly in the key handler.
  useEffect(() => {
    if (!open) return;
    const node = activeIndex >= 0 ? itemRefs.current[activeIndex] : menuRef.current;
    node?.focus?.({ preventScroll: true });
    // Only the transition into the open state; activeIndex is set by `openMenu`.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open]);

  // Capture-phase keyboard ownership while open, like the shortcut menu.
  useEffect(() => {
    if (!open) return;
    const moveTo = (index: number) => {
      if (index < 0) return;
      setActiveIndex(index);
      itemRefs.current[index]?.focus?.({ preventScroll: true });
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      const key = event.key;
      if (key === 'Escape' || key === 'Tab') {
        event.preventDefault();
        event.stopPropagation();
        closeMenu(true);
        return;
      }
      if (key === 'ArrowDown' || key === 'ArrowUp') {
        event.preventDefault();
        event.stopPropagation();
        moveTo(nextEnabledIndex(items, activeIndex, key === 'ArrowDown' ? 1 : -1));
        return;
      }
      if (key === 'Home' || key === 'End') {
        event.preventDefault();
        event.stopPropagation();
        moveTo(edgeEnabledIndex(items, key === 'Home' ? 'first' : 'last'));
        return;
      }
      if (key === 'Enter' || key === ' ' || key === 'Spacebar') {
        event.preventDefault();
        event.stopPropagation();
        activate(items[activeIndex]);
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [open, items, activeIndex, closeMenu, activate]);

  // A press outside closes without swallowing the press; focus loss, resize and
  // a scroll of anything but the menu itself also dismiss it.
  useEffect(() => {
    if (!open) return;
    const inside = (target: EventTarget | null): boolean => {
      if (!target || typeof target !== 'object') return false;
      const node = target as Node;
      return Boolean(menuRef.current?.contains(node) || triggerRef.current?.contains(node));
    };
    const dismiss = () => closeMenu(false);
    const onPointerDown = (event: PointerEvent) => { if (!inside(event.target)) dismiss(); };
    const onScroll = (event: Event) => { if (!inside(event.target)) dismiss(); };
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
  }, [open, closeMenu]);

  const onTriggerKeyDown = (event: ComposingKeyEvent<HTMLButtonElement>) => {
    if (event.isComposing || event.keyCode === 229) return;
    const key = event.key;
    if (key === 'ArrowDown' || key === 'ArrowUp') {
      event.preventDefault();
      event.stopPropagation();
      openMenu(key === 'ArrowUp' ? 'last' : 'first');
      return;
    }
    if (key === 'Enter' || key === ' ' || key === 'Spacebar') {
      event.preventDefault();
      event.stopPropagation();
      if (open) closeMenu(true);
      else openMenu('first');
    }
  };

  const menu = open && anchor && typeof document !== 'undefined' ? createPortal(
    <div
      ref={menuRef}
      id={MENU_ID}
      className={['qat-customize-menu', placed ? '' : 'is-unplaced'].filter(Boolean).join(' ')}
      role="menu"
      aria-label={t('qat.customize')}
      tabIndex={-1}
      style={{ left: `${placed?.left ?? 0}px`, top: `${placed?.top ?? 0}px` }}
    >
      {sections.map((section, sectionIndex) => (
        <React.Fragment key={section.id}>
          {sectionIndex > 0 ? <div className="qat-customize-menu__separator" role="separator" /> : null}
          {section.items.map(item => {
            const index = indexById.get(item.id) ?? -1;
            const toggle = item.kind === 'toggle';
            const disabled = !item.enabled;
            return (
              <button
                key={item.id}
                id={`${ITEM_ID_PREFIX}${item.id}`}
                ref={node => { itemRefs.current[index] = node; }}
                type="button"
                role={toggle ? 'menuitemcheckbox' : 'menuitem'}
                aria-checked={toggle ? Boolean(item.checked) : undefined}
                tabIndex={-1}
                disabled={disabled}
                title={item.title}
                className={[
                  'qat-customize-menu__item',
                  disabled ? 'is-disabled' : '',
                  index === activeIndex ? 'is-active' : '',
                ].filter(Boolean).join(' ')}
                onMouseEnter={() => { if (!disabled) setActiveIndex(index); }}
                onClick={() => activate(item)}
              >
                <span className="qat-customize-menu__check" aria-hidden="true">
                  {toggle && item.checked ? '✓' : ''}
                </span>
                <span className="qat-customize-menu__label">{t(item.key)}</span>
              </button>
            );
          })}
        </React.Fragment>
      ))}
    </div>,
    document.body,
  ) : null;

  return (
    <>
      <IconButton
        ref={triggerRef}
        icon="chevronDown"
        label={t('qat.customize')}
        size="sm"
        active={open}
        className="ui-icon-button qat-customize__trigger"
        aria-haspopup="menu"
        aria-expanded={open}
        aria-controls={MENU_ID}
        onClick={() => {
          if (open) closeMenu(true);
          else openMenu('first');
        }}
        onKeyDown={onTriggerKeyDown}
      />
      {menu}
    </>
  );
}
