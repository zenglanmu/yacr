// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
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
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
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
import { treeFeatureToneClass } from './tree-feature-tone.ts';
import { treeRowToneClass } from './tree-row-tone.ts';
import type { ContextMenuItem } from '../../commands/context-menu.ts';
import { ContextMenu } from '../../components/ContextMenu.tsx';
import { buildFeatureMenu, FEATURE_MENU_ITEMS, featureMenuCommand } from './feature-menu.ts';
import { buildRowContextMenu, isRowContextMenuProperties, rowContextMenuCommand } from './row-context-menu.ts';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';
import { MechanicalTreeToolbars } from './MechanicalTreeToolbars.tsx';
import { TreeOptionsMenu } from './TreeOptionsMenu.tsx';
import { FeatureContextToolbar } from './FeatureContextToolbar.tsx';
import { FeatureDeleteConfirmDialog } from './FeatureDeleteConfirmDialog.tsx';
import { featureRowForSelection } from './feature-toolbar.ts';
import type { FeatureToolbarMenuAnchor } from './feature-toolbar.ts';
import { featureDeleteTarget } from './feature-delete-confirm.ts';
import type { FeatureDeleteTarget } from './feature-delete-confirm.ts';
import { featureDeleteCommand } from './feature-ops.ts';
import { filterMechanicalRows } from './tree-filter.ts';
import {
  mechanicalRowKey,
  selectedEntityIds,
  selectedTreeRowKey,
} from './tree-selection.ts';
import { documentBasename } from './selection-breadcrumb.ts';
import { beginFeatureEdit } from './feature-edit-store.ts';
import { subscribeTreeOptions, treeOptionsSnapshot } from './tree-options-store.ts';
import {
  buildRollbackBarMenu,
  rollbackBarAfter,
  rollbackBarMenuCommand,
  rollbackBarMoveCommand,
  rollbackBarTargetAfter,
  rollbackBarVisibleIndex,
} from './rollback-bar.ts';
import type { RollbackDirection } from './rollback-bar.ts';
import './mechanical-manager.css';

type RollbackDrag = {
  readonly pointerId: number;
  readonly startY: number;
  readonly targetAfter: number | null;
  readonly moved: boolean;
};

const ROLLBACK_DRAG_THRESHOLD = 3;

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
  const treeOptions = useSyncExternalStore(subscribeTreeOptions, treeOptionsSnapshot, treeOptionsSnapshot);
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
  const [localSelectedKey, setLocalSelectedKey] = useState<string | null>(null);
  const [menu, setMenu] = useState<{ row: MechanicalRow; x: number; y: number; rowMenu?: boolean } | null>(null);
  const [barMenu, setBarMenu] = useState<{ x: number; y: number } | null>(null);
  const [pendingDelete, setPendingDelete] = useState<FeatureDeleteTarget | null>(null);
  const [deleteBusy, setDeleteBusy] = useState(false);
  const [deleteError, setDeleteError] = useState('');
  const [rollbackDrag, setRollbackDrag] = useState<RollbackDrag | null>(null);
  const editOrderRef = useRef<HTMLInputElement | null>(null);
  const labelRef = useRef<string | null>(null);
  const rollbackBusyRef = useRef(false);
  const deleteBusyRef = useRef(false);
  const rollbackDragRef = useRef<RollbackDrag | null>(null);
  const treeListRef = useRef<HTMLUListElement | null>(null);
  const rowMenuRequestRef = useRef(0);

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
    setLocalSelectedKey(null);
    setPendingDelete(null);
    setDeleteError('');
    // A pending row-menu selection belongs to the previous document; drop it
    // and any open shortcut menu with the document switch.
    rowMenuRequestRef.current += 1;
    setMenu(null);
    setBarMenu(null);
  }, [documentLabel]);

  const selection = shell.status?.selection;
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
  const hostSelectionKey = shell.status?.selectionKey;
  const selectionSignature = typeof hostSelectionKey === 'string' && hostSelectionKey !== ''
    ? hostSelectionKey
    : selectedEntityIds(selection).join(',');
  const selectedKey = selectedTreeRowKey(rows, selection, localSelectedKey);
  // The floating context toolbar is only for a visible selected feature row;
  // `features` is the filtered list, so filtering the row away hides it.
  const selectedFeatureRow = featureRowForSelection(features, selectedKey);

  useEffect(() => {
    // A filter, truncation or document switch can remove the bar mid-drag.
    // Drop the gesture instead of leaving a stale drag/menu over a hidden bar.
    if (rollbackIndex !== null) return;
    rollbackDragRef.current = null;
    setRollbackDrag(null);
    setBarMenu(null);
  }, [rollbackIndex]);

  const lastSelectionRef = useRef(selectionSignature);

  useEffect(() => {
    // A selection change drops a local row choice that no longer shares a
    // target id with the new selection. The selection identity (not a property
    // edit) drives this, so a click's pending async selection never clears the
    // local key before the host reports the new selection.
    if (lastSelectionRef.current === selectionSignature) return;
    lastSelectionRef.current = selectionSignature;
    setLocalSelectedKey(current => (
      current !== null && selectedTreeRowKey(rows, selection, current) === current
        ? current
        : null
    ));
  }, [rows, selection, selectionSignature]);

  useEffect(() => {
    // A removed or reloaded row cannot stay the local selection.
    if (localSelectedKey === null) return;
    if (rows.some(row => mechanicalRowKey(row) === localSelectedKey)) return;
    setLocalSelectedKey(null);
  }, [rows, localSelectedKey]);

  useEffect(() => {
    // Bring the effective selected row into view when the option is enabled.
    // A row hidden by the filter has no node in the list, so nothing is
    // scrolled. This never focuses the row; turning the option off stops the
    // scroll, and turning it on reveals the current selection again.
    if (selectedKey === null) return;
    if (!treeOptions.scrollSelectedIntoView) return;
    const list = treeListRef.current;
    if (list === null) return;
    for (const node of list.querySelectorAll<HTMLElement>('[data-row-key]')) {
      if (node.getAttribute('data-row-key') !== selectedKey) continue;
      if (typeof node.scrollIntoView !== 'function') break;
      node.scrollIntoView({ block: 'nearest' });
      break;
    }
  }, [selectedKey, treeOptions.scrollSelectedIntoView]);

  const rememberRowKey = (target: EventTarget | null) => {
    if (!(target instanceof Element)) return;
    const holder = target.closest('[data-row-key]');
    const key = holder?.getAttribute('data-row-key');
    if (typeof key === 'string' && key !== '') setLocalSelectedKey(key);
  };

  const selectRow = async (ids: readonly number[]): Promise<boolean> => {
    if (ids.length === 0) return false;
    setSelectError('');
    try {
      const answer = await invoke('cad_select_entities', { entityIds: [...ids] });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(t('mechanical.tree.select_failed'));
      }
      return true;
    } catch (reason: unknown) {
      setSelectError(reason instanceof Error ? reason.message : String(reason));
      return false;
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

  const requestFeatureDelete = (row: MechanicalRow) => {
    // Only a usable feature order opens the confirmation. A body row or a
    // malformed order never produces a modal or a command.
    const target = featureDeleteTarget(row);
    if (target === null) return;
    setEditError('');
    setDeleteError('');
    setPendingDelete(target);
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
    if (item.id === FEATURE_MENU_ITEMS.delete) {
      requestFeatureDelete(target.row);
      return;
    }
    await runFeatureCommand(item, target.row);
  };

  // The toolbar's More button opens the very same six-item right-click menu:
  // one `buildFeatureMenu`, one `runFeatureMenu`. It only places the existing
  // menu beside the button and closes the rollback-bar menu; it never
  // dispatches a command itself, and the toolbar hides while the menu is open.
  const openFeatureMenuFromToolbar = (row: MechanicalRow, anchor: FeatureToolbarMenuAnchor) => {
    setBarMenu(null);
    setMenu({ row, x: anchor.x, y: anchor.y });
  };

  const runFeatureCommand = async (item: ContextMenuItem, row: MechanicalRow) => {
    const command = featureMenuCommand(item.id, row);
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

  const closeRowMenu = () => {
    // Invalidate any in-flight selection request before closing: a late answer
    // must not reopen a menu the user already dismissed.
    rowMenuRequestRef.current += 1;
    setMenu(null);
  };

  const openRowMenu = async (row: MechanicalRow, x: number, y: number) => {
    rowMenuRequestRef.current += 1;
    const request = rowMenuRequestRef.current;
    const document = documentLabel;
    // Close the feature/rollback menus at once: only one shortcut menu may be
    // live, and a stale one must not sit over the row while selection runs.
    setMenu(null);
    setBarMenu(null);
    if (!await selectRow([row.id])) return;
    if (rowMenuRequestRef.current !== request) return;
    if (document === null || labelRef.current !== document) return;
    setMenu({ row, x, y, rowMenu: true });
  };

  const runRowMenu = (item: ContextMenuItem) => {
    const target = menu;
    // The properties entry is chrome-local: open the existing palette through
    // the shell action lane. It has no router command and never calls
    // `runCommand`; the host stays authoritative for what the panel shows. A
    // carrier without palettes renders the entry disabled, and a disabled item
    // must neither close the menu nor run the action.
    if (isRowContextMenuProperties(item.id)) {
      if (item.enabled !== true) return;
      closeRowMenu();
      if (target === null || target.rowMenu !== true) return;
      shell.runAction(SHELL_ACTIONS.properties);
      return;
    }
    closeRowMenu();
    if (target === null || target.rowMenu !== true) return;
    const command = rowContextMenuCommand(item.id, target.row, shell.canCommand);
    if (command === null) return;
    shell.runCommand(command);
  };

  const rowContextMenu = (event: React.MouseEvent<HTMLLIElement>, row: MechanicalRow) => {
    event.preventDefault();
    event.stopPropagation();
    void openRowMenu(row, event.clientX, event.clientY);
  };

  const runFeatureToolbarItem = async (item: ContextMenuItem, row: MechanicalRow) => {
    if (item.id === FEATURE_MENU_ITEMS.edit) {
      loadFeatureIntoEdit(row);
      return;
    }
    if (item.id === FEATURE_MENU_ITEMS.delete) {
      requestFeatureDelete(row);
      return;
    }
    await runFeatureCommand(item, row);
  };

  const confirmFeatureDelete = async () => {
    if (deleteBusyRef.current) return;
    const target = pendingDelete;
    if (target === null) return;
    const command = featureDeleteCommand(target.order);
    if (command === null) {
      setPendingDelete(null);
      setDeleteError('');
      return;
    }
    deleteBusyRef.current = true;
    setDeleteBusy(true);
    setDeleteError('');
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(command);
      }
      setPendingDelete(null);
      setNonce(current => current + 1);
    } catch (reason: unknown) {
      setDeleteError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      deleteBusyRef.current = false;
      setDeleteBusy(false);
    }
  };

  const cancelFeatureDelete = () => {
    if (deleteBusyRef.current) return;
    setPendingDelete(null);
    setDeleteError('');
  };

  const dispatchRollbackCommand = async (command: string) => {
    if (rollbackBusyRef.current) return;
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

  const moveRollbackBarTo = async (targetAfter: number) => {
    if (rollbackBusyRef.current) return;
    if (rollbackAfter === null) return;
    const command = rollbackBarMoveCommand(allFeatures, rollbackAfter, targetAfter);
    if (command === null) return;
    await dispatchRollbackCommand(command);
  };

  const rollbackTargetAt = (clientY: number): number | null => {
    if (state.tree?.truncated === true) return null;
    if (rollbackAfter === null || rollbackIndex === null) return null;
    if (features.length !== allFeatures.length) return null;
    const list = treeListRef.current;
    if (list === null) return null;
    const bands: Array<{ readonly top: number; readonly bottom: number }> = [];
    for (let index = 0; index < allFeatures.length; index += 1) {
      const node = list.querySelector(`[data-feature-index="${index}"]`);
      if (node === null) return null;
      const rect = node.getBoundingClientRect();
      bands.push({ top: rect.top, bottom: rect.bottom });
    }
    return rollbackBarTargetAfter(clientY, bands);
  };

  const beginRollbackDrag = (event: React.PointerEvent<HTMLLIElement>) => {
    if (event.button !== 0) return;
    if (rollbackBusyRef.current) return;
    if (rollbackAfter === null) return;
    event.preventDefault();
    event.stopPropagation();
    event.currentTarget.focus();
    event.currentTarget.setPointerCapture?.(event.pointerId);
    setBarMenu(null);
    const next: RollbackDrag = {
      pointerId: event.pointerId,
      startY: event.clientY,
      targetAfter: rollbackAfter,
      moved: false,
    };
    rollbackDragRef.current = next;
    setRollbackDrag(next);
  };

  const moveRollbackDrag = (event: React.PointerEvent<HTMLLIElement>) => {
    const drag = rollbackDragRef.current;
    if (drag === null || drag.pointerId !== event.pointerId) return;
    const moved = drag.moved || Math.abs(event.clientY - drag.startY) >= ROLLBACK_DRAG_THRESHOLD;
    if (!moved) return;
    event.preventDefault();
    const targetAfter = rollbackTargetAt(event.clientY);
    if (drag.moved && drag.targetAfter === targetAfter) return;
    const next: RollbackDrag = { ...drag, moved: true, targetAfter };
    rollbackDragRef.current = next;
    setRollbackDrag(next);
  };

  const endRollbackDrag = (
    event: React.PointerEvent<HTMLLIElement>,
    cancelled: boolean,
  ) => {
    const drag = rollbackDragRef.current;
    if (drag === null || drag.pointerId !== event.pointerId) return;
    const targetAfter = cancelled || !drag.moved ? null : rollbackTargetAt(event.clientY);
    rollbackDragRef.current = null;
    setRollbackDrag(null);
    if (event.currentTarget.hasPointerCapture?.(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
    if (cancelled || targetAfter === null || rollbackAfter === null) return;
    void moveRollbackBarTo(targetAfter);
  };

  const runRollbackMenu = async (item: ContextMenuItem) => {
    setBarMenu(null);
    if (rollbackAfter === null) return;
    const command = rollbackBarMenuCommand(item.id, allFeatures, rollbackAfter);
    if (command === null) return;
    await dispatchRollbackCommand(command);
  };

  const moveRollbackBar = async (direction: RollbackDirection) => {
    if (rollbackAfter === null) return;
    const targetAfter = direction === 'up' ? rollbackAfter - 1 : rollbackAfter + 1;
    await moveRollbackBarTo(targetAfter);
  };

  const rollbackBar = rollbackAfter === null || rollbackIndex === null ? null : (
    <li
      className={`sw-tree__rollback${rollbackDrag?.moved === true ? ' is-dragging' : ''}`}
      role="separator"
      aria-orientation="horizontal"
      aria-label={t('mechanical.tree.rollback_bar')}
      aria-valuemin={1}
      aria-valuemax={allFeatures.length}
      aria-valuenow={rollbackAfter}
      aria-busy={rollbackBusy}
      tabIndex={0}
      title={t('mechanical.tree.rollback_bar')}
      data-rollback-target={
        rollbackDrag?.moved === true && rollbackDrag.targetAfter !== null
          ? rollbackDrag.targetAfter
          : undefined
      }
      onMouseDown={event => event.currentTarget.focus()}
      onPointerDown={beginRollbackDrag}
      onPointerMove={moveRollbackDrag}
      onPointerUp={event => endRollbackDrag(event, false)}
      onPointerCancel={event => endRollbackDrag(event, true)}
      onLostPointerCapture={event => {
        const drag = rollbackDragRef.current;
        if (drag === null || drag.pointerId !== event.pointerId) return;
        rollbackDragRef.current = null;
        setRollbackDrag(null);
      }}
      onContextMenu={event => {
        event.preventDefault();
        event.stopPropagation();
        setMenu(null);
        setBarMenu({ x: event.clientX, y: event.clientY });
      }}
      onKeyDown={event => {
        if (event.key !== 'ArrowUp' && event.key !== 'ArrowDown') return;
        event.preventDefault();
        event.stopPropagation();
        if (rollbackDragRef.current !== null || barMenu !== null) return;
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
        <TreeOptionsMenu />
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
        <ul
          className={`sw-tree${rollbackDrag?.moved === true ? ' is-rollback-dragging' : ''}`}
          ref={treeListRef}
          onDragStart={event => event.preventDefault()}
          onClickCapture={event => rememberRowKey(event.target)}
          onKeyDownCapture={event => {
            if (event.key !== 'Enter' && event.key !== ' ') return;
            rememberRowKey(event.target);
          }}
        >
          <li className="sw-tree__folder sw-tree__root" title={documentLabel}>
            <Icon name="app" size={13} />
            <span className="sw-tree__name">{documentBasename(documentLabel) ?? documentLabel}</span>
          </li>
          {components.map(row => (
            <li
              key={`component:${row.id}`}
              className={`sw-tree__row${selectedKey === mechanicalRowKey(row) ? ' is-selected' : ''}`}
              data-row-key={mechanicalRowKey(row)}
              role="button"
              tabIndex={0}
              onClick={() => void selectRow([row.id])}
              onContextMenu={event => rowContextMenu(event, row)}
              onKeyDown={event => {
                if (event.key === 'Enter' || event.key === ' ') {
                  event.preventDefault();
                  void selectRow([row.id]);
                }
              }}
            >
              <Icon name="copy" size={13} className={treeRowToneClass(row)} />
              <span className="sw-tree__name">
                {row.token === 'component' ? t('assembly.tree.component') : row.token}
              </span>
              {row.mirrored === true ? (
                <span className="sw-tree__mirror" title={t('assembly.tree.mirrored')}>{t('assembly.tree.mirrored')}</span>
              ) : null}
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
              className={`sw-tree__row${selectedKey === mechanicalRowKey(row) ? ' is-selected' : ''}`}
              data-row-key={mechanicalRowKey(row)}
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
              <Icon name="align" size={13} className={treeRowToneClass(row)} />
              <span className="sw-tree__name">
                {mateKindKey(row.token) ? t(mateKindKey(row.token) as string) : row.token}
              </span>
              <span className="sw-tree__meta">{row.inputs}</span>
            </li>
          ))}
          {sketches.map(row => (
            <li
              key={`sketch:${row.id}`}
              className={`sw-tree__row${selectedKey === mechanicalRowKey(row) ? ' is-selected' : ''}`}
              data-row-key={mechanicalRowKey(row)}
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
              <Icon name="polyline" size={13} className={treeRowToneClass(row)} />
              <span className="sw-tree__name">{t('mechanical.sketch.node')}</span>
              <span className="sw-tree__meta">{row.inputs}</span>
            </li>
          ))}
          {features.map((row, index) => {
            const labelKey = featureOperationKey(row.token);
            const statusKey = mechanicalStatusKey(row.status);
            const rowKey = mechanicalRowKey(row);
            const selectedClass = selectedKey === rowKey ? ' is-selected' : '';
            const dragTarget = rollbackDrag?.moved === true ? rollbackDrag.targetAfter : null;
            const targetClass = dragTarget === null
              ? ''
              : dragTarget === index
                ? ' is-rollback-target'
                : dragTarget === features.length && index === features.length - 1
                  ? ' is-rollback-target-end'
                  : '';
            return (
              <React.Fragment key={`feature:${row.id}:${row.order ?? 0}`}>
                {index === rollbackIndex ? rollbackBar : null}
                <li
                  className={`sw-tree__row${row.status === 'suppressed' ? ' is-suppressed' : ''}${row.status === 'rolled_back' ? ' is-rolled-back' : ''}${targetClass}${selectedClass}`}
                  data-row-key={rowKey}
                  role="button"
                  tabIndex={0}
                  data-feature-index={index}
                  data-feature-order={row.order ?? ''}
                  title={statusKey === null ? row.status : t(statusKey)}
                  onClick={() => void selectRow([row.id])}
                  onDoubleClick={() => loadFeatureIntoEdit(row)}
                  onContextMenu={event => {
                    event.preventDefault();
                    setBarMenu(null);
                    setMenu({ row, x: event.clientX, y: event.clientY });
                  }}
                  onKeyDown={event => {
                    if (event.key === 'Enter' || event.key === ' ') {
                      event.preventDefault();
                      void selectRow([row.id]);
                    }
                  }}
                >
                  <Icon
                    name={featureIcon(row.token)}
                    size={13}
                    className={treeFeatureToneClass(row.token)}
                  />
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
              className={`sw-tree__row${selectedKey === mechanicalRowKey(row) ? ' is-selected' : ''}`}
              data-row-key={mechanicalRowKey(row)}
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
              <Icon name="offset" size={13} className={treeRowToneClass(row)} />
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
              <Icon name="grid" size={13} className={treeRowToneClass(row)} />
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
              <span className="sw-tree__name">
                {`${t('mechanical.panel.body_folder')} (${bodies.length})`}
              </span>
            </li>
          ) : null}
          {bodies.map(row => {
            const kindKey = bodyKindKey(row.token);
            const statusKey = mechanicalStatusKey(row.status);
            return (
              <li
                key={`body:${row.id}`}
                className={`sw-tree__row${selectedKey === mechanicalRowKey(row) ? ' is-selected' : ''}`}
                data-row-key={mechanicalRowKey(row)}
                role="button"
                tabIndex={0}
                title={statusKey === null ? row.status : t(statusKey)}
                onClick={() => void selectRow([row.id])}
                onContextMenu={event => rowContextMenu(event, row)}
                onKeyDown={event => {
                  if (event.key === 'Enter' || event.key === ' ') {
                    event.preventDefault();
                    void selectRow([row.id]);
                  }
                }}
              >
                <Icon name="view" size={13} className={treeRowToneClass(row)} />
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
      {barMenu !== null ? (
        <ContextMenu
          menu={buildRollbackBarMenu(allFeatures, rollbackAfter)}
          anchor={{ x: barMenu.x, y: barMenu.y }}
          onRun={item => { void runRollbackMenu(item); }}
          onDismiss={() => setBarMenu(null)}
        />
      ) : null}
      {menu !== null ? (
        menu.rowMenu === true ? (
          <ContextMenu
            menu={buildRowContextMenu(menu.row, shell.canCommand, shell.palettesAvailable) ?? { sections: [] }}
            anchor={{ x: menu.x, y: menu.y }}
            onRun={item => { runRowMenu(item); }}
            onDismiss={closeRowMenu}
          />
        ) : (
          <ContextMenu
            menu={buildFeatureMenu(menu.row)}
            anchor={{ x: menu.x, y: menu.y }}
            onRun={item => { void runFeatureMenu(item); }}
            onDismiss={() => setMenu(null)}
          />
        )
      ) : null}
      {selectedFeatureRow !== null && selectedKey !== null ? (
        <FeatureContextToolbar
          key={selectedKey}
          row={selectedFeatureRow}
          rowKey={selectedKey}
          listRef={treeListRef}
          layoutKey={query}
          hidden={menu !== null || barMenu !== null || pendingDelete !== null}
          onRun={(item, row) => { void runFeatureToolbarItem(item, row); }}
          onMore={openFeatureMenuFromToolbar}
        />
      ) : null}
      {pendingDelete !== null ? (
        <FeatureDeleteConfirmDialog
          row={pendingDelete.row}
          busy={deleteBusy}
          error={deleteError}
          onConfirm={() => { void confirmFeatureDelete(); }}
          onCancel={cancelFeatureDelete}
        />
      ) : null}
    </div>
  );
}
