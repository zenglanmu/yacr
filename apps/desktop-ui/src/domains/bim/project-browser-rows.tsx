// Rows and root groups of the BIM Project Browser single tree.
//
// Split out of `project-browser.tsx` (moved below the 500-line gate) so the
// palette body keeps the interaction state while these components stay pure
// presentation over the model helpers in `project-browser-model.ts`. Every
// treeitem gets its DOM id from the flattened visible-row list so
// `aria-activedescendant` always names the row the keyboard currently
// highlights. A root group is a treeitem whose nested `<ul role="group">`
// holds its item rows; the item rows indent under it one level per hierarchy
// step.
import type { MouseEvent as ReactMouseEvent } from 'react';
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import type { IconName } from '../../icons.tsx';
import type { Translator } from '../../i18n.ts';
import { browserNodeLabel, browserSectionCount } from './dock-model.ts';
import type { BrowserNode, BrowserNodeKind, BrowserSection } from './dock-model.ts';
import {
  browserFilterButtons,
  browserNodeIsActionable,
  browserNodeOpen,
  splitBrowserHighlight,
} from './project-browser-model.ts';
import type { BrowserFilter } from './project-browser-model.ts';

function sectionIcon(key: string): IconName {
  switch (key) {
    case 'views': return 'view';
    case 'legends': return 'bimColorScheme';
    case 'schedules': return 'properties';
    case 'sheets': return 'drawing';
    case 'families': return 'layers';
    case 'groups': return 'bim';
    case 'links': return 'bimLinkIfc';
    default: return 'dot';
  }
}

function nodeIcon(kind: BrowserNodeKind): IconName {
  switch (kind) {
    case 'model': return 'view';
    case 'view': return 'view';
    case 'layout': return 'drawing';
    case 'family': return 'layers';
    case 'group': return 'bim';
    case 'member': return 'dot';
    case 'link': return 'bimLinkIfc';
    case 'schedule': return 'properties';
    case 'source': return 'reference';
    default: return 'dot';
  }
}

function nodeMeta(node: BrowserNode, t: Translator): string {
  if (!node.metaKey) return '';
  return t(node.metaKey, node.metaCount === undefined ? undefined : { count: node.metaCount });
}

/** Split a label into plain text and highlighted match runs. */
function HighlightLabel({ text, query }: { readonly text: string; readonly query: string }) {
  const parts = splitBrowserHighlight(text, query);
  return (
    <>
      {parts.map((part, index) => part.match
        ? <mark key={index} className="bim-dock__match">{part.text}</mark>
        : <span key={index}>{part.text}</span>)}
    </>
  );
}

export interface BrowserFilterBarProps {
  readonly filter: BrowserFilter;
  readonly onSelect: (filter: BrowserFilter) => void;
}

/**
 * The 2025.2-style top icon filter row above the tree.
 *
 * One button per root group plus All, in canonical order. Each button reuses
 * the group title key (or the dock's existing All label) as its accessible
 * name and title, exposes the single active state with `aria-pressed`, and
 * reports clicks to the body, which owns the toggle-back-to-All rule.
 */
export function BrowserFilterBar({ filter, onSelect }: BrowserFilterBarProps) {
  const { t } = useI18n();
  return (
    <div
      className="bim-dock__filters"
      role="toolbar"
      aria-label={t('bim.panel.project_browser')}
    >
      {browserFilterButtons.map(button => {
        const active = filter === button.filter;
        const label = t(button.labelKey);
        return (
          <button
            key={button.filter}
            type="button"
            className={['bim-dock__filter-button', active ? 'is-active' : ''].filter(Boolean).join(' ')}
            aria-pressed={active}
            aria-label={label}
            title={label}
            onClick={() => onSelect(button.filter)}
          >
            <Icon name={button.icon} size={14} />
          </button>
        );
      })}
    </div>
  );
}

export interface NodeRowProps {
  readonly node: BrowserNode;
  readonly depth: number;
  readonly expanded: ReadonlySet<string>;
  readonly searching: boolean;
  readonly query: string;
  readonly activeKey: string | null;
  readonly rowIds: ReadonlyMap<string, string>;
  readonly onToggle: (key: string) => void;
  readonly onActivate: (node: BrowserNode) => void;
  readonly onMenu: (event: ReactMouseEvent, node: BrowserNode) => void;
}

export function BrowserNodeRow({
  node,
  depth,
  expanded,
  searching,
  query,
  activeKey,
  rowIds,
  onToggle,
  onActivate,
  onMenu,
}: NodeRowProps) {
  const { t } = useI18n();
  const children = node.children ?? [];
  const hasChildren = children.length > 0;
  const open = browserNodeOpen(node, expanded, searching);
  const label = browserNodeLabel(node, t);
  const meta = nodeMeta(node, t);
  const actionable = browserNodeIsActionable(node);
  const active = activeKey === node.key;
  const toggleLabel = t(open ? 'bim.dock.tree.collapse' : 'bim.dock.tree.expand');
  return (
    <li
      id={rowIds.get(node.key)}
      className={['bim-dock__node-row', active ? 'is-active' : ''].filter(Boolean).join(' ')}
      role="treeitem"
      aria-level={depth + 1}
      aria-expanded={hasChildren ? open : undefined}
      aria-selected={active}
      onContextMenu={event => onMenu(event, node)}
    >
      <div
        className="bim-dock__node-line"
        style={{ paddingInlineStart: `${depth * 16}px` }}
      >
        {hasChildren ? (
          <button
            type="button"
            className="bim-dock__chevron"
            aria-expanded={open}
            aria-label={toggleLabel}
            title={toggleLabel}
            onClick={() => onToggle(node.key)}
          >
            <Icon name={open ? 'chevronDown' : 'chevronRight'} size={12} />
          </button>
        ) : (
          <span className="bim-dock__chevron-gap" aria-hidden="true" />
        )}
        <Icon className="bim-dock__node-icon" name={nodeIcon(node.kind)} size={12} />
        {actionable ? (
          <button
            type="button"
            className="bim-dock__node-name is-action"
            title={label}
            onClick={() => onActivate(node)}
          >
            <HighlightLabel text={label} query={query} />
          </button>
        ) : (
          <span className="bim-dock__node-name" title={label}>
            <HighlightLabel text={label} query={query} />
          </span>
        )}
        {meta ? <span className="bim-dock__node-meta" title={meta}>{meta}</span> : null}
      </div>
      {open ? (
        <ul className="bim-dock__list" role="group">
          {children.map(child => (
            <BrowserNodeRow
              key={child.key}
              node={child}
              depth={depth + 1}
              expanded={expanded}
              searching={searching}
              query={query}
              activeKey={activeKey}
              rowIds={rowIds}
              onToggle={onToggle}
              onActivate={onActivate}
              onMenu={onMenu}
            />
          ))}
        </ul>
      ) : null}
    </li>
  );
}

export interface SectionViewProps {
  readonly section: BrowserSection;
  readonly open: boolean;
  readonly searching: boolean;
  readonly query: string;
  readonly activeKey: string | null;
  readonly rowIds: ReadonlyMap<string, string>;
  readonly expanded: ReadonlySet<string>;
  readonly onToggleSection: (key: string) => void;
  readonly onToggleNode: (key: string) => void;
  readonly onActivate: (node: BrowserNode) => void;
  readonly onMenuSection: (event: ReactMouseEvent, section: BrowserSection) => void;
  readonly onMenuNode: (event: ReactMouseEvent, node: BrowserNode) => void;
}

export function BrowserSectionView({
  section,
  open,
  searching,
  query,
  activeKey,
  rowIds,
  expanded,
  onToggleSection,
  onToggleNode,
  onActivate,
  onMenuSection,
  onMenuNode,
}: SectionViewProps) {
  const { t } = useI18n();
  const toggleLabel = t(open ? 'bim.dock.tree.collapse' : 'bim.dock.tree.expand');
  const title = t(section.titleKey);
  const active = activeKey === section.key;
  const count = browserSectionCount(section);
  return (
    <li
      id={rowIds.get(section.key)}
      className={['bim-dock__group-row', active ? 'is-active' : ''].filter(Boolean).join(' ')}
      role="treeitem"
      aria-level={1}
      aria-expanded={open}
      aria-selected={active}
      onContextMenu={event => onMenuSection(event, section)}
    >
      <div className="bim-dock__group-line">
        <button
          type="button"
          className="bim-dock__chevron"
          aria-expanded={open}
          aria-label={toggleLabel}
          title={toggleLabel}
          onClick={() => onToggleSection(section.key)}
        >
          <Icon name={open ? 'chevronDown' : 'chevronRight'} size={12} />
        </button>
        <Icon className="bim-dock__group-icon" name={sectionIcon(section.key)} size={13} />
        <button
          type="button"
          className="bim-dock__group-name"
          title={title}
          onClick={() => onToggleSection(section.key)}
        >
          {title}
        </button>
        <span className="bim-dock__group-count">{count}</span>
      </div>
      {open ? (
        section.nodes.length === 0 ? (
          <p className="bim-dock__empty">{t(section.emptyKey)}</p>
        ) : (
          <ul className="bim-dock__list" role="group">
            {section.nodes.map(node => (
              <BrowserNodeRow
                key={node.key}
                node={node}
                depth={1}
                expanded={expanded}
                searching={searching}
                query={query}
                activeKey={activeKey}
                rowIds={rowIds}
                onToggle={onToggleNode}
                onActivate={onActivate}
                onMenu={onMenuNode}
              />
            ))}
          </ul>
        )
      ) : null}
    </li>
  );
}

export { nodeIcon, nodeMeta, sectionIcon };
