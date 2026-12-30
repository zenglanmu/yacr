// The BIM view templates panel.
//
// The host owns the document's view-template store and every refusal. The
// template list is the host's shell.status.viewTemplates projection; this
// panel keeps no local copy and never paints an optimistic list or selection.
// Pressing a row fills the name field; the three buttons build
// `VIEWTEMPLATE SAVE|APPLY|DELETE <name>` through `./view-templates-model.ts`
// and dispatch on the shell's one command funnel. The next status push is the
// real list.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import {
  normalizedViewTemplateName,
  viewTemplateCommand,
  viewTemplateNameError,
} from './view-templates-model.ts';
import './view-templates.css';

export function BimViewTemplatesBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [name, setName] = useState('');
  const rawTemplates = shell.status?.viewTemplates;
  const templates = Array.isArray(rawTemplates)
    ? rawTemplates.filter((entry): entry is string => typeof entry === 'string' && entry.trim() !== '')
    : [];
  const normalizedName = normalizedViewTemplateName(name);
  const saveCommand = viewTemplateCommand('SAVE', name);
  const applyCommand = viewTemplateCommand('APPLY', name);
  const deleteCommand = viewTemplateCommand('DELETE', name);
  const error = viewTemplateNameError(name);

  return (
    <div className="bim-viewtemplates">
      <p className="concept-panel__hint">{t('bim.viewtemplates.hint')}</p>
      <div className="bim-viewtemplates__fields">
        <label className="bim-viewtemplates__field">
          <span>{t('bim.viewtemplates.name')}</span>
          <input
            className="bim-schedule__input bim-viewtemplates__name"
            type="text"
            value={name}
            title={t('bim.viewtemplates.name')}
            aria-label={t('bim.viewtemplates.name')}
            aria-invalid={error === null ? undefined : true}
            onChange={event => setName(event.currentTarget.value)}
          />
        </label>
      </div>
      <div className="bim-viewtemplates__list-wrap">
        {templates.length === 0 ? (
          <p className="concept-panel__hint bim-viewtemplates__empty" role="status">
            {t('bim.viewtemplates.empty')}
          </p>
        ) : (
          <ul className="bim-viewtemplates__list">
            {templates.map((template, index) => (
              <li className="bim-viewtemplates__item" key={`${template}:${index}`}>
                <button
                  type="button"
                  className="bim-viewtemplates__pick"
                  title={template}
                  aria-pressed={normalizedName === template}
                  onClick={() => setName(template)}
                >
                  {template}
                </button>
              </li>
            ))}
          </ul>
        )}
      </div>
      <div className="bim-viewtemplates__actions">
        <button
          type="button"
          className="concept-panel__action bim-viewtemplates__save"
          title={saveCommand === null ? t('bim.viewtemplates.invalid') : t('bim.viewtemplates.save')}
          disabled={saveCommand === null}
          onClick={() => {
            if (saveCommand !== null) shell.runCommand(saveCommand);
          }}
        >
          {t('bim.viewtemplates.save')}
        </button>
        <button
          type="button"
          className="concept-panel__action bim-viewtemplates__apply"
          title={applyCommand === null ? t('bim.viewtemplates.invalid') : t('bim.viewtemplates.apply')}
          disabled={applyCommand === null}
          onClick={() => {
            if (applyCommand !== null) shell.runCommand(applyCommand);
          }}
        >
          {t('bim.viewtemplates.apply')}
        </button>
        <button
          type="button"
          className="concept-panel__action bim-viewtemplates__delete"
          title={deleteCommand === null ? t('bim.viewtemplates.invalid') : t('bim.viewtemplates.delete')}
          disabled={deleteCommand === null}
          onClick={() => {
            if (deleteCommand !== null) shell.runCommand(deleteCommand);
          }}
        >
          {t('bim.viewtemplates.delete')}
        </button>
      </div>
      {error === null ? null : (
        <p className="concept-panel__hint bim-viewtemplates__error" role="alert">{t(error)}</p>
      )}
    </div>
  );
}
