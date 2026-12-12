// The BIM plan view-range editor.
//
// The four elevations and the optional crop are **view state** owned by the
// host (`cad_status.viewRange`), not a local model. The panel mirrors the status
// into controlled fields and sends the ordinary `VIEWRANGE` command; the next
// status push is the result. No value is clamped or invented here.
import React, { useEffect, useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import type { CadViewRange } from '../../cad/cad-status-types.ts';
import './viewrange.css';

const FIELDS = ['top', 'cut', 'bottom', 'depth'] as const;
type Field = typeof FIELDS[number];

function fieldLabelKey(field: Field): string {
  switch (field) {
    case 'top': return 'bim.viewrange.top';
    case 'cut': return 'bim.viewrange.cut';
    case 'bottom': return 'bim.viewrange.bottom';
    case 'depth': return 'bim.viewrange.depth';
  }
}

function valuesOf(range: CadViewRange | null | undefined): Record<Field, string> {
  return {
    top: range ? String(range.top) : '',
    cut: range ? String(range.cut) : '',
    bottom: range ? String(range.bottom) : '',
    depth: range ? String(range.depth) : '',
  };
}

export function BimViewRangeBody() {
  const { t } = useI18n();
  const shell = useShell();
  const range = shell.status?.viewRange ?? null;
  const isPlan = shell.status?.view?.mode === '2d';
  const enabled = isPlan && shell.canCommand('VIEWRANGE');
  const [fields, setFields] = useState<Record<Field, string>>(() => valuesOf(range));
  const [crop, setCrop] = useState<[string, string, string, string]>(() => range?.crop
    ? [String(range.crop.minX), String(range.crop.minY), String(range.crop.maxX), String(range.crop.maxY)]
    : ['', '', '', '']);

  useEffect(() => {
    setFields(valuesOf(range));
  }, [range?.top, range?.cut, range?.bottom, range?.depth]);
  useEffect(() => {
    setCrop(range?.crop
      ? [String(range.crop.minX), String(range.crop.minY), String(range.crop.maxX), String(range.crop.maxY)]
      : ['', '', '', '']);
  }, [range?.crop?.minX, range?.crop?.minY, range?.crop?.maxX, range?.crop?.maxY]);

  const parsed = FIELDS.map(field => Number(fields[field]));
  const valid = FIELDS.every(field => fields[field].trim() !== ''
    && Number.isFinite(Number(fields[field])));
  const setCommand = valid
    ? `VIEWRANGE SET ${parsed.join(' ')}`
    : null;
  const cropValues = crop.map(Number);
  const cropValid = crop.every(value => value.trim() !== '')
    && cropValues.every(Number.isFinite);
  const cropCommand = cropValid && cropValues[2] > cropValues[0] && cropValues[3] > cropValues[1]
    ? `VIEWRANGE CROP ${cropValues.join(' ')}`
    : null;

  return (
    <div className="bim-viewrange">
      {!enabled ? (
        <p className="bim-viewrange__pending" role="status">
          {t('bim.viewrange.pending')}
        </p>
      ) : null}
      <div className="bim-viewrange__grid">
        {FIELDS.map(field => (
          <label className="bim-viewrange__field" key={field}>
            <span>{t(fieldLabelKey(field))}</span>
            <input
              className="bim-viewrange__input"
              type="number"
              step="any"
              value={fields[field]}
              disabled={!enabled}
              aria-label={t(fieldLabelKey(field))}
              onChange={event => {
                const value = event.currentTarget.value;
                setFields(current => ({ ...current, [field]: value }));
              }}
            />
          </label>
        ))}
      </div>
      <div className="bim-viewrange__actions">
        <button
          type="button"
          className="concept-panel__action"
          disabled={!enabled || setCommand === null}
          onClick={() => { if (setCommand !== null) shell.runCommand(setCommand); }}
        >
          {t('bim.viewrange.apply')}
        </button>
        <button
          type="button"
          className="concept-panel__action"
          disabled={!enabled || range === null}
          onClick={() => shell.runCommand('VIEWRANGE OFF')}
        >
          {t('bim.viewrange.off')}
        </button>
      </div>

      <h4 className="bim-viewrange__title">{t('bim.viewrange.crop')}</h4>
      <div className="bim-viewrange__grid">
        {(['minX', 'minY', 'maxX', 'maxY'] as const).map((key, index) => (
          <label className="bim-viewrange__field" key={key}>
            <span>{key}</span>
            <input
              className="bim-viewrange__input"
              type="number"
              step="any"
              value={crop[index]}
              disabled={!enabled}
              aria-label={`${t('bim.viewrange.crop')} ${key}`}
              onChange={event => {
                const value = event.currentTarget.value;
                setCrop(current => {
                  const next = [...current] as [string, string, string, string];
                  next[index] = value;
                  return next;
                });
              }}
            />
          </label>
        ))}
      </div>
      <div className="bim-viewrange__actions">
        <button
          type="button"
          className="concept-panel__action"
          disabled={!enabled || cropCommand === null}
          onClick={() => { if (cropCommand !== null) shell.runCommand(cropCommand); }}
        >
          {t('bim.viewrange.apply')}
        </button>
        <button
          type="button"
          className="concept-panel__action"
          disabled={!enabled || range?.crop == null}
          onClick={() => shell.runCommand('VIEWRANGE CROP OFF')}
        >
          {t('bim.viewrange.crop_off')}
        </button>
      </div>
    </div>
  );
}
