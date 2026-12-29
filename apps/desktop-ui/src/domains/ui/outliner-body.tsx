// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// The Outliner tray body, split out of `tray-panels.tsx` so that file stays under
// the code-file ceiling. Presentation lives in `outliner-row.tsx`, the row menu
// overlay in `outliner-row-menu.tsx`, the search/bulk toolbar in
// `outliner-toolbar.tsx`, the actions/hints/alerts/group row in
// `outliner-body-header.tsx` and the row list/states/drop zone in
// `outliner-list.tsx`; this module keeps the row state, handlers, menu model,
// anchor and dispatch table.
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
import { selectionCount } from '../../cad/selection-wire.ts';
import {
  buildOutlinerRowMenu,
  collapseAllOutlinerRows,
  expandAllOutlinerRows,
  groupCreateCommand,
  groupEditCommand,
  groupRenameCommand,
  isOutlinerRowMenuKey,
  outlinerCollapsibleKeys,
  outlinerEraseSelectionCommand,
  outlinerPanelRows,
  outlinerRowDeletable,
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
  OutlinerRowMenuKeyModifiers,
} from '../concept/outliner.ts';
import { OutlinerBodyHeader } from './outliner-body-header.tsx';
import { OutlinerList } from './outliner-list.tsx';
import { OutlinerRowMenu } from './outliner-row-menu.tsx';
import { OutlinerToolbar } from './outliner-toolbar.tsx';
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
  // Drop late async results from an earlier document: each action captures its start label.
  const documentRef = useRef<string | null>(documentLabel);
  documentRef.current = documentLabel;
  const [state, setState] = useState<{
    phase: 'ready' | 'loading' | 'error';
    answer: OutlinerAnswer | null;
    reason: string;
  }>({ phase: 'ready', answer: null, reason: '' });
  // A document switch starts with a clean local view: search, collapse,
  // selection, rename/group drafts, drag keys, row menu and errors. Empty-set
  // updates keep the previous reference so the initial mount is a no-op; the
  // read effect below owns `state` and `nonce` so they are left untouched.
  useEffect(() => {
    setQuery('');
    setCollapsed(previous => (previous.size === 0 ? previous : new Set<string>()));
    setSelected(previous => (previous.size === 0 ? previous : new Set<string>()));
    setRenaming(null);
    setRenameValue('');
    setGroupName('');
    setDragKeys(previous => (previous.size === 0 ? previous : new Set<string>()));
    setRowMenu(null);
    setSelectionError('');
    setZoomError('');
    setEraseError('');
  }, [documentLabel]);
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
    const documentAtStart = documentRef.current;
    void shell.submitCommand(zoomCommand).catch((reason: unknown) => {
      if (documentRef.current !== documentAtStart) return;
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
    const documentAtStart = documentRef.current;
    void shell.submitCommand(eraseCommand).catch((reason: unknown) => {
      if (documentRef.current !== documentAtStart) return;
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
    const documentAtStart = documentRef.current;
    void selectBimEntities(invoke, ids).then(result => {
      if (documentRef.current !== documentAtStart) return;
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
    const documentAtStart = documentRef.current;
    void selectBimEntities(invoke, plan.ids).then(result => {
      if (documentRef.current !== documentAtStart) return;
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
  const beginDrag = (row: OutlinerRow) => {
    if (filtering || row.kind === 'group' || !row.selectable) return;
    const key = outlinerRowKey(row);
    setDragKeys(selected.has(key) ? selected : new Set([key]));
  };
  const rowDragOver = (row: OutlinerRow, event: React.DragEvent<HTMLLIElement>) => {
    if (filtering || row.kind !== 'group') return;
    if (groupEditCommand(row.label, 'ADD', selectedOutlinerIds(rows, dragKeys)) !== null) {
      event.preventDefault();
    }
  };
  const rowDrop = (row: OutlinerRow, event: React.DragEvent<HTMLLIElement>) => {
    event.preventDefault();
    event.stopPropagation();
    dropOnGroup(row);
  };
  const groupSelected = () => {
    const ids = selectedOutlinerIds(rows, selected);
    const command = groupCreateCommand(groupName);
    if (ids.length === 0 || command === null) return;
    setSelectionError('');
    const documentAtStart = documentRef.current;
    void selectBimEntities(invoke, ids).then(result => {
      if (documentRef.current !== documentAtStart) return;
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
    const documentAtStart = documentRef.current;
    void selectBimEntities(invoke, row.selectIds).then(result => {
      if (documentRef.current !== documentAtStart) return;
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
    const documentAtStart = documentRef.current;
    void selectBimEntities(invoke, row.selectIds).then(result => {
      if (documentRef.current !== documentAtStart) return;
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
  // ContextMenu and Shift+F10 on the focused name button open the existing row
  // menu at the button's left/bottom edge. The menu's own dismiss/run paths
  // already restore focus to the trigger captured here.
  const openRowMenuForKey = (
    key: string,
    event: React.KeyboardEvent<HTMLButtonElement>,
    composing: boolean,
    modifiers: OutlinerRowMenuKeyModifiers,
  ): boolean => {
    if (!isOutlinerRowMenuKey(event.key, composing, modifiers, {
      renaming: renaming !== null,
      rowMenu: rowMenu !== null,
    })) return false;
    const row = rows.find(candidate => outlinerRowKey(candidate) === key);
    if (row === undefined) return false;
    event.preventDefault();
    event.stopPropagation();
    // The same selection contract as a right-click: an unselected selectable
    // row is selected through the one wire before its menu opens.
    if (row.selectable && !selected.has(outlinerRowKey(row))) select(row, false);
    const rect = event.currentTarget.getBoundingClientRect();
    setRowMenu({
      key: outlinerRowKey(row),
      x: rect.left,
      y: rect.bottom,
      trigger: event.currentTarget,
    });
    return true;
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
    const composing = event.nativeEvent.isComposing || event.keyCode === 229;
    const modifiers = {
      ctrl: event.ctrlKey,
      alt: event.altKey,
      meta: event.metaKey,
      shift: event.shiftKey,
    };
    if (openRowMenuForKey(key, event, composing, modifiers)) return;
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
      composing,
      modifiers,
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
  const ungroupDragOver = (event: React.DragEvent<HTMLDivElement>) => {
    if (!filtering && ungroupCommands(rows, dragKeys).length > 0) event.preventDefault();
  };
  const ungroupDrop = (event: React.DragEvent<HTMLDivElement>) => {
    event.preventDefault();
    if (!filtering) dropToUngroup();
  };
  const showAllHidden = () => {
    shell.runCommand('UNISOLATEOBJECTS');
    setNonce(value => value + 1);
  };
  return (
    <div className="concept-outlinerpanel">
      <OutlinerToolbar
        query={query}
        onQueryChange={setQuery}
        canExpandOrCollapse={canExpandOrCollapse}
        expandAllTitle={expandAllTitle}
        collapseAllTitle={collapseAllTitle}
        expandAll={expandAll}
        collapseAll={collapseAll}
      />
      <OutlinerBodyHeader
        zoomTitle={zoomTitle}
        zoomDisabled={zoomCommand === null}
        zoomToSelection={zoomToSelection}
        eraseTitle={eraseTitle}
        eraseDisabled={eraseCommand === null}
        eraseSelection={eraseSelection}
        zoomError={zoomError}
        eraseError={eraseError}
        filtering={filtering}
        showFilterSummary={filtering && rows.length > 0}
        filterCount={view.filter.matchedKeys.size}
        groupName={groupName}
        onGroupNameChange={setGroupName}
        groupDisabled={selectedOutlinerIds(rows, selected).length === 0
          || groupCreateCommand(groupName) === null
          || !shell.canCommand('GROUP')}
        groupSelected={groupSelected}
        phase={state.phase}
        reason={state.reason}
        selectionError={selectionError}
      />
      <OutlinerList
        rows={rows}
        visible={visible}
        loading={state.phase === 'loading'}
        filterQuery={view.filter.query}
        matchedKeys={view.filter.matchedKeys}
        filtering={filtering}
        collapsed={collapsed}
        selected={selected}
        renaming={renaming}
        renameValue={renameValue}
        renameInputRef={renameInputRef}
        rowMenuOpen={rowMenu !== null}
        eraseAvailable={eraseCommand !== null}
        gates={{
          canGroupEdit: shell.canCommand('GROUPEDIT'),
          canReorder: shell.canCommand('DRAWORDER'),
          canShow: shell.canCommand('SHOWOBJECTS'),
          canHide: shell.canCommand('HIDEOBJECTS'),
        }}
        canRenameRow={canRenameRow}
        onToggle={toggle}
        onSelect={select}
        onDragStart={beginDrag}
        onDragOver={rowDragOver}
        onDrop={rowDrop}
        onReorder={reorder}
        onHide={hide}
        onShow={show}
        onRemoveFromGroup={removeFromGroup}
        onBeginRename={beginRename}
        onCommitRename={commitRename}
        onCancelRename={() => setRenaming(null)}
        onChangeRenameValue={setRenameValue}
        onOpenMenu={openRowMenu}
        onRowKeyDown={rowRenameKeyDown}
        onNameKeyDown={outlinerRowNameKeyDown}
        onNameDoubleClick={rowRenameDoubleClick}
        onUngroupDragOver={ungroupDragOver}
        onUngroupDrop={ungroupDrop}
        truncated={state.answer !== null && state.answer.truncated}
        total={state.answer?.total ?? 0}
        hasHidden={rows.some(row => row.hidden)}
        showAllDisabled={!shell.canCommand('UNISOLATEOBJECTS')}
        onShowAll={showAllHidden}
      />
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
