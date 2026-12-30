// The BIM level manager.
//
// The list is the host's own `cad_status.levels` projection (native `level` BIM
// elements and their `Level Data` psets). The panel never keeps a local level
// store and never mutates the list itself: every button sends the ordinary
// `LEVEL`/`LEVELEDIT` command and the next status push is the result.
//
// Moving a level moves its datum line, label and psets only. Native walls,
// floors and openings carry no level reference, so they do not follow; the
// panel states that instead of implying a full parametric level system.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { levelsOf } from '../../cad/cad-status-shape.ts';
import type { CadLevelStatus } from '../../cad/cad-status-drawing.ts';
import {
  levelAddCommand,
  levelDeleteCommand,
  levelElevationCommand,
  levelRenameCommand,
  levelRows,
  parseElevation,
} from './level-model.ts';

function LevelRowEditor({ level }: { readonly level: CadLevelStatus }) {
  const { t } = useI18n();
  const shell = useShell();
  const [elevation, setElevation] = useState(String(level.elevation));
  const [name, setName] = useState(level.name);
  const editable = level.editable;
  const parsed = parseElevation(elevation);
  const apply = editable && parsed !== null
    ? levelElevationCommand(level.name, parsed)
    : null;
  const rename = editable ? levelRenameCommand(level.name, name) : null;
  const remove = editable ? levelDeleteCommand(level.name) : null;
  return (
    <li
      className={`bim-levels__row${editable ? '' : ' is-readonly'}`}
      data-level={level.name}
    >
      <span className="bim-levels__label" title={level.name}>{level.name}</span>
      {editable ? null : (
        <span className="bim-levels__meta">
          {t('bim.levels.imported', { source: level.source.toUpperCase() })}
        </span>
      )}
      <input
        className="bim-levels__input"
        type="number"
        step="any"
        value={elevation}
        disabled={!editable}
        aria-label={`${t('bim.levels.elevation')} ${level.name}`}
        onChange={event => setElevation(event.currentTarget.value)}
      />
      <button
        type="button"
        className="concept-panel__action"
        disabled={apply === null}
        title={`${t('bim.levels.apply')} ${level.name}`}
        aria-label={`${t('bim.levels.apply')} ${level.name}`}
        onClick={() => { if (apply !== null) shell.runCommand(apply); }}
      >
        {t('bim.levels.apply')}
      </button>
      <input
        className="bim-levels__input bim-levels__input--name"
        type="text"
        value={name}
        disabled={!editable}
        aria-label={`${t('bim.levels.new_name')} ${level.name}`}
        onChange={event => setName(event.currentTarget.value)}
      />
      <button
        type="button"
        className="concept-panel__action"
        disabled={rename === null}
        title={`${t('bim.levels.rename')} ${level.name}`}
        aria-label={`${t('bim.levels.rename')} ${level.name}`}
        onClick={() => { if (rename !== null) shell.runCommand(rename); }}
      >
        {t('bim.levels.rename')}
      </button>
      <button
        type="button"
        className="concept-panel__action"
        disabled={remove === null}
        title={`${t('bim.levels.delete')} ${level.name}`}
        aria-label={`${t('bim.levels.delete')} ${level.name}`}
        onClick={() => { if (remove !== null) shell.runCommand(remove); }}
      >
        {t('bim.levels.delete')}
      </button>
    </li>
  );
}

export function BimLevelsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const levels = levelRows(levelsOf(shell.status));
  const hasDocument = typeof shell.status?.documentLabel === 'string'
    && shell.status.documentLabel.length > 0;
  const [newElevation, setNewElevation] = useState('0');
  const [newName, setNewName] = useState('');
  const parsed = parseElevation(newElevation);
  const add = hasDocument && parsed !== null
    ? levelAddCommand(parsed, newName)
    : null;
  return (
    <div className="bim-levels">
      <div className="bim-levels__add">
        <label className="bim-levels__field">
          <span>{t('bim.levels.elevation')}</span>
          <input
            className="bim-levels__input"
            type="number"
            step="any"
            value={newElevation}
            aria-label={t('bim.levels.elevation')}
            onChange={event => setNewElevation(event.currentTarget.value)}
          />
        </label>
        <label className="bim-levels__field">
          <span>{t('bim.levels.name')}</span>
          <input
            className="bim-levels__input bim-levels__input--name"
            type="text"
            value={newName}
            aria-label={t('bim.levels.name')}
            onChange={event => setNewName(event.currentTarget.value)}
          />
        </label>
        <button
          type="button"
          className="concept-panel__action"
          disabled={add === null}
          onClick={() => { if (add !== null) shell.runCommand(add); }}
        >
          {t('bim.levels.add')}
        </button>
      </div>
      <p className="concept-panel__hint">{t('bim.levels.hint')}</p>
      {!hasDocument && levels.length === 0 ? (
        <p className="concept-panel__hint">{t('bim.dock.browser.no_document')}</p>
      ) : levels.length === 0 ? (
        <p className="concept-panel__hint">{t('bim.levels.empty')}</p>
      ) : (
        <ul className="bim-levels__list">
          {levels.map(level => (
            <LevelRowEditor
              key={`${level.source}:${level.name}:${level.elevation}`}
              level={level}
            />
          ))}
        </ul>
      )}
    </div>
  );
}
