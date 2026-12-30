// The BIM datum-and-scope panel.
//
// The host owns every geometry check, document refusal and datum/scope write:
// `PROJECTBASEPOINT`/`SURVEYPOINT` set the two datum points, `SCOPEBOX` and
// `SECTIONBOX` create the reference boxes and `SCOPECROP` applies a named
// scope box as the active plan view's crop. This panel only reads the typed
// fields, builds one command line per group through `./datum-tools-model.ts`,
// and dispatches it on the shell's one command funnel. It never writes
// geometry, never reads or writes a file and never reports success on its own;
// the host's command status and error channel own the outcome.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import {
  projectBasePointCommand,
  projectBasePointInputError,
  scopeBoxCommand,
  scopeBoxInputError,
  scopeCropCommand,
  scopeCropInputError,
  sectionBoxCommand,
  sectionBoxInputError,
  surveyPointCommand,
  surveyPointInputError,
} from './datum-tools-model.ts';
import './datum-tools.css';

interface DatumFieldProps {
  readonly label: string;
  readonly value: string;
  readonly onChange: (value: string) => void;
  readonly inputMode?: 'decimal' | 'text';
  readonly name?: boolean;
}

function DatumField(props: DatumFieldProps) {
  const { label, value, onChange, inputMode, name } = props;
  const fieldClass = name === true
    ? 'bim-datumtools__field bim-datumtools__field--name'
    : 'bim-datumtools__field';
  return (
    <label className={fieldClass}>
      <span>{label}</span>
      <input
        className="bim-schedule__input bim-datumtools__input"
        type="text"
        inputMode={inputMode ?? 'decimal'}
        value={value}
        aria-label={label}
        onChange={event => onChange(event.currentTarget.value)}
      />
    </label>
  );
}

export function BimDatumToolsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [projectX, setProjectX] = useState('');
  const [projectY, setProjectY] = useState('');
  const [projectZ, setProjectZ] = useState('');
  const [surveyX, setSurveyX] = useState('');
  const [surveyY, setSurveyY] = useState('');
  const [surveyZ, setSurveyZ] = useState('');
  const [scopeX1, setScopeX1] = useState('');
  const [scopeY1, setScopeY1] = useState('');
  const [scopeX2, setScopeX2] = useState('');
  const [scopeY2, setScopeY2] = useState('');
  const [scopeName, setScopeName] = useState('');
  const [sectionX1, setSectionX1] = useState('');
  const [sectionY1, setSectionY1] = useState('');
  const [sectionZ1, setSectionZ1] = useState('');
  const [sectionX2, setSectionX2] = useState('');
  const [sectionY2, setSectionY2] = useState('');
  const [sectionZ2, setSectionZ2] = useState('');
  const [cropName, setCropName] = useState('');

  const projectInput = { x: projectX, y: projectY, z: projectZ };
  const surveyInput = { x: surveyX, y: surveyY, z: surveyZ };
  const scopeInput = {
    x1: scopeX1,
    y1: scopeY1,
    x2: scopeX2,
    y2: scopeY2,
    name: scopeName,
  };
  const sectionInput = {
    x1: sectionX1,
    y1: sectionY1,
    z1: sectionZ1,
    x2: sectionX2,
    y2: sectionY2,
    z2: sectionZ2,
  };
  const cropInput = { name: cropName };
  const projectCommand = projectBasePointCommand(projectInput);
  const surveyCommand = surveyPointCommand(surveyInput);
  const scopeCommand = scopeBoxCommand(scopeInput);
  const sectionCommand = sectionBoxCommand(sectionInput);
  const cropCommand = scopeCropCommand(cropInput);
  const projectError = projectBasePointInputError(projectInput);
  const surveyError = surveyPointInputError(surveyInput);
  const scopeError = scopeBoxInputError(scopeInput);
  const sectionError = sectionBoxInputError(sectionInput);
  const cropError = scopeCropInputError(cropInput);

  return (
    <div className="bim-datumtools">
      <h3 className="bim-datumtools__title">{t('bim.datumtools.title')}</h3>
      <p className="concept-panel__hint">{t('bim.datumtools.hint')}</p>

      <section className="bim-datumtools__group" aria-label={t('bim.item.project_base_point')}>
        <h4 className="bim-datumtools__group-title">{t('bim.item.project_base_point')}</h4>
        <div className="bim-datumtools__fields">
          <DatumField label={t('bim.openingtools.x')} value={projectX} onChange={setProjectX} />
          <DatumField label={t('bim.openingtools.y')} value={projectY} onChange={setProjectY} />
          <DatumField label={t('bim.openingtools.z')} value={projectZ} onChange={setProjectZ} />
          <button
            type="button"
            className="concept-panel__action"
            aria-label={`${t('bim.item.project_base_point')} ${t('bim.annotationtools.apply')}`}
            disabled={projectCommand === null}
            onClick={() => {
              if (projectCommand !== null) shell.runCommand(projectCommand);
            }}
          >
            {t('bim.annotationtools.apply')}
          </button>
        </div>
        {projectError === null ? null : (
          <p className="concept-panel__hint bim-datumtools__error" role="alert">{t(projectError)}</p>
        )}
      </section>

      <section className="bim-datumtools__group" aria-label={t('bim.item.survey_point')}>
        <h4 className="bim-datumtools__group-title">{t('bim.item.survey_point')}</h4>
        <div className="bim-datumtools__fields">
          <DatumField label={t('bim.openingtools.x')} value={surveyX} onChange={setSurveyX} />
          <DatumField label={t('bim.openingtools.y')} value={surveyY} onChange={setSurveyY} />
          <DatumField label={t('bim.openingtools.z')} value={surveyZ} onChange={setSurveyZ} />
          <button
            type="button"
            className="concept-panel__action"
            aria-label={`${t('bim.item.survey_point')} ${t('bim.annotationtools.apply')}`}
            disabled={surveyCommand === null}
            onClick={() => {
              if (surveyCommand !== null) shell.runCommand(surveyCommand);
            }}
          >
            {t('bim.annotationtools.apply')}
          </button>
        </div>
        {surveyError === null ? null : (
          <p className="concept-panel__hint bim-datumtools__error" role="alert">{t(surveyError)}</p>
        )}
      </section>

      <section
        className="bim-datumtools__group bim-datumtools__group--scope"
        aria-label={t('bim.item.scope_box')}
      >
        <h4 className="bim-datumtools__group-title">{t('bim.item.scope_box')}</h4>
        <div className="bim-datumtools__fields">
          <DatumField label={t('bim.annotationtools.x1')} value={scopeX1} onChange={setScopeX1} />
          <DatumField label={t('bim.annotationtools.y1')} value={scopeY1} onChange={setScopeY1} />
          <DatumField label={t('bim.annotationtools.x2')} value={scopeX2} onChange={setScopeX2} />
          <DatumField label={t('bim.annotationtools.y2')} value={scopeY2} onChange={setScopeY2} />
          <DatumField
            label={t('bim.datumtools.name')}
            value={scopeName}
            onChange={setScopeName}
            inputMode="text"
            name
          />
          <button
            type="button"
            className="concept-panel__action"
            aria-label={`${t('bim.item.scope_box')} ${t('bim.annotationtools.apply')}`}
            disabled={scopeCommand === null}
            onClick={() => {
              if (scopeCommand !== null) shell.runCommand(scopeCommand);
            }}
          >
            {t('bim.annotationtools.apply')}
          </button>
        </div>
        {scopeError === null ? null : (
          <p className="concept-panel__hint bim-datumtools__error" role="alert">{t(scopeError)}</p>
        )}
      </section>

      <section
        className="bim-datumtools__group bim-datumtools__group--section"
        aria-label={t('bim.item.section_box')}
      >
        <h4 className="bim-datumtools__group-title">{t('bim.item.section_box')}</h4>
        <div className="bim-datumtools__fields">
          <DatumField label={t('bim.annotationtools.x1')} value={sectionX1} onChange={setSectionX1} />
          <DatumField label={t('bim.annotationtools.y1')} value={sectionY1} onChange={setSectionY1} />
          <DatumField label={t('bim.datumtools.z1')} value={sectionZ1} onChange={setSectionZ1} />
          <DatumField label={t('bim.annotationtools.x2')} value={sectionX2} onChange={setSectionX2} />
          <DatumField label={t('bim.annotationtools.y2')} value={sectionY2} onChange={setSectionY2} />
          <DatumField label={t('bim.datumtools.z2')} value={sectionZ2} onChange={setSectionZ2} />
          <button
            type="button"
            className="concept-panel__action"
            aria-label={`${t('bim.item.section_box')} ${t('bim.annotationtools.apply')}`}
            disabled={sectionCommand === null}
            onClick={() => {
              if (sectionCommand !== null) shell.runCommand(sectionCommand);
            }}
          >
            {t('bim.annotationtools.apply')}
          </button>
        </div>
        {sectionError === null ? null : (
          <p className="concept-panel__hint bim-datumtools__error" role="alert">{t(sectionError)}</p>
        )}
      </section>

      <section
        className="bim-datumtools__group bim-datumtools__group--crop"
        aria-label={t('bim.item.scope_crop')}
      >
        <h4 className="bim-datumtools__group-title">{t('bim.item.scope_crop')}</h4>
        <div className="bim-datumtools__fields">
          <DatumField
            label={t('bim.datumtools.crop_name')}
            value={cropName}
            onChange={setCropName}
            inputMode="text"
            name
          />
          <button
            type="button"
            className="concept-panel__action"
            aria-label={`${t('bim.item.scope_crop')} ${t('bim.annotationtools.apply')}`}
            disabled={cropCommand === null}
            onClick={() => {
              if (cropCommand !== null) shell.runCommand(cropCommand);
            }}
          >
            {t('bim.annotationtools.apply')}
          </button>
        </div>
        {cropError === null ? null : (
          <p className="concept-panel__hint bim-datumtools__error" role="alert">{t(cropError)}</p>
        )}
      </section>
    </div>
  );
}
