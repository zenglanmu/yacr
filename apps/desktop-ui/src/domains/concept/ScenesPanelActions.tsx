// The Scenes panel bottom actions view, split out of
// `ConceptScenesPanel.tsx`: the custom-name save row, the Play control and
// interval, Update, Rename and the keyboard hint. It is display-only; the body
// owns every state value, playback timer, handler and command dispatch it
// binds through props.
import type { KeyboardEvent } from 'react';
import { useI18n } from '../../context.ts';
import { ScenePlayInterval } from './ScenePlayInterval.tsx';

interface ScenesPanelActionsProps {
  readonly name: string;
  readonly canScene: boolean;
  readonly busy: boolean;
  readonly saveDisabled: boolean;
  readonly onNameChange: (raw: string) => void;
  readonly onSave: () => void;
  readonly playing: boolean;
  readonly playTitle: string;
  readonly playDisabled: boolean;
  readonly onTogglePlay: () => void;
  readonly playDelayDraft: string;
  readonly playDelayError: boolean;
  readonly changePlayDelay: (raw: string) => void;
  readonly normalizePlayDelayDraft: () => void;
  readonly playDelayKeyDown: (event: KeyboardEvent<HTMLInputElement>) => void;
  readonly resetPlayDelay: () => void;
  readonly updateDisabled: boolean;
  readonly updateTitle: string;
  readonly onUpdate: () => void;
  readonly renameTitle: string;
  readonly onRename: () => void;
}

/** The Scenes panel custom-name row, playback controls, Update, Rename and hint. */
export function ScenesPanelActions({
  name,
  canScene,
  busy,
  saveDisabled,
  onNameChange,
  onSave,
  playing,
  playTitle,
  playDisabled,
  onTogglePlay,
  playDelayDraft,
  playDelayError,
  changePlayDelay,
  normalizePlayDelayDraft,
  playDelayKeyDown,
  resetPlayDelay,
  updateDisabled,
  updateTitle,
  onUpdate,
  renameTitle,
  onRename,
}: ScenesPanelActionsProps) {
  const { t } = useI18n();
  return (
    <>
      <div className="concept-scenespanel__custom">
        <input
          type="text"
          className="concept-scenespanel__input"
          value={name}
          placeholder={t('concept.scenes.name')}
          aria-label={t('concept.scenes.name')}
          disabled={!canScene || busy}
          onChange={event => { onNameChange(event.currentTarget.value); }}
        />
        <button
          type="button"
          className="concept-scenespanel__save"
          disabled={saveDisabled}
          onClick={onSave}
        >
          {t('concept.scenes.save')}
        </button>
      </div>
      <div className="concept-scenespanel__actions">
        <button
          type="button"
          className="concept-scenespanel__play"
          data-playing={playing ? 'true' : undefined}
          aria-label={playing ? t('concept.scenes.stop') : t('concept.scenes.play')}
          title={playTitle}
          disabled={playDisabled}
          onClick={onTogglePlay}
        >
          {playing ? t('concept.scenes.stop') : t('concept.scenes.play')}
        </button>
        <ScenePlayInterval
          draft={playDelayDraft}
          error={playDelayError}
          disabled={playing}
          onChange={changePlayDelay}
          onBlur={normalizePlayDelayDraft}
          onKeyDown={playDelayKeyDown}
          onReset={resetPlayDelay}
        />
        <button
          type="button"
          className="concept-scenespanel__update"
          title={updateTitle}
          disabled={updateDisabled}
          onClick={onUpdate}
        >
          {t('concept.scenes.update')}
        </button>
        <button
          type="button"
          className="concept-scenespanel__rename"
          title={renameTitle}
          disabled={updateDisabled}
          onClick={onRename}
        >
          {t('concept.scenes.rename')}
        </button>
      </div>
      <p className="concept-scenespanel__hint">{t('concept.scenes.hint')} {t('concept.scenes.row_nav_hint')}</p>
    </>
  );
}
