// Preferences > Files: the real Support File Search Path list and the disabled
// file-location rows.
//
// The list is staged in the window draft: Add, Remove and Move Up/Move Down edit
// the local sequence; OK sends the whole ordered array once and only after the
// host confirms the read-back. The existing file-location rows stay disabled
// with a neutral reason.
import React, { useState } from 'react';
import type { Translator } from '../../i18n.ts';
import { Icon } from '../../icons.tsx';
import type { ConceptPreferencesDraft } from './preferences-draft.ts';
import {
  addConceptSupportPath,
  conceptSupportPathsErrorText,
} from './preferences-files.ts';
import {
  moveSupportPathDown,
  moveSupportPathUp,
  removeSupportPath,
} from '../../options/options-files.ts';

const FILE_ROWS: readonly string[] = Object.freeze([
  'models',
  'components',
  'materials',
  'styles',
  'texture_images',
  'watermark_images',
  'export',
  'classifications',
  'templates',
]);

function unavailable(t: Translator): string {
  return t('concept.preferences.unavailable');
}

export function ConceptPreferencesFilesPage({
  t,
  draft,
  busy,
  settingsReady,
  onSupportPaths,
}: {
  readonly t: Translator;
  readonly draft: ConceptPreferencesDraft;
  readonly busy: boolean;
  readonly settingsReady: boolean;
  readonly onSupportPaths: (paths: readonly string[]) => void;
}) {
  const [input, setInput] = useState('');
  const [pathError, setPathError] = useState<string | null>(null);
  const paths = draft.supportPaths;
  const available = settingsReady && paths !== null;
  const disabled = !available || busy;
  const title = available ? undefined : unavailable(t);

  function addPath(): void {
    if (disabled || paths === null) return;
    const result = addConceptSupportPath(paths, input);
    if (!result.ok) {
      setPathError(conceptSupportPathsErrorText(result.code, t));
      return;
    }
    setPathError(null);
    setInput('');
    onSupportPaths(result.paths);
  }

  function changePaths(next: readonly string[]): void {
    if (disabled) return;
    setPathError(null);
    onSupportPaths(next);
  }

  return (
    <div>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.files.support_paths')}</h3>
        <div className="concept-preferences__path-add">
          <input
            id="concept-preferences-support-path-input"
            type="text"
            className="concept-preferences__input"
            aria-label={t('concept.preferences.files.support_path_label')}
            placeholder={t('concept.preferences.files.support_path_placeholder')}
            value={input}
            disabled={disabled}
            title={title}
            onChange={event => setInput(event.target.value)}
            onKeyDown={event => {
              if (event.key === 'Enter' && !event.nativeEvent.isComposing) {
                event.preventDefault();
                addPath();
              }
            }}
          />
          <button
            type="button"
            className="concept-preferences__button concept-preferences__path-add-button"
            onClick={addPath}
            disabled={disabled}
            title={title}
          >
            {t('concept.preferences.files.add')}
          </button>
        </div>
        {available && (
          <p className="concept-preferences__hint concept-preferences__hint--flush">
            {t('concept.preferences.files.support_paths_hint')}
          </p>
        )}
        {paths !== null && (
          <ul className="concept-preferences__paths" aria-label={t('concept.preferences.files.support_paths')}>
            {paths.length === 0 ? (
              <li className="concept-preferences__paths-empty">
                {t('concept.preferences.files.support_paths_empty')}
              </li>
            ) : paths.map((path, index) => (
              <li key={`${index}:${path}`} className="concept-preferences__path-row">
                <span className="concept-preferences__path-text" title={path}>{path}</span>
                <button
                  type="button"
                  className="concept-preferences__path-button"
                  aria-label={`${t('concept.preferences.files.move_up')} ${path}`}
                  title={t('concept.preferences.files.move_up')}
                  disabled={disabled || index === 0}
                  onClick={() => changePaths(moveSupportPathUp(paths, index))}
                >
                  {t('concept.preferences.files.move_up')}
                </button>
                <button
                  type="button"
                  className="concept-preferences__path-button"
                  aria-label={`${t('concept.preferences.files.move_down')} ${path}`}
                  title={t('concept.preferences.files.move_down')}
                  disabled={disabled || index === paths.length - 1}
                  onClick={() => changePaths(moveSupportPathDown(paths, index))}
                >
                  {t('concept.preferences.files.move_down')}
                </button>
                <button
                  type="button"
                  className="concept-preferences__path-button"
                  aria-label={`${t('concept.preferences.files.remove')} ${path}`}
                  title={t('concept.preferences.files.remove')}
                  disabled={disabled}
                  onClick={() => changePaths(removeSupportPath(paths, index))}
                >
                  {t('concept.preferences.files.remove')}
                </button>
              </li>
            ))}
          </ul>
        )}
        {pathError !== null && (
          <p className="concept-preferences__path-error" role="alert">{pathError}</p>
        )}
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.files.locations')}</h3>
        {FILE_ROWS.map(row => (
          <div key={row} className="concept-preferences__file-row">
            <span className="concept-preferences__file-label">{t(`concept.preferences.files.${row}`)}</span>
            <input
              type="text"
              className="concept-preferences__input concept-preferences__file-path"
              aria-label={t(`concept.preferences.files.${row}`)}
              title={unavailable(t)}
              readOnly
              disabled
            />
            <button
              type="button"
              className="concept-preferences__button concept-preferences__folder-button"
              aria-label={t('concept.preferences.files.open_folder')}
              title={t('concept.preferences.files.open_folder')}
              disabled
            >
              <Icon name="open" size={13} />
            </button>
          </div>
        ))}
      </section>
    </div>
  );
}
