// Options > Files page.
//
// Official shape: a left category tree (the 28 Help categories in order, with
// Support File Search Path expanded to its real path rows) and a right action
// column in the official Browse/Add/Remove/Move Up/Move Down/Set Current order.
// Only Support File Search Path is editable: every path operation writes the
// whole ordered list once and confirms it by re-reading `cad_settings`; a
// refusal keeps the previous list and shows the real error. The other 27
// categories select a neutral unavailable state and show no fake paths.
//
// The product's own font-directory rows live in the Additional Settings group
// at the bottom and stay staged through the dialog's normal Apply/OK path.
import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useI18n } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import { pickDirectory } from '../options/fonts-dir.ts';
import {
  FILES_ACTIONS,
  FILES_CATEGORIES,
  FILES_INVALID_PATH,
  FILES_NOT_VISIBLE,
  SUPPORT_FILE_SEARCH_PATH_CATEGORY,
  SUPPORT_FILE_SEARCH_PATHS_KEY,
  addSupportPath,
  filesActionState,
  isSupportPathCategory,
  moveSupportPathDown,
  moveSupportPathUp,
  removeSupportPath,
  replaceSupportPath,
  sameSupportPaths,
  settleSupportPaths,
  supportPathsErrorText,
  supportPathsFromSettings,
  supportPathsPayload,
} from '../options/options-files.ts';
import type { FilesAction, FilesSelection } from '../options/options-files.ts';
import { writeSetting } from '../options/options.ts';
import type { SettingsSnapshot } from '../options/options-draft.ts';
import { PENDING_UNAVAILABLE_KEY } from '../options/options-pending.ts';
import { Button } from './primitives.tsx';

interface FilesError {
  readonly code: string;
  readonly text: string;
}

export interface OptionsFilesViewProps {
  readonly settings: SettingsSnapshot;
  readonly canPick: boolean;
  readonly renderReal: (fieldId: string) => React.ReactNode;
  readonly onSettingsAdopted: (settings: SettingsSnapshot) => void;
  /** Reads the host's latest `cad_status.error` at the moment of failure. */
  readonly readHostError: () => string | null;
}

export function OptionsFilesView({
  settings,
  canPick,
  renderReal,
  onSettingsAdopted,
  readHostError,
}: OptionsFilesViewProps) {
  const { t } = useI18n();
  const hostPaths = useMemo(() => supportPathsFromSettings(settings), [settings]);
  const hostKey = hostPaths.join('\u0000');
  const [paths, setPaths] = useState<string[]>(hostPaths);
  const [selection, setSelection] = useState<FilesSelection>({
    categoryId: SUPPORT_FILE_SEARCH_PATH_CATEGORY,
    pathIndex: null,
  });
  const [input, setInput] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<FilesError | null>(null);
  const alive = useRef(true);
  // The synchronous half of the busy gate: two actions in the same tick must
  // not both start a whole-list write before React renders the disabled state.
  const inFlight = useRef(false);

  useEffect(() => {
    alive.current = true;
    return () => { alive.current = false; };
  }, []);

  // A host snapshot change (dialog Apply/OK or our own confirmed write) is the
  // baseline. A selected path index that no longer exists falls back to the
  // category row instead of pointing at a removed entry.
  useEffect(() => {
    setPaths(hostPaths);
    setSelection(previous => {
      if (previous.categoryId !== SUPPORT_FILE_SEARCH_PATH_CATEGORY) return previous;
      if (previous.pathIndex === null) return previous;
      return previous.pathIndex < hostPaths.length
        ? previous
        : { categoryId: SUPPORT_FILE_SEARCH_PATH_CATEGORY, pathIndex: null };
    });
  }, [hostKey]);

  const showError = useCallback((code: string) => {
    setError({ code, text: supportPathsErrorText(code, t) });
  }, [t]);

  const showThrown = useCallback((thrown: unknown) => {
    const text = String(thrown ?? '').trim();
    const code = text.length > 0 ? text : FILES_INVALID_PATH;
    setError({ code, text: supportPathsErrorText(code, t) });
  }, [t]);

  /**
   * Write one whole ordered list, then re-read until the host shows it.
   * Any refusal or stale read-back keeps the previous list unchanged.
   */
  const commit = useCallback(async (
    next: readonly string[],
    nextSelection?: FilesSelection,
  ): Promise<boolean> => {
    if (busy || inFlight.current) return false;
    const previous = paths;
    const expected = supportPathsPayload(next);
    inFlight.current = true;
    setBusy(true);
    setError(null);
    const written = await writeSetting(invoke, SUPPORT_FILE_SEARCH_PATHS_KEY, expected);
    if (!alive.current) {
      inFlight.current = false;
      return false;
    }
    if (written.kind !== 'accepted') {
      inFlight.current = false;
      setBusy(false);
      showError(written.code);
      return false;
    }
    const settled = await settleSupportPaths(invoke, expected);
    if (!alive.current) {
      inFlight.current = false;
      return false;
    }
    inFlight.current = false;
    setBusy(false);
    if (settled.kind === 'ok') {
      const confirmed = supportPathsFromSettings(settled.settings);
      if (!sameSupportPaths(confirmed, expected)) {
        setPaths(previous);
        showError(FILES_NOT_VISIBLE);
        return false;
      }
      setPaths(confirmed);
      if (nextSelection) setSelection(nextSelection);
      setInput('');
      setError(null);
      onSettingsAdopted(settled.settings);
      return true;
    }
    setPaths(previous);
    if (settled.kind === 'failed') {
      showError(settled.error);
    } else {
      const current = readHostError();
      if (typeof current === 'string' && current.trim().length > 0) {
        const code = current.trim();
        setError({ code, text: supportPathsErrorText(code, t) });
      } else {
        showError(FILES_NOT_VISIBLE);
      }
    }
    return false;
  }, [busy, onSettingsAdopted, paths, readHostError, showError, t]);

  const pickAndAppend = useCallback(async () => {
    try {
      const picked = await pickDirectory(invoke);
      if (!alive.current || picked === null) return;
      const result = addSupportPath(paths, picked);
      if (!result.ok) {
        showError(result.code);
        return;
      }
      await commit(result.paths, {
        categoryId: SUPPORT_FILE_SEARCH_PATH_CATEGORY,
        pathIndex: result.paths.length - 1,
      });
    } catch (thrown) {
      if (alive.current) showThrown(thrown);
    }
  }, [commit, paths, showError, showThrown]);

  const onAdd = useCallback(() => {
    if (busy || selection.categoryId !== SUPPORT_FILE_SEARCH_PATH_CATEGORY) return;
    if (input.length > 0) {
      const result = addSupportPath(paths, input);
      if (!result.ok) {
        showError(result.code);
        return;
      }
      void commit(result.paths, {
        categoryId: SUPPORT_FILE_SEARCH_PATH_CATEGORY,
        pathIndex: result.paths.length - 1,
      });
      return;
    }
    // Empty input asks the carrier's directory picker. On a carrier without
    // one the picker call itself refuses with `unsupported-runtime: ...`, and
    // that real error is shown instead of pretending the user cancelled.
    void pickAndAppend();
  }, [busy, commit, input, paths, pickAndAppend, selection.categoryId, showError]);

  const onBrowse = useCallback(async () => {
    const index = selection.pathIndex;
    if (busy || !canPick || selection.categoryId !== SUPPORT_FILE_SEARCH_PATH_CATEGORY || index === null) {
      return;
    }
    try {
      const picked = await pickDirectory(invoke);
      if (!alive.current || picked === null) return;
      const result = replaceSupportPath(paths, index, picked);
      if (!result.ok) {
        showError(result.code);
        return;
      }
      await commit(result.paths, {
        categoryId: SUPPORT_FILE_SEARCH_PATH_CATEGORY,
        pathIndex: index,
      });
    } catch (thrown) {
      if (alive.current) showThrown(thrown);
    }
  }, [busy, canPick, commit, paths, selection.categoryId, selection.pathIndex, showError, showThrown]);

  const onRemove = useCallback(() => {
    const index = selection.pathIndex;
    if (busy || selection.categoryId !== SUPPORT_FILE_SEARCH_PATH_CATEGORY || index === null) return;
    const next = removeSupportPath(paths, index);
    if (next.length === paths.length) return;
    const nextIndex = next.length === 0 ? null : Math.min(index, next.length - 1);
    void commit(next, {
      categoryId: SUPPORT_FILE_SEARCH_PATH_CATEGORY,
      pathIndex: nextIndex,
    });
  }, [busy, commit, paths, selection.categoryId, selection.pathIndex]);

  const onMoveUp = useCallback(() => {
    const index = selection.pathIndex;
    if (busy || selection.categoryId !== SUPPORT_FILE_SEARCH_PATH_CATEGORY || index === null) return;
    const next = moveSupportPathUp(paths, index);
    if (sameSupportPaths(next, paths)) return;
    void commit(next, {
      categoryId: SUPPORT_FILE_SEARCH_PATH_CATEGORY,
      pathIndex: index - 1,
    });
  }, [busy, commit, paths, selection.categoryId, selection.pathIndex]);

  const onMoveDown = useCallback(() => {
    const index = selection.pathIndex;
    if (busy || selection.categoryId !== SUPPORT_FILE_SEARCH_PATH_CATEGORY || index === null) return;
    const next = moveSupportPathDown(paths, index);
    if (sameSupportPaths(next, paths)) return;
    void commit(next, {
      categoryId: SUPPORT_FILE_SEARCH_PATH_CATEGORY,
      pathIndex: index + 1,
    });
  }, [busy, commit, paths, selection.categoryId, selection.pathIndex]);

  const actionState = filesActionState(selection, paths.length, canPick);
  const enabledFor = (action: FilesAction): boolean => {
    switch (action.id) {
      case 'browse': return actionState.browse;
      case 'add': return actionState.add;
      case 'remove': return actionState.remove;
      case 'move_up': return actionState.moveUp;
      case 'move_down': return actionState.moveDown;
      case 'set_current': return actionState.setCurrent;
      default: return false;
    }
  };
  const onAction = (action: FilesAction) => {
    if (busy || !enabledFor(action)) return;
    switch (action.id) {
      case 'browse': void onBrowse(); break;
      case 'add': onAdd(); break;
      case 'remove': onRemove(); break;
      case 'move_up': onMoveUp(); break;
      case 'move_down': onMoveDown(); break;
      case 'set_current': break;
    }
  };

  const supportSelected = selection.categoryId === SUPPORT_FILE_SEARCH_PATH_CATEGORY;
  const supportPathSelected = supportSelected && selection.pathIndex !== null;

  return (
    <section
      className="options-files"
      aria-label={t('options.files.tree_label')}
      aria-busy={busy || undefined}
      data-options-files="true"
    >
      <div className="options-files__layout">
        <div className="options-files__browser">
          <div
            role="tree"
            aria-label={t('options.files.tree_label')}
            className="options-files__tree"
          >
            {FILES_CATEGORIES.map(category => {
              const editable = isSupportPathCategory(category.id);
              const categorySelected = selection.categoryId === category.id && selection.pathIndex === null;
              return (
                <div key={category.id} className="options-files__node">
                  <button
                    type="button"
                    role="treeitem"
                    aria-level={1}
                    aria-selected={categorySelected}
                    aria-expanded={editable ? true : undefined}
                    className={`options-files__category${categorySelected ? ' is-selected' : ''}`}
                    onClick={() => {
                      setSelection({ categoryId: category.id, pathIndex: null });
                      setError(null);
                    }}
                  >
                    {editable ? <span className="options-files__twisty" aria-hidden="true">▾</span> : null}
                    <span>{t(category.labelKey)}</span>
                  </button>
                  {editable ? (
                    <div role="group" className="options-files__children">
                      {paths.length === 0 ? (
                        <p className="options-files__empty">{t('options.files.empty')}</p>
                      ) : paths.map((path, index) => {
                        const pathSelected = selection.categoryId === category.id && selection.pathIndex === index;
                        return (
                          <button
                            key={`${index}:${path}`}
                            type="button"
                            role="treeitem"
                            aria-level={2}
                            aria-selected={pathSelected}
                            className={`options-files__path${pathSelected ? ' is-selected' : ''}`}
                            title={path}
                            onClick={() => {
                              setSelection({ categoryId: category.id, pathIndex: index });
                              setError(null);
                            }}
                          >
                            <span>{path}</span>
                          </button>
                        );
                      })}
                    </div>
                  ) : null}
                </div>
              );
            })}
          </div>
          {supportSelected ? (
            <div className="options-files__entry">
              <label className="options-files__label" htmlFor="options-files-path-input">
                {t('options.files.path_label')}
              </label>
              <input
                id="options-files-path-input"
                type="text"
                className="options-pending__input options-files__input"
                value={input}
                placeholder={t('options.files.path_placeholder')}
                disabled={busy}
                aria-invalid={error ? true : undefined}
                aria-describedby={error ? 'options-files-error' : undefined}
                onChange={event => { setInput(event.target.value); setError(null); }}
              />
            </div>
          ) : (
            <p className="options-files__unavailable" role="status">
              {t('options.files.unavailable')}
            </p>
          )}
          {error ? (
            <p id="options-files-error" className="palette__error" role="alert" title={error.code}>
              {error.text}
            </p>
          ) : null}
          <p className="options-files__status" role="status" aria-live="polite">
            {busy ? t('dialog.options.saving') : ''}
          </p>
        </div>
        <div
          className="options-files__actions"
          role="group"
          aria-label={t('options.tab.files')}
          data-files-actions="right"
        >
          {FILES_ACTIONS.map(action => {
            const enabled = enabledFor(action);
            const disabled = busy || !enabled;
            const title = disabled
              ? (action.id === 'browse' && supportPathSelected && !canPick
                ? t('options.files.picker_unavailable')
                : t(PENDING_UNAVAILABLE_KEY))
              : undefined;
            return (
              <Button
                key={action.id}
                disabled={disabled}
                aria-disabled={disabled || undefined}
                title={title}
                data-files-action={action.id}
                onClick={() => { onAction(action); }}
              >
                {t(action.labelKey)}
              </Button>
            );
          })}
        </div>
      </div>
      <fieldset
        className="options-pending__group options-pending__group--additional"
        data-additional-group="additional"
      >
        <legend className="options-pending__group-title">
          {t('options.pending.files.group.additional')}
        </legend>
        {renderReal('fontsDir')}
        {renderReal('fontsDirEffective')}
      </fieldset>
    </section>
  );
}
