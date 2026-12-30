// The BIM project information panel.
//
// The host owns the document's project information block
// (`shell.status.projectInfo`) and every validation refusal. This panel reads
// that status projection, keeps only a local draft for the selected field, and
// dispatches `PROJECTINFO SET`/`PROJECTINFO CLEAR` through the shell's one
// command funnel. It never writes `shell.status` and never paints an optimistic
// value: the next status push is the real document state.
import React, { useEffect, useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import {
  PROJECT_INFO_FIELDS,
  PROJECT_INFO_FIELD_LABEL_KEYS,
  projectInfoClearCommand,
  projectInfoField,
  projectInfoRows,
  projectInfoSetCommand,
  projectInfoValueError,
  projectInfoValues,
} from './project-info-model.ts';
import type { ProjectInfoField } from './project-info-model.ts';
import './project-info.css';

const DEFAULT_FIELD: ProjectInfoField = 'name';

export function BimProjectInfoBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [field, setField] = useState<ProjectInfoField>(DEFAULT_FIELD);
  const [draft, setDraft] = useState(() =>
    projectInfoValues(shell.status?.projectInfo)[DEFAULT_FIELD],
  );
  const values = projectInfoValues(shell.status?.projectInfo);
  const current = values[field];

  // Switching fields seeds the local draft with that field's authoritative
  // value; a fresh status push after Apply/Clear re-seeds it the same way.
  useEffect(() => {
    setDraft(current);
  }, [field, current]);

  const command = projectInfoSetCommand(field, draft);
  const clearCommand = projectInfoClearCommand(field);
  const error = projectInfoValueError(draft);
  // Quiet until the draft differs from the host's stored value: an empty
  // field is initially seeded with the authoritative value (often empty), and
  // that state must not paint an invalid alert before the user types.
  const showError = error !== null && draft !== current;
  const rows = projectInfoRows(shell.status?.projectInfo);

  return (
    <section className="bim-projectinfo" aria-label={t('bim.projectinfo.title')}>
      <p className="concept-panel__hint">{t('bim.projectinfo.hint')}</p>
      <div className="bim-projectinfo__fields">
        <label className="bim-projectinfo__field-wrap">
          <span>{t('bim.projectinfo.field')}</span>
          <select
            className="bim-projectinfo__field"
            value={field}
            title={t('bim.projectinfo.field')}
            aria-label={t('bim.projectinfo.field')}
            onChange={event => {
              const next = projectInfoField(event.currentTarget.value) ?? DEFAULT_FIELD;
              setField(next);
              setDraft(values[next]);
            }}
          >
            {PROJECT_INFO_FIELDS.map(option => (
              <option key={option} value={option}>
                {t(PROJECT_INFO_FIELD_LABEL_KEYS[option])}
              </option>
            ))}
          </select>
        </label>
        <label className="bim-projectinfo__input-wrap">
          <span>{t('bim.projectinfo.value')}</span>
          <input
            className="bim-schedule__input bim-projectinfo__input"
            type="text"
            value={draft}
            title={t('bim.projectinfo.value')}
            aria-label={t('bim.projectinfo.value')}
            aria-invalid={showError ? true : undefined}
            onChange={event => setDraft(event.currentTarget.value)}
          />
        </label>
      </div>
      <div className="bim-projectinfo__actions">
        <button
          type="button"
          className="concept-panel__action bim-projectinfo__apply"
          title={command === null ? t('bim.projectinfo.invalid') : t('bim.projectinfo.apply')}
          aria-label={t('bim.projectinfo.apply')}
          disabled={command === null}
          onClick={() => {
            if (command !== null) shell.runCommand(command);
          }}
        >
          {t('bim.projectinfo.apply')}
        </button>
        <button
          type="button"
          className="concept-panel__action bim-projectinfo__clear"
          title={t('bim.projectinfo.clear')}
          aria-label={t('bim.projectinfo.clear')}
          disabled={current === ''}
          onClick={() => {
            if (clearCommand !== null) shell.runCommand(clearCommand);
          }}
        >
          {t('bim.projectinfo.clear')}
        </button>
      </div>
      <dl className="bim-projectinfo__values">
        {rows.map(row => (
          <div className="bim-projectinfo__row" key={row.field}>
            <dt className="bim-projectinfo__label">{t(row.labelKey)}</dt>
            <dd className="bim-projectinfo__current">
              {row.value === '' ? (
                <span className="bim-projectinfo__empty">{t('bim.projectinfo.empty')}</span>
              ) : (
                row.value
              )}
            </dd>
          </div>
        ))}
      </dl>
      {error !== null && draft !== current ? (
        <p className="concept-panel__hint bim-projectinfo__error" role="alert">{t(error)}</p>
      ) : null}
    </section>
  );
}
