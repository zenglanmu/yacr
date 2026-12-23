// The Outliner tray body, split out of `tray-panels.tsx` so that file stays under
// the code-file ceiling. The row's context menu overlay lives in
// `outliner-row-menu.tsx`; this module keeps the menu model, anchor and
// dispatch table.
//
// The host's tree is a flat pre-order list (`cad_outliner`); the panel only
// applies the user's collapse state and renders the indentation. Clicking a
// selectable row sends its `selectIds` through the one selection wire
// (`cad_select_entities`); a component member row is a readable leaf and says
// why it cannot be selected. No local "selected" state: the host's
// `cad_status.selection` is the authority. Every write (group, rename, reorder,
// hide/show, ungroup) goes through the ordinary command path.
//
// The search field is a local view over the host's real rows: it keeps matching
// rows and their ancestors, and never invents a row. While a query is active the
// order-sensitive gestures (drag regroup, reorder) pause; selection, rename and
// hide/show still address the host's real rows through the same commands.
//
// Zoom Selection reframes the view on the host's `cad_status.selection` count,
// not on the panel's highlighted row set: a row click only requests selection,
// so the action is enabled only after the host reports a real selection and the
// shared admission accepts `ZOOM OBJECT`. It travels through the one shell
// command funnel (`submitCommand`), with failures left to the shared command
// message and an unexpected rejection shown verbatim.
//
// Erase works the same way on the same host selection: the bare `ERASE` line
// is payload-free and deletes the host's current selection in one transaction,
// refusing an empty selection by name. It is enabled only after the host
// reports a selection and admission accepts `ERASE`, and sends that line
// through `submitCommand` without a local confirmation or optimistic removal.
import React, { useEffect, useRef, useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { selectBimEntities } from '../../bim/selection.ts';
import { Icon } from '../../icons.tsx';
import { selectionCount } from '../../cad/selection-wire.ts';
import {
  buildOutlinerRowMenu,
  collapseAllOutlinerRows,
  expandAllOutlinerRows,
  groupCreateCommand,
  groupEditCommand,
  groupRenameCommand,
  outlinerCollapsibleKeys,
  outlinerEraseSelectionCommand,
  outlinerPanelRows,
  outlinerRowDeletable,
  outlinerRowIcon,
  outlinerRowKey,
  outlinerRowNameNavigation,
  outlinerRowRenamable,
  outlinerZoomSelectionCommand,
  OUTLINER_MENU_ITEMS,
  ungroupCommands,
  readOutliner,
  reorderPlan,
  selectedOutlinerIds,
} from '../concept/outliner.ts';
import type {
  OutlinerAnswer,
  OutlinerMenuItem,
  OutlinerRow,
} from '../concept/outliner.ts';
import { OutlinerRowMenu } from './outliner-row-menu.tsx';
import '../concept/concept-outliner-panel.css';

/**
 * The Outliner panel.
 *
 * The host's tree is a flat pre-order list (`cad_outliner`); the panel only
 * applies the user's collapse state and renders the indentation. Clicking a
 * selectable row sends its `selectIds` through the one selection wire
 * (`cad_select_entities`); a component member row is a readable leaf and says
 * why it cannot be selected. No local "selected" state: the host's
 * `cad_status.selection` is the authority.
 */
export function OutlinerBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const entityCount = shell.status?.entityCount ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
  const [nonce, setNonce] = useState(0);
  const [collapsed, setCollapsed] = useState<ReadonlySet<string>>(() => new Set<string>());
  const [selectionError, setSelectionError] = useState('');
  const [zoomError, setZoomError] = useState('');
  const [eraseError, setEraseError] = useState('');
  const [renaming, setRenaming] = useState<string | null>(null);
  const [renameValue, setRenameValue] = useState('');
  const [selected, setSelected] = useState<ReadonlySet<string>>(() => new Set<string>());
  const [groupName, setGroupName] = useState('');
  const [dragKeys, setDragKeys] = useState<ReadonlySet<string>>(() => new Set<string>());
  const [query, setQuery] = useState('');
  const [rowMenu, setRowMenu] = useState<{
    readonly key: string;
    readonly x: number;
    readonly y: number;
    readonly trigger: HTMLElement | null;
  } | null>(null);
  const renameInputRef = useRef<HTMLInputElement | null>(null);
  const [state, setState] = useState<{
    phase: 'ready' | 'loading' | 'error';
    answer: OutlinerAnswer | null;
    reason: string;
  }>({ phase: 'ready', answer: null, reason: '' });
  useEffect(() => {
    if (renaming !== null) renameInputRef.current?.focus();
  }, [renaming]);
  useEffect(() => {
    if (documentLabel === null) {
      setState({ phase: 'ready', answer: null, reason: '' });
      return undefined;
    }
    let live = true;
    setState(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));
    readOutliner(invoke)
      .then(answer => {
        if (live) setState({ phase: 'ready', answer, reason: '' });
      })
      .catch((error: unknown) => {
        if (!live) return;
        const reason = error instanceof Error ? error.message : String(error);
        setState(previous => ({ phase: 'error', answer: previous.answer, reason }));
    });
    return () => { live = false; };
  }, [documentLabel, entityCount, commandCount, nonce]);
  const rows = state.answer?.rows ?? [];
  useEffect(() => {
    if (rowMenu === null) return;
    if (!rows.some(row => outlinerRowKey(row) === rowMenu.key)) setRowMenu(null);
  }, [rows, rowMenu]);

  if (documentLabel === null) {
    return <p className="concept-panel__hint">{t('concept.outliner.no_document')}</p>;
  }
  const view = outlinerPanelRows(rows, collapsed, query);
  // Bulk expand/collapse covers the whole real host tree, not only the current
  // search matches; a query is a temporary view and never shrinks "all".
  const collapsibleKeys = outlinerCollapsibleKeys(rows);
  const canExpandOrCollapse = collapsibleKeys.size > 0;
  const expandAllTitle = canExpandOrCollapse
    ? t('concept.outliner.expand_all')
    : t('concept.outliner.expand_all_unavailable');
  const collapseAllTitle = canExpandOrCollapse
    ? t('concept.outliner.collapse_all')
    : t('concept.outliner.collapse_all_unavailable');
  const hostSelection = selectionCount(shell.status?.selection);
  const zoomCommand = outlinerZoomSelectionCommand(
    hostSelection,
    shell.canCommand('ZOOM OBJECT'),
  );
  const zoomTitle = hostSelection === 0
    ? t('concept.outliner.zoom_no_selection')
    : zoomCommand === null
      ? t('concept.outliner.zoom_unavailable')
      : t('concept.outliner.zoom_selection');
  const zoomToSelection = () => {
    if (zoomCommand === null) return;
    setZoomError('');
    void shell.submitCommand(zoomCommand).catch((reason: unknown) => {
      setZoomError(reason instanceof Error ? reason.message : String(reason));
    });
  };
  const eraseCommand = outlinerEraseSelectionCommand(
    hostSelection,
    shell.canCommand('ERASE'),
  );
  const eraseTitle = hostSelection === 0
    ? t('concept.outliner.erase_no_selection')
    : eraseCommand === null
      ? t('concept.outliner.erase_unavailable')
      : t('concept.outliner.erase_selection');
  const eraseSelection = () => {
    if (eraseCommand === null) return;
    setEraseError('');
    void shell.submitCommand(eraseCommand).catch((reason: unknown) => {
      setEraseError(reason instanceof Error ? reason.message : String(reason));
    });
  };
  const visible = view.rows;
  const filtering = view.filter.active;
  const toggle = (row: OutlinerRow) => {
    if (filtering) return;
    const key = outlinerRowKey(row);
    setCollapsed(previous => {
      const next = new Set(previous);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
  };
  // Both bulk controls only change the local `collapsed` view set over the
  // host's real rows. They never touch selection, visibility, host data or the
  // command channel; no-op updates keep the previous set reference.
  const expandAll = () => {
    if (!canExpandOrCollapse) return;
    setCollapsed(previous => expandAllOutlinerRows(previous));
  };
  const collapseAll = () => {
    if (!canExpandOrCollapse) return;
    setCollapsed(previous => collapseAllOutlinerRows(rows, previous));
  };
  const select = (row: OutlinerRow, additive: boolean) => {
    if (!row.selectable) return;
    setSelectionError('');
    const key = outlinerRowKey(row);
    const next = new Set(additive ? selected : []);
    if (additive && next.has(key)) next.delete(key);
    else next.add(key);
    setSelected(next);
    const ids = selectedOutlinerIds(rows, next);
    if (ids.length === 0) return;
    void selectBimEntities(invoke, ids).then(result => {
      if (result.kind === 'error') setSelectionError(result.reason);
      else setNonce(value => value + 1);
    });
  };
  const draggedRows = () => rows.filter(candidate =>
    dragKeys.has(outlinerRowKey(candidate))
    && candidate.selectable
    && candidate.kind !== 'group');
  const reorder = (row: OutlinerRow, direction: 'up' | 'down') => {
    if (filtering) return;
    const plan = reorderPlan(rows, outlinerRowKey(row), direction);
    if (plan === null) return;
    setSelectionError('');
    void selectBimEntities(invoke, plan.ids).then(result => {
      if (result.kind === 'error') {
        setSelectionError(result.reason);
        return;
      }
      shell.runCommand(plan.command);
      setNonce(value => value + 1);
    });
  };
  const dropToUngroup = () => {
    if (filtering) return;
    const commands = ungroupCommands(rows, dragKeys);
    if (commands.length === 0) return;
    for (const command of commands) shell.runCommand(command);
    setDragKeys(new Set());
    setNonce(value => value + 1);
  };
  const dropOnGroup = (row: OutlinerRow) => {
    if (filtering) return;
    if (row.kind !== 'group') return;
    const dragged = draggedRows();
    if (dragged.length === 0) return;
    const target = row.label;
    // A real regroup moves the rows: remove them from their current groups first,
    // then add them to the target. The two GROUPEDIT commands are two undo steps.
    const moving = dragged.filter(candidate => candidate.parentGroup !== target);
    const addCommand = groupEditCommand(
      target,
      'ADD',
      selectedOutlinerIds(rows, new Set(
        moving.map(candidate => outlinerRowKey(candidate)),
      )),
    );
    if (addCommand === null) return;
    const parents = new Set<string>();
    for (const candidate of moving) {
      if (candidate.parentGroup !== null) parents.add(candidate.parentGroup);
    }
    for (const parent of parents) {
      const removeCommand = groupEditCommand(
        parent,
        'REMOVE',
        selectedOutlinerIds(rows, new Set(
          moving
            .filter(candidate => candidate.parentGroup === parent)
            .map(candidate => outlinerRowKey(candidate)),
        )),
      );
      if (removeCommand !== null) shell.runCommand(removeCommand);
    }
    shell.runCommand(addCommand);
    setDragKeys(new Set());
    setNonce(value => value + 1);
  };
  const groupSelected = () => {
    const ids = selectedOutlinerIds(rows, selected);
    const command = groupCreateCommand(groupName);
    if (ids.length === 0 || command === null) return;
    setSelectionError('');
    void selectBimEntities(invoke, ids).then(result => {
      if (result.kind === 'error') {
        setSelectionError(result.reason);
        return;
      }
      shell.runCommand(command);
      setGroupName('');
      setSelected(new Set());
      setNonce(value => value + 1);
    });
  };
  const hide = (row: OutlinerRow) => {
    if (!row.selectable || row.hidden) return;
    setSelectionError('');
    void selectBimEntities(invoke, row.selectIds).then(result => {
      if (result.kind === 'error') {
        setSelectionError(result.reason);
        return;
      }
      shell.runCommand('HIDEOBJECTS');
      setNonce(value => value + 1);
    });
  };
  const show = (row: OutlinerRow) => {
    if (!row.selectable || !row.hidden) return;
    setSelectionError('');
    void selectBimEntities(invoke, row.selectIds).then(result => {
      if (result.kind === 'error') {
        setSelectionError(result.reason);
        return;
      }
      shell.runCommand('SHOWOBJECTS');
      setNonce(value => value + 1);
    });
  };
  const beginRename = (row: OutlinerRow) => {
    setSelectionError('');
    setRenameValue(row.label);
    setRenaming(outlinerRowKey(row));
  };
  const commitRename = (row: OutlinerRow) => {
    const command = groupRenameCommand(row.label, renameValue);
    if (command === null) return;
    shell.runCommand(command);
    setRenaming(null);
  };
  const canRenameRow = (row: OutlinerRow) =>
    outlinerRowRenamable(row, shell.canCommand('GROUPEDIT'));
  // F2 works while the row itself or its name has focus; a nested control
  // (toggle, eye, move, remove, rename buttons or a text field) keeps its own
  // keys and never opens the editor.
  const renameKeyTargetAllowed = (target: EventTarget | null): boolean => {
    if (!(target instanceof Element)) return true;
    if (target.closest('input, textarea, select') !== null) return false;
    const button = target.closest('button');
    return button === null || button.classList.contains('concept-outlinerpanel__name');
  };
  // Arrow Up/Down/Home/End move focus between the painted selectable row name
  // buttons. The list is read from the DOM at key time, so search filtering,
  // collapsed children, a rename field replacing its row's name and disabled
  // buttons are already reflected. Focus clamps at the ends and never wraps or
  // activates a row; Enter/Space, F2/Delete, IME composition, modifier chords
  // and an open rename editor or row menu are left alone. The handler sits on
  // the selectable name button alone, so toggles, eyes, move/remove/rename
  // controls, the rename field and member spans keep their own keys.
  const outlinerRowNameKeyDown = (key: string, event: React.KeyboardEvent<HTMLButtonElement>) => {
    if (event.defaultPrevented || event.target !== event.currentTarget) return;
    const scope = event.currentTarget.closest('.concept-outliner');
    const buttons = scope === null
      ? []
      : Array.from(scope.querySelectorAll<HTMLButtonElement>(
        'button.concept-outlinerpanel__name:not(:disabled)',
      ));
    const keys = buttons.map(button => button.dataset.outlinerKey ?? '');
    const navigation = outlinerRowNameNavigation(
      keys,
      key,
      event.key,
      event.nativeEvent.isComposing || event.keyCode === 229,
      {
        ctrl: event.ctrlKey,
        alt: event.altKey,
        meta: event.metaKey,
        shift: event.shiftKey,
      },
      { renaming: renaming !== null, rowMenu: rowMenu !== null },
    );
    if (!navigation.handled) return;
    event.preventDefault();
    event.stopPropagation();
    if (navigation.target === null) return;
    const next = buttons.find(
      button => (button.dataset.outlinerKey ?? '') === navigation.target,
    );
    if (next !== undefined && !next.disabled) next.focus();
  };
  // Delete on a focused selected row calls the same erase handler as the
  // button and row menu. An unselected or unavailable row falls through
  // untouched, and a text field, nested control, rename editor or open menu
  // keeps its own Delete behaviour.
  const rowDeleteKeyDown = (row: OutlinerRow, event: React.KeyboardEvent<HTMLLIElement>) => {
    if (event.key !== 'Delete') return;
    if (event.nativeEvent.isComposing || event.keyCode === 229) return;
    if (event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return;
    if (!renameKeyTargetAllowed(event.target)) return;
    if (!outlinerRowDeletable(row, selected, renaming !== null, rowMenu !== null)) return;
    if (eraseCommand === null) return;
    event.preventDefault();
    event.stopPropagation();
    eraseSelection();
  };
  const rowRenameKeyDown = (row: OutlinerRow, event: React.KeyboardEvent<HTMLLIElement>) => {
    if (event.key === 'Delete') {
      rowDeleteKeyDown(row, event);
      return;
    }
    if (event.key !== 'F2' || event.nativeEvent.isComposing || event.keyCode === 229) return;
    if (!canRenameRow(row) || !renameKeyTargetAllowed(event.target)) return;
    event.preventDefault();
    event.stopPropagation();
    beginRename(row);
  };
  // A name double-click opens the same inline editor once; the surrounding row
  // (selection, drag, context menu, collapse) keeps its own gestures.
  const rowRenameDoubleClick = (row: OutlinerRow, event: React.MouseEvent<HTMLElement>) => {
    if (!canRenameRow(row)) return;
    event.preventDefault();
    event.stopPropagation();
    beginRename(row);
  };
  const removeFromGroup = (row: OutlinerRow) => {
    if (row.parentGroup === null) return;
    const command = groupEditCommand(row.parentGroup, 'REMOVE', row.selectIds);
    if (command === null) return;
    shell.runCommand(command);
    setNonce(value => value + 1);
  };
  const menuRow = rowMenu === null
    ? null
    : rows.find(row => outlinerRowKey(row) === rowMenu.key) ?? null;
  const menuModel = rowMenu !== null && menuRow !== null
    ? buildOutlinerRowMenu(menuRow, {
      selection: hostSelection,
      canCommand: name => shell.canCommand(name),
      selectedIds: selectedOutlinerIds(rows, selected),
      groupName,
      renaming: renaming === rowMenu.key,
    })
    : null;
  const openRowMenu = (row: OutlinerRow, event: React.MouseEvent<HTMLLIElement>) => {
    event.preventDefault();
    event.stopPropagation();
    const target = event.target;
    if (target instanceof Element) {
      const button = target.closest('button');
      if (button !== null && !button.classList.contains('concept-outlinerpanel__name')) return;
      if (target.closest('input, textarea, select') !== null) return;
    }
    // Right-clicking an unselected selectable row selects that row through the
    // same selection wire as a click; an already selected row keeps the current
    // multi-selection, and a non-selectable member row changes nothing.
    if (row.selectable && !selected.has(outlinerRowKey(row))) select(row, false);
    const trigger = event.currentTarget.querySelector<HTMLElement>(
      '.concept-outlinerpanel__name',
    );
    setRowMenu({ key: outlinerRowKey(row), x: event.clientX, y: event.clientY, trigger });
  };
  const dismissRowMenu = (restoreFocus: boolean) => {
    const trigger = rowMenu?.trigger ?? null;
    setRowMenu(null);
    if (restoreFocus) trigger?.focus?.({ preventScroll: true });
  };
  const runRowMenu = (item: OutlinerMenuItem) => {
    const target = menuRow;
    const trigger = rowMenu?.trigger ?? null;
    // Close first: a refusal must not leave a live menu over the tree.
    setRowMenu(null);
    if (target === null || !item.enabled) return;
    switch (item.id) {
      case OUTLINER_MENU_ITEMS.zoom:
        zoomToSelection();
        break;
      case OUTLINER_MENU_ITEMS.erase:
        eraseSelection();
        break;
      case OUTLINER_MENU_ITEMS.rename:
        beginRename(target);
        return;
      case OUTLINER_MENU_ITEMS.visibility:
        if (target.hidden) show(target);
        else hide(target);
        break;
      case OUTLINER_MENU_ITEMS.group:
        groupSelected();
        break;
      case OUTLINER_MENU_ITEMS.removeFromGroup:
        removeFromGroup(target);
        break;
      default:
        break;
    }
    trigger?.focus?.({ preventScroll: true });
  };
  return (
    <div className="concept-outlinerpanel">
      <div className="concept-outlinerpanel__toolbar">
        <div className="concept-outlinerpanel__search">
          <Icon name="search" size={14} className="concept-outlinerpanel__search-icon" />
          <input
            type="search"
            className="concept-outlinerpanel__search-input"
            value={query}
            placeholder={t('concept.outliner.search_placeholder')}
            aria-label={t('concept.outliner.search_label')}
            onChange={event => setQuery(event.currentTarget.value)}
            onKeyDown={event => {
              if (event.key === 'Escape' && query !== '') {
                event.preventDefault();
                setQuery('');
              }
            }}
          />
        </div>
        <button
          type="button"
          className="concept-outlinerpanel__viewbtn"
          aria-label={t('concept.outliner.expand_all')}
          title={expandAllTitle}
          disabled={!canExpandOrCollapse}
          onClick={expandAll}
        >
          <Icon name="plus" size={12} />
        </button>
        <button
          type="button"
          className="concept-outlinerpanel__viewbtn"
          aria-label={t('concept.outliner.collapse_all')}
          title={collapseAllTitle}
          disabled={!canExpandOrCollapse}
          onClick={collapseAll}
        >
          <Icon name="minus" size={12} />
        </button>
      </div>
      <div className="concept-outlinerpanel__actions">
        <button
          type="button"
          className="concept-panel__action"
          title={zoomTitle}
          disabled={zoomCommand === null}
          onClick={zoomToSelection}
        >
          {t('concept.outliner.zoom_selection')}
        </button>
        <button
          type="button"
          className="concept-panel__action"
          title={eraseTitle}
          disabled={eraseCommand === null}
          onClick={eraseSelection}
        >
          {t('concept.outliner.erase_selection')}
        </button>
      </div>
      <p className="concept-panel__hint">{t('concept.outliner.zoom_hint')}</p>
      <p className="concept-panel__hint">{t('concept.outliner.erase_hint')}</p>
      {zoomError !== '' ? (
        <p className="concept-panel__hint" role="alert">
          {t('concept.outliner.zoom_failed', { reason: zoomError })}
        </p>
      ) : null}
      {eraseError !== '' ? (
        <p className="concept-panel__hint" role="alert">
          {t('concept.outliner.erase_failed', { reason: eraseError })}
        </p>
      ) : null}
      <p className="concept-panel__hint">{t('concept.outliner.hint')}</p>
      <p className="concept-panel__hint">{t('concept.outliner.rename_f2_hint')}</p>
      <p className="concept-panel__hint">{t('concept.outliner.delete_hint')}</p>
      {filtering ? (
        <p className="concept-panel__hint">{t('concept.outliner.filter_paused')}</p>
      ) : (
        <p className="concept-panel__hint">{t('concept.outliner.regroup_hint')}</p>
      )}
      {filtering && rows.length > 0 ? (
        <p className="concept-outlinerpanel__summary" role="status">
          {t('concept.outliner.filter_summary', { count: view.filter.matchedKeys.size })}
        </p>
      ) : null}
      <div className="concept-scenes__save">
        <input
          type="text"
          className="concept-scenes__name"
          value={groupName}
          placeholder={t('concept.outliner.group_name')}
          aria-label={t('concept.outliner.group_name')}
          onChange={event => setGroupName(event.currentTarget.value)}
        />
        <button
          type="button"
          className="concept-panel__action"
          disabled={selectedOutlinerIds(rows, selected).length === 0
            || groupCreateCommand(groupName) === null
            || !shell.canCommand('GROUP')}
          onClick={groupSelected}
        >
          {t('concept.outliner.group_selected')}
        </button>
      </div>
      {state.phase === 'error' ? (
        <p className="concept-panel__hint" role="alert">
          {t('concept.outliner.error', { reason: state.reason })}
        </p>
      ) : null}
      {selectionError !== '' ? (
        <p className="concept-panel__hint" role="alert">
          {t('concept.outliner.selection_failed', { reason: selectionError })}
        </p>
      ) : null}
      {rows.length === 0 ? (
        <p className="concept-panel__hint">
          {state.phase === 'loading' ? t('concept.outliner.loading') : t('concept.outliner.empty')}
        </p>
      ) : visible.length === 0 ? (
        <p className="concept-panel__hint" role="status">
          {t('concept.outliner.no_match', { query: view.filter.query })}
        </p>
      ) : (
        <ul className="concept-outliner">
          {visible.map(row => {
            const key = outlinerRowKey(row);
            const isCollapsed = collapsed.has(key);
            const isSelected = selected.has(key);
            const rowDeletable = outlinerRowDeletable(
              row,
              selected,
              renaming !== null,
              rowMenu !== null,
            ) && eraseCommand !== null;
            const rowShortcuts = [
              canRenameRow(row) ? 'F2' : null,
              rowDeletable ? 'Delete' : null,
            ].filter((shortcut): shortcut is string => shortcut !== null).join(' ');
            const isMatch = view.filter.matchedKeys.has(key);
            const rowClass = [
              'concept-outlinerpanel__row',
              isMatch ? 'concept-outlinerpanel__row--match' : '',
              row.hidden ? 'concept-outlinerpanel__row--hidden' : '',
              isSelected ? 'concept-outlinerpanel__row--selected' : '',
            ].filter(part => part !== '').join(' ');
            return (
              <li
                key={key}
                className={rowClass}
                style={{ paddingInlineStart: `${row.depth * 14}px` }}
                onContextMenu={event => openRowMenu(row, event)}
                onKeyDown={event => rowRenameKeyDown(row, event)}
                draggable={!filtering && row.kind !== 'group' && row.selectable}
                onDragStart={() => {
                  if (filtering || row.kind === 'group' || !row.selectable) return;
                  setDragKeys(selected.has(key) ? selected : new Set([key]));
                }}
                onDragOver={!filtering && row.kind === 'group'
                  ? event => {
                    if (groupEditCommand(
                      row.label,
                      'ADD',
                      selectedOutlinerIds(rows, dragKeys),
                    ) !== null) {
                      event.preventDefault();
                    }
                  }
                  : undefined}
                onDrop={!filtering && row.kind === 'group'
                  ? event => {
                    event.preventDefault();
                    event.stopPropagation();
                    dropOnGroup(row);
                  }
                  : undefined}
              >
                {row.hasChildren ? (
                  <button
                    type="button"
                    className="concept-outliner__toggle concept-outlinerpanel__toggle"
                    aria-label={t(isCollapsed ? 'concept.outliner.expand' : 'concept.outliner.collapse')}
                    aria-expanded={!(isCollapsed && !filtering)}
                    disabled={filtering}
                    title={filtering ? t('concept.outliner.filter_paused') : undefined}
                    onClick={() => toggle(row)}
                  >
                    <Icon name={isCollapsed && !filtering ? 'chevronRight' : 'chevronDown'} size={12} />
                  </button>
                ) : (
                  <span
                    className="concept-outliner__toggle concept-outlinerpanel__toggle-placeholder"
                    aria-hidden="true"
                  />
                )}
                <Icon
                  name={outlinerRowIcon(row.kind)}
                  size={14}
                  className="concept-outlinerpanel__icon"
                />
                {renaming === key ? (
                  <>
                    <input
                      ref={renameInputRef}
                      type="text"
                      className="concept-scenes__name"
                      value={renameValue}
                      aria-label={t('concept.outliner.rename')}
                      onFocus={event => { event.currentTarget.select(); }}
                      onChange={event => setRenameValue(event.currentTarget.value)}
                      onKeyDown={event => {
                        if (event.key === 'Enter') commitRename(row);
                        if (event.key === 'Escape') setRenaming(null);
                      }}
                    />
                    <button
                      type="button"
                      className="concept-panel__action"
                      disabled={groupRenameCommand(row.label, renameValue) === null
                        || !shell.canCommand('GROUPEDIT')}
                      onClick={() => commitRename(row)}
                    >
                      {t('concept.outliner.rename_save')}
                    </button>
                    <button
                      type="button"
                      className="concept-panel__action"
                      onClick={() => setRenaming(null)}
                    >
                      {t('concept.outliner.rename_cancel')}
                    </button>
                  </>
                ) : row.selectable ? (
                  <button
                    type="button"
                    className="concept-rows__label concept-outliner__name concept-outlinerpanel__name"
                    data-outliner-key={key}
                    title={`${t('concept.outliner.select', { name: row.label })} · ${t('concept.outliner.name_nav_hint')}`}
                    aria-pressed={isSelected}
                    aria-keyshortcuts={rowShortcuts === '' ? undefined : rowShortcuts}
                    onKeyDown={event => outlinerRowNameKeyDown(key, event)}
                    onClick={event => {
                      // The second click of a rename double-click is already
                      // covered by the first click's selection; skipping it
                      // keeps selection at one request and lets the double
                      // click open the editor once.
                      if (canRenameRow(row) && event.detail >= 2) return;
                      select(row, event.ctrlKey || event.metaKey || event.shiftKey);
                    }}
                    onDoubleClick={event => rowRenameDoubleClick(row, event)}
                  >
                    {row.label}
                  </button>
                ) : (
                  <span
                    className="concept-outliner__name concept-outliner__member concept-outlinerpanel__name"
                    title={t('concept.outliner.not_selectable')}
                    onDoubleClick={event => rowRenameDoubleClick(row, event)}
                  >
                    {row.label}
                  </span>
                )}
                {row.hidden ? (
                  <span className="concept-outliner__hidden">{t('concept.outliner.hidden')}</span>
                ) : null}
                {row.selectable ? (
                  <button
                    type="button"
                    className="concept-outlinerpanel__eye"
                    aria-label={t(
                      row.hidden ? 'concept.outliner.show_named' : 'concept.outliner.hide_named',
                      { name: row.label },
                    )}
                    aria-pressed={row.hidden}
                    disabled={row.hidden
                      ? !shell.canCommand('SHOWOBJECTS')
                      : !shell.canCommand('HIDEOBJECTS')}
                    title={t(
                      row.hidden ? 'concept.outliner.show_named' : 'concept.outliner.hide_named',
                      { name: row.label },
                    )}
                    onClick={() => (row.hidden ? show(row) : hide(row))}
                  >
                    <Icon name={row.hidden ? 'eyeOff' : 'eye'} size={14} />
                  </button>
                ) : null}
                {row.parentGroup !== null && row.selectable ? (
                  <button
                    type="button"
                    className="concept-outlinerpanel__iconbtn"
                    disabled={groupEditCommand(row.parentGroup, 'REMOVE', row.selectIds) === null
                      || !shell.canCommand('GROUPEDIT')}
                    aria-label={t('concept.outliner.remove_named', { name: row.parentGroup })}
                    title={t('concept.outliner.remove_named', { name: row.parentGroup })}
                    onClick={() => removeFromGroup(row)}
                  >
                    <Icon name="minus" size={12} />
                  </button>
                ) : null}
                {(row.depth === 0 && row.kind !== 'group' && row.selectable)
                  || (row.depth === 1 && row.kind === 'entity' && row.parentGroup !== null) ? (
                  <>
                    <button
                      type="button"
                      className="concept-outlinerpanel__iconbtn"
                      disabled={filtering
                        || reorderPlan(rows, key, 'up') === null
                        || !shell.canCommand('DRAWORDER')}
                      aria-label={t('concept.outliner.move_up')}
                      title={filtering
                        ? t('concept.outliner.filter_paused')
                        : t('concept.outliner.move_up')}
                      onClick={() => reorder(row, 'up')}
                    >
                      <Icon name="chevronUp" size={12} />
                    </button>
                    <button
                      type="button"
                      className="concept-outlinerpanel__iconbtn"
                      disabled={filtering
                        || reorderPlan(rows, key, 'down') === null
                        || !shell.canCommand('DRAWORDER')}
                      aria-label={t('concept.outliner.move_down')}
                      title={filtering
                        ? t('concept.outliner.filter_paused')
                        : t('concept.outliner.move_down')}
                      onClick={() => reorder(row, 'down')}
                    >
                      <Icon name="chevronDown" size={12} />
                    </button>
                  </>
                ) : null}
                {renaming !== key && row.kind === 'group'
                  && groupRenameCommand(row.label, row.label) !== null ? (
                  <button
                    type="button"
                    className="concept-outlinerpanel__iconbtn"
                    disabled={!shell.canCommand('GROUPEDIT')}
                    aria-label={t('concept.outliner.rename')}
                    title={t('concept.outliner.rename')}
                    onClick={() => beginRename(row)}
                  >
                    <Icon name="pencil" size={12} />
                  </button>
                ) : null}
              </li>
            );
          })}
        </ul>
      )}
      <div
        className="concept-outliner__ungroup concept-outlinerpanel__ungroup"
        aria-disabled={filtering ? 'true' : undefined}
        title={filtering ? t('concept.outliner.filter_paused') : undefined}
        onDragOver={event => {
          if (!filtering && ungroupCommands(rows, dragKeys).length > 0) event.preventDefault();
        }}
        onDrop={event => {
          event.preventDefault();
          if (!filtering) dropToUngroup();
        }}
      >
        {t('concept.outliner.drop_to_ungroup')}
      </div>
      {state.answer !== null && state.answer.truncated ? (
        <p className="concept-panel__hint">
          {t('concept.outliner.truncated', {
            shown: rows.length,
            total: state.answer.total,
          })}
        </p>
      ) : null}
      {rows.some(row => row.hidden) ? (
        <button
          type="button"
          className="concept-panel__action"
          disabled={!shell.canCommand('UNISOLATEOBJECTS')}
          onClick={() => {
            shell.runCommand('UNISOLATEOBJECTS');
            setNonce(value => value + 1);
          }}
        >
          {t('concept.outliner.show_all')}
        </button>
      ) : null}
      {rowMenu !== null && menuRow !== null && menuModel !== null ? (
        <OutlinerRowMenu
          menu={menuModel}
          anchor={{ x: rowMenu.x, y: rowMenu.y }}
          label={t('concept.outliner.menu_label')}
          onRun={runRowMenu}
          onDismiss={dismissRowMenu}
        />
      ) : null}
    </div>
  );
}
