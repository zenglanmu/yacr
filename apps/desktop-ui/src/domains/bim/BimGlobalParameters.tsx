// The BIM global parameters panel.
//
// The host owns the document's global-parameter table and every refusal. The
// parameter list is the host's `shell.status.globalParameters` projection and
// every entry is rendered verbatim; this panel keeps no local copy and never
// paints an optimistic list. Pressing a row fills the name field with the text
// before `=`; the three buttons build `GLOBALPARAM ADD|SET|DELETE <name>
// [<formula>]` through `./global-parameters-model.ts` and dispatch it on the
// shell's one command funnel. The next status push is the real list.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import {
  globalParamCommand,
  globalParamEntryName,
  globalParamFormulaError,
  globalParamInputError,
  globalParamNameError,
  normalizedGlobalParamName,
} from './global-parameters-model.ts';
import './global-parameters.css';

export function BimGlobalParametersBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [name, setName] = useState('');
  const [formula, setFormula] = useState('');
  const rawParameters = shell.status?.globalParameters;
  const parameters = Array.isArray(rawParameters)
    ? rawParameters.filter(
        (entry): entry is string => typeof entry === 'string' && entry.trim() !== '',
      )
    : [];
  const addCommand = globalParamCommand('ADD', name, formula);
  const setCommand = globalParamCommand('SET', name, formula);
  const deleteCommand = globalParamCommand('DELETE', name);
  const error = globalParamInputError(name, formula);
  const normalizedName = normalizedGlobalParamName(name);
  const nameInvalid = globalParamNameError(name) !== null;
  const formulaInvalid = globalParamFormulaError(formula) !== null;

  return (
    <section className="bim-globalparams" aria-label={t('bim.globalparams.title')}>
      <p className="concept-panel__hint">{t('bim.globalparams.hint')}</p>
      <div className="bim-globalparams__fields">
        <label className="bim-globalparams__field">
          <span>{t('bim.globalparams.name')}</span>
          <input
            className="bim-globalparams__name"
            type="text"
            value={name}
            title={t('bim.globalparams.name')}
            aria-label={t('bim.globalparams.name')}
            aria-invalid={nameInvalid ? true : undefined}
            onChange={event => setName(event.currentTarget.value)}
          />
        </label>
        <label className="bim-globalparams__field">
          <span>{t('bim.globalparams.formula')}</span>
          <input
            className="bim-globalparams__formula"
            type="text"
            value={formula}
            title={t('bim.globalparams.formula')}
            aria-label={t('bim.globalparams.formula')}
            aria-invalid={formulaInvalid ? true : undefined}
            onChange={event => setFormula(event.currentTarget.value)}
          />
        </label>
      </div>
      <div className="bim-globalparams__list-wrap">
        {parameters.length === 0 ? (
          <p className="concept-panel__hint bim-globalparams__empty" role="status">
            {t('bim.globalparams.empty')}
          </p>
        ) : (
          <ul className="bim-globalparams__list">
            {parameters.map((entry, index) => {
              const picked = globalParamEntryName(entry);
              return (
                <li className="bim-globalparams__item" key={`${entry}:${index}`}>
                  <button
                    type="button"
                    className="bim-globalparams__pick"
                    title={entry}
                    aria-pressed={picked !== null && normalizedName === picked}
                    onClick={() => {
                      if (picked !== null) setName(picked);
                    }}
                  >
                    {entry}
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </div>
      <div className="bim-globalparams__actions">
        <button
          type="button"
          className="concept-panel__action bim-globalparams__add"
          title={addCommand === null ? t('bim.globalparams.invalid') : t('bim.globalparams.add')}
          disabled={addCommand === null}
          onClick={() => {
            if (addCommand !== null) shell.runCommand(addCommand);
          }}
        >
          {t('bim.globalparams.add')}
        </button>
        <button
          type="button"
          className="concept-panel__action bim-globalparams__set"
          title={setCommand === null ? t('bim.globalparams.invalid') : t('bim.globalparams.set')}
          disabled={setCommand === null}
          onClick={() => {
            if (setCommand !== null) shell.runCommand(setCommand);
          }}
        >
          {t('bim.globalparams.set')}
        </button>
        <button
          type="button"
          className="concept-panel__action bim-globalparams__delete"
          title={deleteCommand === null ? t('bim.globalparams.invalid') : t('bim.globalparams.delete')}
          disabled={deleteCommand === null}
          onClick={() => {
            if (deleteCommand !== null) shell.runCommand(deleteCommand);
          }}
        >
          {t('bim.globalparams.delete')}
        </button>
      </div>
      {error === null ? null : (
        <p className="concept-panel__hint bim-globalparams__error" role="alert">{t(error)}</p>
      )}
    </section>
  );
}
