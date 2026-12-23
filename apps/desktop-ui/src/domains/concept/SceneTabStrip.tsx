// The display-only Scene Tabs tab strip and its message row, split out of
// `ConceptSceneTabs.tsx`: the tab list, the inline rename field, the empty
// sentence, the add-scene control and the alert row with its retry button.
// The strip body keeps every state owner (read data, pending action, problem,
// inline rename, context menu), the host read, the command funnel, the active
// store, focus return and the window/tab keyboard handlers; this module only
// renders values and callbacks it is handed.
import type { KeyboardEvent, MouseEvent, RefObject } from 'react';
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { sceneRenameProblemText } from './scenes-panel.ts';
import type { SceneRenameProblem } from './scenes-panel.ts';
import { sceneTabsFailureText } from './scene-tabs.ts';
import type { SceneTabsActionFailure } from './scene-tabs.ts';

/** The controlled inline rename field values owned by the strip body. */
export interface SceneTabStripRename {
  readonly from: string;
  readonly draft: string;
  readonly problem: SceneRenameProblem | null;
}

/** The strip body's callbacks the tab-strip view wires to its DOM events. */
export interface SceneTabStripActions {
  readonly queueRestore: (name: string, detail: number) => void;
  readonly openTabMenu: (name: string, event: MouseEvent<HTMLButtonElement>) => void;
  readonly openTabMenuByKey: (name: string, event: KeyboardEvent<HTMLButtonElement>) => boolean;
  readonly beginRename: (name: string) => void;
  readonly changeRenameDraft: (value: string) => void;
  readonly submitRename: () => void;
  readonly cancelRename: () => void;
  readonly renameBlur: () => void;
  readonly addScene: () => void;
}

/** The props the strip body passes to the tab-strip view. */
export interface SceneTabStripProps extends SceneTabStripActions {
  readonly scenes: readonly { readonly name: string }[];
  readonly active: string | null;
  readonly rename: SceneTabStripRename | null;
  readonly renameInputRef: RefObject<HTMLInputElement | null>;
  readonly canScene: boolean;
  readonly busy: boolean;
  readonly restoreDisabled: boolean;
  readonly addDisabled: boolean;
  readonly loading: boolean;
  readonly phase: 'idle' | 'loading' | 'ready' | 'error';
}

/** The tab list, rename field, empty sentence and add control. */
export function SceneTabStrip({
  scenes,
  active,
  rename,
  renameInputRef,
  canScene,
  busy,
  restoreDisabled,
  addDisabled,
  loading,
  phase,
  queueRestore,
  openTabMenu,
  openTabMenuByKey,
  beginRename,
  changeRenameDraft,
  submitRename,
  cancelRename,
  renameBlur,
  addScene,
}: SceneTabStripProps) {
  const { t } = useI18n();
  const emptyText = scenes.length === 0
    ? loading
      ? t('concept.scene_tabs.loading')
      : phase === 'ready'
        ? t('concept.scene_tabs.empty')
        : null
    : null;
  return (
    <div className="concept-scene-tabs__strip">
      <div
        className="concept-scene-tabs__tablist"
        role="tablist"
        aria-label={t('concept.scene_tabs.label')}
      >
        {scenes.map(scene => {
          const selected = active === scene.name;
          if (rename !== null && rename.from === scene.name) {
            return (
              <div
                key={scene.name}
                className={[
                  'concept-scene-tabs__tab',
                  'concept-scene-tabs__tab--editing',
                  selected ? 'is-active' : '',
                ].filter(Boolean).join(' ')}
              >
                <input
                  ref={renameInputRef}
                  type="text"
                  className="concept-scene-tabs__rename-input"
                  value={rename.draft}
                  aria-label={t('concept.scene_tabs.rename_input')}
                  aria-invalid={rename.problem !== null ? true : undefined}
                  placeholder={t('concept.scene_tabs.rename_input')}
                  autoFocus
                  readOnly={busy}
                  onFocus={event => { event.currentTarget.select(); }}
                  onChange={event => {
                    const value = event.currentTarget.value;
                    changeRenameDraft(value);
                  }}
                  onKeyDown={event => {
                    if (event.nativeEvent.isComposing) return;
                    if (event.key === 'Enter') {
                      event.preventDefault();
                      event.stopPropagation();
                      submitRename();
                    } else if (event.key === 'Escape') {
                      event.preventDefault();
                      event.stopPropagation();
                      cancelRename();
                    }
                  }}
                  onBlur={() => {
                    renameBlur();
                  }}
                />
              </div>
            );
          }
          return (
            <button
              key={scene.name}
              type="button"
              role="tab"
              aria-selected={selected}
              aria-keyshortcuts="F2"
              className={['concept-scene-tabs__tab', selected ? 'is-active' : ''].filter(Boolean).join(' ')}
              disabled={restoreDisabled}
              title={canScene ? scene.name : t('concept.scene_tabs.unavailable')}
              onClick={event => { queueRestore(scene.name, event.detail); }}
              onContextMenu={event => { openTabMenu(scene.name, event); }}
              onDoubleClick={event => {
                event.preventDefault();
                beginRename(scene.name);
              }}
              onKeyDown={event => {
                if (openTabMenuByKey(scene.name, event)) return;
                if (event.key === 'F2') {
                  event.preventDefault();
                  event.stopPropagation();
                  beginRename(scene.name);
                }
              }}
            >
              <span className="concept-scene-tabs__label">{scene.name}</span>
            </button>
          );
        })}
      </div>
      {emptyText !== null ? (
        <span className="concept-scene-tabs__empty">{emptyText}</span>
      ) : null}
      <button
        type="button"
        className="concept-scene-tabs__add"
        aria-label={t('concept.scene_tabs.add')}
        title={addDisabled ? t('concept.scene_tabs.unavailable') : t('concept.scene_tabs.add')}
        disabled={addDisabled}
        onClick={addScene}
      >
        <Icon name="plus" size={14} />
      </button>
    </div>
  );
}

/** The read data the message row reads (phase and error sentence). */
export interface SceneTabsMessageData {
  readonly phase: 'idle' | 'loading' | 'ready' | 'error';
  readonly reason: string;
}

/** One failed scene action as the message row renders it. */
export interface SceneTabsMessageProblem {
  readonly action: 'restore' | 'save' | 'rename' | 'update' | 'delete';
  readonly failure: SceneTabsActionFailure;
}

/** The props the strip body passes to the message row. */
export interface SceneTabsMessageProps {
  readonly data: SceneTabsMessageData;
  readonly problem: SceneTabsMessageProblem | null;
  readonly rename: SceneTabStripRename | null;
  readonly onRetry: () => void;
}

/** The failure, rename-problem and read-error row with its retry control. */
export function SceneTabsMessage({
  data,
  problem,
  rename,
  onRetry,
}: SceneTabsMessageProps) {
  const { t } = useI18n();
  const problemText = problem === null
    ? null
    : sceneTabsFailureText(t, problem.action, problem.failure);
  const renameProblemText = rename !== null && rename.problem !== null
    ? sceneRenameProblemText(t, rename.problem)
    : null;
  const dataText = data.phase === 'error'
    ? t('concept.scene_tabs.read_error', { reason: data.reason })
    : null;
  return problemText !== null || renameProblemText !== null || dataText !== null ? (
    <div className="concept-scene-tabs__message" role="alert">
      {problemText !== null ? (
        <span className="concept-scene-tabs__message-text">{problemText}</span>
      ) : null}
      {renameProblemText !== null ? (
        <span className="concept-scene-tabs__message-text">{renameProblemText}</span>
      ) : null}
      {dataText !== null ? (
        <span className="concept-scene-tabs__message-text">{dataText}</span>
      ) : null}
      {data.phase === 'error' ? (
        <button
          type="button"
          className="concept-scene-tabs__retry"
          onClick={onRetry}
        >
          {t('concept.scene_tabs.retry')}
        </button>
      ) : null}
    </div>
  ) : null;
}
