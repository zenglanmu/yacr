// The Scenes panel play-interval control, split out of
// `ConceptScenesPanel.tsx` so the tray body stays under the code-file ceiling.
// The body keeps the playback timer and queue and only reads the interval ref
// every time it arms a frame; this module owns the shared-store subscription,
// validation and the display component while the delay helper owns storage.
import { useRef, useState, useSyncExternalStore } from 'react';
import type { KeyboardEvent } from 'react';
import { useI18n } from '../../context.ts';
import {
  DEFAULT_SCENE_PLAY_DELAY_MS,
  MAX_SCENE_PLAY_DELAY_MS,
  MIN_SCENE_PLAY_DELAY_MS,
  SCENE_PLAY_DELAY_STEP_MS,
  formatScenePlayDelaySeconds,
  getScenePlayDelayMs,
  parseScenePlayDelayInput,
  setScenePlayDelayMs,
  subscribeScenePlayDelay,
} from './scene-play-delay.ts';

interface ScenePlayIntervalProps {
  readonly draft: string;
  readonly error: boolean;
  readonly disabled: boolean;
  readonly onChange: (raw: string) => void;
  readonly onBlur: () => void;
  readonly onKeyDown: (event: KeyboardEvent<HTMLInputElement>) => void;
  readonly onReset: () => void;
}

/**
 * The local Play interval state and handlers.
 *
 * The interval lives in this browser profile only: a lazy read is safe under
 * StrictMode (no write), and the shared store holds the one value that both
 * this control and Model Info > Animation read. The ref carries the latest
 * valid value into each timer without waiting for a render. Valid drafts take
 * effect immediately in every mounted control and on disk; invalid drafts keep
 * the current interval and write nothing. Blur, Enter on a valid draft or
 * Escape re-normalizes the visible field, and Reset returns to the default in
 * the shared store, ref, draft and storage.
 */
export function useScenePlayInterval() {
  const playDelayMs = useSyncExternalStore(
    subscribeScenePlayDelay,
    getScenePlayDelayMs,
    getScenePlayDelayMs,
  );
  const [playDelayDraft, setPlayDelayDraft] = useState(
    () => formatScenePlayDelaySeconds(playDelayMs),
  );
  const [playDelayError, setPlayDelayError] = useState(false);
  const playDelayRef = useRef(playDelayMs);
  const [syncedDelayMs, setSyncedDelayMs] = useState(playDelayMs);
  // Another mounted control changed the shared value: show it here at once.
  // A draft typed in this instance records the same value first, so its raw
  // text stays until blur/Enter/Escape normalization.
  if (syncedDelayMs !== playDelayMs) {
    setSyncedDelayMs(playDelayMs);
    setPlayDelayDraft(formatScenePlayDelaySeconds(playDelayMs));
    setPlayDelayError(false);
  }
  playDelayRef.current = playDelayMs;

  /** A valid draft takes effect immediately, inside this page and on disk. */
  const changePlayDelay = (raw: string) => {
    setPlayDelayDraft(raw);
    const parsed = parseScenePlayDelayInput(raw);
    if (!parsed.ok) {
      // Empty, non-numeric, out-of-range and off-step drafts keep the current
      // interval, write nothing and only show the neutral invalid hint.
      setPlayDelayError(true);
      return;
    }
    setPlayDelayError(false);
    setSyncedDelayMs(parsed.delayMs);
    playDelayRef.current = parsed.delayMs;
    setScenePlayDelayMs(parsed.delayMs);
  };
  /** Blur, Enter on a valid draft or Escape re-normalizes the visible field. */
  const normalizePlayDelayDraft = () => {
    setPlayDelayDraft(formatScenePlayDelaySeconds(playDelayRef.current));
    setPlayDelayError(false);
  };
  const playDelayKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      if (parseScenePlayDelayInput(playDelayDraft).ok) normalizePlayDelayDraft();
    } else if (event.key === 'Escape') {
      event.preventDefault();
      normalizePlayDelayDraft();
    }
  };
  const resetPlayDelay = () => {
    setSyncedDelayMs(DEFAULT_SCENE_PLAY_DELAY_MS);
    playDelayRef.current = DEFAULT_SCENE_PLAY_DELAY_MS;
    setPlayDelayDraft(formatScenePlayDelaySeconds(DEFAULT_SCENE_PLAY_DELAY_MS));
    setPlayDelayError(false);
    setScenePlayDelayMs(DEFAULT_SCENE_PLAY_DELAY_MS);
  };

  return {
    draft: playDelayDraft,
    error: playDelayError,
    ref: playDelayRef,
    onChange: changePlayDelay,
    onBlur: normalizePlayDelayDraft,
    onKeyDown: playDelayKeyDown,
    onReset: resetPlayDelay,
  };
}

/**
 * The local Play interval field next to the Play control.
 *
 * This view only renders the labelled number input, unit, Reset and the hint
 * or invalid alert from explicit props. Both controls are disabled while
 * playback runs so no value can change between arming a scheduled frame and
 * firing it.
 */
export function ScenePlayInterval({
  draft,
  error,
  disabled,
  onChange,
  onBlur,
  onKeyDown,
  onReset,
}: ScenePlayIntervalProps) {
  const { t } = useI18n();
  return (
    <div className="concept-scenespanel__play-interval">
      <label
        className="concept-scenespanel__play-interval-label"
        htmlFor="concept-scenespanel-play-interval"
      >
        {t('concept.scenes.play_interval')}
      </label>
      <input
        id="concept-scenespanel-play-interval"
        type="number"
        className="concept-scenespanel__play-interval-input"
        min={MIN_SCENE_PLAY_DELAY_MS / 1000}
        max={MAX_SCENE_PLAY_DELAY_MS / 1000}
        step={SCENE_PLAY_DELAY_STEP_MS / 1000}
        value={draft}
        aria-label={t('concept.scenes.play_interval')}
        aria-describedby="concept-scenespanel-play-interval-hint"
        aria-invalid={error ? true : undefined}
        title={t('concept.scenes.play_interval_hint')}
        disabled={disabled}
        onChange={event => { onChange(event.currentTarget.value); }}
        onBlur={onBlur}
        onKeyDown={onKeyDown}
      />
      <span className="concept-scenespanel__play-interval-unit">
        {t('concept.scenes.play_interval_unit')}
      </span>
      <button
        type="button"
        className="concept-scenespanel__play-interval-reset"
        title={t('concept.scenes.play_interval_reset_hint')}
        disabled={disabled}
        onClick={onReset}
      >
        {t('concept.scenes.play_interval_reset')}
      </button>
      <span
        id="concept-scenespanel-play-interval-hint"
        className="concept-scenespanel__play-interval-hint"
      >
        {t('concept.scenes.play_interval_hint')}
      </span>
      {error ? (
        <span
          className="concept-scenespanel__play-interval-error"
          role="alert"
        >
          {t('concept.scenes.play_interval_invalid')}
        </span>
      ) : null}
    </div>
  );
}
