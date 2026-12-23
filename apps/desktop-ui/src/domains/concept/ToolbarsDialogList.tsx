// The Toolbars window list page, split out of `ConceptToolbarsDialog.tsx`:
// the built-in and custom toolbar rows with their visibility checkboxes and
// the Reset/Reset All/New/Rename/Edit Tools/Delete buttons. The window keeps
// the shared state, the store reads and every write; this view only renders
// the rows it is handed and forwards each gesture through a callback.
import { useI18n } from '../../context.ts';
import type { ConceptToolbarId } from './toolbar-prefs.ts';

export type ToolbarsDialogSelection =
  | { readonly kind: 'builtin'; readonly id: ConceptToolbarId }
  | { readonly kind: 'custom'; readonly id: string };

export interface ToolbarsDialogBuiltinRow {
  readonly id: ConceptToolbarId;
  readonly labelKey: string;
  readonly visible: boolean;
}

export interface ToolbarsDialogCustomRow {
  readonly id: string;
  readonly name: string;
  readonly visible: boolean;
}

interface ToolbarsDialogListProps {
  readonly builtinRows: readonly ToolbarsDialogBuiltinRow[];
  readonly customRows: readonly ToolbarsDialogCustomRow[];
  readonly selected: ToolbarsDialogSelection | null;
  readonly selectedIsHidden: boolean;
  readonly canManageCustom: boolean;
  readonly onSelectBuiltin: (id: ConceptToolbarId) => void;
  readonly onToggleBuiltin: (id: ConceptToolbarId, checked: boolean) => void;
  readonly onSelectCustom: (id: string) => void;
  readonly onToggleCustom: (id: string, checked: boolean) => void;
  readonly onResetSelected: () => void;
  readonly onResetAll: () => void;
  readonly onNew: () => void;
  readonly onRename: () => void;
  readonly onEditTools: () => void;
  readonly onDelete: () => void;
}

/** The scrollable toolbar list and its action row. */
export function ToolbarsDialogList({
  builtinRows,
  customRows,
  selected,
  selectedIsHidden,
  canManageCustom,
  onSelectBuiltin,
  onToggleBuiltin,
  onSelectCustom,
  onToggleCustom,
  onResetSelected,
  onResetAll,
  onNew,
  onRename,
  onEditTools,
  onDelete,
}: ToolbarsDialogListProps) {
  const { t } = useI18n();
  return (
    <>
      <ul className="concept-toolbars__list" aria-label={t('concept.toolbars.list_label')}>
        {builtinRows.map(row => {
          const checkboxId = `concept-toolbars-check-${row.id}`;
          const rowSelected = selected?.kind === 'builtin' && selected.id === row.id;
          return (
            <li
              key={row.id}
              className={`concept-toolbars__row${rowSelected ? ' is-selected' : ''}`}
              onPointerDown={() => onSelectBuiltin(row.id)}
            >
              <input
                id={checkboxId}
                type="checkbox"
                className="concept-toolbars__check"
                checked={row.visible}
                onFocus={() => onSelectBuiltin(row.id)}
                onChange={event => {
                  onToggleBuiltin(row.id, event.target.checked);
                }}
              />
              <label htmlFor={checkboxId} className="concept-toolbars__check-label">
                {t(row.labelKey)}
              </label>
            </li>
          );
        })}
        {customRows.map(row => {
          const checkboxId = `concept-toolbars-check-${row.id}`;
          const rowSelected = selected?.kind === 'custom' && selected.id === row.id;
          return (
            <li
              key={row.id}
              className={`concept-toolbars__row${rowSelected ? ' is-selected' : ''}`}
              onPointerDown={() => onSelectCustom(row.id)}
            >
              <input
                id={checkboxId}
                type="checkbox"
                className="concept-toolbars__check"
                checked={row.visible}
                onFocus={() => onSelectCustom(row.id)}
                onChange={event => {
                  onToggleCustom(row.id, event.target.checked);
                }}
              />
              <label htmlFor={checkboxId} className="concept-toolbars__check-label">
                {row.name}
              </label>
            </li>
          );
        })}
      </ul>

      <div className="concept-toolbars__actions">
        <button
          type="button"
          className="concept-toolbars__button concept-toolbars__button--reset"
          title={t('concept.toolbars.reset_hint')}
          disabled={!selectedIsHidden}
          onClick={onResetSelected}
        >
          {t('concept.toolbars.reset')}
        </button>
        <button
          type="button"
          className="concept-toolbars__button"
          onClick={onResetAll}
        >
          {t('concept.toolbars.reset_all')}
        </button>
        <button
          type="button"
          className="concept-toolbars__button"
          onClick={onNew}
        >
          {t('concept.toolbars.new')}
        </button>
        <button
          type="button"
          className="concept-toolbars__button"
          title={canManageCustom ? undefined : t('concept.toolbars.select_custom_hint')}
          aria-describedby={canManageCustom ? undefined : 'concept-toolbars-custom-hint'}
          disabled={!canManageCustom}
          onClick={onRename}
        >
          {t('concept.toolbars.rename')}
        </button>
        <button
          type="button"
          className="concept-toolbars__button"
          title={canManageCustom ? undefined : t('concept.toolbars.select_custom_hint')}
          aria-describedby={canManageCustom ? undefined : 'concept-toolbars-custom-hint'}
          disabled={!canManageCustom}
          onClick={onEditTools}
        >
          {t('concept.toolbars.edit_tools')}
        </button>
        <button
          type="button"
          className="concept-toolbars__button"
          title={canManageCustom ? undefined : t('concept.toolbars.select_custom_hint')}
          aria-describedby={canManageCustom ? undefined : 'concept-toolbars-custom-hint'}
          disabled={!canManageCustom}
          onClick={onDelete}
        >
          {t('concept.toolbars.delete')}
        </button>
        <span id="concept-toolbars-custom-hint" className="sr-only">
          {t('concept.toolbars.select_custom_hint')}
        </span>
      </div>
    </>
  );
}
