// The BIM curtain-grid-tools panel.
//
// The host owns every geometry check, the frame result and the document
// refusal: the panel emits `CURTAINGRID <x> <y> <z> <width> <height> <spacing>
// <mullion> <depth> [PANEL <thickness>] [XPOS <p1> <p2> ...] [ZPOS <p1> <p2>
// ...] [MATERIAL <material...>] [NAME <name>]`. This panel only reads the
// typed fields, builds the command line through `./curtaingrid-tools-model.ts`,
// and dispatches it on
// the shell's one command funnel. It never writes geometry, never reads or
// writes a file and never reports success on its own; the host's command
// status and error channel own the outcome.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import type { CurtainGridFieldKey } from './curtaingrid-tools-model.ts';
import {
  CURTAIN_GRID_FIELDS,
  curtainGridCommand,
  curtainGridFieldValid,
  curtainGridInputError,
} from './curtaingrid-tools-model.ts';
import './curtaingrid-tools.css';

type CurtainGridValues = Record<CurtainGridFieldKey, string>;

function anyTyped(...values: string[]): boolean {
  return values.some(value => value.trim() !== '');
}

export function BimCurtainGridToolsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [values, setValues] = useState<CurtainGridValues>({
    x: '',
    y: '',
    z: '',
    width: '',
    height: '',
    spacing: '',
    mullion: '',
    depth: '',
    panel: '',
    xpos: '',
    zpos: '',
    material: '',
    name: '',
  });

  const input = { ...values };
  const command = curtainGridCommand(input);
  const error = curtainGridInputError(input);
  const typed = anyTyped(...CURTAIN_GRID_FIELDS.map(field => values[field.key]));

  return (
    <div className="bim-curtaingrid">
      <p className="concept-panel__hint">{t('bim.curtaingrid.hint')}</p>

      <div className="bim-curtaingrid__fields">
        {CURTAIN_GRID_FIELDS.map(field => (
          <label className="bim-curtaingrid__field" key={field.key}>
            <span>{t(field.labelKey)}</span>
            <input
              className="bim-schedule__input bim-curtaingrid__input"
              type="text"
              inputMode={field.kind === 'name' || field.kind === 'material' ? 'text' : 'decimal'}
              value={values[field.key]}
              title={t(field.labelKey)}
              aria-label={t(field.labelKey)}
              aria-invalid={typed && !curtainGridFieldValid(field, values[field.key])
                ? true
                : undefined}
              onChange={event => {
                const next = event.currentTarget.value;
                setValues(previous => {
                  const updated: CurtainGridValues = { ...previous };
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
            ? t('bim.curtaingrid.invalid')
            : t('bim.curtaingrid.create')}
          aria-label={t('bim.curtaingrid.create')}
          disabled={command === null}
          onClick={() => {
            if (command !== null) shell.runCommand(command);
          }}
        >
          {t('bim.curtaingrid.create')}
        </button>
      </div>
      {error === null ? null : (
        <p className="concept-panel__hint bim-curtaingrid__error" role="alert">{t(error)}</p>
      )}
    </div>
  );
}
