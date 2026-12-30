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
  normalizedLoadFamilyTypeName,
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
  const typeInvalid = typeName.trim() !== '' && normalizedLoadFamilyTypeName(typeName) === null;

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
            title={t('bim.loadfamily.path')}
            aria-label={t('bim.loadfamily.path')}
            aria-invalid={error === null ? undefined : true}
            onChange={event => setPath(event.currentTarget.value)}
          />
        </label>
        <label className="bim-load-family__field">
          <span>{t('bim.loadfamily.type')}</span>
          <input
            className="bim-schedule__input bim-load-family__type"
            type="text"
            value={typeName}
            title={t('bim.loadfamily.type')}
            aria-label={t('bim.loadfamily.type')}
            aria-invalid={typeInvalid ? true : undefined}
            onChange={event => setTypeName(event.currentTarget.value)}
          />
        </label>
      </div>
      <div className="bim-load-family__actions">
        <button
          type="button"
          className="concept-panel__action"
          title={loadCommand === null ? t('bim.loadfamily.invalid') : t('bim.loadfamily.load')}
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
          title={typeOnlyCommand === null ? t('bim.loadfamily.invalid') : t('bim.loadfamily.load_type')}
          disabled={typeOnlyCommand === null}
          onClick={() => {
            if (typeOnlyCommand !== null) shell.runCommand(typeOnlyCommand);
          }}
        >
          {t('bim.loadfamily.load_type')}
        </button>
      </div>
      {error === null ? null : (
        <p className="concept-panel__hint bim-load-family__error" role="alert">{t(error)}</p>
      )}
    </div>
  );
}
