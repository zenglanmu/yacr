// Title-block fields and one linear dimension, on the active drawing sheet.
//
// The eight title values are the host's real `cad_status.layouts[].titleFields`
// (read from the paper TEXT rows); Apply sends `DRAWTITLE <field> <text>`.
// `project`, `author`, `project_number`, `client` and `issue_date` are the
// title-block rows the host reports beside title, sheet and scale; the command
// keeps the rest of the line, so names with spaces pass through raw and
// unquoted. `DRAWDIM x1 y1 x2 y2` takes four
// paper coordinates inside the projected view, maps them back through the
// viewport on the host, and writes a persisted annotation whose value is the
// model distance. Every write rides `cad_command`.
import React, { useEffect, useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { activeSpaceOf, layoutTabsOf } from '../../cad/cad-status.ts';

const FIELDS = [
  'title',
  'sheet',
  'scale',
  'project',
  'author',
  'project_number',
  'client',
  'issue_date',
] as const;
type FieldToken = typeof FIELDS[number];

const LABEL_KEYS: Record<FieldToken, string> = {
  title: 'drawing.fields.title',
  sheet: 'drawing.fields.sheet',
  scale: 'drawing.fields.scale',
  project: 'drawing.fields.project',
  author: 'drawing.fields.author',
  project_number: 'drawing.fields.project_number',
  client: 'drawing.fields.client',
  issue_date: 'drawing.fields.issue_date',
};

export function DrawingFieldsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const layouts = layoutTabsOf(shell.status);
  const active = activeSpaceOf(shell.status);
  const activeId = active.kind === 'paper' ? active.id : null;
  const sheet = layouts.find(layout => layout.id === activeId) ?? null;
  const sheetId = sheet?.id ?? null;
  // A fresh `cad_status` object identity is not a sheet change. Key the title
  // re-read on the sheet id plus the host-reported values, so an unrelated
  // status update keeps an unsent draft while a sheet switch or a host write
  // re-syncs the eight inputs.
  const fieldKey = sheet === null
    ? ''
    : `${sheet.id}:${JSON.stringify(FIELDS.map(field => [
        field,
        (sheet.titleFields ?? []).find(item => item.field === field)?.value ?? '',
      ]))}`;
  const [values, setValues] = useState<Record<FieldToken, string>>({
    title: '', sheet: '', scale: '', project: '', author: '',
    project_number: '', client: '', issue_date: '',
  });
  const [x1, setX1] = useState('70');
  const [y1, setY1] = useState('90');
  const [x2, setX2] = useState('220');
  const [y2, setY2] = useState('90');
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const [failedField, setFailedField] = useState<FieldToken | null>(null);

  useEffect(() => {
    const next: Record<FieldToken, string> = {
      title: '', sheet: '', scale: '', project: '', author: '',
      project_number: '', client: '', issue_date: '',
    };
    for (const field of sheet?.titleFields ?? []) {
      if ((FIELDS as readonly string[]).includes(field.field)) {
        next[field.field as FieldToken] = field.value;
      }
    }
    setValues(next);
  }, [fieldKey]);

  // Switching sheets (or leaving paper space) drops the previous sheet's
  // error mark and success notice. Same-sheet host refreshes keep them.
  useEffect(() => {
    setError('');
    setNotice('');
    setFailedField(null);
  }, [sheetId]);

  const run = async (command: string, field: FieldToken | null = null) => {
    setError('');
    setNotice('');
    setFailedField(null);
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(t('drawing.fields.refused'));
      }
      setNotice(command);
    } catch (reason: unknown) {
      setFailedField(field);
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  const applyField = (field: FieldToken) => {
    void run(`DRAWTITLE ${field.toUpperCase()} ${values[field]}`, field);
  };
  const applyDimension = () => {
    const parts = [x1, y1, x2, y2].map(text => text.trim());
    const numbers = parts.map(Number);
    if (parts.some(text => text === '') || numbers.some(value => !Number.isFinite(value))) {
      setNotice('');
      setFailedField(null);
      setError(t('drawing.fields.dimension_invalid'));
      return;
    }
    void run(`DRAWDIM ${numbers.join(' ')}`);
  };

  return (
    <div className="drawing-fields">
      {sheet === null ? <p className="concept-panel__hint">{t('drawing.fields.no_sheet')}</p> : null}
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
      {notice !== '' ? <p className="concept-panel__hint" role="status">{notice}</p> : null}
      {FIELDS.map(field => {
        const label = t(LABEL_KEYS[field]);
        return (
          <label key={field} className="drawing-fields__field">
            <span>{label}</span>
            <span className="drawing-fields__row">
              <input
                type="text"
                maxLength={256}
                value={values[field]}
                title={label}
                aria-label={label}
                aria-invalid={failedField === field}
                disabled={sheet === null}
                onChange={event => {
                  const value = event.currentTarget.value;
                  setValues(current => ({ ...current, [field]: value }));
                  if (failedField === field) {
                    setFailedField(null);
                    setError('');
                  }
                }}
              />
              <button
                type="button"
                title={`${t('drawing.fields.apply')} ${label}`}
                className="assembly-mates__apply-button"
                disabled={sheet === null}
                onClick={() => applyField(field)}
              >
                {t('drawing.fields.apply')}
              </button>
            </span>
          </label>
        );
      })}
      <p className="concept-panel__hint">{t('drawing.fields.dimension_hint')}</p>
      <div className="drawing-fields__coords">
        {([
          ['x1', x1, setX1],
          ['y1', y1, setY1],
          ['x2', x2, setX2],
          ['y2', y2, setY2],
        ] as const).map(([key, value, setter]) => (
          <label key={key} className="drawing-fields__coord">
            <span>{key.toUpperCase()}</span>
            <input
              type="number"
              step="any"
              value={value}
              disabled={sheet === null}
              onChange={event => setter(event.currentTarget.value)}
            />
          </label>
        ))}
      </div>
      <button
        type="button"
        title={t('drawing.fields.add_dimension')}
        className="assembly-mates__apply-button"
        disabled={sheet === null}
        onClick={applyDimension}
      >
        {t('drawing.fields.add_dimension')}
      </button>
    </div>
  );
}
