// One painted Outliner row, split out of `outliner-body.tsx` so that file stays
// under the code-file ceiling. The body owns every piece of state, the drag /
// collapse / rename / erase / context-menu handlers and the host command
// funnel; this module only renders the row's presentation and forwards the
// row's gestures through the callbacks it is given.
import React from 'react';
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { outlinerRowIcon } from '../concept/outliner.ts';
import type { OutlinerRow as OutlinerRowModel } from '../concept/outliner.ts';

export interface OutlinerRowProps {
  readonly row: OutlinerRowModel;
  readonly rowKey: string;
  readonly filtering: boolean;
  readonly collapsed: boolean;
  readonly selected: boolean;
  readonly renaming: boolean;
  readonly rowClass: string;
  readonly rowShortcuts: string;
  readonly canRename: boolean;
  readonly canSaveRename: boolean;
  readonly canGroupEdit: boolean;
  readonly showRenameButton: boolean;
  readonly canRemoveFromGroup: boolean;
  readonly canMoveUp: boolean;
  readonly canMoveDown: boolean;
  readonly canShow: boolean;
  readonly canHide: boolean;
  readonly renameValue: string;
  readonly renameInputRef: React.RefObject<HTMLInputElement | null>;
  readonly onToggle: (row: OutlinerRowModel) => void;
  readonly onSelect: (row: OutlinerRowModel, additive: boolean) => void;
  readonly onDragStart: (row: OutlinerRowModel) => void;
  readonly onDragOver: (row: OutlinerRowModel, event: React.DragEvent<HTMLLIElement>) => void;
  readonly onDrop: (row: OutlinerRowModel, event: React.DragEvent<HTMLLIElement>) => void;
  readonly onReorder: (row: OutlinerRowModel, direction: 'up' | 'down') => void;
  readonly onHide: (row: OutlinerRowModel) => void;
  readonly onShow: (row: OutlinerRowModel) => void;
  readonly onRemoveFromGroup: (row: OutlinerRowModel) => void;
  readonly onBeginRename: (row: OutlinerRowModel) => void;
  readonly onCommitRename: (row: OutlinerRowModel) => void;
  readonly onCancelRename: () => void;
  readonly onChangeRenameValue: (value: string) => void;
  readonly onOpenMenu: (row: OutlinerRowModel, event: React.MouseEvent<HTMLLIElement>) => void;
  readonly onRowKeyDown: (
    row: OutlinerRowModel,
    event: React.KeyboardEvent<HTMLLIElement>,
  ) => void;
  readonly onNameKeyDown: (
    key: string,
    event: React.KeyboardEvent<HTMLButtonElement>,
  ) => void;
  readonly onNameDoubleClick: (
    row: OutlinerRowModel,
    event: React.MouseEvent<HTMLElement>,
  ) => void;
}

/**
 * One Outliner row.
 *
 * It is a pure render over the values and callbacks the body passes: caret,
 * kind glyph, inline rename editor, selectable name or member span, hidden
 * marker, eye toggle, remove-from-group, reorder, rename and the row drag /
 * context-menu gestures. Selection, collapse, rename, erase, grouping and
 * every host command stay owned by the body.
 */
export function OutlinerRow({
  row,
  rowKey,
  filtering,
  collapsed,
  selected,
  renaming,
  rowClass,
  rowShortcuts,
  canRename,
  canSaveRename,
  canGroupEdit,
  showRenameButton,
  canRemoveFromGroup,
  canMoveUp,
  canMoveDown,
  canShow,
  canHide,
  renameValue,
  renameInputRef,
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
}: OutlinerRowProps) {
  const { t } = useI18n();
  return (
    <li
      className={rowClass}
      style={{ paddingInlineStart: `${row.depth * 14}px` }}
      onContextMenu={event => onOpenMenu(row, event)}
      onKeyDown={event => onRowKeyDown(row, event)}
      draggable={!filtering && row.kind !== 'group' && row.selectable}
      onDragStart={() => onDragStart(row)}
      onDragOver={!filtering && row.kind === 'group'
        ? event => onDragOver(row, event)
        : undefined}
      onDrop={!filtering && row.kind === 'group'
        ? event => onDrop(row, event)
        : undefined}
    >
      {row.hasChildren ? (
        <button
          type="button"
          className="concept-outliner__toggle concept-outlinerpanel__toggle"
          aria-label={t(collapsed ? 'concept.outliner.expand' : 'concept.outliner.collapse')}
          aria-expanded={!(collapsed && !filtering)}
          disabled={filtering}
          title={filtering ? t('concept.outliner.filter_paused') : undefined}
          onClick={() => onToggle(row)}
        >
          <Icon name={collapsed && !filtering ? 'chevronRight' : 'chevronDown'} size={12} />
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
      {renaming ? (
        <>
          <input
            ref={renameInputRef}
            type="text"
            className="concept-scenes__name"
            value={renameValue}
            aria-label={t('concept.outliner.rename')}
            onFocus={event => { event.currentTarget.select(); }}
            onChange={event => onChangeRenameValue(event.currentTarget.value)}
            onKeyDown={event => {
              if (event.key === 'Enter') onCommitRename(row);
              if (event.key === 'Escape') onCancelRename();
            }}
          />
          <button
            type="button"
            className="concept-panel__action"
            disabled={!canSaveRename}
            onClick={() => onCommitRename(row)}
          >
            {t('concept.outliner.rename_save')}
          </button>
          <button
            type="button"
            className="concept-panel__action"
            onClick={onCancelRename}
          >
            {t('concept.outliner.rename_cancel')}
          </button>
        </>
      ) : row.selectable ? (
        <button
          type="button"
          className="concept-rows__label concept-outliner__name concept-outlinerpanel__name"
          data-outliner-key={rowKey}
          title={`${t('concept.outliner.select', { name: row.label })} · ${t('concept.outliner.name_nav_hint')}`}
          aria-pressed={selected}
          aria-keyshortcuts={rowShortcuts === '' ? undefined : rowShortcuts}
          onKeyDown={event => onNameKeyDown(rowKey, event)}
          onClick={event => {
            // The second click of a rename double-click is already
            // covered by the first click's selection; skipping it
            // keeps selection at one request and lets the double
            // click open the editor once.
            if (canRename && event.detail >= 2) return;
            onSelect(row, event.ctrlKey || event.metaKey || event.shiftKey);
          }}
          onDoubleClick={event => onNameDoubleClick(row, event)}
        >
          {row.label}
        </button>
      ) : (
        <span
          className="concept-outliner__name concept-outliner__member concept-outlinerpanel__name"
          title={t('concept.outliner.not_selectable')}
          onDoubleClick={event => onNameDoubleClick(row, event)}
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
          disabled={row.hidden ? !canShow : !canHide}
          title={t(
            row.hidden ? 'concept.outliner.show_named' : 'concept.outliner.hide_named',
            { name: row.label },
          )}
          onClick={() => (row.hidden ? onShow(row) : onHide(row))}
        >
          <Icon name={row.hidden ? 'eyeOff' : 'eye'} size={14} />
        </button>
      ) : null}
      {row.parentGroup !== null && row.selectable ? (
        <button
          type="button"
          className="concept-outlinerpanel__iconbtn"
          disabled={!canRemoveFromGroup}
          aria-label={t('concept.outliner.remove_named', { name: row.parentGroup })}
          title={t('concept.outliner.remove_named', { name: row.parentGroup })}
          onClick={() => onRemoveFromGroup(row)}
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
            disabled={!canMoveUp}
            aria-label={t('concept.outliner.move_up')}
            title={filtering
              ? t('concept.outliner.filter_paused')
              : t('concept.outliner.move_up')}
            onClick={() => onReorder(row, 'up')}
          >
            <Icon name="chevronUp" size={12} />
          </button>
          <button
            type="button"
            className="concept-outlinerpanel__iconbtn"
            disabled={!canMoveDown}
            aria-label={t('concept.outliner.move_down')}
            title={filtering
              ? t('concept.outliner.filter_paused')
              : t('concept.outliner.move_down')}
            onClick={() => onReorder(row, 'down')}
          >
            <Icon name="chevronDown" size={12} />
          </button>
        </>
      ) : null}
      {showRenameButton ? (
        <button
          type="button"
          className="concept-outlinerpanel__iconbtn"
          disabled={!canGroupEdit}
          aria-label={t('concept.outliner.rename')}
          title={t('concept.outliner.rename')}
          onClick={() => onBeginRename(row)}
        >
          <Icon name="pencil" size={12} />
        </button>
      ) : null}
    </li>
  );
}
