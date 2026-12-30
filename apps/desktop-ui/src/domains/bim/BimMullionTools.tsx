// The BIM mullion-tools panel.
//
// The host owns every geometry check, the solid creation and the document
// refusal: the vertical orientation emits `MULLION <x> <y> <z> <height> <width>
// <depth> [name]` (section width along X, depth along Y, height from `z` toward
// +Z) and the horizontal orientation emits `MULLIONH <x> <y> <z> <length>
// <height> <depth> [name]` (from the section centre `(x, y, z)` toward +X by
// `length`, height along Z, depth along Y). This panel only reads the typed
// fields, builds the command line through `./mullion-tools-model.ts`, and
// dispatches it on the shell's one command funnel. It never writes geometry,
// never reads or writes a file and never reports success on its own; the host's
// command status and error channel own the outcome.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import type { MullionDimensionKey, MullionOrientation } from './mullion-tools-model.ts';
import {
  isMullionCoordinate,
  isMullionPositiveLength,
  mullionCommand,
  mullionDimensionsFor,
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
  const [orientation, setOrientation] = useState<MullionOrientation>('vertical');
  const [x, setX] = useState('');
  const [y, setY] = useState('');
  const [z, setZ] = useState('');
  const [dimensions, setDimensions] = useState<Record<MullionDimensionKey, string>>({
    height: '',
    width: '',
    length: '',
    depth: '',
  });
  const [name, setName] = useState('');

  const dimensionFields = mullionDimensionsFor(orientation);
  const input = { x, y, z, orientation, ...dimensions, name };
  const command = mullionCommand(input);
  const error = mullionInputError(input);

  const typed = anyTyped(
    x,
    y,
    z,
    ...dimensionFields.map(field => dimensions[field.key]),
    name,
  );
  const nameInvalid = name.trim() !== '' && mullionName(name) === null;

  const changeOrientation = (next: MullionOrientation) => {
    setOrientation(next);
    // Keep the position and name drafts; clear the orientation-specific sizes
    // so a vertical height never silently becomes a horizontal section height.
    setDimensions({ height: '', width: '', length: '', depth: '' });
  };

  return (
    <div className="bim-mullion">
      <p className="concept-panel__hint">{t('bim.mullion.hint')}</p>

      <div className="bim-mullion__fields">
        <label className="bim-mullion__field bim-mullion__field--orientation">
          <span>{t('bim.mullion.orientation')}</span>
          <select
            className="bim-mullion__orientation"
            value={orientation}
            title={t('bim.mullion.orientation')}
            aria-label={t('bim.mullion.orientation')}
            onChange={event => changeOrientation(event.currentTarget.value as MullionOrientation)}
          >
            <option value="vertical">{t('bim.mullion.vertical')}</option>
            <option value="horizontal">{t('bim.mullion.horizontal')}</option>
          </select>
        </label>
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
        {dimensionFields.map(field => (
          <MullionField
            key={field.key}
            label={t(field.labelKey)}
            value={dimensions[field.key]}
            onChange={value => setDimensions(previous => ({ ...previous, [field.key]: value }))}
            invalid={typed && !isMullionPositiveLength(dimensions[field.key])}
          />
        ))}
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
