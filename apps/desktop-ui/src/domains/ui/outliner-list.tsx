// The Outliner row list, empty/loading states, ungroup drop zone, truncation
// note and show-all button, split out of `outliner-body.tsx` so the body keeps
// the row state, handlers, menu model and command dispatch. This module only
// renders the props and callbacks the body hands it, folding the capability
// gates and pure row-model helpers into the row's presentation flags; no
// state, command, IPC, storage or stylesheet lives here.
import type { DragEvent, KeyboardEvent, MouseEvent, RefObject } from 'react';
import { useI18n } from '../../context.ts';
import {
  groupEditCommand,
  groupRenameCommand,
  outlinerRowDeletable,
  outlinerRowKey,
  reorderPlan,
} from '../concept/outliner.ts';
import type { OutlinerRow } from '../concept/outliner.ts';
import { OutlinerRow as OutlinerRowView } from './outliner-row.tsx';

export interface OutlinerListGates {
  readonly canGroupEdit: boolean;
  readonly canReorder: boolean;
  readonly canShow: boolean;
  readonly canHide: boolean;
}

export interface OutlinerListProps {
  readonly rows: readonly OutlinerRow[];
  readonly visible: readonly OutlinerRow[];
  readonly loading: boolean;
  readonly filterQuery: string;
  readonly matchedKeys: ReadonlySet<string>;
  readonly filtering: boolean;
  readonly collapsed: ReadonlySet<string>;
  readonly selected: ReadonlySet<string>;
  readonly renaming: string | null;
  readonly renameValue: string;
  readonly renameInputRef: RefObject<HTMLInputElement | null>;
  readonly rowMenuOpen: boolean;
  readonly eraseAvailable: boolean;
  readonly gates: OutlinerListGates;
  readonly canRenameRow: (row: OutlinerRow) => boolean;
  readonly onToggle: (row: OutlinerRow) => void;
  readonly onSelect: (row: OutlinerRow, additive: boolean) => void;
  readonly onDragStart: (row: OutlinerRow) => void;
  readonly onDragOver: (row: OutlinerRow, event: DragEvent<HTMLLIElement>) => void;
  readonly onDrop: (row: OutlinerRow, event: DragEvent<HTMLLIElement>) => void;
  readonly onReorder: (row: OutlinerRow, direction: 'up' | 'down') => void;
  readonly onHide: (row: OutlinerRow) => void;
  readonly onShow: (row: OutlinerRow) => void;
  readonly onRemoveFromGroup: (row: OutlinerRow) => void;
  readonly onBeginRename: (row: OutlinerRow) => void;
  readonly onCommitRename: (row: OutlinerRow) => void;
  readonly onCancelRename: () => void;
  readonly onChangeRenameValue: (value: string) => void;
  readonly onOpenMenu: (row: OutlinerRow, event: MouseEvent<HTMLLIElement>) => void;
  readonly onRowKeyDown: (
    row: OutlinerRow,
    event: KeyboardEvent<HTMLLIElement>,
  ) => void;
  readonly onNameKeyDown: (
    key: string,
    event: KeyboardEvent<HTMLButtonElement>,
  ) => void;
  readonly onNameDoubleClick: (
    row: OutlinerRow,
    event: MouseEvent<HTMLElement>,
  ) => void;
  readonly onUngroupDragOver: (event: DragEvent<HTMLDivElement>) => void;
  readonly onUngroupDrop: (event: DragEvent<HTMLDivElement>) => void;
  readonly truncated: boolean;
  readonly total: number;
  readonly hasHidden: boolean;
  readonly showAllDisabled: boolean;
  readonly onShowAll: () => void;
}

/**
 * The Outliner row list and its surrounding list states.
 *
 * An empty answer shows loading or empty copy; a query with no match shows
 * the query through the shared copy; otherwise the visible rows render with the
 * body's callbacks and capability gates. The ungroup drop zone, truncation note
 * and show-all button keep their existing order after the list.
 */
export function OutlinerList({
  rows,
  visible,
  loading,
  filterQuery,
  matchedKeys,
  filtering,
  collapsed,
  selected,
  renaming,
  renameValue,
  renameInputRef,
  rowMenuOpen,
  eraseAvailable,
  gates,
  canRenameRow,
  onToggle,
  onSelect,
  onDragStart,
  onDragOver,
  onDrop,
  onReorder,
  onHide,
  onShow,
  onRemoveFromGroup,
  onBeginRename,
  onCommitRename,
  onCancelRename,
  onChangeRenameValue,
  onOpenMenu,
  onRowKeyDown,
  onNameKeyDown,
  onNameDoubleClick,
  onUngroupDragOver,
  onUngroupDrop,
  truncated,
  total,
  hasHidden,
  showAllDisabled,
  onShowAll,
}: OutlinerListProps) {
  const { t } = useI18n();
  return (
    <>
      {rows.length === 0 ? (
        <p className="concept-panel__hint">
          {loading ? t('concept.outliner.loading') : t('concept.outliner.empty')}
        </p>
      ) : visible.length === 0 ? (
        <p className="concept-panel__hint" role="status">
          {t('concept.outliner.no_match', { query: filterQuery })}
        </p>
      ) : (
        <ul className="concept-outliner">
          {visible.map(row => {
            const key = outlinerRowKey(row);
            const isSelected = selected.has(key);
            const rowDeletable = outlinerRowDeletable(
              row,
              selected,
              renaming !== null,
              rowMenuOpen,
            ) && eraseAvailable;
            const rowShortcuts = [
              canRenameRow(row) ? 'F2' : null,
              rowDeletable ? 'Delete' : null,
            ].filter((shortcut): shortcut is string => shortcut !== null).join(' ');
            const isMatch = matchedKeys.has(key);
            const rowClass = [
              'concept-outlinerpanel__row',
              isMatch ? 'concept-outlinerpanel__row--match' : '',
              row.hidden ? 'concept-outlinerpanel__row--hidden' : '',
              isSelected ? 'concept-outlinerpanel__row--selected' : '',
            ].filter(part => part !== '').join(' ');
            return (
              <OutlinerRowView
                key={key}
                row={row}
                rowKey={key}
                filtering={filtering}
                collapsed={collapsed.has(key)}
                selected={isSelected}
                renaming={renaming === key}
                rowClass={rowClass}
                rowShortcuts={rowShortcuts}
                canRename={canRenameRow(row)}
                canSaveRename={groupRenameCommand(row.label, renameValue) !== null
                  && gates.canGroupEdit}
                canGroupEdit={gates.canGroupEdit}
                showRenameButton={renaming !== key && row.kind === 'group'
                  && groupRenameCommand(row.label, row.label) !== null}
                canRemoveFromGroup={groupEditCommand(
                  row.parentGroup,
                  'REMOVE',
                  row.selectIds,
                ) !== null && gates.canGroupEdit}
                canMoveUp={!filtering
                  && reorderPlan(rows, key, 'up') !== null
                  && gates.canReorder}
                canMoveDown={!filtering
                  && reorderPlan(rows, key, 'down') !== null
                  && gates.canReorder}
                canShow={gates.canShow}
                canHide={gates.canHide}
                renameValue={renameValue}
                renameInputRef={renameInputRef}
                onToggle={onToggle}
                onSelect={onSelect}
                onDragStart={onDragStart}
                onDragOver={onDragOver}
                onDrop={onDrop}
                onReorder={onReorder}
                onHide={onHide}
                onShow={onShow}
                onRemoveFromGroup={onRemoveFromGroup}
                onBeginRename={onBeginRename}
                onCommitRename={onCommitRename}
                onCancelRename={onCancelRename}
                onChangeRenameValue={onChangeRenameValue}
                onOpenMenu={onOpenMenu}
                onRowKeyDown={onRowKeyDown}
                onNameKeyDown={onNameKeyDown}
                onNameDoubleClick={onNameDoubleClick}
              />
            );
          })}
        </ul>
      )}
      <div
        className="concept-outliner__ungroup concept-outlinerpanel__ungroup"
        aria-disabled={filtering ? 'true' : undefined}
        title={filtering ? t('concept.outliner.filter_paused') : undefined}
        onDragOver={onUngroupDragOver}
        onDrop={onUngroupDrop}
      >
        {t('concept.outliner.drop_to_ungroup')}
      </div>
      {truncated ? (
        <p className="concept-panel__hint">
          {t('concept.outliner.truncated', {
            shown: rows.length,
            total,
          })}
        </p>
      ) : null}
      {hasHidden ? (
        <button
          type="button"
          className="concept-panel__action"
          disabled={showAllDisabled}
          onClick={onShowAll}
        >
          {t('concept.outliner.show_all')}
        </button>
      ) : null}
    </>
  );
}
