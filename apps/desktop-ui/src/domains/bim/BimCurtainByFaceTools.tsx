// The BIM curtain-by-face-tools panel.
//
// The host owns the selected planar face, every geometry check, the frame
// result and the document refusal: the panel emits
// `CURTAINBYFACE <spacing> <mullion> <depth> [PANEL <thickness>] [name]`. This
// panel only reads the typed fields, builds the command line through
// `./curtainbyface-tools-model.ts`, and dispatches it on the shell's one
// command funnel. It never writes geometry, never reads or writes a file and
// never reports success on its own; the host's command status and error
// channel own the outcome.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import type { CurtainByFaceFieldKey } from './curtainbyface-tools-model.ts';
import {
  CURTAIN_BY_FACE_FIELDS,
  curtainByFaceCommand,
  curtainByFaceFieldValid,
  curtainByFaceInputError,
} from './curtainbyface-tools-model.ts';
import './curtainbyface-tools.css';

type CurtainByFaceValues = Record<CurtainByFaceFieldKey, string>;

function anyTyped(...values: string[]): boolean {
  return values.some(value => value.trim() !== '');
}

export function BimCurtainByFaceToolsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [values, setValues] = useState<CurtainByFaceValues>({
    spacing: '',
    mullion: '',
    depth: '',
    panel: '',
    name: '',
  });

  const input = { ...values };
  const command = curtainByFaceCommand(input);
  const error = curtainByFaceInputError(input);
  const typed = anyTyped(...CURTAIN_BY_FACE_FIELDS.map(field => values[field.key]));

  return (
    <div className="bim-curtainbyface">
      <p className="concept-panel__hint">{t('bim.curtainbyface.hint')}</p>

      <div className="bim-curtainbyface__fields">
        {CURTAIN_BY_FACE_FIELDS.map(field => (
          <label className="bim-curtainbyface__field" key={field.key}>
            <span>{t(field.labelKey)}</span>
            <input
              className="bim-schedule__input bim-curtainbyface__input"
              type="text"
              inputMode={field.kind === 'name' ? 'text' : 'decimal'}
              value={values[field.key]}
              title={t(field.labelKey)}
              aria-label={t(field.labelKey)}
              aria-invalid={typed && !curtainByFaceFieldValid(field, values[field.key])
                ? true
                : undefined}
              onChange={event => {
                const next = event.currentTarget.value;
                setValues(previous => {
                  const updated: CurtainByFaceValues = { ...previous };
                  updated[field.key] = next;
                  return updated;
                });
              }}
            />
          </label>
        ))}
        <button
          type="button"
          className="concept-panel__action"
          title={command === null
            ? t('bim.curtainbyface.invalid')
            : t('bim.curtainbyface.create')}
          aria-label={t('bim.curtainbyface.create')}
          disabled={command === null}
          onClick={() => {
            if (command !== null) shell.runCommand(command);
          }}
        >
          {t('bim.curtainbyface.create')}
        </button>
      </div>
      {error === null ? null : (
        <p className="concept-panel__hint bim-curtainbyface__error" role="alert">{t(error)}</p>
      )}
    </div>
  );
}
