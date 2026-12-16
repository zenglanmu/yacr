// The BIM application domain's left dock: Revit's two stacked palettes
// (Properties and Project Browser) above the profile's remaining tray panels.
//
// The dock is presentation only. Properties reads the host's real
// `cad_status.selection` rows (grouped by `row.group`), and the Project Browser
// is built from the host's own layout/block/group/reference/family blocks. A tree
// row may send `cad_select_entities` only when the host reported an exact entity
// id (the group member leaves), or through the imported-type query helper (the
// family type children); every other row is informational. The schedule leaf
// opens the live component schedule panel (the same `cad_bim_query` answer),
// never an invented table.
//
// The two palettes own their title bars and collapse chevrons. Expand/collapse
// state and the browser search are chrome-local `useState`; no geometry, no
// document state and no second data source is created here.
import { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import type { ReactNode } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import type { IconName } from '../../icons.tsx';
import type { Translator } from '../../i18n.ts';
import { invoke } from '../../host/invoke.ts';
import { selectBimEntities } from '../../bim/selection.ts';
import { selectBimFamilyType } from '../../bim/family-select.ts';
import { familySelectErrorText } from './family-model.ts';
import { clearFocusedTrayPanel, domainStoreSnapshot, focusTrayPanel, subscribeDomainStore, toggleTray } from '../store.ts';
import { BIM_ACTION } from '../../ribbon/bim-panel.ts';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';
import { propertyGroupLabel, propertyRowLabel } from '../../properties/property-labels.ts';
import type { CadSelection } from '../../cad/cad-status.ts';
import type { TrayPanel } from '../ui/slots.ts';
import {
  EMPTY_VALUE,
  browserNodeLabel,
  buildBrowserTree,
  filterBrowserTree,
  groupSelectionRows,
  selectionValue,
} from './dock-model.ts';
import type {
  BrowserHostStatus,
  BrowserNode,
  BrowserNodeKind,
  BrowserSection,
} from './dock-model.ts';
import './dock.css';

function sectionIcon(key: string): IconName {
  switch (key) {
    case 'views': return 'view';
    case 'sheets': return 'drawing';
    case 'families': return 'layers';
    case 'groups': return 'bim';
    case 'links': return 'open';
    case 'schedules': return 'properties';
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
    case 'link': return 'open';
    case 'schedule': return 'properties';
    case 'source': return 'reference';
    default: return 'dot';
  }
}

function nodeMeta(node: BrowserNode, t: Translator): string {
  if (!node.metaKey) return '';
  return t(node.metaKey, node.metaCount === undefined ? undefined : { count: node.metaCount });
}

/**
 * The Type Selector row: a disabled field that shows the selected element's
 * `bim_type` row when the host reported one, otherwise the pending placeholder.
 * Switching a selected element's type is not implemented.
 */
function TypeSelector({ typeValue }: { readonly typeValue: string | null }) {
  const { t } = useI18n();
  const pending = t('bim.dock.properties.type_selector_pending');
  return (
    <div className="bim-dock__type">
      <label className="bim-dock__caption" htmlFor="bim-dock-type-selector">
        {t('bim.dock.properties.type_selector')}
      </label>
      <input
        id="bim-dock-type-selector"
        className="bim-dock__type-field"
        type="text"
        value={typeValue ?? t('bim.dock.properties.type_selector_value')}
        readOnly
        disabled
        title={pending}
        aria-label={t('bim.dock.properties.type_selector')}
        aria-describedby="bim-dock-type-pending"
      />
      <p className="bim-dock__hint" id="bim-dock-type-pending">{pending}</p>
    </div>
  );
}

/**
 * The Properties palette body.
 *
 * `cad_status.selection` is the only property source. Rows keep the host's own
 * `group`/`key`/`value` metadata; the browser labels them through the shared
 * property catalog. Imported family types are listed in the Families panel; the
 * Type Selector shows the selected element's reported `bim_type` value read-only
 * and the "Type Properties" lane stays an explicit pending sentence.
 */
export function BimPropertiesBody() {
  const { t } = useI18n();
  const shell = useShell();
  const selection = (shell.status?.selection ?? null) as CadSelection | null;
  const empty = selection === null || selection.empty || selection.count === 0;
  const groups = empty ? [] : groupSelectionRows(selection.rows);
  const typeRow = empty ? undefined : selection.rows.find(row => row.key === 'bim_type');
  const typeValue = typeRow !== undefined
    && !typeRow.mixed
    && typeof typeRow.value === 'string'
    && typeRow.value.trim() !== ''
    ? typeRow.value
    : null;
  return (
    <div className="bim-dock__properties">
      <TypeSelector typeValue={typeValue} />

      <h4 className="bim-dock__section-title">{t('bim.dock.properties.instance')}</h4>
      {empty ? (
        <p className="bim-dock__hint">{t('bim.dock.properties.no_selection')}</p>
      ) : (
        <>
          <p className="bim-dock__hint">
            {t('bim.dock.properties.count', { count: selection.count })}
          </p>
          {groups.length === 0 ? (
            <p className="bim-dock__hint">{t('bim.dock.properties.no_rows')}</p>
          ) : groups.map(group => (
            <section className="bim-dock__group" key={group.group}>
              <div className="bim-dock__group-title">{propertyGroupLabel(t, group.group)}</div>
              <ul className="bim-dock__rows">
                {group.rows.map(row => {
                  const value = selectionValue(row);
                  return (
                    <li className="bim-dock__row" key={row.key}>
                      <span className="bim-dock__row-label">{propertyRowLabel(t, row.key)}</span>
                      <span
                        className={[
                          'bim-dock__row-value',
                          value === EMPTY_VALUE ? 'is-empty' : '',
                        ].filter(Boolean).join(' ')}
                        title={row.mixed ? t('bim.dock.properties.mixed') : (row.value ?? undefined)}
                      >
                        {value}
                      </span>
                    </li>
                  );
                })}
              </ul>
            </section>
          ))}
        </>
      )}

      <h4 className="bim-dock__section-title">{t('bim.dock.properties.type')}</h4>
      <p className="bim-dock__pending" role="status">{t('bim.dock.properties.type_pending')}</p>

      <button
        type="button"
        className="bim-dock__action"
        onClick={() => shell.runAction(SHELL_ACTIONS.properties)}
      >
        {t('bim.dock.properties.open')}
      </button>
    </div>
  );
}

interface NodeRowProps {
  readonly node: BrowserNode;
  readonly depth: number;
  readonly expanded: ReadonlySet<string>;
  readonly searching: boolean;
  readonly onToggle: (key: string) => void;
  readonly onActivate: (node: BrowserNode) => void;
}

function BrowserNodeRow({ node, depth, expanded, searching, onToggle, onActivate }: NodeRowProps) {
  const { t } = useI18n();
  const children = node.children ?? [];
  const hasChildren = children.length > 0;
  const open = hasChildren && (searching || expanded.has(node.key));
  const label = browserNodeLabel(node, t);
  const meta = nodeMeta(node, t);
  const actionable = node.command !== undefined
    || node.action !== undefined
    || (node.entityIds?.length ?? 0) > 0;
  const toggleLabel = t(open ? 'bim.dock.tree.collapse' : 'bim.dock.tree.expand');
  return (
    <li className="bim-dock__node">
      <div className="bim-dock__node-row" style={{ paddingInlineStart: `${depth * 12}px` }}>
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
            onClick={() => onActivate(node)}
          >
            {label}
          </button>
        ) : (
          <span className="bim-dock__node-name">{label}</span>
        )}
        {meta ? <span className="bim-dock__node-meta">{meta}</span> : null}
      </div>
      {open ? (
        <ul className="bim-dock__list">
          {children.map(child => (
            <BrowserNodeRow
              key={child.key}
              node={child}
              depth={depth + 1}
              expanded={expanded}
              searching={searching}
              onToggle={onToggle}
              onActivate={onActivate}
            />
          ))}
        </ul>
      ) : null}
    </li>
  );
}

interface SectionViewProps {
  readonly section: BrowserSection;
  readonly open: boolean;
  readonly searching: boolean;
  readonly expanded: ReadonlySet<string>;
  readonly onToggleSection: (key: string) => void;
  readonly onToggleNode: (key: string) => void;
  readonly onActivate: (node: BrowserNode) => void;
}

function BrowserSectionView({
  section,
  open,
  searching,
  expanded,
  onToggleSection,
  onToggleNode,
  onActivate,
}: SectionViewProps) {
  const { t } = useI18n();
  const toggleLabel = t(open ? 'bim.dock.tree.collapse' : 'bim.dock.tree.expand');
  return (
    <div className="bim-dock__section">
      <button
        type="button"
        className="bim-dock__section-head"
        aria-expanded={open}
        onClick={() => onToggleSection(section.key)}
      >
        <Icon name={open ? 'chevronDown' : 'chevronRight'} size={12} />
        <Icon className="bim-dock__section-icon" name={sectionIcon(section.key)} size={13} />
        <span className="bim-dock__section-label">{t(section.titleKey)}</span>
        <span className="bim-dock__section-count">{section.nodes.length}</span>
        <span className="bim-dock__visually-hidden">{toggleLabel}</span>
      </button>
      {open ? (
        section.nodes.length === 0 ? (
          <p className="bim-dock__empty">{t(section.emptyKey)}</p>
        ) : (
          <ul className="bim-dock__list">
            {section.nodes.map(node => (
              <BrowserNodeRow
                key={node.key}
                node={node}
                depth={0}
                expanded={expanded}
                searching={searching}
                onToggle={onToggleNode}
                onActivate={onActivate}
              />
            ))}
          </ul>
        )
      ) : null}
    </div>
  );
}

/**
 * The Project Browser palette body.
 *
 * Search and expansion are local. The tree is rebuilt from `cad_status` on every
 * render (pure, cheap) and filtered through `filterBrowserTree`. A group member
 * row carries exact entity ids and selects them through `cad_select_entities`;
 * the schedule leaf opens the BIM browse panel. Rows without either stay
 * informational — there is no local selected state.
 */
export function BimBrowserBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [query, setQuery] = useState('');
  const [collapsedSections, setCollapsedSections] = useState<ReadonlySet<string>>(
    () => new Set<string>(),
  );
  const [expandedNodes, setExpandedNodes] = useState<ReadonlySet<string>>(
    () => new Set<string>(),
  );
  const [selectError, setSelectError] = useState('');

  const documentLabel = shell.status?.documentLabel ?? null;
  const sections = buildBrowserTree(shell.status as BrowserHostStatus | null);
  const searching = query.trim() !== '';
  const visible = filterBrowserTree(sections, query, t);
  const anyRows = sections.some(section => section.nodes.length > 0);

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

  return (
    <div className="bim-dock__browser">
      <input
        type="search"
        className="bim-dock__search"
        value={query}
        placeholder={t('bim.dock.browser.search')}
        aria-label={t('bim.dock.browser.search')}
        onChange={event => setQuery(event.currentTarget.value)}
      />
      {documentLabel === null ? (
        <p className="bim-dock__hint">{t('bim.dock.browser.no_document')}</p>
      ) : null}
      {searching && anyRows && visible.length === 0 ? (
        <p className="bim-dock__empty">{t('bim.dock.browser.no_match')}</p>
      ) : null}
      {selectError !== '' ? (
        <p className="bim-dock__hint bim-dock__error" role="alert">{selectError}</p>
      ) : null}
      {visible.map(section => (
        <BrowserSectionView
          key={section.key}
          section={section}
          open={searching || !collapsedSections.has(section.key)}
          searching={searching}
          expanded={expandedNodes}
          onToggleSection={toggleSection}
          onToggleNode={toggleNode}
          onActivate={activate}
        />
      ))}
    </div>
  );
}

/** One collapsible palette with a real title bar and chevron. */
function Palette({
  id,
  titleKey,
  open,
  onToggle,
  onClose,
  children,
}: {
  readonly id: string;
  readonly titleKey: string;
  readonly open: boolean;
  readonly onToggle: (id: string) => void;
  /** The dock-level hide control; only the first palette carries it. */
  readonly onClose?: () => void;
  readonly children: ReactNode;
}) {
  const { t } = useI18n();
  const toggleLabel = t(open ? 'bim.dock.tree.collapse' : 'bim.dock.tree.expand');
  return (
    <section className="bim-dock__palette" data-open={open ? 'true' : 'false'} aria-label={t(titleKey)}>
      <div className="bim-dock__palette-head">
        <button
          type="button"
          className="bim-dock__palette-toggle"
          aria-expanded={open}
          onClick={() => onToggle(id)}
        >
          <Icon name={open ? 'chevronDown' : 'chevronRight'} size={13} />
          <span className="bim-dock__palette-title">{t(titleKey)}</span>
          <span className="bim-dock__visually-hidden">{toggleLabel}</span>
        </button>
        {onClose === undefined ? null : (
          <button
            type="button"
            className="bim-dock__hide"
            aria-label={t('domain.tray_hide')}
            title={t('domain.tray_hide')}
            onClick={onClose}
          >
            <Icon name="close" size={13} />
          </button>
        )}
      </div>
      {open ? <div className="bim-dock__palette-body">{children}</div> : null}
    </section>
  );
}

/** One remaining tray panel, collapsed by default, rendered by the shared Body. */
function MorePanel({
  panel,
  renderPanel,
}: {
  readonly panel: TrayPanel;
  readonly renderPanel: (panel: TrayPanel) => ReactNode;
}) {
  const { t } = useI18n();
  const [open, setOpen] = useState(false);
  const details = useRef<HTMLDetailsElement>(null);
  const focused = useSyncExternalStore(
    subscribeDomainStore,
    () => domainStoreSnapshot().focusedPanel,
    () => domainStoreSnapshot().focusedPanel,
  );
  // A project-browser leaf can name this panel (`focusTrayPanel`); open it and
  // scroll it into view, then consume the request. The body mounts only when
  // open, so a collapsed schedule does not issue a query on every domain load.
  useEffect(() => {
    if (focused !== panel.id) return;
    setOpen(true);
    details.current?.scrollIntoView({ block: 'nearest' });
    clearFocusedTrayPanel();
  }, [focused, panel.id]);
  return (
    <details
      ref={details}
      className="bim-dock__more-panel"
      open={open}
      onToggle={event => setOpen(event.currentTarget.open)}
    >
      <summary className="bim-dock__more-summary">
        {panel.title ?? t(panel.titleKey)}
      </summary>
      {open ? <div className="bim-dock__more-body">{renderPanel(panel)}</div> : null}
    </details>
  );
}

export interface BimDockProps {
  /** The remaining registered BIM panels (the two palettes are removed). */
  readonly panels: readonly TrayPanel[];
  /** The shared tray-body dispatcher, so this file does not import it back. */
  readonly renderPanel: (panel: TrayPanel) => ReactNode;
}

/**
 * The complete BIM left dock.
 *
 * The Properties and Project Browser palettes fill the dock's top area; the
 * profile's other registered panels (Visibility/Graphics, BIM Browse, Schedules,
 * Instructor) stay available below them, collapsed by default, through the same
 * `Body` renderer the generic tray uses. There are no resize handles: the dock
 * is a flex column, exactly like the generic tray, so the CAD partition rect is
 * unchanged.
 */
export function BimDock({ panels, renderPanel }: BimDockProps) {
  const { t } = useI18n();
  const [collapsed, setCollapsed] = useState<ReadonlySet<string>>(() => new Set<string>());
  const open = (id: string) => !collapsed.has(id);
  const toggle = (id: string) => {
    setCollapsed(previous => {
      const next = new Set(previous);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };
  return (
    <aside className="concept-tray concept-tray--left bim-dock" aria-label={t('domain.tray_label')}>
      <div className="bim-dock__palettes">
        <Palette
          id="properties"
          titleKey="bim.panel.properties"
          open={open('properties')}
          onToggle={toggle}
          onClose={toggleTray}
        >
          <BimPropertiesBody />
        </Palette>
        <Palette
          id="browser"
          titleKey="bim.panel.project_browser"
          open={open('browser')}
          onToggle={toggle}
        >
          <BimBrowserBody />
        </Palette>
      </div>
      {panels.length > 0 ? (
        <div className="bim-dock__more" aria-label={t('domain.tray_label')}>
          {panels.map(panel => (
            <MorePanel key={panel.id} panel={panel} renderPanel={renderPanel} />
          ))}
        </div>
      ) : null}
    </aside>
  );
}
