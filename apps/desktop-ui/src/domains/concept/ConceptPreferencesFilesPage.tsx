// Preferences > Files: the real Support File Search Path list and the disabled
// file-location rows.
//
// The list is staged in the window draft: Add, Remove and Move Up/Move Down edit
// the local sequence; OK sends the whole ordered array once and only after the
// host confirms the read-back. The existing file-location rows stay disabled
// with a neutral reason. The fonts directory row uses the host's directory
// picker and stages the chosen override in the same draft; Clear stages the
// documented empty override. Only OK writes the changed key.
import React, { useState } from 'react';
import type { Translator } from '../../i18n.ts';
import { Icon } from '../../icons.tsx';
import { invoke } from '../../host/invoke.ts';
import {
  ACIS_VERSION_CHOICES,
  DXF_VERSION_CHOICES,
  PLOT_FORMAT_CHOICES,
  REF_PATH_TYPE_CHOICES,
} from './preferences-draft.ts';
import type { ConceptPreferencesDraft } from './preferences-draft.ts';
import {
  IMPORT_MAX_MESH_EDGES_MAX,
  IMPORT_MAX_MESH_EDGES_MIN,
} from './preferences-draft-io-defaults.ts';
import {
  addConceptSupportPath,
  conceptSupportPathsErrorText,
} from './preferences-files.ts';
import { pickDirectory } from '../../options/fonts-dir.ts';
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
  canPick,
  onSupportPaths,
  onFontsDirOverride,
  onRefPathType,
  onPlotFormat,
  onDxfVersion,
  onAcisVersion,
  onPdfIncludeLayers,
  onImportMaxMeshEdgesText,
}: {
  readonly t: Translator;
  readonly draft: ConceptPreferencesDraft;
  readonly busy: boolean;
  readonly settingsReady: boolean;
  readonly canPick: boolean;
  readonly onSupportPaths: (paths: readonly string[]) => void;
  readonly onFontsDirOverride: (value: string) => void;
  readonly onRefPathType: (value: string) => void;
  readonly onPlotFormat: (value: string) => void;
  readonly onDxfVersion: (value: string) => void;
  readonly onAcisVersion: (value: string) => void;
  readonly onPdfIncludeLayers: (value: boolean) => void;
  readonly onImportMaxMeshEdgesText: (value: string) => void;
}) {
  const [input, setInput] = useState('');
  const [pathError, setPathError] = useState<string | null>(null);
  const [fontError, setFontError] = useState<string | null>(null);
  const [picking, setPicking] = useState(false);
  const paths = draft.supportPaths;
  const available = settingsReady && paths !== null;
  const disabled = !available || busy;
  const title = available ? undefined : unavailable(t);
  const fontsSupported = draft.fontsDirOverride !== null;
  const fontsAvailable = settingsReady && canPick && fontsSupported;
  const fontsDisabled = !fontsAvailable || busy || picking;
  const fontsTitle = fontsAvailable ? t('options.help.fontsDir') : unavailable(t);
  const savedFonts = draft.fontsDirOverride ?? '';
  const effectiveFonts = draft.fontsDirEffective;
  const refPathAvailable = settingsReady && draft.refPathType !== null;
  const refPathTitle = refPathAvailable
    ? t('concept.preferences.files.ref_path_help')
    : unavailable(t);
  const plotFormatAvailable = settingsReady && draft.plotFormat !== null;
  const plotFormatTitle = plotFormatAvailable
    ? t('options.help.plotFormat')
    : unavailable(t);
  const dxfAvailable = settingsReady && draft.dxfVersion !== null;
  const dxfTitle = dxfAvailable
    ? t('options.setting.dxf_version.help')
    : unavailable(t);
  const acisAvailable = settingsReady && draft.acisVersion !== null;
  const acisTitle = acisAvailable
    ? t('options.setting.acis_version.help')
    : unavailable(t);
  const pdfLayersAvailable = settingsReady && draft.pdfIncludeLayers !== null;
  const pdfLayersTitle = pdfLayersAvailable
    ? t('pdf_options.reason.layers_setting')
    : unavailable(t);
  const importMaxMeshEdgesAvailable = settingsReady && draft.importMaxMeshEdgesText !== null;
  const importMaxMeshEdgesTitle = importMaxMeshEdgesAvailable
    ? t('options.help.importMaxMeshEdges')
    : unavailable(t);

  async function chooseFontsDir(): Promise<void> {
    if (fontsDisabled) return;
    setPicking(true);
    setFontError(null);
    try {
      const picked = await pickDirectory(invoke);
      if (picked === null) return;
      onFontsDirOverride(picked);
    } catch (thrown) {
      const text = String(thrown ?? '').trim();
      setFontError(text.length > 0 ? text : t('concept.preferences.files.fonts_pick_failed'));
    } finally {
      setPicking(false);
    }
  }

  function clearFontsDir(): void {
    if (fontsDisabled || savedFonts.length === 0) return;
    setFontError(null);
    onFontsDirOverride('');
  }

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
        <h3 className="concept-preferences__group-title">{t('concept.preferences.files.fonts')}</h3>
        <div className="concept-preferences__file-row">
          <span className="concept-preferences__file-label">{t('options.field.fontsDir')}</span>
          <input
            id="concept-preferences-fonts-dir"
            type="text"
            className="concept-preferences__input concept-preferences__file-path"
            aria-label={t('options.field.fontsDir')}
            value={savedFonts}
            placeholder={effectiveFonts ?? undefined}
            title={fontsTitle}
            readOnly
            disabled={!fontsAvailable || busy}
          />
          <button
            type="button"
            className="concept-preferences__button"
            onClick={() => { void chooseFontsDir(); }}
            disabled={fontsDisabled}
            title={fontsTitle}
          >
            {t('concept.preferences.files.fonts_choose')}
          </button>
          <button
            type="button"
            className="concept-preferences__button"
            onClick={clearFontsDir}
            disabled={!fontsAvailable || busy || picking || savedFonts.length === 0}
            title={fontsTitle}
          >
            {t('concept.preferences.files.fonts_clear')}
          </button>
        </div>
        <div className="concept-preferences__file-row">
          <span className="concept-preferences__file-label">{t('options.field.fontsDirEffective')}</span>
          <input
            id="concept-preferences-fonts-dir-effective"
            type="text"
            className="concept-preferences__input concept-preferences__file-path"
            aria-label={t('options.field.fontsDirEffective')}
            value={effectiveFonts ?? ''}
            title={effectiveFonts ?? unavailable(t)}
            readOnly
            disabled
          />
        </div>
        {fontsAvailable && (
          <p className="concept-preferences__hint concept-preferences__hint--flush">
            {t('options.help.fontsDir')}
          </p>
        )}
        {settingsReady && !fontsAvailable && (
          <p className="concept-preferences__hint concept-preferences__hint--flush">
            {t('options.help.fontsDirUnavailable')}
          </p>
        )}
        {draft.fontsDirMissing && (
          <p className="concept-preferences__path-error" role="alert">
            {t('options.status.fontsDirMissing')}
          </p>
        )}
        {fontError !== null && (
          <p className="concept-preferences__path-error" role="alert">{fontError}</p>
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
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.files.reference_path_type')}</h3>
        <div className="concept-preferences__row">
          <label
            htmlFor="concept-preferences-ref-path-type"
            className={`concept-preferences__label${refPathAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={refPathTitle}
          >
            {t('concept.preferences.files.reference_path_type')}
          </label>
          <select
            id="concept-preferences-ref-path-type"
            className="concept-preferences__select"
            aria-label={t('concept.preferences.files.reference_path_type')}
            value={draft.refPathType ?? ''}
            disabled={!refPathAvailable || busy}
            title={refPathTitle}
            onChange={event => onRefPathType(event.target.value)}
          >
            {draft.refPathType === null && (
              <option value="" disabled>{t('concept.preferences.unavailable')}</option>
            )}
            {REF_PATH_TYPE_CHOICES.map(choice => (
              <option key={choice} value={choice}>{t(`concept.preferences.files.ref_path_${choice}`)}</option>
            ))}
          </select>
        </div>
        {refPathAvailable && (
          <p className="concept-preferences__hint">{t('concept.preferences.files.ref_path_help')}</p>
        )}
      </section>
      <section className="concept-preferences__group">
        <h3 className="concept-preferences__group-title">{t('concept.preferences.files.export_defaults')}</h3>
        <div className="concept-preferences__row">
          <label
            htmlFor="concept-preferences-plot-format"
            className={`concept-preferences__label${plotFormatAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={plotFormatTitle}
          >
            {t('options.field.plotFormat')}
          </label>
          <select
            id="concept-preferences-plot-format"
            className="concept-preferences__select"
            aria-label={t('options.field.plotFormat')}
            value={draft.plotFormat ?? ''}
            disabled={!plotFormatAvailable || busy}
            title={plotFormatTitle}
            onChange={event => onPlotFormat(event.target.value)}
          >
            {draft.plotFormat === null && (
              <option value="" disabled>{t('concept.preferences.unavailable')}</option>
            )}
            {PLOT_FORMAT_CHOICES.map(choice => (
              <option key={choice} value={choice}>{choice.toUpperCase()}</option>
            ))}
          </select>
        </div>
        {plotFormatAvailable && (
          <p className="concept-preferences__hint">{t('options.help.plotFormat')}</p>
        )}
        <div className="concept-preferences__row">
          <label
            htmlFor="concept-preferences-dxf-version"
            className={`concept-preferences__label${dxfAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={dxfTitle}
          >
            {t('options.setting.dxf_version.label')}
          </label>
          <select
            id="concept-preferences-dxf-version"
            className="concept-preferences__select"
            aria-label={t('options.setting.dxf_version.label')}
            value={draft.dxfVersion ?? ''}
            disabled={!dxfAvailable || busy}
            title={dxfTitle}
            onChange={event => onDxfVersion(event.target.value)}
          >
            {draft.dxfVersion === null && (
              <option value="" disabled>{t('concept.preferences.unavailable')}</option>
            )}
            {DXF_VERSION_CHOICES.map(choice => (
              <option key={choice} value={choice}>{choice.toUpperCase()}</option>
            ))}
          </select>
        </div>
        {dxfAvailable && (
          <p className="concept-preferences__hint">{t('options.setting.dxf_version.help')}</p>
        )}
        <div className="concept-preferences__row">
          <label
            htmlFor="concept-preferences-acis-version"
            className={`concept-preferences__label${acisAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={acisTitle}
          >
            {t('options.setting.acis_version.label')}
          </label>
          <select
            id="concept-preferences-acis-version"
            className="concept-preferences__select"
            aria-label={t('options.setting.acis_version.label')}
            value={draft.acisVersion ?? ''}
            disabled={!acisAvailable || busy}
            title={acisTitle}
            onChange={event => onAcisVersion(event.target.value)}
          >
            {draft.acisVersion === null && (
              <option value="" disabled>{t('concept.preferences.unavailable')}</option>
            )}
            {ACIS_VERSION_CHOICES.map(choice => (
              <option key={choice} value={choice}>{choice.toUpperCase()}</option>
            ))}
          </select>
        </div>
        {acisAvailable && (
          <p className="concept-preferences__hint">{t('options.setting.acis_version.help')}</p>
        )}
        <div className="concept-preferences__row">
          <input
            id="concept-preferences-pdf-include-layers"
            type="checkbox"
            className="concept-preferences__check"
            aria-label={t('pdf_options.option.include_layer_information')}
            checked={draft.pdfIncludeLayers === true}
            disabled={!pdfLayersAvailable || busy}
            title={pdfLayersTitle}
            onChange={event => onPdfIncludeLayers(event.target.checked)}
          />
          <label
            htmlFor="concept-preferences-pdf-include-layers"
            className={`concept-preferences__label${pdfLayersAvailable ? '' : ' concept-preferences__label--disabled'}`}
            title={pdfLayersTitle}
          >
            {t('pdf_options.option.include_layer_information')}
          </label>
        </div>
        {pdfLayersAvailable && (
          <p className="concept-preferences__hint">{t('pdf_options.reason.layers_setting')}</p>
        )}
      </section>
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
              className="concept-preferences__input concept-preferences__input--short"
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
    </div>
  );
}
