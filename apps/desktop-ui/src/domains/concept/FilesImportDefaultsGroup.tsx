// Preferences > Files: the Import defaults group.
//
// The mesh-edge budget renders the staged window draft text and forwards edits
// to the window callback. A missing value stays disabled with the neutral
// reason. No state, host access, command or write lives here.
import React from 'react';
import type { Translator } from '../../i18n.ts';
import type { ConceptPreferencesDraft } from './preferences-draft.ts';
import {
  IMPORT_MAX_MESH_EDGES_MAX,
  IMPORT_MAX_MESH_EDGES_MIN,
} from './preferences-draft-io-defaults.ts';
import { unavailable } from './ConceptPreferencesStaticPages.tsx';

export function FilesImportDefaultsGroup({
  t,
  draft,
  busy,
  settingsReady,
  onImportMaxMeshEdgesText,
}: {
  readonly t: Translator;
  readonly draft: ConceptPreferencesDraft;
  readonly busy: boolean;
  readonly settingsReady: boolean;
  readonly onImportMaxMeshEdgesText: (value: string) => void;
}) {
  const importMaxMeshEdgesAvailable = settingsReady && draft.importMaxMeshEdgesText !== null;
  const importMaxMeshEdgesTitle = importMaxMeshEdgesAvailable
    ? t('options.help.importMaxMeshEdges')
    : unavailable(t);
  return (
    <section className="concept-preferences__group">
      <h3 className="concept-preferences__group-title">{t('concept.preferences.files.import_defaults')}</h3>
      <div className="concept-preferences__row">
        <label
          htmlFor="concept-preferences-import-max-mesh-edges"
          className={`concept-preferences__label${importMaxMeshEdgesAvailable ? '' : ' concept-preferences__label--disabled'}`}
          title={importMaxMeshEdgesTitle}
        >
          {t('options.field.importMaxMeshEdges')}
        </label>
        <span className="concept-preferences__inline">
          <input
            id="concept-preferences-import-max-mesh-edges"
            type="number"
            inputMode="numeric"
            className="concept-preferences__input concept-preferences__input--wide"
            aria-label={t('options.field.importMaxMeshEdges')}
            min={IMPORT_MAX_MESH_EDGES_MIN}
            max={IMPORT_MAX_MESH_EDGES_MAX}
            step={1}
            value={draft.importMaxMeshEdgesText ?? ''}
            disabled={!importMaxMeshEdgesAvailable || busy}
            title={importMaxMeshEdgesTitle}
            onChange={event => onImportMaxMeshEdgesText(event.target.value)}
          />
          <span className="concept-preferences__unit">{t('options.unit.segments')}</span>
        </span>
      </div>
      {importMaxMeshEdgesAvailable && (
        <p className="concept-preferences__hint">{t('options.help.importMaxMeshEdges')}</p>
      )}
    </section>
  );
}
