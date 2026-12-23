// The Manage Trays tray list, split out of `ManageTraysDialog.tsx`: the
// Default Tray plus every named tray, the inline New/Rename forms and the
// error line. The window keeps the selected tray, the draft names, the refs,
// the validation and every store write; this view only renders the values and
// callbacks it is handed.
import type { RefObject } from 'react';
import { useI18n } from '../../context.ts';
import { CONCEPT_DEFAULT_TRAY_ID } from './tray-layout.ts';
import type { ConceptTray } from './tray-layout.ts';

interface ManageTraysListProps {
  readonly trays: readonly ConceptTray[];
  readonly effectiveSelectedId: string;
  readonly newInputOpen: boolean;
  readonly newName: string;
  readonly renameTray: ConceptTray | undefined;
  readonly renameName: string;
  readonly error: string | null;
  readonly newInputRef: RefObject<HTMLInputElement | null>;
  readonly renameInputRef: RefObject<HTMLInputElement | null>;
  readonly onSelectTray: (id: string) => void;
  readonly onNewNameChange: (name: string) => void;
  readonly onSubmitNew: () => void;
  readonly onCancelNew: () => void;
  readonly onRenameNameChange: (name: string) => void;
  readonly onSubmitRename: () => void;
  readonly onCancelRename: () => void;
}

/** The left-hand tray list and its inline rename/new forms. */
export function ManageTraysList({
  trays,
  effectiveSelectedId,
  newInputOpen,
  newName,
  renameTray,
  renameName,
  error,
  newInputRef,
  renameInputRef,
  onSelectTray,
  onNewNameChange,
  onSubmitNew,
  onCancelNew,
  onRenameNameChange,
  onSubmitRename,
  onCancelRename,
}: ManageTraysListProps) {
  const { t } = useI18n();
  return (
    <div className="concept-manage-trays__column">
      <div
        id="concept-manage-trays-trays-label"
        className="concept-manage-trays__label"
      >
        {t('concept.trays.trays')}
      </div>
      <div
        className="concept-manage-trays__list"
        role="list"
        aria-labelledby="concept-manage-trays-trays-label"
      >
        <div role="listitem">
          <button
            type="button"
            className={`concept-manage-trays__tray${effectiveSelectedId === CONCEPT_DEFAULT_TRAY_ID ? ' is-selected' : ''}`}
            aria-current={effectiveSelectedId === CONCEPT_DEFAULT_TRAY_ID ? 'true' : undefined}
            onClick={() => onSelectTray(CONCEPT_DEFAULT_TRAY_ID)}
          >
            {t('concept.trays.default_tray')}
          </button>
        </div>
        {trays.map(tray => (
          <div key={tray.id} role="listitem">
            <button
              type="button"
              className={`concept-manage-trays__tray${effectiveSelectedId === tray.id ? ' is-selected' : ''}`}
              aria-current={effectiveSelectedId === tray.id ? 'true' : undefined}
              onClick={() => onSelectTray(tray.id)}
            >
              {tray.name}
            </button>
          </div>
        ))}
      </div>

      {newInputOpen ? (
        <form
          className="concept-manage-trays__edit"
          onSubmit={event => {
            event.preventDefault();
            onSubmitNew();
          }}
        >
          <input
            ref={newInputRef}
            type="text"
            className="concept-manage-trays__input"
            data-concept-tray-edit="true"
            aria-label={t('concept.trays.name_label')}
            placeholder={t('concept.trays.name_label')}
            value={newName}
            onChange={event => onNewNameChange(event.target.value)}
            onKeyDown={event => {
              if (event.key !== 'Escape') return;
              event.preventDefault();
              event.stopPropagation();
              onCancelNew();
            }}
          />
          <div className="concept-manage-trays__edit-actions">
            <button type="submit" className="concept-manage-trays__small-button">
              {t('concept.trays.create')}
            </button>
            <button type="button" className="concept-manage-trays__small-button" onClick={onCancelNew}>
              {t('concept.trays.cancel')}
            </button>
          </div>
        </form>
      ) : renameTray !== undefined ? (
        <form
          className="concept-manage-trays__edit"
          onSubmit={event => {
            event.preventDefault();
            onSubmitRename();
          }}
        >
          <input
            ref={renameInputRef}
            type="text"
            className="concept-manage-trays__input"
            data-concept-tray-edit="true"
            aria-label={t('concept.trays.name_label')}
            value={renameName}
            onChange={event => onRenameNameChange(event.target.value)}
            onKeyDown={event => {
              if (event.key !== 'Escape') return;
              event.preventDefault();
              event.stopPropagation();
              onCancelRename();
            }}
          />
          <div className="concept-manage-trays__edit-actions">
            <button type="submit" className="concept-manage-trays__small-button">
              {t('concept.trays.apply_name')}
            </button>
            <button type="button" className="concept-manage-trays__small-button" onClick={onCancelRename}>
              {t('concept.trays.cancel')}
            </button>
          </div>
        </form>
      ) : null}
      {error !== null ? (
        <p role="alert" className="concept-manage-trays__error">{error}</p>
      ) : null}
    </div>
  );
}
