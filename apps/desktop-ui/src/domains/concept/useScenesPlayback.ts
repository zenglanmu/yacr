// The Scenes panel Play Animation loop, split out of the tray body so the
// tray body stays under the code-file ceiling. This hook owns the
// session-local playback state, queue, timer, cleanup effects and the bound
// Play interval control; the body keeps the command funnel, in-flight request
// and editor/menu/problem state and passes the reset and restore callbacks in.
import { useEffect, useRef, useState } from 'react';
import type { ActiveSceneSnapshot } from './active-scene.ts';
import { useScenePlayInterval } from './ScenePlayInterval.tsx';
import { scenePlayDelayTimeoutMs } from './scene-play-delay.ts';
import type { SceneRow } from './scenes.ts';
import { scenePlayOrder } from './scenes-panel.ts';
import type { ScenePanelAction } from './scenes-panel.ts';

/** The body's one scene-action funnel, read at call time by playback. */
interface ScenesPlaybackSubmitAction {
  current: (kind: ScenePanelAction, rawName: string, rawTarget?: string) => boolean;
}

interface ScenesPlaybackOptions {
  readonly documentLabel: string | null;
  readonly scenes: readonly SceneRow[];
  readonly active: string | null;
  readonly activeSnapshot: ActiveSceneSnapshot;
  readonly playAvailable: boolean;
  readonly submitActionRef: ScenesPlaybackSubmitAction;
  /** Clear the panel's open editors/menu/problem before playback starts. */
  readonly onStart: () => void;
}

/**
 * Session-local Play Animation.
 *
 * The walk visits the ready scene list once through the body's restore
 * funnel, waits for each accepted step to settle, and only then arms the next
 * frame with the current shared interval. Every stop path clears the armed
 * timer and queue; a restore already accepted still settles normally.
 */
export function useScenesPlayback({
  documentLabel,
  scenes,
  active,
  activeSnapshot,
  playAvailable,
  submitActionRef,
  onStart,
}: ScenesPlaybackOptions) {
  const [playing, setPlaying] = useState(false);
  // The interval component owns its local state; the ref carries the latest valid value.
  const {
    draft: playDelayDraft,
    error: playDelayError,
    ref: playDelayRef,
    onChange: changePlayDelay,
    onBlur: normalizePlayDelayDraft,
    onKeyDown: playDelayKeyDown,
    onReset: resetPlayDelay,
  } = useScenePlayInterval();
  const playingRef = useRef(false);
  const playTimerRef = useRef<number | null>(null);
  const playQueueRef = useRef<readonly string[]>([]);
  const playIndexRef = useRef(0);
  const playAwaitingRef = useRef<string | null>(null);
  const playConfirmedRef = useRef<string | null>(null);
  const playSubmitRef = useRef<() => void>(() => {});
  const playDocumentRef = useRef<string | null>(null);
  const sceneNamesRef = useRef<readonly string[]>([]);
  const documentRef = useRef<string | null>(documentLabel);
  documentRef.current = documentLabel;
  sceneNamesRef.current = scenes.map(scene => scene.name);
  const clearPlayTimer = () => {
    if (playTimerRef.current !== null) {
      window.clearTimeout(playTimerRef.current);
      playTimerRef.current = null;
    }
  };

  // Session-local playback; a restore already accepted settles normally.
  const stopPlayback = () => {
    clearPlayTimer();
    playingRef.current = false;
    playQueueRef.current = [];
    playIndexRef.current = 0;
    playAwaitingRef.current = null;
    playConfirmedRef.current = null;
    setPlaying(false);
  };
  const scheduleNextPlayStep = () => {
    if (!playingRef.current) return;
    if (playIndexRef.current >= playQueueRef.current.length) {
      stopPlayback();
      return;
    }
    clearPlayTimer();
    playTimerRef.current = window.setTimeout(() => {
      playTimerRef.current = null;
      if (!playingRef.current) return;
      if (documentRef.current !== playDocumentRef.current) {
        stopPlayback();
        return;
      }
      playSubmitRef.current();
    }, scenePlayDelayTimeoutMs(playDelayRef.current));
  };
  // A click outside Play/Stop ends playback before it reaches a row or the tabs.
  useEffect(() => {
    if (!playing) return undefined;
    const onPointerDown = (event: PointerEvent) => {
      const target = event.target;
      if (target instanceof Element && target.closest('.concept-scenespanel__play') !== null) return;
      stopPlayback();
    };
    document.addEventListener('pointerdown', onPointerDown, true);
    return () => document.removeEventListener('pointerdown', onPointerDown, true);
  }, [playing]);

  // Unmounting (closing the tray) drops the timer; StrictMode is unharmed.
  useEffect(() => () => {
    if (playTimerRef.current !== null) {
      window.clearTimeout(playTimerRef.current);
      playTimerRef.current = null;
    }
    playingRef.current = false;
    playQueueRef.current = [];
  }, []);

  // Another surface (tabs, a reset, a fresh list) changed active: stop.
  useEffect(() => {
    if (!playingRef.current) return;
    if (active !== null && active === playAwaitingRef.current) return;
    if (playConfirmedRef.current !== null && active === playConfirmedRef.current) return;
    if (active === null && playConfirmedRef.current === null
      && activeSnapshot.document === documentRef.current) return;
    stopPlayback();
  }, [active, activeSnapshot]);

  const submitPlayStep = () => {
    if (!playingRef.current) return;
    const order = playQueueRef.current;
    const index = playIndexRef.current;
    if (index >= order.length) {
      stopPlayback();
      return;
    }
    const target = order[index];
    if (!sceneNamesRef.current.includes(target)) {
      stopPlayback();
      return;
    }
    playIndexRef.current = index + 1;
    playAwaitingRef.current = target;
    if (!submitActionRef.current('restore', target)) stopPlayback();
  };
  playSubmitRef.current = submitPlayStep;
  const startPlayback = () => {
    if (playingRef.current || !playAvailable) return;
    clearPlayTimer();
    onStart();
    playQueueRef.current = scenePlayOrder(scenes, active);
    playIndexRef.current = 0;
    playAwaitingRef.current = null;
    playConfirmedRef.current = null;
    playDocumentRef.current = documentLabel;
    playingRef.current = true;
    setPlaying(true);
    submitPlayStep();
  };

  return {
    playing,
    playingRef,
    playAwaitingRef,
    playConfirmedRef,
    startPlayback,
    stopPlayback,
    scheduleNextPlayStep,
    playDelayDraft,
    playDelayError,
    changePlayDelay,
    normalizePlayDelayDraft,
    playDelayKeyDown,
    resetPlayDelay,
  };
}
