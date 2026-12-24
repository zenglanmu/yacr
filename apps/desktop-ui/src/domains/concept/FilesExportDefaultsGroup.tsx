// Preferences > Files: the Export defaults group.
//
// The plot-format, DXF-version and ACIS-version selects and the PDF
// layer-information checkbox render the staged window draft and forward edits
// to the window callbacks. A missing or invalid value stays disabled with the
// neutral reason. No state, host access, command or write lives here.
import React from 'react';
import type { Translator } from '../../i18n.ts';
import type { ConceptPreferencesDraft } from './preferences-draft.ts';
import {
  ACIS_VERSION_CHOICES,
  DXF_VERSION_CHOICES,
  PLOT_FORMAT_CHOICES,
} from './preferences-draft.ts';
import { unavailable } from './ConceptPreferencesStaticPages.tsx';

export function FilesExportDefaultsGroup({
  t,
  draft,
  busy,
  settingsReady,
  onPlotFormat,
  onDxfVersion,
  onAcisVersion,
  onPdfIncludeLayers,
}: {
  readonly t: Translator;
  readonly draft: ConceptPreferencesDraft;
  readonly busy: boolean;
  readonly settingsReady: boolean;
  readonly onPlotFormat: (value: string) => void;
  readonly onDxfVersion: (value: string) => void;
  readonly onAcisVersion: (value: string) => void;
  readonly onPdfIncludeLayers: (value: boolean) => void;
}) {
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
  return (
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
  );
}
