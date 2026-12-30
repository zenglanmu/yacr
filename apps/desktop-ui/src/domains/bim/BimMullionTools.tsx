// The BIM mullion-tools panel.
//
// The host owns every geometry check, the solid creation and the document
// refusal: `MULLION <x> <y> <z> <height> <width> <depth> [name]` creates one
// vertical mullion whose rectangular section is `width` along X and `depth`
// along Y and whose height grows from `z` toward +Z. This panel only reads the
// typed fields, builds the command line through `./mullion-tools-model.ts`, and
// dispatches it on the shell's one command funnel. It never writes geometry,
// never reads or writes a file and never reports success on its own; the host's
// command status and error channel own the outcome.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import {
  isMullionCoordinate,
  isMullionPositiveLength,
  mullionCommand,
  mullionInputError,
  mullionName,
} from './mullion-tools-model.ts';
import './mullion-tools.css';

interface MullionFieldProps {
  readonly label: string;
  readonly value: string;
  readonly onChange: (value: string) => void;
  readonly inputMode?: 'decimal' | 'text';
  readonly name?: boolean;
  readonly invalid?: boolean;
}

function anyTyped(...values: string[]): boolean {
  return values.some(value => value.trim() !== '');
}

function MullionField(props: MullionFieldProps) {
  const { label, value, onChange, inputMode, name, invalid } = props;
  const fieldClass = name === true
    ? 'bim-mullion__field bim-mullion__field--name'
    : 'bim-mullion__field';
  return (
    <label className={fieldClass}>
      <span>{label}</span>
      <input
        className="bim-schedule__input bim-mullion__input"
        type="text"
        inputMode={inputMode ?? 'decimal'}
        value={value}
        title={label}
        aria-label={label}
        aria-invalid={invalid ? true : undefined}
        onChange={event => onChange(event.currentTarget.value)}
      />
    </label>
  );
}

export function BimMullionToolsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [x, setX] = useState('');
  const [y, setY] = useState('');
  const [z, setZ] = useState('');
  const [height, setHeight] = useState('');
  const [width, setWidth] = useState('');
  const [depth, setDepth] = useState('');
  const [name, setName] = useState('');

  const input = { x, y, z, height, width, depth, name };
  const command = mullionCommand(input);
  const error = mullionInputError(input);

  const typed = anyTyped(x, y, z, height, width, depth, name);
  const nameInvalid = name.trim() !== '' && mullionName(name) === null;

  return (
    <div className="bim-mullion">
      <p className="concept-panel__hint">{t('bim.mullion.hint')}</p>

      <div className="bim-mullion__fields">
        <MullionField
          label={t('bim.mullion.x')}
          value={x}
          onChange={setX}
          invalid={typed && !isMullionCoordinate(x)}
        />
        <MullionField
          label={t('bim.mullion.y')}
          value={y}
          onChange={setY}
          invalid={typed && !isMullionCoordinate(y)}
        />
        <MullionField
          label={t('bim.mullion.z')}
          value={z}
          onChange={setZ}
          invalid={typed && !isMullionCoordinate(z)}
        />
        <MullionField
          label={t('bim.mullion.height')}
          value={height}
          onChange={setHeight}
          invalid={typed && !isMullionPositiveLength(height)}
        />
        <MullionField
          label={t('bim.mullion.width')}
          value={width}
          onChange={setWidth}
          invalid={typed && !isMullionPositiveLength(width)}
        />
        <MullionField
          label={t('bim.mullion.depth')}
          value={depth}
          onChange={setDepth}
          invalid={typed && !isMullionPositiveLength(depth)}
        />
        <MullionField
          label={t('bim.mullion.name')}
          value={name}
          onChange={setName}
          inputMode="text"
          name
          invalid={nameInvalid}
        />
        <button
          type="button"
          className="concept-panel__action"
          title={command === null
            ? t('bim.mullion.invalid')
            : t('bim.mullion.create')}
          aria-label={t('bim.mullion.create')}
          disabled={command === null}
          onClick={() => {
            if (command !== null) shell.runCommand(command);
          }}
        >
          {t('bim.mullion.create')}
        </button>
      </div>
      {error === null ? null : (
        <p className="concept-panel__hint bim-mullion__error" role="alert">{t(error)}</p>
      )}
    </div>
  );
}
