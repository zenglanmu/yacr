// The Manage Trays window chrome, split out of `ManageTraysDialog.tsx`:
// the title bar (title and close-x) and the right-hand action column (New,
// Rename, Delete and Close). The window owns the open state, the rename and
// delete flows and every store write; these views only render the values and
// callbacks they are handed.
import type { RefObject } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n } from '../../context.ts';

interface ManageTraysTitlebarProps {
  readonly onClose: () => void;
}

interface ManageTraysActionsProps {
  readonly canManageCustom: boolean;
  readonly deleteButtonRef: RefObject<HTMLButtonElement | null>;
  readonly onNew: () => void;
  readonly onRename: () => void;
  readonly onDelete: () => void;
  readonly onClose: () => void;
}

/** The title bar of Manage Trays. */
export function ManageTraysTitlebar({ onClose }: ManageTraysTitlebarProps) {
  const { t } = useI18n();
  return (
    <header className="concept-manage-trays__titlebar">
      <h2 id="concept-manage-trays-title" className="concept-manage-trays__title">
        {t('concept.trays.title')}
      </h2>
      <button
        type="button"
        className="concept-manage-trays__close-x"
        aria-label={t('concept.trays.close')}
        title={t('concept.trays.close')}
        onClick={onClose}
      >
        <Icon name="close" size={12} />
      </button>
    </header>
  );
}

/** The action column of Manage Trays. */
export function ManageTraysActions({
  canManageCustom,
  deleteButtonRef,
  onNew,
  onRename,
  onDelete,
  onClose,
}: ManageTraysActionsProps) {
  const { t } = useI18n();
  const defaultFixed = t('concept.trays.default_fixed');
  return (
    <div className="concept-manage-trays__actions">
      <button
        type="button"
        className="concept-manage-trays__button"
        onClick={onNew}
      >
        {t('concept.trays.new')}
      </button>
      <button
        type="button"
        className="concept-manage-trays__button"
        title={canManageCustom ? undefined : defaultFixed}
        disabled={!canManageCustom}
        onClick={onRename}
      >
        {t('concept.trays.rename')}
      </button>
      <button
        ref={deleteButtonRef}
        type="button"
        className="concept-manage-trays__button"
        title={canManageCustom ? undefined : defaultFixed}
        disabled={!canManageCustom}
        onClick={onDelete}
      >
        {t('concept.trays.delete')}
      </button>
      <button
        type="button"
        className="concept-manage-trays__button concept-manage-trays__button--close"
        onClick={onClose}
      >
        {t('concept.trays.close')}
      </button>
    </div>
  );
}
