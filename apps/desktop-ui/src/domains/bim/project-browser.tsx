// Split out of `BimDock.tsx` (piece 3) to keep both files within the 500-line gate.
//
// The Project Browser palette body with the 2026 interactions: eight fixed
// tabs, search across every tab with highlighted matches, keyboard navigation
// over the visible rows, the right-click expand/collapse menu and Ctrl+wheel
// list zoom.
//
// Data remains honest: the tree is rebuilt from the host's own `cad_status`
// rows on every render, categories without host data keep their empty sentence,
// and a row only dispatches a real command/action/entity selection. A non-empty
// query searches every category regardless of the active tab and switching tabs
// keeps that result set; clearing the query returns to the current tab. While a
// query is active the result is shown fully expanded and the stored
// expand/collapse state is preserved for when the query is cleared. The context
// menu is clamped into the viewport after layout measurement. Zoom is
// session-local component state, never persisted.
import { Fragment, useEffect, useLayoutEffect, useRef, useState } from 'react';
import type { CSSProperties, KeyboardEvent as ReactKeyboardEvent, MouseEvent as ReactMouseEvent } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { selectBimEntities } from '../../bim/selection.ts';
import { selectBimFamilyType } from '../../bim/family-select.ts';
import { familySelectErrorText } from './family-model.ts';
import { focusTrayPanel } from '../store.ts';
import { BIM_ACTION } from '../../ribbon/bim-panel.ts';
import { buildBrowserTree } from './dock-model.ts';
import type {
  BrowserHostStatus,
  BrowserNode,
  BrowserSection,
} from './dock-model.ts';
import {
  BROWSER_MENU_FALLBACK_HEIGHT,
  BROWSER_MENU_FALLBACK_WIDTH,
  BROWSER_FONT_DEFAULT,
  BROWSER_TABS,
  DEFAULT_BROWSER_TAB,
  browserEdgeActiveRow,
  browserMenuItems,
  browserNodeIsActionable,
  browserRowDomId,
  browserSectionOpen,
  browserSectionsForView,
  browserZoomMetrics,
  clampMenuPosition,
  collapseAllBrowser,
  expandAllBrowser,
  flattenVisibleRows,
  stepBrowserActiveRow,
  stepBrowserFont,
} from './project-browser-model.ts';
import type {
  BrowserMenuCommand,
  BrowserMenuTarget,
  BrowserTabId,
} from './project-browser-model.ts';
import { BrowserSectionView } from './project-browser-rows.tsx';
import './dock.css';

interface BrowserMenuView {
  readonly target: BrowserMenuTarget;
  readonly expandable: boolean;
  readonly x: number;
  readonly y: number;
}

/**
 * The Project Browser palette body.
 *
 * Search, active tab, expansion, keyboard row, context menu and zoom are all
 * chrome-local state; the tree itself is derived from `cad_status` each render.
 * Activation uses the existing dispatch path: a `command` row runs
 * `shell.runCommand`, the schedule leaf opens the BIM browse panel, a family
 * type selects its instances and a group member selects its exact entity ids.
 * Rows without any real target are informational and Enter is a no-op.
 */
export function BimBrowserBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [query, setQuery] = useState('');
  const [tab, setTab] = useState<BrowserTabId>(DEFAULT_BROWSER_TAB);
  const [collapsedSections, setCollapsedSections] = useState<ReadonlySet<string>>(
    () => new Set<string>(),
  );
  const [expandedNodes, setExpandedNodes] = useState<ReadonlySet<string>>(
    () => new Set<string>(),
  );
  const [activeKey, setActiveKey] = useState<string | null>(null);
  const [menu, setMenu] = useState<BrowserMenuView | null>(null);
  const [fontPx, setFontPx] = useState(BROWSER_FONT_DEFAULT);
  const [selectError, setSelectError] = useState('');
  const treeRef = useRef<HTMLDivElement>(null);
  const menuRef = useRef<HTMLDivElement>(null);

  const documentLabel = shell.status?.documentLabel ?? null;
  const sections = buildBrowserTree(shell.status as BrowserHostStatus | null);
  const searching = query.trim() !== '';
  const visible = browserSectionsForView(sections, tab, query, t);
  const rows = flattenVisibleRows(visible, collapsedSections, expandedNodes, searching);
  const rowIds = new Map<string, string>();
  rows.forEach((row, index) => rowIds.set(row.key, browserRowDomId(index)));
  const activeId = activeKey !== null ? rowIds.get(activeKey) : undefined;
  const zoom = browserZoomMetrics(fontPx);
  const treeStyle = {
    '--bim-pb-font': zoom.fontSize,
    '--bim-pb-row': zoom.rowHeight,
  } as CSSProperties;

  // Ctrl+wheel zooms the list font/row height and must stop the page/WebView
  // zoom. React's synthetic wheel listener is passive, so listen natively with
  // `passive: false` to make preventDefault effective.
  useEffect(() => {
    const element = treeRef.current;
    if (element === null) return;
    const handleWheel = (event: WheelEvent) => {
      if (!event.ctrlKey) return;
      event.preventDefault();
      setFontPx(current => stepBrowserFont(current, event.deltaY));
    };
    element.addEventListener('wheel', handleWheel, { passive: false });
    return () => element.removeEventListener('wheel', handleWheel);
  }, []);

  // The menu is `position: fixed` at the pointer. Measure the rendered menu and
  // clamp it into the viewport before paint so it never hangs off an edge.
  useLayoutEffect(() => {
    if (menu === null) return;
    const element = menuRef.current;
    const width = (element?.offsetWidth ?? 0) > 0
      ? (element?.offsetWidth ?? 0)
      : BROWSER_MENU_FALLBACK_WIDTH;
    const height = (element?.offsetHeight ?? 0) > 0
      ? (element?.offsetHeight ?? 0)
      : BROWSER_MENU_FALLBACK_HEIGHT;
    const next = clampMenuPosition(
      menu.x,
      menu.y,
      width,
      height,
      window.innerWidth,
      window.innerHeight,
    );
    if (next.x !== menu.x || next.y !== menu.y) {
      setMenu(current => (current === null ? null : { ...current, x: next.x, y: next.y }));
    }
  }, [menu]);

  useEffect(() => {
    if (menu === null) return;
    const handlePointerDown = (event: PointerEvent) => {
      if (menuRef.current?.contains(event.target as Node)) return;
      setMenu(null);
    };
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return;
      event.preventDefault();
      setMenu(null);
    };
    document.addEventListener('pointerdown', handlePointerDown, true);
    document.addEventListener('keydown', handleKeyDown);
    return () => {
      document.removeEventListener('pointerdown', handlePointerDown, true);
      document.removeEventListener('keydown', handleKeyDown);
    };
  }, [menu]);

  const toggleSection = (key: string) => {
    setCollapsedSections(previous => {
      const next = new Set(previous);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
  };
  const toggleNode = (key: string) => {
    setExpandedNodes(previous => {
      const next = new Set(previous);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
  };
  const selectTab = (next: BrowserTabId) => {
    setTab(next);
    setActiveKey(null);
  };
  const activate = (node: BrowserNode) => {
    if (node.command !== undefined) {
      shell.runCommand(node.command);
      return;
    }
    if (node.action === 'bimBrowse') {
      shell.runAction(BIM_ACTION);
      return;
    }
    if (node.action === 'bimSchedule') {
      focusTrayPanel('bim.schedule_view');
      return;
    }
    if (node.action === 'bimFamilyType') {
      if (node.bimTypeId === undefined) return;
      setSelectError('');
      void selectBimFamilyType(invoke, node.bimTypeId).then(result => {
        if (result.kind === 'error') {
          setSelectError(familySelectErrorText(t, result.reason));
        }
      });
      return;
    }
    const ids = node.entityIds ?? [];
    if (ids.length === 0) return;
    setSelectError('');
    void selectBimEntities(invoke, ids).then(result => {
      if (result.kind === 'error') setSelectError(result.reason);
    });
  };
  const moveActive = (direction: 'down' | 'up') => {
    const next = stepBrowserActiveRow(rows, activeKey, direction);
    if (next !== null) setActiveKey(next);
  };
  const jumpActive = (edge: 'first' | 'last') => {
    const next = browserEdgeActiveRow(rows, edge);
    if (next !== null) setActiveKey(next);
  };
  const activateActive = () => {
    if (activeKey === null) return;
    const row = rows.find(entry => entry.key === activeKey);
    if (row === undefined || !browserNodeIsActionable(row.node)) return;
    activate(row.node);
  };
  const onSearchKeyDown = (event: ReactKeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      moveActive('down');
      return;
    }
    if (event.key === 'ArrowUp') {
      event.preventDefault();
      moveActive('up');
      return;
    }
    if (event.key === 'Enter') {
      event.preventDefault();
      activateActive();
      return;
    }
    if (event.key === 'Escape') {
      event.preventDefault();
      setQuery('');
      setActiveKey(null);
    }
  };
  const onTreeKeyDown = (event: ReactKeyboardEvent<HTMLDivElement>) => {
    const target = event.target as HTMLElement;
    // A focused button keeps its own Enter/Space activation; everything else
    // (the tree container, the blank list area) drives the active row.
    if (event.key === 'Enter' && target.tagName === 'BUTTON') return;
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      moveActive('down');
      treeRef.current?.focus();
      return;
    }
    if (event.key === 'ArrowUp') {
      event.preventDefault();
      moveActive('up');
      treeRef.current?.focus();
      return;
    }
    if (event.key === 'Enter') {
      event.preventDefault();
      activateActive();
      return;
    }
    if (event.key === 'Home') {
      event.preventDefault();
      jumpActive('first');
      return;
    }
    if (event.key === 'End') {
      event.preventDefault();
      jumpActive('last');
      return;
    }
    if (event.key === 'Escape') {
      setQuery('');
      setActiveKey(null);
    }
  };
  const openSectionMenu = (event: ReactMouseEvent, section: BrowserSection) => {
    event.preventDefault();
    event.stopPropagation();
    setMenu({
      target: { kind: 'section', key: section.key },
      expandable: true,
      x: event.clientX,
      y: event.clientY,
    });
  };
  const openNodeMenu = (event: ReactMouseEvent, node: BrowserNode) => {
    event.preventDefault();
    event.stopPropagation();
    setMenu({
      target: { kind: 'node', key: node.key },
      expandable: (node.children?.length ?? 0) > 0,
      x: event.clientX,
      y: event.clientY,
    });
  };
  const openBlankMenu = (event: ReactMouseEvent) => {
    event.preventDefault();
    setMenu({
      target: { kind: 'blank' },
      expandable: false,
      x: event.clientX,
      y: event.clientY,
    });
  };
  const applyMenuCommand = (command: BrowserMenuCommand) => {
    if (menu === null) return;
    const { target } = menu;
    if (command === 'expand-all') {
      const next = expandAllBrowser(sections);
      setCollapsedSections(next.collapsedSections);
      setExpandedNodes(next.expandedNodes);
    } else if (command === 'collapse-all') {
      const next = collapseAllBrowser(sections);
      setCollapsedSections(next.collapsedSections);
      setExpandedNodes(next.expandedNodes);
    } else if (command === 'expand-selected') {
      if (target.kind === 'section') {
        setCollapsedSections(previous => {
          const next = new Set(previous);
          next.delete(target.key);
          return next;
        });
      } else if (target.kind === 'node') {
        setExpandedNodes(previous => {
          const next = new Set(previous);
          next.add(target.key);
          return next;
        });
      }
    } else if (command === 'collapse-selected') {
      if (target.kind === 'section') {
        setCollapsedSections(previous => {
          const next = new Set(previous);
          next.add(target.key);
          return next;
        });
      } else if (target.kind === 'node') {
        setExpandedNodes(previous => {
          const next = new Set(previous);
          next.delete(target.key);
          return next;
        });
      }
    }
    setMenu(null);
  };
  const menuItems = menu === null ? [] : browserMenuItems(menu.target, menu.expandable);

  return (
    <div className="bim-dock__browser">
      <div className="bim-dock__tabs" role="tablist" aria-label={t('bim.dock.tabs.label')}>
        {BROWSER_TABS.map(entry => (
          <button
            key={entry.id}
            type="button"
            role="tab"
            id={`bim-pb-tab-${entry.id}`}
            className={['bim-dock__tab', entry.id === tab ? 'is-active' : ''].filter(Boolean).join(' ')}
            aria-selected={entry.id === tab}
            aria-controls="bim-pb-panel"
            onClick={() => selectTab(entry.id)}
          >
            {t(entry.labelKey)}
          </button>
        ))}
      </div>
      <input
        type="search"
        className="bim-dock__search"
        value={query}
        placeholder={t('bim.dock.browser.search')}
        aria-label={t('bim.dock.browser.search')}
        aria-controls="bim-pb-tree"
        aria-activedescendant={activeId}
        onChange={event => {
          setQuery(event.currentTarget.value);
          setActiveKey(null);
        }}
        onKeyDown={onSearchKeyDown}
      />
      {documentLabel === null ? (
        <p className="bim-dock__hint">{t('bim.dock.browser.no_document')}</p>
      ) : null}
      {searching ? (
        <p className="bim-dock__visually-hidden" role="status" aria-live="polite">
          {t('bim.dock.browser.search_results', { count: rows.length })}
        </p>
      ) : null}
      <div
        id="bim-pb-panel"
        className="bim-dock__panel"
        role="tabpanel"
        aria-labelledby={`bim-pb-tab-${tab}`}
      >
        <div
          id="bim-pb-tree"
          ref={treeRef}
          className="bim-dock__tree"
          role="tree"
          aria-label={t('bim.panel.project_browser')}
          aria-activedescendant={activeId}
          tabIndex={0}
          style={treeStyle}
          onKeyDown={onTreeKeyDown}
          onContextMenu={openBlankMenu}
        >
          {searching && visible.length === 0 ? (
            <p className="bim-dock__empty">{t('bim.dock.browser.no_match')}</p>
          ) : null}
          {selectError !== '' ? (
            <p className="bim-dock__hint bim-dock__error" role="alert">{selectError}</p>
          ) : null}
          {visible.map(section => (
            <BrowserSectionView
              key={section.key}
              section={section}
              open={browserSectionOpen(section.key, collapsedSections, searching)}
              searching={searching}
              query={query}
              activeKey={activeKey}
              rowIds={rowIds}
              expanded={expandedNodes}
              onToggleSection={toggleSection}
              onToggleNode={toggleNode}
              onActivate={activate}
              onMenuSection={openSectionMenu}
              onMenuNode={openNodeMenu}
            />
          ))}
        </div>
      </div>
      {menu === null ? null : (
        <div
          ref={menuRef}
          className="bim-dock__menu"
          role="menu"
          aria-label={t('bim.dock.browser.menu')}
          style={{ left: `${menu.x}px`, top: `${menu.y}px` }}
          onContextMenu={event => event.preventDefault()}
        >
          {menuItems.map(item => (
            <Fragment key={item.id}>
              {item.startsGroup ? <div className="bim-dock__menu-sep" role="separator" /> : null}
              <button
                type="button"
                role="menuitem"
                className="bim-dock__menu-item"
                disabled={item.disabled}
                onClick={() => applyMenuCommand(item.id)}
              >
                {t(item.labelKey)}
              </button>
            </Fragment>
          ))}
        </div>
      )}
    </div>
  );
}
