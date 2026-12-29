// The BIM load-family panel.
//
// The host owns every read and refusal: the user-named file channel reads the
// `.rfa`/`.rft` bytes, parses the PartAtom types and writes the definition
// table. This panel only reads the two typed inputs, builds `LOADFAMILY <path>`
// or `LOADFAMILYTYPE <path> <type-name>` through `./load-family-model.ts`, and
// dispatches it on the shell's one command funnel. It never reads a file or
// reports success on its own; the host's command status and error channel own
// the outcome.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import {
  loadFamilyCommand,
  loadFamilyPathError,
  loadFamilyTypeCommand,
} from './load-family-model.ts';
import './load-family.css';

export function BimLoadFamilyBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [path, setPath] = useState('');
  const [typeName, setTypeName] = useState('');
  const input = { path, typeName };
  const loadCommand = loadFamilyCommand(input);
  const typeOnlyCommand = loadFamilyTypeCommand(input);
  const error = loadFamilyPathError(path);

  return (
    <div className="bim-load-family">
      <p className="concept-panel__hint">{t('bim.loadfamily.hint')}</p>
      <div className="bim-load-family__fields">
        <label className="bim-load-family__field">
          <span>{t('bim.loadfamily.path')}</span>
          <input
            className="bim-schedule__input bim-load-family__path"
            type="text"
            value={path}
            placeholder=".rfa / .rft"
            aria-label={t('bim.loadfamily.path')}
            onChange={event => setPath(event.currentTarget.value)}
          />
        </label>
        <label className="bim-load-family__field">
          <span>{t('bim.loadfamily.type')}</span>
          <input
            className="bim-schedule__input bim-load-family__type"
            type="text"
            value={typeName}
            aria-label={t('bim.loadfamily.type')}
            onChange={event => setTypeName(event.currentTarget.value)}
          />
        </label>
      </div>
      <div className="bim-load-family__actions">
        <button
          type="button"
          className="concept-panel__action"
          disabled={loadCommand === null}
          onClick={() => {
            if (loadCommand !== null) shell.runCommand(loadCommand);
          }}
        >
          {t('bim.loadfamily.load')}
        </button>
        <button
          type="button"
          className="concept-panel__action"
          disabled={typeOnlyCommand === null}
          onClick={() => {
            if (typeOnlyCommand !== null) shell.runCommand(typeOnlyCommand);
          }}
        >
          {t('bim.loadfamily.load_type')}
        </button>
      </div>
      {error === null ? null : (
        <p className="concept-panel__hint" role="alert">{t(error)}</p>
      )}
    </div>
  );
}
