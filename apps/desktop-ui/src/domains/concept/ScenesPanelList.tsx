// The Scenes panel list view, split out of `ConceptScenesPanel.tsx`: the empty
// loading state, the row list and the truncated-list note. It is display-only
// and forwards every row interaction to the body's handlers, which keep the
// shared state, the menu model, the playback timer and the command funnel.
import type { KeyboardEvent, MouseEvent } from 'react';
import { useI18n } from '../../context.ts';
import { ScenePanelRows } from './ScenePanelRow.tsx';
import type { SceneRow } from './scenes.ts';

interface ScenesPanelListProps {
  readonly scenes: readonly SceneRow[];
  /** The full stored row count, so a filter with no matches is not empty/loading. */
  readonly sceneCount: number;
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
  readonly errorPhase: boolean;
  readonly loading: boolean;
  readonly truncated: boolean;
  readonly total: number;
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

/** The Scenes panel empty/loading state, row list and truncated note. */
export function ScenesPanelList({
  scenes,
  sceneCount,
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
  errorPhase,
  loading,
  truncated,
  total,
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
}: ScenesPanelListProps) {
  const { t } = useI18n();
  return (
    <>
      {scenes.length === 0 ? (
        !errorPhase ? (
          sceneCount > 0 ? (
            <p className="concept-scenespanel__state" role="status">
              {t('concept.scenes.no_matches')}
            </p>
          ) : (
            <p className="concept-scenespanel__state">
              {loading ? t('concept.scenes.loading') : t('concept.scenes.empty')}
            </p>
          )
        ) : null
      ) : (
        <ScenePanelRows
          scenes={scenes} active={active} canScene={canScene} busy={busy}
          unavailableTitle={unavailableTitle} restoreDisabled={restoreDisabled}
          renaming={renaming} confirmDelete={confirmDelete} menuOpen={menuOpen}
          renameDraft={renameDraft} renameProblemText={renameProblemText}
          onContextMenu={onContextMenu}
          onRestore={onRestore}
          onDeleteRequest={onDeleteRequest}
          onConfirmDelete={onConfirmDelete}
          onCancelDelete={onCancelDelete} onRowKeyDown={onRowKeyDown}
          onRenameDraftChange={onRenameDraftChange}
          onRenameKeyDown={onRenameKeyDown}
          onSubmitRename={onSubmitRename} onCancelRename={onCancelRename}
        />
      )}
      {truncated ? (
        <p className="concept-scenespanel__note">
          {t('concept.scenes.truncated', { shown: scenes.length, total })}
        </p>
      ) : null}
    </>
  );
}
