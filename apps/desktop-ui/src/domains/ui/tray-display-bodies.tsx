// The Scenes, Shadows/Fog and Soften Edges tray bodies, split out of
// `DomainTray.tsx` so that file stays under the code-file ceiling. Each one reads
// the host's own projection (`cad_scenes`, `cad_display`) and writes only through
// the ordinary command path, so the commands own every refusal.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { useI18n, useShell } from '../../context.ts';
import type { ShellStatus } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { Icon } from '../../icons.tsx';
import { readScenes } from '../concept/scenes.ts';
import type { ScenesAnswer } from '../concept/scenes.ts';
import {
  findSceneName,
  nextSceneName,
  sceneNameForCommand,
  sceneRenameStoredName,
  sceneRestoreCommand,
  sceneSaveCommand,
  sceneTabsBaseline,
  sceneTabsTransition,
} from '../concept/scene-tabs.ts';
import type { SceneTabsBaseline } from '../concept/scene-tabs.ts';
import {
  sceneDeleteCommand,
  scenePanelFailureText,
  scenePanelMeta,
  sceneRenamePanelCommand,
  sceneRenameProblemText,
  sceneRenameValidationError,
  sceneUpdateCommand,
} from '../concept/scenes-panel.ts';
import type {
  ScenePanelAction,
  ScenePanelActionFailure,
  SceneRenameProblem,
} from '../concept/scenes-panel.ts';
import {
  activeSceneNameFor,
  activeSceneSnapshot,
  bindActiveSceneDocument,
  renameActiveScene,
  setActiveScene,
  subscribeActiveScene,
  syncActiveSceneScenes,
} from '../concept/active-scene.ts';
import '../concept/concept-scenes-panel.css';
import { readDisplay } from '../concept/display.ts';
import type { DisplayAnswer } from '../concept/display.ts';
import {
  fogColorCommand,
  fogColorHex,
  fogRangeCommand,
  fogRangeValues,
  fogToggleCommand,
  parsePanelNumber,
  shadowsCastCommand,
  shadowsSunCommand,
  shadowsSunValues,
  shadowsToggleCommand,
  softenAngleValue,
  softenEdgesCommand,
} from '../concept/display-panels.ts';
import '../concept/concept-display-panels.css';
import { surfaceModeFromShell, SURFACE_MODE_DOM_CANVAS } from '../../cad/surface.ts';
import type { CadCommandResult } from '../../cad/cad-command.ts';

/** One scenes read's state; the last good answer survives a failed refresh. */
type ScenesState =
  | { readonly phase: 'ready'; readonly answer: ScenesAnswer | null; readonly reason: '' }
  | { readonly phase: 'loading'; readonly answer: ScenesAnswer | null; readonly reason: '' }
  | { readonly phase: 'error'; readonly answer: ScenesAnswer | null; readonly reason: string };

/** One in-flight panel request, with the snapshot its outcome is read against. */
interface PendingSceneAction {
  readonly kind: ScenePanelAction;
  readonly name: string;
  readonly renameTo?: string;
  readonly baseline: SceneTabsBaseline<ShellStatus | null>;
  /** Whether the accepted funnel result has already been observed. */
  readonly accepted: boolean;
}

/** The last failed panel request and the real words that explain it. */
interface ScenePanelProblem {
  readonly action: ScenePanelAction;
  readonly failure: ScenePanelActionFailure;
}

/**
 * The Scenes panel (SketchUp pages).
 *
 * Rows come from the host's `cad_scenes` read of `tables/scenes.json`; a row
 * click dispatches `SCENE RESTORE <name>` and the confirmed delete button
 * `SCENE DELETE <name>`, so every write goes through the one shell funnel and
 * the panel never mutates the document itself. The `+` tool saves the first
 * unused automatic name; the name field is the secondary path for an explicit
 * name; Update Scene re-saves the shared active row. Row information is only
 * the host's real space/style/3D values, and a save or delete is reported as
 * done only after a fresh read shows the row appeared (or disappeared).
 */
export function ScenesBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const entityCount = shell.status?.entityCount ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
  const [name, setName] = useState('');
  const [nonce, setNonce] = useState(0);
  const [state, setState] = useState<ScenesState>({ phase: 'ready', answer: null, reason: '' });
  const [pending, setPending] = useState<PendingSceneAction | null>(null);
  const [problem, setProblem] = useState<ScenePanelProblem | null>(null);
  const [confirmDelete, setConfirmDelete] = useState<string | null>(null);
  const [renaming, setRenaming] = useState<string | null>(null);
  const [renameDraft, setRenameDraft] = useState('');
  const [renameProblem, setRenameProblem] = useState<SceneRenameProblem | null>(null);
  const pendingRef = useRef<PendingSceneAction | null>(null);
  pendingRef.current = pending;
  const readSequenceRef = useRef(0);
  const activeSnapshot = useSyncExternalStore(
    subscribeActiveScene,
    activeSceneSnapshot,
    activeSceneSnapshot,
  );
  const active = activeSceneNameFor(documentLabel, activeSnapshot);

  // A new drawing starts with no local selection, draft or in-flight request.
  useEffect(() => {
    pendingRef.current = null;
    setPending(null);
    setProblem(null);
    bindActiveSceneDocument(documentLabel);
    setConfirmDelete(null);
    setRenaming(null); setRenameDraft(''); setRenameProblem(null);
    setName('');
  }, [documentLabel]);

  useEffect(() => {
    if (documentLabel === null) {
      setState({ phase: 'ready', answer: null, reason: '' });
      return undefined;
    }
    const sequence = readSequenceRef.current + 1;
    readSequenceRef.current = sequence;
    let live = true;
    setState(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));
    readScenes(invoke)
      .then(answer => {
        if (!live || readSequenceRef.current !== sequence) return;
        setState({ phase: 'ready', answer, reason: '' });
        const current = pendingRef.current;
        if (current !== null && current.accepted) {
          if (current.kind === 'save') {
            const stored = findSceneName(answer.scenes, current.name);
            pendingRef.current = null;
            setPending(null);
            if (stored !== null) {
              setProblem(null);
              setActiveScene(documentLabel, stored);
            } else {
              setProblem({ action: 'save', failure: { kind: 'unconfirmed' } });
            }
          } else if (current.kind === 'delete') {
            const remaining = findSceneName(answer.scenes, current.name);
            pendingRef.current = null;
            setPending(null);
            if (remaining === null) {
              setProblem(null);
            } else {
              setProblem({ action: 'delete', failure: { kind: 'unconfirmed' } });
            }
          } else if (current.kind === 'rename' && current.renameTo !== undefined) {
            // Shared with Scene Tabs: case-only renames confirm by stored spelling.
            const stored = sceneRenameStoredName(answer.scenes, current.name, current.renameTo);
            pendingRef.current = null;
            setPending(null);
            if (stored !== null) {
              setProblem(null);
              renameActiveScene(documentLabel, current.name, stored);
              setRenaming(previous => (previous === current.name ? null : previous));
              setRenameDraft('');
            } else {
              setProblem({ action: 'rename', failure: { kind: 'unconfirmed' } });
            }
          }
        }
        syncActiveSceneScenes(documentLabel, answer.scenes.map(scene => scene.name));
      })
      .catch((error: unknown) => {
        if (!live || readSequenceRef.current !== sequence) return;
        const reason = error instanceof Error ? error.message : String(error);
        setState(previous => ({ phase: 'error', answer: previous.answer, reason }));
        const current = pendingRef.current;
        if (current !== null && current.accepted && current.kind !== 'restore') {
          pendingRef.current = null;
          setPending(null);
          setProblem({ action: current.kind, failure: { kind: 'unconfirmed' } });
        }
      });
    return () => { live = false; };
  }, [documentLabel, entityCount, commandCount, nonce]);

  // Settle the in-flight request from the next fresh command/status snapshot.
  useEffect(() => {
    const current = pendingRef.current;
    if (current === null) return;
    const transition = sceneTabsTransition({
      baseline: current.baseline,
      accepted: current.accepted,
      status: shell.status,
      commandResult: (shell.commandResult ?? null) as CadCommandResult | null,
    });
    if (transition.kind === 'wait') return;
    if (transition.kind === 'failed') {
      pendingRef.current = null;
      setPending(null);
      setProblem({ action: current.kind, failure: transition.failure });
      return;
    }
    if (current.kind === 'restore') {
      pendingRef.current = null;
      setPending(null);
      setProblem(null);
      setActiveScene(documentLabel, current.name);
      setNonce(value => value + 1);
      return;
    }
    if (current.kind === 'update') {
      // The update keeps the same active row; the fresh read refreshes the
      // row's facts without claiming a write when the host reported no change.
      pendingRef.current = null;
      setPending(null);
      setProblem(null);
      setNonce(value => value + 1);
      return;
    }
    // A save/delete waits for its row to appear/disappear in a fresh read; only
    // the accepted marker is recorded here and the read effect confirms it.
    const acceptedPending: PendingSceneAction = { ...current, accepted: true };
    pendingRef.current = acceptedPending;
    setPending(acceptedPending);
    setNonce(value => value + 1);
  }, [shell.status, shell.commandResult, pending, documentLabel]);

  if (documentLabel === null) {
    return <p className="concept-panel__hint">{t('concept.scenes.no_document')}</p>;
  }
  const scenes = state.answer?.scenes ?? [];
  const hasAnswer = state.answer !== null;
  const loading = state.phase === 'loading' || (state.phase === 'ready' && !hasAnswer);
  const canScene = shell.canCommand('SCENE');
  const busy = pending !== null || shell.pending;
  const addDisabled = !canScene || busy || state.phase !== 'ready' || !hasAnswer;
  const restoreDisabled = !canScene || busy;
  const namedValid = sceneNameForCommand(name) !== null;
  const saveDisabled = !canScene || busy || !namedValid || state.phase !== 'ready' || !hasAnswer;
  const activeInList = active !== null && scenes.some(scene => scene.name === active);
  const updateDisabled = !canScene || busy || active === null || !activeInList
    || state.phase !== 'ready' || !hasAnswer;
  const unavailableTitle = t('concept.scenes.unavailable');
  const updateTitle = !canScene
    ? unavailableTitle
    : active === null || !activeInList
      ? t('concept.scenes.update_unavailable')
      : updateDisabled
        ? unavailableTitle
        : t('concept.scenes.update');
  const renameTitle = !canScene ? unavailableTitle
    : active === null || !activeInList ? t('concept.scenes.rename_unavailable')
      : updateDisabled ? unavailableTitle : t('concept.scenes.rename');

  /** Dispatch one real `SCENE` line through the one funnel. */
  const submitAction = (kind: ScenePanelAction, rawName: string, rawTarget?: string): boolean => {
    if (pendingRef.current !== null || shell.pending) return false;
    const sceneName = sceneNameForCommand(rawName);
    if (sceneName === null || !shell.canCommand('SCENE')) return false;
    const targetName = rawTarget === undefined ? null : sceneNameForCommand(rawTarget);
    if (kind === 'rename' && targetName === null) return false;
    const command = kind === 'save'
      ? sceneSaveCommand(sceneName)
      : kind === 'restore'
        ? sceneRestoreCommand(sceneName)
        : kind === 'update'
          ? sceneUpdateCommand(sceneName)
          : kind === 'rename'
            ? sceneRenamePanelCommand(sceneName, targetName ?? '')
          : sceneDeleteCommand(sceneName);
    if (command === null) return false;
    const nextPending: PendingSceneAction = {
      kind,
      name: sceneName,
      renameTo: targetName ?? undefined,
      baseline: sceneTabsBaseline(
        shell.status,
        (shell.commandResult ?? null) as CadCommandResult | null,
      ),
      accepted: false,
    };
    pendingRef.current = nextPending;
    setPending(nextPending);
    setProblem(null);
    setConfirmDelete(null);
    if (kind !== 'rename') { setRenaming(null); setRenameDraft(''); setRenameProblem(null); }
    void shell.submitCommand(command).catch((reason: unknown) => {
      if (pendingRef.current !== nextPending) return;
      pendingRef.current = null;
      setPending(null);
      setProblem({
        action: kind,
        failure: {
          kind: 'host',
          detail: reason instanceof Error ? reason.message : String(reason),
        },
      });
    });
    return true;
  };
  const addScene = () => {
    const existing = scenes.map(scene => scene.name);
    submitAction('save', nextSceneName(existing, t('concept.scenes.default_name')));
  };
  const saveNamed = () => {
    if (submitAction('save', name)) setName('');
  };
  const updateScene = () => {
    if (active === null) return;
    submitAction('update', active);
  };
  const cancelRename = () => { setRenaming(null); setRenameDraft(''); setRenameProblem(null); };
  const submitRename = () => {
    if (renaming === null) return;
    const invalid = sceneRenameValidationError(
      renaming, renameDraft, scenes.map(scene => scene.name));
    if (invalid !== null) { setRenameProblem(invalid); return; }
    const target = renameDraft.trim();
    if (target === renaming) { cancelRename(); return; }
    if (submitAction('rename', renaming, target)) setRenameProblem(null);
  };
  const problemText = problem === null
    ? null
    : scenePanelFailureText(t, problem.action, problem.failure);

  return (
    <div
      className="concept-scenespanel"
      aria-busy={busy || loading ? true : undefined}
    >
      {state.phase === 'error' ? (
        <div className="concept-scenespanel__message" role="alert">
          <span className="concept-scenespanel__message-text">
            {t('concept.scenes.error', { reason: state.reason })}
          </span>
          <button
            type="button"
            className="concept-scenespanel__retry"
            onClick={() => setNonce(value => value + 1)}
          >
            {t('concept.scenes.retry')}
          </button>
        </div>
      ) : null}
      {problemText !== null ? (
        <div className="concept-scenespanel__message" role="alert">
          <span className="concept-scenespanel__message-text">{problemText}</span>
        </div>
      ) : null}
      <div className="concept-scenespanel__toolbar">
        <button
          type="button"
          className="concept-scenespanel__tool"
          aria-label={t('concept.scenes.add')}
          title={addDisabled ? unavailableTitle : t('concept.scenes.add')}
          disabled={addDisabled}
          onClick={addScene}
        >
          <Icon name="plus" size={14} />
        </button>
      </div>
      {scenes.length === 0 ? (
        state.phase !== 'error' ? (
          <p className="concept-scenespanel__state">
            {loading ? t('concept.scenes.loading') : t('concept.scenes.empty')}
          </p>
        ) : null
      ) : (
        <ul className="concept-scenespanel__list" aria-label={t('concept.scenes.list_label')}>
          {scenes.map(scene => {
            const isActive = active === scene.name;
            const meta = scenePanelMeta(scene, t('concept.scenes.three_d'));
            return (
              <li
                key={scene.name}
                className="concept-scenespanel__row"
                data-active={isActive ? 'true' : undefined}
              >
                <div className="concept-scenespanel__card">
                  <button
                    type="button"
                    className="concept-scenespanel__scene"
                    aria-current={isActive ? 'true' : undefined}
                    disabled={restoreDisabled}
                    title={canScene ? t('concept.scenes.restore') : unavailableTitle}
                    onClick={() => { submitAction('restore', scene.name); }}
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
                      <span className="concept-scenespanel__name">{scene.name}</span>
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
                    onClick={() => setConfirmDelete(scene.name)}
                  >
                    <Icon name="trash" size={14} />
                  </button>
                </div>
                {confirmDelete === scene.name ? (
                  <div className="concept-scenespanel__confirm">
                    <span className="concept-scenespanel__confirm-text">
                      {t('concept.scenes.delete_confirm', { name: scene.name })}
                    </span>
                    <button
                      type="button"
                      className="concept-scenespanel__confirm-yes"
                      disabled={!canScene || busy}
                      onClick={() => { submitAction('delete', scene.name); }}
                    >
                      {t('concept.scenes.confirm_delete')}
                    </button>
                    <button
                      type="button"
                      className="concept-scenespanel__confirm-no"
                      onClick={() => setConfirmDelete(null)}
                    >
                      {t('concept.scenes.cancel')}
                    </button>
                  </div>
                ) : null}
                {isActive && renaming === scene.name ? (
                  <div className="concept-scenespanel__rename-editor">
                    <input type="text" className="concept-scenespanel__rename-input" value={renameDraft} aria-label={t('concept.scenes.rename_input')} placeholder={t('concept.scenes.rename_input')} autoFocus disabled={busy} onChange={event => { setRenameDraft(event.currentTarget.value); setRenameProblem(null); }} onKeyDown={event => { if (event.key === 'Enter') { event.preventDefault(); submitRename(); } else if (event.key === 'Escape') { event.preventDefault(); cancelRename(); } }} />
                    <button type="button" className="concept-scenespanel__rename-confirm" disabled={busy || !canScene} onClick={submitRename}>{t('concept.scenes.rename_confirm')}</button>
                    <button type="button" className="concept-scenespanel__rename-cancel" onClick={cancelRename}>{t('concept.scenes.cancel')}</button>
                    {renameProblem !== null ? <span className="concept-scenespanel__rename-error" role="alert">{sceneRenameProblemText(t, renameProblem)}</span> : null}
                  </div>
                ) : null}
              </li>
            );
          })}
        </ul>
      )}
      {state.answer !== null && state.answer.truncated ? (
        <p className="concept-scenespanel__note">
          {t('concept.scenes.truncated', {
            shown: scenes.length,
            total: state.answer.total,
          })}
        </p>
      ) : null}
      <div className="concept-scenespanel__custom">
        <input
          type="text"
          className="concept-scenespanel__input"
          value={name}
          placeholder={t('concept.scenes.name')}
          aria-label={t('concept.scenes.name')}
          disabled={!canScene || busy}
          onChange={event => setName(event.currentTarget.value)}
        />
        <button
          type="button"
          className="concept-scenespanel__save"
          disabled={saveDisabled}
          onClick={saveNamed}
        >
          {t('concept.scenes.save')}
        </button>
      </div>
      <div className="concept-scenespanel__actions">
        <button
          type="button"
          className="concept-scenespanel__update"
          title={updateTitle}
          disabled={updateDisabled}
          onClick={updateScene}
        >
          {t('concept.scenes.update')}
        </button>
        <button
          type="button"
          className="concept-scenespanel__rename"
          title={renameTitle}
          disabled={updateDisabled}
          onClick={() => { if (active !== null) { setRenaming(active); setRenameDraft(active); setRenameProblem(null); setConfirmDelete(null); setProblem(null); } }}
        >
          {t('concept.scenes.rename')}
        </button>
      </div>
      <p className="concept-scenespanel__hint">{t('concept.scenes.hint')}</p>
    </div>
  );
}

/**
 * One disabled official-style row: the labels and the slider/field shape are
 * present, but the value is a dash and no write is possible.
 */
function DisabledSliderRow({ label, title }: { readonly label: string; readonly title: string }) {
  return (
    <div
      className="concept-displaypanels__row concept-displaypanels__row--disabled"
      title={title}
      aria-disabled="true"
    >
      <span className="concept-displaypanels__label">{label}</span>
      <input type="range" min={0} max={100} step={1} defaultValue={0} disabled tabIndex={-1} />
      <input
        type="text"
        className="concept-displaypanels__field"
        defaultValue=""
        placeholder="—"
        disabled
        tabIndex={-1}
      />
    </div>
  );
}

/** One disabled official-style checkbox: visible and labelled, never checked. */
function DisabledCheck({ label, title }: { readonly label: string; readonly title: string }) {
  return (
    <label className="concept-displaypanels__check" title={title} aria-disabled="true">
      <input type="checkbox" defaultChecked={false} disabled tabIndex={-1} />
      <span>{label}</span>
    </label>
  );
}

/**
 * The Soften Edges panel.
 *
 * SketchUp's dialog equivalent: one angle (degrees) applied to the current
 * selection with `SOFTENEDGES <angle>`. All semantics live in the command (the
 * selection must be 3D bodies, the range is `0..=180`, one undo step); the panel
 * only validates the input enough to disable a meaningless click. Dragging the
 * slider updates a local draft; blur, Enter or Apply commits one typed line.
 */
export function SoftenBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [angle, setAngle] = useState('20');
  const parsed = softenAngleValue(angle);
  const valid = parsed !== null;
  const available = shell.canCommand('SOFTENEDGES');
  const hasSelection = (shell.status?.selection?.count ?? 0) > 0;
  const unavailableTitle = t('concept.soften.unavailable');
  const sliderValue = parsed !== null ? Math.min(180, Math.max(0, parsed)) : 20;
  const degrees = parsed !== null ? parsed.toFixed(1) : '—';
  const commitAngle = () => {
    const line = softenEdgesCommand(angle);
    if (line === null || !available || !hasSelection) return;
    shell.runCommand(line);
  };
  const commitOnEnter = (event: React.KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      commitAngle();
    }
  };
  return (
    <div className="concept-displaypanels concept-displaypanels__soften">
      <p className="concept-panel__hint">{t('concept.soften.hint')}</p>
      <div className="concept-displaypanels__section">
        <span className="concept-displaypanels__label">
          {t('concept.soften.angle')}
        </span>
        <span className="concept-displaypanels__value" aria-live="polite">
          {t('concept.soften.degrees', { value: degrees })}
        </span>
        <input
          type="range"
          className="concept-displaypanels__slider"
          min={0}
          max={180}
          step={1}
          value={sliderValue}
          disabled={!available}
          aria-label={t('concept.soften.angle')}
          onChange={event => setAngle(event.currentTarget.value)}
          onBlur={commitAngle}
          onKeyDown={commitOnEnter}
        />
        <div className="concept-displaypanels__row">
          <input
            type="number"
            min={0}
            max={180}
            step={0.1}
            className="concept-displaypanels__field"
            value={angle}
            disabled={!available}
            aria-label={t('concept.soften.angle')}
            onChange={event => setAngle(event.currentTarget.value)}
            onBlur={commitAngle}
            onKeyDown={commitOnEnter}
          />
          <button
            type="button"
            className="concept-panel__action concept-displaypanels__apply"
            disabled={!valid || !available || !hasSelection}
            onClick={commitAngle}
          >
            {t('concept.soften.apply')}
          </button>
        </div>
      </div>
      <div className="concept-displaypanels__section">
        <DisabledCheck label={t('concept.soften.smooth_normals')} title={unavailableTitle} />
        <DisabledCheck label={t('concept.soften.soften_coplanar')} title={unavailableTitle} />
      </div>
      {!valid ? (
        <p className="concept-panel__hint" role="alert">{t('concept.soften.invalid')}</p>
      ) : null}
      {available && !hasSelection ? (
        <p className="concept-panel__hint" role="status">{t('concept.soften.no_selection')}</p>
      ) : null}
      {!available ? (
        <p className="concept-panel__hint">{t('concept.soften.no_document')}</p>
      ) : null}
    </div>
  );
}

/**
 * The Shadows and Fog panels (one body each, one shared document record).
 *
 * Both write through the ordinary command path (`SHADOWS ...`, `FOG ...`); the
 * panel only validates inputs enough to disable a meaningless click, and the
 * command re-validates everything. Sliders and numeric fields edit local draft
 * text; blur, Enter or Apply commits exactly one typed line, so dragging a
 * slider never writes an undo step per pixel. Official controls without a
 * command behind them stay disabled and carry a neutral unavailable title.
 */
export function DisplayBody({ part }: { readonly part: 'shadows' | 'fog' }) {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const entityCount = shell.status?.entityCount ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
  const [nonce, setNonce] = useState(0);
  const [state, setState] = useState<{
    phase: 'ready' | 'loading' | 'error';
    answer: DisplayAnswer | null;
    reason: string;
  }>({ phase: 'ready', answer: null, reason: '' });
  const [azimuth, setAzimuth] = useState<string | null>(null);
  const [elevation, setElevation] = useState<string | null>(null);
  const [start, setStart] = useState<string | null>(null);
  const [end, setEnd] = useState<string | null>(null);
  useEffect(() => {
    if (documentLabel === null) {
      setState({ phase: 'ready', answer: null, reason: '' });
      return undefined;
    }
    let live = true;
    setState(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));
    readDisplay(invoke)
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

  if (documentLabel === null) {
    return (
      <p className="concept-panel__hint">
        {t(part === 'shadows' ? 'concept.shadows.no_document' : 'concept.fog.no_document')}
      </p>
    );
  }
  const answer = state.answer;
  const refresh = () => setNonce(value => value + 1);
  const failure = state.phase === 'error' ? (
    <p className="concept-panel__hint" role="alert">
      {t('concept.display.error', { reason: state.reason })}
    </p>
  ) : null;

  if (part === 'shadows') {
    const enabled = answer?.shadows.enabled === true;
    const cast = answer?.shadows.cast === true;
    const currentAzimuth = answer?.shadows.azimuth ?? 135;
    const currentElevation = answer?.shadows.elevation ?? 45;
    const azimuthText = azimuth ?? String(currentAzimuth);
    const elevationText = elevation ?? String(currentElevation);
    const azimuthValue = parsePanelNumber(azimuthText);
    const elevationValue = parsePanelNumber(elevationText);
    const valid = shadowsSunValues(azimuthText, elevationText) !== null;
    const available = shell.canCommand('SHADOWS');
    const castAvailable = available
      && surfaceModeFromShell({ status: shell.status }) !== SURFACE_MODE_DOM_CANVAS;
    const unavailableTitle = t('concept.shadows.unavailable');
    const azimuthSliderValue = azimuthValue !== null && azimuthValue >= 0 && azimuthValue < 360
      ? Math.min(359, azimuthValue)
      : Math.min(359, Math.max(0, currentAzimuth));
    const elevationSliderValue = elevationValue !== null && elevationValue >= 0 && elevationValue <= 90
      ? elevationValue
      : Math.min(90, Math.max(0, currentElevation));
    const commitSun = () => {
      const line = shadowsSunCommand(azimuthText, elevationText);
      if (line === null || !available) return;
      const values = shadowsSunValues(azimuthText, elevationText);
      if (values !== null
        && values.azimuth === currentAzimuth && values.elevation === currentElevation) {
        setAzimuth(null);
        setElevation(null);
        return;
      }
      shell.runCommand(line);
      setAzimuth(null);
      setElevation(null);
      refresh();
    };
    const commitOnEnter = (event: React.KeyboardEvent<HTMLInputElement>) => {
      if (event.key === 'Enter') {
        event.preventDefault();
        commitSun();
      }
    };
    return (
      <div className="concept-displaypanels concept-displaypanels__shadows">
        <p className="concept-panel__hint">{t('concept.shadows.hint')}</p>
        <label className="concept-displaypanels__check">
          <input
            type="checkbox"
            checked={enabled}
            disabled={!available}
            onChange={event => {
              shell.runCommand(shadowsToggleCommand(event.currentTarget.checked));
              refresh();
            }}
          />
          <span>{t('concept.shadows.display')}</span>
        </label>
        <label
          className="concept-displaypanels__check"
          title={castAvailable ? undefined : unavailableTitle}
        >
          <input
            type="checkbox"
            checked={cast}
            disabled={!castAvailable}
            onChange={event => {
              shell.runCommand(shadowsCastCommand(event.currentTarget.checked));
              refresh();
            }}
          />
          <span>{t('concept.shadows.cast')}</span>
        </label>
        <div className="concept-displaypanels__section">
          <span className="concept-displaypanels__sectionTitle">
            {t('concept.shadows.sun_group')}
          </span>
          <div className="concept-displaypanels__row">
            <span className="concept-displaypanels__label" title={t('concept.shadows.azimuth')}>{t('concept.shadows.azimuth_label')}</span>
            <input
              type="range"
              className="concept-displaypanels__slider"
              min={0}
              max={359}
              step={1}
              value={azimuthSliderValue}
              disabled={!available}
              aria-label={t('concept.shadows.azimuth')}
              onChange={event => setAzimuth(event.currentTarget.value)}
              onBlur={commitSun}
              onKeyDown={commitOnEnter}
            />
            <input
              type="number"
              min={0}
              max={359.9}
              step={0.1}
              className="concept-displaypanels__field"
              value={azimuthText}
              disabled={!available}
              aria-label={t('concept.shadows.azimuth')}
              onChange={event => setAzimuth(event.currentTarget.value)}
              onBlur={commitSun}
              onKeyDown={commitOnEnter}
            />
          </div>
          <div className="concept-displaypanels__row">
            <span className="concept-displaypanels__label" title={t('concept.shadows.elevation')}>{t('concept.shadows.elevation_label')}</span>
            <input
              type="range"
              className="concept-displaypanels__slider"
              min={0}
              max={90}
              step={1}
              value={elevationSliderValue}
              disabled={!available}
              aria-label={t('concept.shadows.elevation')}
              onChange={event => setElevation(event.currentTarget.value)}
              onBlur={commitSun}
              onKeyDown={commitOnEnter}
            />
            <input
              type="number"
              min={0}
              max={90}
              step={0.1}
              className="concept-displaypanels__field"
              value={elevationText}
              disabled={!available}
              aria-label={t('concept.shadows.elevation')}
              onChange={event => setElevation(event.currentTarget.value)}
              onBlur={commitSun}
              onKeyDown={commitOnEnter}
            />
          </div>
          <button
            type="button"
            className="concept-panel__action concept-displaypanels__apply"
            disabled={!valid || !available}
            onClick={commitSun}
          >
            {t('concept.shadows.apply')}
          </button>
        </div>
        <div className="concept-displaypanels__section">
          <span className="concept-displaypanels__sectionTitle">
            {t('concept.shadows.lighting_group')}
          </span>
          <DisabledSliderRow label={t('concept.shadows.time')} title={unavailableTitle} />
          <DisabledSliderRow label={t('concept.shadows.date')} title={unavailableTitle} />
          <DisabledSliderRow label={t('concept.shadows.light')} title={unavailableTitle} />
          <DisabledSliderRow label={t('concept.shadows.dark')} title={unavailableTitle} />
          <DisabledCheck label={t('concept.shadows.use_sun')} title={unavailableTitle} />
        </div>
        <div className="concept-displaypanels__section">
          <span className="concept-displaypanels__sectionTitle">
            {t('concept.shadows.display_group')}
          </span>
          <DisabledCheck label={t('concept.shadows.on_faces')} title={unavailableTitle} />
          <DisabledCheck label={t('concept.shadows.on_ground')} title={unavailableTitle} />
          <DisabledCheck label={t('concept.shadows.from_edges')} title={unavailableTitle} />
        </div>
        {!valid ? (
          <p className="concept-panel__hint" role="alert">{t('concept.shadows.invalid')}</p>
        ) : null}
        {failure}
      </div>
    );
  }

  const enabled = answer?.fog.enabled === true;
  const currentStart = answer?.fog.start ?? 100;
  const currentEnd = answer?.fog.end ?? 1000;
  const color = answer?.fog.color ?? [200, 210, 220];
  const startText = start ?? String(currentStart);
  const endText = end ?? String(currentEnd);
  const valid = fogRangeValues(startText, endText) !== null;
  const available = shell.canCommand('FOG');
  const unavailableTitle = t('concept.fog.unavailable');
  const hex = fogColorHex(color);
  const commitRange = () => {
    const line = fogRangeCommand(startText, endText);
    if (line === null || !available) return;
    const values = fogRangeValues(startText, endText);
    if (values !== null && values.start === currentStart && values.end === currentEnd) {
      setStart(null);
      setEnd(null);
      return;
    }
    shell.runCommand(line);
    setStart(null);
    setEnd(null);
    refresh();
  };
  const commitOnEnter = (event: React.KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      commitRange();
    }
  };
  return (
    <div className="concept-displaypanels concept-displaypanels__fog">
      <p className="concept-panel__hint">{t('concept.fog.hint')}</p>
      <label className="concept-displaypanels__check">
        <input
          type="checkbox"
          checked={enabled}
          disabled={!available}
          onChange={event => {
            shell.runCommand(fogToggleCommand(event.currentTarget.checked));
            refresh();
          }}
        />
        <span>{t('concept.fog.display')}</span>
      </label>
      <div className="concept-displaypanels__section">
        <span className="concept-displaypanels__sectionTitle">
          {t('concept.fog.distance_group')}
        </span>
        <div className="concept-displaypanels__row">
          <span className="concept-displaypanels__label">{t('concept.fog.start')}</span>
          <input
            type="number"
            min={0}
            step={1}
            className="concept-displaypanels__field"
            value={startText}
            disabled={!available}
            aria-label={t('concept.fog.start')}
            onChange={event => setStart(event.currentTarget.value)}
            onBlur={commitRange}
            onKeyDown={commitOnEnter}
          />
        </div>
        <div className="concept-displaypanels__row">
          <span className="concept-displaypanels__label">{t('concept.fog.end')}</span>
          <input
            type="number"
            min={0}
            step={1}
            className="concept-displaypanels__field"
            value={endText}
            disabled={!available}
            aria-label={t('concept.fog.end')}
            onChange={event => setEnd(event.currentTarget.value)}
            onBlur={commitRange}
            onKeyDown={commitOnEnter}
          />
        </div>
        <button
          type="button"
          className="concept-panel__action concept-displaypanels__apply"
          disabled={!valid || !available}
          onClick={commitRange}
        >
          {t('concept.fog.apply')}
        </button>
        <div
          className="concept-displaypanels__row concept-displaypanels__row--disabled"
          title={unavailableTitle}
          aria-disabled="true"
        >
          <span className="concept-displaypanels__label">{t('concept.fog.percent')}</span>
          <input type="range" min={0} max={100} step={1} defaultValue={0} disabled tabIndex={-1} />
        </div>
      </div>
      <div className="concept-displaypanels__section">
        <span className="concept-displaypanels__sectionTitle">
          {t('concept.fog.color_group')}
        </span>
        <DisabledCheck label={t('concept.fog.use_background')} title={unavailableTitle} />
        <label className="concept-displaypanels__row">
          <span className="concept-displaypanels__label">{t('concept.fog.color')}</span>
          <input
            type="color"
            value={hex}
            disabled={!available}
            aria-label={t('concept.fog.color')}
            onChange={event => {
              const line = fogColorCommand(event.currentTarget.value);
              if (line !== null && available) {
                shell.runCommand(line);
                refresh();
              }
            }}
          />
          <span className="concept-displaypanels__hex">{hex.toUpperCase()}</span>
        </label>
      </div>
      {!valid ? (
        <p className="concept-panel__hint" role="alert">{t('concept.fog.invalid')}</p>
      ) : null}
      {failure}
    </div>
  );
}
