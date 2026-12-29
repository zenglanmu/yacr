// The BIM link-model panel.
//
// The host owns every read and refusal: the user-named file channel reads the
// `.ifc`/`.rvt`/`.rte` bytes and attaches the linked reference. This panel only
// reads the typed path, builds the link line through `./link-model.ts`, and
// dispatches it on the shell's one command funnel. It never reads a file or
// reports success on its own; the host's command status and error channel own
// the outcome.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { linkCommand, linkPathError } from './link-model.ts';
import './link.css';

export function BimLinkBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [path, setPath] = useState('');
  const ifcCommand = linkCommand(path, 'ifc');
  const rvtCommand = linkCommand(path, 'rvt');
  const ifcError = linkPathError(path, 'ifc');
  const rvtError = linkPathError(path, 'rvt');
  // Show the shared invalid hint only when the typed path matches neither
  // target; an empty path stays quiet until the user types.
  const error = ifcError !== null && rvtError !== null ? ifcError : null;

  return (
    <div className="bim-link">
      <p className="concept-panel__hint">{t('bim.link.hint')}</p>
      <div className="bim-link__fields">
        <label className="bim-link__field">
          <span>{t('bim.link.path')}</span>
          <input
            className="bim-schedule__input bim-link__path"
            type="text"
            value={path}
            placeholder=".ifc / .rvt"
            aria-label={t('bim.link.path')}
            onChange={event => setPath(event.currentTarget.value)}
          />
        </label>
      </div>
      <div className="bim-link__actions">
        <button
          type="button"
          className="concept-panel__action"
          disabled={ifcCommand === null}
          onClick={() => {
            if (ifcCommand !== null) shell.runCommand(ifcCommand);
          }}
        >
          {t('bim.link.ifc')}
        </button>
        <button
          type="button"
          className="concept-panel__action"
          disabled={rvtCommand === null}
          onClick={() => {
            if (rvtCommand !== null) shell.runCommand(rvtCommand);
          }}
        >
          {t('bim.link.rvt')}
        </button>
      </div>
      {error === null ? null : (
        <p className="concept-panel__hint" role="alert">{t(error)}</p>
      )}
    </div>
  );
}
