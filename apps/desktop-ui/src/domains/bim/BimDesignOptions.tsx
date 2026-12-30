// The BIM design options panel.
//
// The host owns design-option storage, the active option, assignment and every
// refusal. The option list and active name are the host's
// `shell.status.designOptions` / `shell.status.activeDesignOption` projections;
// this panel keeps no local copy and never paints an optimistic list or
// selection. Pressing a row fills the name field; the Apply button builds
// `DESIGNOPTIONS <name> [ASSIGN]` through `./design-options-model.ts` and
// dispatches it on the shell's one command funnel. The next status push is the
// real list.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import {
  designOptionNameError,
  designOptionsCommand,
  normalizedDesignOptionName,
} from './design-options-model.ts';
import './design-options.css';

export function BimDesignOptionsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [name, setName] = useState('');
  const [assign, setAssign] = useState(false);
  const rawOptions = shell.status?.designOptions;
  const options = Array.isArray(rawOptions)
    ? rawOptions.filter(
        (entry): entry is string => typeof entry === 'string' && entry.trim() !== '',
      )
    : [];
  const rawActive = shell.status?.activeDesignOption;
  const activeOption = typeof rawActive === 'string' ? rawActive : null;
  const command = designOptionsCommand({ name, assign });
  const error = designOptionNameError(name);
  const normalizedName = normalizedDesignOptionName(name);

  return (
    <section className="bim-designoptions" aria-label={t('bim.designoptions.title')}>
      <p className="concept-panel__hint">{t('bim.designoptions.hint')}</p>
      <div className="bim-designoptions__fields">
        <label className="bim-designoptions__field">
          <span>{t('bim.designoptions.name')}</span>
          <input
            className="bim-schedule__input bim-designoptions__name"
            type="text"
            value={name}
            title={t('bim.designoptions.name')}
            aria-label={t('bim.designoptions.name')}
            aria-invalid={error === null ? undefined : true}
            onChange={event => setName(event.currentTarget.value)}
          />
        </label>
        <label className="bim-designoptions__assign">
          <input
            type="checkbox"
            checked={assign}
            title={t('bim.designoptions.assign')}
            onChange={event => setAssign(event.currentTarget.checked)}
          />
          <span>{t('bim.designoptions.assign')}</span>
        </label>
      </div>
      <div className="bim-designoptions__list-wrap">
        {options.length === 0 ? (
          <p className="concept-panel__hint bim-designoptions__empty" role="status">
            {t('bim.designoptions.empty')}
          </p>
        ) : (
          <ul className="bim-designoptions__list">
            {options.map((option, index) => {
              const isActive = activeOption !== null && activeOption === option;
              return (
                <li className="bim-designoptions__item" key={`${option}:${index}`}>
                  <button
                    type="button"
                    className="bim-designoptions__pick"
                    title={option}
                    aria-pressed={normalizedName === option}
                    aria-current={isActive ? 'true' : undefined}
                    onClick={() => setName(option)}
                  >
                    {option}
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </div>
      <div className="bim-designoptions__actions">
        <button
          type="button"
          className="concept-panel__action"
          title={command === null ? t('bim.designoptions.invalid') : t('bim.designoptions.apply')}
          disabled={command === null}
          onClick={() => {
            if (command !== null) shell.runCommand(command);
          }}
        >
          {t('bim.designoptions.apply')}
        </button>
      </div>
      {error === null ? null : (
        <p className="concept-panel__hint bim-designoptions__error" role="alert">{t(error)}</p>
      )}
    </section>
  );
}
