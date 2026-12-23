// The Scenes panel row's context menu overlay, split out of
// `ConceptScenesPanel.tsx` so both files stay under the code-file ceiling. The
// panel body owns the menu model, its anchor and the dispatch table; this
// module only renders the shared menu surface and its keyboard/pointer
// dismissal behaviour.
import React, { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { useI18n } from '../../context.ts';
import {
  edgeEnabledIndex,
  nextEnabledIndex,
  placeContextMenu,
} from '../../commands/context-menu.ts';
import { sceneTabMenuItems } from './scene-tabs.ts';
import type { SceneTabMenuItem, SceneTabMenuModel } from './scene-tabs.ts';

interface ScenePanelMenuProps {
  readonly menu: SceneTabMenuModel;
  readonly anchor: { readonly x: number; readonly y: number };
  readonly label: string;
  readonly message: string | null;
  readonly onRun: (item: SceneTabMenuItem) => void;
  readonly onDismiss: (restoreFocus: boolean) => void;
}

/**
 * The scene row's context-menu overlay.
 *
 * It uses the shared pure placement and enabled-item navigation helpers from
 * `commands/context-menu.ts`: the focused root drives `aria-activedescendant`,
 * arrows/Home/End walk enabled rows, Enter/Space run, Escape/Tab close with
 * focus restored to the row, and an outside press, window blur, resize or
 * scroll dismisses. No backdrop intercepts the press outside.
 */
export function ScenePanelContextMenu({
  menu,
  anchor,
  label,
  message,
  onRun,
  onDismiss,
}: ScenePanelMenuProps) {
  const { t } = useI18n();
  const rootRef = useRef<HTMLDivElement | null>(null);
  const [placed, setPlaced] = useState<{ readonly left: number; readonly top: number } | null>(null);
  const [activeIndex, setActiveIndex] = useState(-1);
  const items = useMemo(() => sceneTabMenuItems(menu), [menu]);
  const indexById = useMemo(
    () => new Map(items.map((item, index) => [item.id, index])),
    [items],
  );

  useLayoutEffect(() => {
    const node = rootRef.current;
    if (node === null) return;
    const rect = node.getBoundingClientRect();
    setPlaced(placeContextMenu({
      anchor,
      size: { width: rect.width, height: rect.height },
      viewport: { width: window.innerWidth, height: window.innerHeight },
    }));
  }, [anchor, items, t]);

  useEffect(() => {
    rootRef.current?.focus?.({ preventScroll: true });
  }, []);

  // A phase change is a different menu (main vs confirming delete): start
  // with no active item so a stale index never selects a removed row.
  useEffect(() => {
    setActiveIndex(-1);
  }, [menu]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      const key = event.key;
      const close = () => {
        event.preventDefault();
        event.stopPropagation();
        onDismiss(true);
      };
      if (key === 'Escape' || key === 'Tab') {
        close();
        return;
      }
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
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [items, activeIndex, onDismiss, onRun]);

  useEffect(() => {
    const dismiss = () => onDismiss(false);
    const contains = (target: EventTarget | null): boolean => {
      const root = rootRef.current;
      return Boolean(root && target && typeof target === 'object' && root.contains(target as Node));
    };
    const onPointerDown = (event: PointerEvent) => {
      if (!contains(event.target)) dismiss();
    };
    const onScroll = (event: Event) => {
      if (!contains(event.target)) dismiss();
    };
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

  const activeItem = items[activeIndex];
  const activeId = activeItem ? `concept-scenespanel-menu-item-${activeItem.id}` : undefined;
  return (
    <div
      ref={rootRef}
      className={['concept-scenespanel__menu', placed ? '' : 'is-unplaced'].filter(Boolean).join(' ')}
      role="menu"
      tabIndex={-1}
      aria-label={label}
      aria-activedescendant={activeId}
      style={{ left: `${placed?.left ?? 0}px`, top: `${placed?.top ?? 0}px` }}
      data-yacr-scenes-panel-menu="row"
      onContextMenu={event => event.preventDefault()}
    >
      {message !== null ? (
        <div className="concept-scenespanel__menu-message">{message}</div>
      ) : null}
      {menu.sections.map((section, sectionIndex) => (
        <React.Fragment key={section.id}>
          {sectionIndex > 0 ? (
            <div className="concept-scenespanel__menu-separator" role="separator" />
          ) : null}
          {section.items.map(item => {
            const index = indexById.get(item.id) ?? -1;
            const disabled = item.enabled !== true;
            return (
              <button
                key={item.id}
                id={`concept-scenespanel-menu-item-${item.id}`}
                type="button"
                role="menuitem"
                tabIndex={-1}
                className={[
                  'concept-scenespanel__menu-item',
                  disabled ? 'is-disabled' : '',
                  index === activeIndex ? 'is-active' : '',
                ].filter(Boolean).join(' ')}
                aria-disabled={disabled ? 'true' : undefined}
                title={t(item.titleKey)}
                onMouseEnter={() => {
                  if (!disabled) setActiveIndex(index);
                }}
                onClick={() => {
                  if (!disabled) onRun(item);
                }}
              >
                <span className="concept-scenespanel__menu-label">{t(item.key)}</span>
              </button>
            );
          })}
        </React.Fragment>
      ))}
    </div>
  );
}
