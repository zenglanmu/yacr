// The Scenes panel row list, split out of `ConceptScenesPanel.tsx` so both
// files stay under the code-file ceiling. The body keeps every piece of shared
// state, every handler, the playback timer and the command funnel; this module
// only renders the list, each row's main button, neutral thumbnail, row facts,
// active marker, confirmation strip and inline rename editor from explicit
// props. It never imports the shell, the active store or the row menu.
import type { KeyboardEvent, MouseEvent } from 'react';
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { scenePanelMeta } from './scenes-panel.ts';
import type { SceneRow } from './scenes.ts';

interface ScenePanelRowsProps {
  readonly scenes: readonly SceneRow[];
  readonly active: string | null;
  readonly canScene: boolean;
  readonly busy: boolean;
  readonly unavailableTitle: string;
  readonly restoreDisabled: boolean;
  readonly renaming: string | null;
  readonly confirmDelete: string | null;
  readonly menuOpen: boolean;
  readonly renameDraft: string;
  readonly renameProblemText: string | null;
  readonly onContextMenu: (rowName: string, event: MouseEvent<HTMLLIElement>) => void;
  readonly onRestore: (rowName: string) => void;
  readonly onDeleteRequest: (rowName: string) => void;
  readonly onConfirmDelete: (rowName: string) => void;
  readonly onCancelDelete: () => void;
  readonly onRowKeyDown: (rowName: string, event: KeyboardEvent<HTMLButtonElement>) => void;
  readonly onRenameDraftChange: (raw: string) => void;
  readonly onRenameKeyDown: (event: KeyboardEvent<HTMLInputElement>) => void;
  readonly onSubmitRename: () => void;
  readonly onCancelRename: () => void;
}

interface ScenePanelRowProps {
  readonly name: string;
  readonly isActive: boolean;
  readonly meta: readonly string[];
  readonly canScene: boolean;
  readonly busy: boolean;
  readonly unavailableTitle: string;
  readonly restoreDisabled: boolean;
  readonly renameKeyReady: boolean;
  readonly deleteKeyReady: boolean;
  readonly confirming: boolean;
  readonly renaming: boolean;
  readonly renameDraft: string;
  readonly renameProblemText: string | null;
  readonly onContextMenu: (event: MouseEvent<HTMLLIElement>) => void;
  readonly onRestore: () => void;
  readonly onDeleteRequest: () => void;
  readonly onConfirmDelete: () => void;
  readonly onCancelDelete: () => void;
  readonly onRowKeyDown: (event: KeyboardEvent<HTMLButtonElement>) => void;
  readonly onRenameDraftChange: (raw: string) => void;
  readonly onRenameKeyDown: (event: KeyboardEvent<HTMLInputElement>) => void;
  readonly onSubmitRename: () => void;
  readonly onCancelRename: () => void;
}

/**
 * The row list over the real scene rows.
 *
 * Rows keep the host's save order; each row derives only its own display facts
 * from explicit props and forwards every interaction to the body's handlers.
 */
export function ScenePanelRows({
  scenes,
  active,
  canScene,
  busy,
  unavailableTitle,
  restoreDisabled,
  renaming,
  confirmDelete,
  menuOpen,
  renameDraft,
  renameProblemText,
  onContextMenu,
  onRestore,
  onDeleteRequest,
  onConfirmDelete,
  onCancelDelete,
  onRowKeyDown,
  onRenameDraftChange,
  onRenameKeyDown,
  onSubmitRename,
  onCancelRename,
}: ScenePanelRowsProps) {
  const { t } = useI18n();
  return (
    <ul className="concept-scenespanel__list" aria-label={t('concept.scenes.list_label')}>
      {scenes.map(scene => {
        const isActive = active === scene.name;
        const meta = scenePanelMeta(scene, t('concept.scenes.three_d'));
        const renameKeyReady = !restoreDisabled && renaming === null
          && confirmDelete === null && !menuOpen;
        const deleteKeyReady = !restoreDisabled && renaming === null && !menuOpen;
        return (
          <ScenePanelRow
            key={scene.name}
            name={scene.name}
            isActive={isActive}
            meta={meta}
            canScene={canScene}
            busy={busy}
            unavailableTitle={unavailableTitle}
            restoreDisabled={restoreDisabled}
            renameKeyReady={renameKeyReady}
            deleteKeyReady={deleteKeyReady}
            confirming={confirmDelete === scene.name}
            renaming={renaming === scene.name}
            renameDraft={renameDraft}
            renameProblemText={renameProblemText}
            onContextMenu={event => { onContextMenu(scene.name, event); }}
            onRestore={() => { onRestore(scene.name); }}
            onDeleteRequest={() => { onDeleteRequest(scene.name); }}
            onConfirmDelete={() => { onConfirmDelete(scene.name); }}
            onCancelDelete={onCancelDelete}
            onRowKeyDown={event => { onRowKeyDown(scene.name, event); }}
            onRenameDraftChange={onRenameDraftChange}
            onRenameKeyDown={onRenameKeyDown}
            onSubmitRename={onSubmitRename}
            onCancelRename={onCancelRename}
          />
        );
      })}
    </ul>
  );
}

/**
 * One scene row: its main restore button, neutral thumbnail, real facts, delete
 * button and whichever inline confirmation or rename editor is open.
 */
export function ScenePanelRow({
  name,
  isActive,
  meta,
  canScene,
  busy,
  unavailableTitle,
  restoreDisabled,
  renameKeyReady,
  deleteKeyReady,
  confirming,
  renaming,
  renameDraft,
  renameProblemText,
  onContextMenu,
  onRestore,
  onDeleteRequest,
  onConfirmDelete,
  onCancelDelete,
  onRowKeyDown,
  onRenameDraftChange,
  onRenameKeyDown,
  onSubmitRename,
  onCancelRename,
}: ScenePanelRowProps) {
  const { t } = useI18n();
  return (
    <li
      className="concept-scenespanel__row"
      data-active={isActive ? 'true' : undefined}
      onContextMenu={onContextMenu}
    >
      <div className="concept-scenespanel__card">
        <button
          type="button"
          className="concept-scenespanel__scene"
          data-scene-name={name}
          aria-current={isActive ? 'true' : undefined}
          disabled={restoreDisabled}
          title={canScene ? t('concept.scenes.restore') : unavailableTitle}
          aria-keyshortcuts={renameKeyReady ? 'ArrowUp ArrowDown Home End F2 Delete' : deleteKeyReady ? 'Delete' : undefined}
          onKeyDown={onRowKeyDown}
          onClick={onRestore}
        >
          <span
            className="concept-scenespanel__thumb"
            role="img"
            aria-label={t('concept.scenes.thumbnail_unavailable')}
            title={t('concept.scenes.thumbnail_unavailable')}
          >
            <Icon name="image" size={18} />
          </span>
          <span className="concept-scenespanel__text">
            <span className="concept-scenespanel__name">{name}</span>
            {meta.length > 0 ? (
              <span className="concept-scenespanel__meta">{meta.join(' · ')}</span>
            ) : null}
          </span>
        </button>
        <button
          type="button"
          className="concept-scenespanel__delete"
          aria-label={t('concept.scenes.delete')}
          title={canScene ? t('concept.scenes.delete') : unavailableTitle}
          disabled={!canScene || busy}
          onClick={onDeleteRequest}
        >
          <Icon name="trash" size={14} />
        </button>
      </div>
      {confirming ? (
        <div className="concept-scenespanel__confirm">
          <span className="concept-scenespanel__confirm-text">
            {t('concept.scenes.delete_confirm', { name })}
          </span>
          <button
            type="button"
            className="concept-scenespanel__confirm-yes"
            disabled={!canScene || busy}
            onClick={onConfirmDelete}
          >
            {t('concept.scenes.confirm_delete')}
          </button>
          <button
            type="button"
            className="concept-scenespanel__confirm-no"
            onClick={onCancelDelete}
          >
            {t('concept.scenes.cancel')}
          </button>
        </div>
      ) : null}
      {renaming ? (
        <div className="concept-scenespanel__rename-editor">
          <input type="text" className="concept-scenespanel__rename-input" value={renameDraft} aria-label={t('concept.scenes.rename_input')} placeholder={t('concept.scenes.rename_input')} autoFocus disabled={busy} onChange={event => { onRenameDraftChange(event.currentTarget.value); }} onKeyDown={onRenameKeyDown} />
          <button type="button" className="concept-scenespanel__rename-confirm" disabled={busy || !canScene} onClick={onSubmitRename}>{t('concept.scenes.rename_confirm')}</button>
          <button type="button" className="concept-scenespanel__rename-cancel" onClick={onCancelRename}>{t('concept.scenes.cancel')}</button>
          {renameProblemText !== null ? <span className="concept-scenespanel__rename-error" role="alert">{renameProblemText}</span> : null}
        </div>
      ) : null}
    </li>
  );
}
