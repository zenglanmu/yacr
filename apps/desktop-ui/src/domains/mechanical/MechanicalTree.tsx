// The FeatureManager design tree body.
//
// Split out of `DomainTray.tsx` so that file stays under the repository's
// 1000-line code gate. It reads the host's `cad_mechanical_tree` projection —
// never the drawing itself — and adds only presentation (root node, folders,
// icons, row selection through the shared `cad_select_entities` seam).
//
// A feature row is `applied` when the part really ran the operation and
// `schema_only` when only a parametric definition exists (no evaluator). The
// order/distance toolbar rebuilds one applied EXTRUDE through `FEATUREEDIT`; it
// never fabricates a feature or a value.
import React, { useEffect, useRef, useState } from 'react';
import { Icon } from '../../icons.tsx';
import type { IconName } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import type { Translator } from '../../i18n.ts';
import { mateKindKey } from '../assembly/mate-kind.ts';
import { invoke } from '../../host/invoke.ts';
import {
  bodyKindKey,
  featureOperationKey,
  mechanicalStatusKey,
  readMechanicalTree,
} from '../mechanical/tree.ts';
import type { MechanicalRow, MechanicalTreeAnswer } from '../mechanical/tree.ts';
import type { ContextMenuItem } from '../../commands/context-menu.ts';
import { ContextMenu } from '../../components/ContextMenu.tsx';
import { buildFeatureMenu, FEATURE_MENU_ITEMS, featureMenuCommand } from './feature-menu.ts';
import { MechanicalTreeToolbars } from './MechanicalTreeToolbars.tsx';
import { filterMechanicalRows } from './tree-filter.ts';
import { documentBasename } from './selection-breadcrumb.ts';
import { beginFeatureEdit } from './feature-edit-store.ts';
import {
  rollbackBarAfter,
  rollbackBarCommand,
  rollbackBarVisibleIndex,
} from './rollback-bar.ts';
import type { RollbackDirection } from './rollback-bar.ts';
import './mechanical-manager.css';

type TreeState =
  | { readonly phase: 'ready'; readonly tree: MechanicalTreeAnswer | null; readonly reason: '' }
  | { readonly phase: 'loading'; readonly tree: MechanicalTreeAnswer | null; readonly reason: '' }
  | { readonly phase: 'error'; readonly tree: MechanicalTreeAnswer | null; readonly reason: string };

function featureIcon(token: string): IconName {
  switch (token) {
    case 'extrude': return 'pushPull';
    case 'revolve': return 'rotate';
    case 'loft': return 'polyline';
    case 'sweep': return 'spline';
    case 'boolean_union':
    case 'boolean_subtract':
    case 'boolean_intersect': return 'dot';
    case 'fillet': return 'fillet';
    case 'shell': return 'offset';
    case 'hole': return 'circle';
    case 'pattern': return 'arrayrect';
    default: return 'view';
  }
}

function valueText(row: MechanicalRow): string {
  if (row.value !== null) return row.value.toFixed(2);
  return row.parameters > 0 ? String(row.parameters) : '';
}

/** The same display name the row renders, used only for filter matching. */
function rowFilterLabel(row: MechanicalRow, t: Translator): string {
  switch (row.kind) {
    case 'component':
      return row.token === 'component' ? t('assembly.tree.component') : row.token;
    case 'mate': {
      const key = mateKindKey(row.token);
      return key === null ? row.token : t(key);
    }
    case 'sketch':
      return t('mechanical.sketch.node');
    case 'feature': {
      const key = featureOperationKey(row.token);
      return key === null ? row.token : t(key);
    }
    case 'weldment':
      switch (row.token) {
        case 'end_cap': return t('mechanical.weldment.end_cap');
        case 'gusset': return t('mechanical.weldment.gusset');
        case 'weld_bead': return t('mechanical.weldment.weld_bead');
        case 'end_trim': return t('mechanical.weldment.end_trim');
        case 'weld_symbol': return t('mechanical.weldment.weld_symbol');
        default: return t('mechanical.weldment.structural_member');
      }
    case 'cutlist':
      return row.token;
    case 'body': {
      const key = bodyKindKey(row.token);
      return key === null ? row.token : t(key);
    }
    default:
      return row.token;
  }
}

export function MechanicalTreeBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const entityCount = shell.status?.entityCount ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
  const [nonce, setNonce] = useState(0);
  const [query, setQuery] = useState('');
  const [editError, setEditError] = useState('');
  const [editOrder, setEditOrder] = useState('0');
  const [editValue, setEditValue] = useState('');
  const [selectError, setSelectError] = useState('');
  const [rollbackBusy, setRollbackBusy] = useState(false);
  const [toolsOpen, setToolsOpen] = useState(false);
  const [state, setState] = useState<TreeState>({ phase: 'ready', tree: null, reason: '' });
  const [menu, setMenu] = useState<{ row: MechanicalRow; x: number; y: number } | null>(null);
  const editOrderRef = useRef<HTMLInputElement | null>(null);
  const labelRef = useRef<string | null>(null);
  const rollbackBusyRef = useRef(false);

  useEffect(() => {
    const sameDocument = labelRef.current === documentLabel;
    labelRef.current = documentLabel;
    if (documentLabel === null) {
      setState({ phase: 'ready', tree: null, reason: '' });
      return undefined;
    }
    let live = true;
    setState(previous => ({
      phase: 'loading',
      tree: sameDocument ? previous.tree : null,
      reason: '',
    }));
    readMechanicalTree(invoke).then(tree => {
      if (live) setState({ phase: 'ready', tree, reason: '' });
    }).catch((reason: unknown) => {
      if (!live) return;
      setState(previous => ({
        phase: 'error',
        tree: previous.tree,
        reason: reason instanceof Error ? reason.message : String(reason),
      }));
    });
    return () => { live = false; };
  }, [documentLabel, entityCount, commandCount, nonce]);

  useEffect(() => {
    // The filter is a view of the open document's tree; switching documents
    // starts from the unfiltered list again.
    setQuery('');
  }, [documentLabel]);

  const rows = state.tree?.rows ?? [];
  const filteredRows = filterMechanicalRows(rows, query, row => rowFilterLabel(row, t));
  const components = filteredRows.filter(row => row.kind === 'component');
  const mates = filteredRows.filter(row => row.kind === 'mate');
  const sketches = filteredRows.filter(row => row.kind === 'sketch');
  const allFeatures = rows.filter(row => row.kind === 'feature');
  const features = filteredRows.filter(row => row.kind === 'feature');
  const weldments = filteredRows.filter(row => row.kind === 'weldment');
  const cutlists = filteredRows.filter(row => row.kind === 'cutlist');
  const bodies = filteredRows.filter(row => row.kind === 'body');
  // The bar position and every move command come from the complete feature
  // list, never from the filtered subset. A filter that hides a feature also
  // hides the bar, since its insertion point can no longer be shown safely; a
  // truncated page cannot prove the insertion point either.
  const rollbackAfter = state.tree?.truncated === true ? null : rollbackBarAfter(allFeatures);
  const rollbackIndex = rollbackAfter === null
    ? null
    : rollbackBarVisibleIndex(allFeatures, features, rollbackAfter);

  const selectRow = async (ids: readonly number[]) => {
    if (ids.length === 0) return;
    setSelectError('');
    try {
      const answer = await invoke('cad_select_entities', { entityIds: [...ids] });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(t('mechanical.tree.select_failed'));
      }
    } catch (reason: unknown) {
      setSelectError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  const loadFeatureIntoEdit = (row: MechanicalRow) => {
    const order = row.order;
    if (documentLabel === null) return;
    if (typeof order !== 'number' || !Number.isSafeInteger(order) || order < 0) return;
    const labelKey = featureOperationKey(row.token);
    // The edit begins in the PropertyManager (the store switches the manager
    // strip); the old numeric toolbar stays available for its manual strips.
    beginFeatureEdit({
      document: documentLabel,
      order,
      value: row.value,
      label: labelKey === null ? row.token : t(labelKey),
    });
  };

  const runFeatureMenu = async (item: ContextMenuItem) => {
    const target = menu;
    // The menu closes in every case before the dispatch: a refusal must not
    // leave a live shortcut menu over the tree.
    setMenu(null);
    if (target === null) return;
    // `feature.edit` is chrome-local: begin the PropertyManager edit and let
    // the user confirm there. It never dispatches a command of its own.
    if (item.id === FEATURE_MENU_ITEMS.edit) {
      loadFeatureIntoEdit(target.row);
      return;
    }
    const command = featureMenuCommand(item.id, target.row);
    if (command === null) return;
    setEditError('');
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(command);
      }
      setNonce(current => current + 1);
    } catch (reason: unknown) {
      setEditError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  const moveRollbackBar = async (direction: RollbackDirection) => {
    if (rollbackBusyRef.current) return;
    if (rollbackAfter === null) return;
    const command = rollbackBarCommand(allFeatures, rollbackAfter, direction);
    if (command === null) return;
    rollbackBusyRef.current = true;
    setRollbackBusy(true);
    setEditError('');
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(command);
      }
      setNonce(current => current + 1);
    } catch (reason: unknown) {
      setEditError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      rollbackBusyRef.current = false;
      setRollbackBusy(false);
    }
  };

  const rollbackBar = rollbackAfter === null || rollbackIndex === null ? null : (
    <li
      className="sw-tree__rollback"
      role="separator"
      aria-orientation="horizontal"
      aria-label={t('mechanical.tree.rollback_bar')}
      aria-valuemin={1}
      aria-valuemax={allFeatures.length}
      aria-valuenow={rollbackAfter}
      aria-busy={rollbackBusy}
      tabIndex={0}
      title={t('mechanical.tree.rollback_bar')}
      onMouseDown={event => event.currentTarget.focus()}
      onKeyDown={event => {
        if (event.key !== 'ArrowUp' && event.key !== 'ArrowDown') return;
        event.preventDefault();
        event.stopPropagation();
        void moveRollbackBar(event.key === 'ArrowUp' ? 'up' : 'down');
      }}
    />
  );

  return (
    <div className="mechanical-tree">
      <div className="sw-tree__filter" role="search">
        <Icon name="filter" size={12} />
        <input
          type="text"
          className="sw-tree__filter-input"
          value={query}
          placeholder={t('mechanical.tree.filter_placeholder')}
          aria-label={t('mechanical.tree.filter_label')}
          onChange={event => setQuery(event.currentTarget.value)}
          onKeyDown={event => {
            if (event.key === 'Escape') {
              event.preventDefault();
              setQuery('');
            }
          }}
        />
        <button
          type="button"
          className="sw-tree__filter-clear"
          disabled={query === ''}
          title={t('mechanical.tree.filter_clear')}
          aria-label={t('mechanical.tree.filter_clear')}
          onClick={() => setQuery('')}
        >
          <Icon name="close" size={11} />
        </button>
      </div>
      <div className="sw-tree__toolbar">
        <button
          type="button"
          className="sw-tree__refresh"
          title={t('mechanical.tree.refresh')}
          aria-label={t('mechanical.tree.refresh')}
          onClick={() => setNonce(value => value + 1)}
        >
          <Icon name="refresh" size={13} />
        </button>
        <span className="sw-tree__count">
          {t('mechanical.tree.truncated', { shown: filteredRows.length, total: state.tree?.total ?? rows.length })}
        </span>
      </div>
      <details
        className="sw-tree__tools"
        open={toolsOpen}
        onToggle={event => setToolsOpen(event.currentTarget.open)}
      >
        <summary className="sw-tree__tools-summary">{t('mechanical.tree.tools')}</summary>
        <div className="sw-tree__tools-body">
          <MechanicalTreeToolbars
            onEditError={setEditError}
            onChanged={() => setNonce(current => current + 1)}
            editOrder={editOrder}
            editValue={editValue}
            onEditOrder={setEditOrder}
            onEditValue={setEditValue}
            editOrderRef={editOrderRef}
          />
        </div>
      </details>
      {state.phase === 'error' ? (
        <p className="concept-panel__hint" role="alert">
          {t('mechanical.tree.error', { reason: state.reason })}
        </p>
      ) : null}
      {editError !== '' ? <p className="concept-panel__hint" role="alert">{editError}</p> : null}
      {selectError !== '' ? <p className="concept-panel__hint" role="alert">{selectError}</p> : null}
      {documentLabel === null ? (
        <p className="concept-panel__hint">{t('mechanical.tree.empty')}</p>
      ) : (
        <ul className="sw-tree">
          <li className="sw-tree__folder sw-tree__root" title={documentLabel}>
            <Icon name="app" size={13} />
            <span className="sw-tree__name">{documentBasename(documentLabel) ?? documentLabel}</span>
          </li>
          {components.map(row => (
            <li
              key={`component:${row.id}`}
              className="sw-tree__row"
              role="button"
              tabIndex={0}
              onClick={() => void selectRow([row.id])}
              onKeyDown={event => {
                if (event.key === 'Enter' || event.key === ' ') {
                  event.preventDefault();
                  void selectRow([row.id]);
                }
              }}
            >
              <Icon name="copy" size={13} />
              <span className="sw-tree__name">
                {row.token === 'component' ? t('assembly.tree.component') : row.token}
              </span>
              <span className="sw-tree__meta">#{row.id}</span>
            </li>
          ))}
          {mates.length > 0 ? (
            <li className="sw-tree__folder">
              <Icon name="open" size={13} />
              <span className="sw-tree__name">{t('assembly.tree.mates')}</span>
              <span className="sw-tree__meta">{mates.length}</span>
            </li>
          ) : null}
          {mates.map(row => (
            <li
              key={`mate:${row.id}`}
              className="sw-tree__row"
              role="button"
              tabIndex={0}
              title={t('assembly.tree.mate_meta', { count: row.inputs })}
              onClick={() => void selectRow(row.members)}
              onKeyDown={event => {
                if (event.key === 'Enter' || event.key === ' ') {
                  event.preventDefault();
                  void selectRow(row.members);
                }
              }}
            >
              <Icon name="align" size={13} />
              <span className="sw-tree__name">
                {mateKindKey(row.token) ? t(mateKindKey(row.token) as string) : row.token}
              </span>
              <span className="sw-tree__meta">{row.inputs}</span>
            </li>
          ))}
          {sketches.map(row => (
            <li
              key={`sketch:${row.id}`}
              className="sw-tree__row"
              role="button"
              tabIndex={0}
              title={t('mechanical.tree.sketch_meta', { entities: row.inputs, relations: row.parameters })}
              onClick={() => void selectRow(row.members.length > 0 ? row.members : [row.id])}
              onKeyDown={event => {
                if (event.key === 'Enter' || event.key === ' ') {
                  event.preventDefault();
                  void selectRow(row.members.length > 0 ? row.members : [row.id]);
                }
              }}
            >
              <Icon name="polyline" size={13} />
              <span className="sw-tree__name">{t('mechanical.sketch.node')}</span>
              <span className="sw-tree__meta">{row.inputs}</span>
            </li>
          ))}
          {features.length > 0 ? (
            <li className="sw-tree__folder">
              <Icon name="open" size={13} />
              <span className="sw-tree__name">{t('mechanical.panel.feature_base')}</span>
              <span className="sw-tree__meta">{features.length}</span>
            </li>
          ) : null}
          {features.map((row, index) => {
            const labelKey = featureOperationKey(row.token);
            const statusKey = mechanicalStatusKey(row.status);
            return (
              <React.Fragment key={`feature:${row.id}:${row.order ?? 0}`}>
                {index === rollbackIndex ? rollbackBar : null}
                <li
                  className={`sw-tree__row${row.status === 'suppressed' ? ' is-suppressed' : ''}${row.status === 'rolled_back' ? ' is-rolled-back' : ''}`}
                  role="button"
                  tabIndex={0}
                  title={statusKey === null ? row.status : t(statusKey)}
                  onClick={() => void selectRow([row.id])}
                  onDoubleClick={() => loadFeatureIntoEdit(row)}
                  onContextMenu={event => {
                    event.preventDefault();
                    setMenu({ row, x: event.clientX, y: event.clientY });
                  }}
                  onKeyDown={event => {
                    if (event.key === 'Enter' || event.key === ' ') {
                      event.preventDefault();
                      void selectRow([row.id]);
                    }
                  }}
                >
                  <Icon name={featureIcon(row.token)} size={13} />
                  <span className="sw-tree__name">{labelKey === null ? row.token : t(labelKey)}</span>
                  <span className="sw-tree__meta">
                    {valueText(row)}
                    {row.status === 'suppressed' ? ` · ${t('mechanical.status.suppressed')}` : ''}
                    {row.status === 'rolled_back' ? ` · ${t('mechanical.status.rolled_back')}` : ''}
                  </span>
                </li>
              </React.Fragment>
            );
          })}
          {rollbackIndex === features.length ? rollbackBar : null}
          {weldments.length > 0 ? (
            <li className="sw-tree__folder">
              <Icon name="offset" size={13} />
              <span className="sw-tree__name">{t('mechanical.weldment.folder')}</span>
              <span className="sw-tree__meta">{weldments.length}</span>
            </li>
          ) : null}
          {weldments.map(row => (
            <li
              key={`weldment:${row.token}:${row.id}`}
              className="sw-tree__row"
              role="button"
              tabIndex={0}
              title={t('mechanical.weldment.structural_member')}
              onClick={() => void selectRow([row.id])}
              onKeyDown={event => {
                if (event.key === 'Enter' || event.key === ' ') {
                  event.preventDefault();
                  void selectRow([row.id]);
                }
              }}
            >
              <Icon name="offset" size={13} />
              <span className="sw-tree__name">
                {row.token === 'end_cap'
                  ? t('mechanical.weldment.end_cap')
                  : row.token === 'gusset'
                    ? t('mechanical.weldment.gusset')
                    : row.token === 'weld_bead'
                      ? t('mechanical.weldment.weld_bead')
                      : row.token === 'end_trim'
                        ? t('mechanical.weldment.end_trim')
                        : row.token === 'weld_symbol'
                          ? t('mechanical.weldment.weld_symbol')
                          : t('mechanical.weldment.structural_member')}
              </span>
              <span className="sw-tree__meta">{valueText(row)}</span>
            </li>
          ))}
          {cutlists.length > 0 ? (
            <li className="sw-tree__folder">
              <Icon name="grid" size={13} />
              <span className="sw-tree__name">{t('mechanical.weldment.cutlist')}</span>
              <span className="sw-tree__meta">{cutlists.length}</span>
            </li>
          ) : null}
          {cutlists.map(row => (
            <li key={`cutlist:${row.id}`} className="sw-tree__row" title={row.token}>
              <Icon name="grid" size={13} />
              <span className="sw-tree__name">{row.token}</span>
              <span className="sw-tree__meta">
                {t('mechanical.weldment.cutlist_row', {
                  qty: String(row.inputs),
                  length: row.value === null ? '' : row.value.toFixed(2),
                })}
              </span>
            </li>
          ))}
          {bodies.length > 0 ? (
            <li className="sw-tree__folder">
              <Icon name="open" size={13} />
              <span className="sw-tree__name">{t('mechanical.panel.body_folder')}</span>
              <span className="sw-tree__meta">{bodies.length}</span>
            </li>
          ) : null}
          {bodies.map(row => {
            const kindKey = bodyKindKey(row.token);
            const statusKey = mechanicalStatusKey(row.status);
            return (
              <li
                key={`body:${row.id}`}
                className="sw-tree__row"
                role="button"
                tabIndex={0}
                title={statusKey === null ? row.status : t(statusKey)}
                onClick={() => void selectRow([row.id])}
                onKeyDown={event => {
                  if (event.key === 'Enter' || event.key === ' ') {
                    event.preventDefault();
                    void selectRow([row.id]);
                  }
                }}
              >
                <Icon name="view" size={13} />
                <span className="sw-tree__name">{kindKey === null ? row.token : t(kindKey)}</span>
                <span className="sw-tree__meta">#{row.id}</span>
              </li>
            );
          })}
        </ul>
      )}
      {state.phase === 'loading' ? (
        <p className="concept-panel__hint">{t('mechanical.tree.loading')}</p>
      ) : null}
      {state.phase === 'ready' && documentLabel !== null && rows.length === 0 ? (
        <p className="concept-panel__hint">{t('mechanical.tree.no_rows')}</p>
      ) : null}
      {state.phase === 'ready' && documentLabel !== null && rows.length > 0 && filteredRows.length === 0 ? (
        <p className="sw-tree__empty">{t('mechanical.tree.filter_no_match')}</p>
      ) : null}
      {menu !== null ? (
        <ContextMenu
          menu={buildFeatureMenu(menu.row)}
          anchor={{ x: menu.x, y: menu.y }}
          onRun={item => { void runFeatureMenu(item); }}
          onDismiss={() => setMenu(null)}
        />
      ) : null}
    </div>
  );
}
