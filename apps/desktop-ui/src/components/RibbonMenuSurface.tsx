// One open level of the collapsed ribbon's menu overlay, split out of
// `RibbonMenuBar.tsx` so that file stays under the code-file ceiling.
//
// Measurement lives here (the menu must never flash at an unclamped position,
// and its height budget is applied before that measurement so the placement can
// never flip it upward), and the deepest level is the focused node — rows are
// driven by `aria-activedescendant`, so focus never leaves the menu and no row
// can be tabbed out of order. `placeRibbonMenuLevel` owns all placement
// arithmetic; this component only measures and applies its answer. The rows are
// markup: every interaction is the menu bar's own handler.
import { Fragment, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { Icon } from '../icons.tsx';
import type { IconName } from '../icons.tsx';
import { useI18n, useShell } from '../context.ts';
import type { MenuPlacement } from '../commands/context-menu.ts';
import { placeRibbonMenuLevel } from '../ribbon/ribbon-menu.ts';
import { rowTitle } from './ribbon-menu-views.ts';
import type { AnchorRect, RowView } from './ribbon-menu-views.ts';

export interface MenuSurfaceProps {
  readonly anchor: AnchorRect;
  readonly depth: number;
  readonly label: string;
  readonly activeId: string | undefined;
  readonly rowsKey: string;
  /** The inline height budget: the space below the anchor (see `ribbonMenuMaxHeight`). */
  readonly maxHeight: number;
  /** Only the deepest open menu holds the keyboard and the focused node. */
  readonly takeFocus: boolean;
  /** This level's rows (already projected by `ribbon-menu-views.ts`). */
  readonly rows: readonly RowView[];
  /** The active row index of this level (`-1` for none). */
  readonly activeIndex: number;
  /** The parent row index whose submenu is open at this level, if any. */
  readonly openParent: number | undefined;
  readonly onCloseDeeper: (depth: number) => void;
  readonly onHoverRow: (depth: number, index: number) => void;
  readonly onCancelHover: () => void;
  readonly onActivateRow: (depth: number, index: number, viaKeyboard: boolean) => void;
}

/**
 * One menu level: the positioned overlay.
 *
 * Measurement lives here (the menu must never flash at an unclamped position,
 * and its height budget is applied before that measurement so the placement can
 * never flip it upward), and the deepest level is the focused node — items are
 * driven by `aria-activedescendant`, so focus never leaves the menu and no row
 * can be tabbed out of order. `placeRibbonMenuLevel` owns all placement
 * arithmetic; this component only measures and applies its answer.
 */
export function MenuSurface({
  anchor,
  depth,
  label,
  activeId,
  rowsKey,
  maxHeight,
  takeFocus,
  rows,
  activeIndex,
  openParent,
  onCloseDeeper,
  onHoverRow,
  onCancelHover,
  onActivateRow,
}: MenuSurfaceProps) {
  const { t } = useI18n();
  const shell = useShell();
  const rootRef = useRef<HTMLDivElement | null>(null);
  const [placed, setPlaced] = useState<MenuPlacement | null>(null);
  useLayoutEffect(() => {
    const node = rootRef.current;
    if (!node) return;
    const rect = node.getBoundingClientRect();
    const next = placeRibbonMenuLevel({
      anchor,
      depth,
      size: { width: rect.width, height: rect.height },
      viewport: { width: window.innerWidth, height: window.innerHeight },
    });
    setPlaced(previous => (previous && previous.left === next.left && previous.top === next.top ? previous : next));
  }, [anchor, depth, rowsKey]);
  useEffect(() => {
    if (takeFocus) rootRef.current?.focus?.({ preventScroll: true });
  }, [takeFocus]);
  return (
    <div
      ref={rootRef}
      className={['ribbon-menu', placed ? '' : 'is-unplaced'].filter(Boolean).join(' ')}
      role="menu"
      tabIndex={-1}
      aria-label={label}
      aria-activedescendant={activeId}
      style={{ left: `${placed?.left ?? 0}px`, top: `${placed?.top ?? 0}px`, maxHeight: `${maxHeight}px` }}
      data-yacr-ribbon-menu="collapsed"
      data-depth={depth}
      // Which side of the parent a flyout opened on. Its elevation is biased
      // away from that seam, so the shadow never darkens the parent's border or
      // padding; a flipped flyout gets the mirror image of the same shadow.
      // A top-level dropdown has no seam and keeps the symmetric one.
      data-side={depth > 0 && placed ? (placed.left >= anchor.right ? 'right' : 'left') : undefined}
    >
      {rows.map((view, index) => {
        // A group start gets a hairline above it, unless it is the first
        // row. Captions, panel submenus and the first row of a section whose
        // caption was suppressed all carry `startsGroup`.
        const separator = index > 0 && view.startsGroup
          ? <div className="ribbon-menu__separator" role="separator" />
          : null;
        if (view.kind === 'caption') {
          return (
            <Fragment key={view.id}>
              {separator}
              <div
                className="ribbon-menu__caption"
                role="presentation"
                onMouseEnter={() => onCloseDeeper(depth)}
              >
                {view.label ?? t(view.labelKey)}
              </div>
            </Fragment>
          );
        }
        const expanded = openParent === index;
        return (
          <Fragment key={view.id}>
            {separator}
            <button
              id={view.id}
              type="button"
              role={view.checked === undefined ? 'menuitem' : 'menuitemcheckbox'}
              aria-checked={view.checked === undefined ? undefined : view.checked}
              tabIndex={-1}
              className={[
                'ribbon-menu__row',
                view.enabled ? '' : 'is-disabled',
                index === activeIndex ? 'is-active' : '',
                view.kind === 'panel' ? 'is-panel' : '',
                view.checked === undefined ? '' : 'has-check',
              ].filter(Boolean).join(' ')}
              aria-disabled={view.enabled ? undefined : 'true'}
              aria-haspopup={view.hasSubmenu ? 'menu' : undefined}
              aria-expanded={view.hasSubmenu ? expanded : undefined}
              aria-keyshortcuts={view.shortcut}
              title={rowTitle(t, shell, view)}
              onMouseEnter={() => onHoverRow(depth, index)}
              onMouseLeave={() => onCancelHover()}
              onClick={() => onActivateRow(depth, index, false)}
            >
              {view.checked === undefined
                ? (view.item
                    ? <Icon name={view.item.icon as IconName} size={15} />
                    : <span className="ribbon-menu__glyph" aria-hidden="true" />)
                : <span className="ribbon-menu__check" aria-hidden="true">{view.checked ? '✓' : ''}</span>}
              <span className="ribbon-menu__label">{view.label ?? t(view.labelKey)}</span>
              {view.item?.command ? <span className="ribbon-menu__command">{view.item.command}</span> : null}
              {view.shortcut === undefined
                ? null
                : <span className="ribbon-menu__shortcut" aria-hidden="true">{view.shortcut}</span>}
              <span className="ribbon-menu__chevron" aria-hidden="true">
                {view.hasSubmenu ? <Icon name="chevronRight" size={13} /> : null}
              </span>
            </button>
          </Fragment>
        );
      })}
    </div>
  );
}
