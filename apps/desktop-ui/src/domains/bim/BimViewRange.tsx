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
const CROP_FIELDS = ['minX', 'minY', 'maxX', 'maxY'] as const;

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
  const fieldReady = (field: Field): boolean => {
    const text = fields[field].trim();
    return text !== '' && Number.isFinite(Number(text));
  };
  const valid = FIELDS.every(fieldReady);
  const setCommand = valid
    ? `VIEWRANGE SET ${parsed.join(' ')}`
    : null;
  const cropValues = crop.map(Number);
  const cropEntered = crop.some(value => value.trim() !== '');
  const cropValid = crop.every(value => value.trim() !== '')
    && cropValues.every(Number.isFinite);
  const cropCommand = cropValid && cropValues[2] > cropValues[0] && cropValues[3] > cropValues[1]
    ? `VIEWRANGE CROP ${cropValues.join(' ')}`
    : null;
  // Name the first field that blocks Apply so a disabled button is never a
  // silent dead end. The host still owns the range-ordering rule and its
  // refusal sentence; the shell reports that next status/error.
  let blockedName: string | null = null;
  if (enabled) {
    const missingField = FIELDS.find(field => !fieldReady(field));
    if (missingField !== undefined) {
      blockedName = t(fieldLabelKey(missingField));
    } else if (cropEntered && cropCommand === null) {
      const missingCrop = crop.findIndex(value => {
        const text = value.trim();
        return text === '' || !Number.isFinite(Number(text));
      });
      const orderingCrop = cropValues[2] <= cropValues[0] ? 2 : 3;
      blockedName = `${t('bim.viewrange.crop')} ${CROP_FIELDS[missingCrop < 0 ? orderingCrop : missingCrop]}`;
    }
  }
  const pendingTitle = t('bim.viewrange.pending');
  const rangeApplyTitle = enabled
    ? `${t('bim.viewrange.apply')} ${t('bim.viewrange.title')}`
    : pendingTitle;
  const cropApplyTitle = enabled
    ? `${t('bim.viewrange.apply')} ${t('bim.viewrange.crop')}`
    : pendingTitle;

  return (
    <section className="bim-viewrange" aria-label={t('bim.viewrange.title')}>
      {!enabled ? (
        <p className="bim-viewrange__pending" role="status">
          {t('bim.viewrange.pending')}
        </p>
      ) : null}
      <div className="bim-viewrange__grid">
        {FIELDS.map(field => {
          const invalid = fields[field].trim() !== ''
            && !Number.isFinite(Number(fields[field]));
          return (
            <label className="bim-viewrange__field" key={field}>
              <span>{t(fieldLabelKey(field))}</span>
              <input
                className="bim-viewrange__input"
                type="number"
                step="any"
                value={fields[field]}
                disabled={!enabled}
                title={t(fieldLabelKey(field))}
                aria-label={t(fieldLabelKey(field))}
                aria-invalid={invalid ? true : undefined}
                onChange={event => {
                  const value = event.currentTarget.value;
                  setFields(current => ({ ...current, [field]: value }));
                }}
              />
            </label>
          );
        })}
      </div>
      <div className="bim-viewrange__actions">
        <button
          type="button"
          className="concept-panel__action"
          title={rangeApplyTitle}
          aria-label={rangeApplyTitle}
          disabled={!enabled || setCommand === null}
          onClick={() => { if (setCommand !== null) shell.runCommand(setCommand); }}
        >
          {t('bim.viewrange.apply')}
        </button>
        <button
          type="button"
          className="concept-panel__action"
          title={enabled ? t('bim.viewrange.off') : pendingTitle}
          aria-label={enabled ? t('bim.viewrange.off') : pendingTitle}
          disabled={!enabled || range === null}
          onClick={() => shell.runCommand('VIEWRANGE OFF')}
        >
          {t('bim.viewrange.off')}
        </button>
      </div>

      <h4 className="bim-viewrange__title">{t('bim.viewrange.crop')}</h4>
      <div className="bim-viewrange__grid">
        {CROP_FIELDS.map((key, index) => {
          const invalid = crop[index].trim() !== ''
            && !Number.isFinite(Number(crop[index]));
          return (
            <label className="bim-viewrange__field" key={key}>
              <span>{key}</span>
              <input
                className="bim-viewrange__input"
                type="number"
                step="any"
                value={crop[index]}
                disabled={!enabled}
                title={`${t('bim.viewrange.crop')} ${key}`}
                aria-label={`${t('bim.viewrange.crop')} ${key}`}
                aria-invalid={invalid ? true : undefined}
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
          );
        })}
      </div>
      <div className="bim-viewrange__actions">
        <button
          type="button"
          className="concept-panel__action"
          title={cropApplyTitle}
          aria-label={cropApplyTitle}
          disabled={!enabled || cropCommand === null}
          onClick={() => { if (cropCommand !== null) shell.runCommand(cropCommand); }}
        >
          {t('bim.viewrange.apply')}
        </button>
        <button
          type="button"
          className="concept-panel__action"
          title={enabled ? t('bim.viewrange.crop_off') : pendingTitle}
          aria-label={enabled ? t('bim.viewrange.crop_off') : pendingTitle}
          disabled={!enabled || range?.crop == null}
          onClick={() => shell.runCommand('VIEWRANGE CROP OFF')}
        >
          {t('bim.viewrange.crop_off')}
        </button>
      </div>
      {blockedName === null ? null : (
        <p className="bim-viewrange__error" role="alert">
          {t('status.tool_parameter.invalid', { name: blockedName })}
        </p>
      )}
    </section>
  );
}
