// The BIM assembly tools panel.
//
// The host owns the current selection and creates the assembly from the typed
// name; this panel only reads the name, builds `ASSEMBLY <name...>` through
// `./assembly-tools-model.ts`, and dispatches it on the shell's one command
// funnel. It never writes `shell.status`, never paints an optimistic selection
// or assembly, never reads or writes a file and never reports success on its
// own; the host's command status and error channel own the outcome.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { assemblyCommand, assemblyInputError } from './assembly-tools-model.ts';
import './assembly-tools.css';

export function BimAssemblyToolsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [name, setName] = useState('');
  const command = assemblyCommand(name);
  const error = assemblyInputError(name);

  return (
    <div className="bim-assembly">
      <p className="concept-panel__hint">{t('bim.assembly.hint')}</p>
      <div className="bim-assembly__fields">
        <label className="bim-assembly__field">
          <span>{t('bim.assembly.name')}</span>
          <input
            className="bim-schedule__input bim-assembly__name"
            type="text"
            value={name}
            aria-label={t('bim.assembly.name')}
            onChange={event => setName(event.currentTarget.value)}
          />
        </label>
        <button
          type="button"
          className="concept-panel__action bim-assembly__create"
          disabled={command === null}
          onClick={() => {
            if (command !== null) shell.runCommand(command);
          }}
        >
          {t('bim.assembly.create')}
        </button>
      </div>
      {error === null ? null : (
        <p className="concept-panel__hint bim-assembly__error" role="alert">{t(error)}</p>
      )}
    </div>
  );
}
