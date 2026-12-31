// QuickCalc's History, Units Conversion and Variables panels.
//
// The panels are presentational shells over the pure models in
// `properties/quickcalc-history.ts`, `properties/quickcalc-units.ts` and
// `properties/quickcalc-variables.ts`. Every value shown is computed by those
// modules; there are no placeholder units or fake sample numbers.
import React, { useState, useSyncExternalStore } from 'react';
import { useI18n } from '../context.ts';
import { Icon } from '../icons.tsx';
import { formatCalcNumber } from '../properties/quickcalc-engine.ts';
import type { CalcHistoryEntry } from '../properties/quickcalc-history.ts';
import {
  UNIT_CATEGORIES,
  convertUnit,
  formatUnitValue,
  parseUnitInput,
  unitsForCategory,
} from '../properties/quickcalc-units.ts';
import type { UnitCategoryId } from '../properties/quickcalc-units.ts';
import {
  PENDING_SAMPLE_VARIABLES,
  addSessionVariable,
  deleteSessionVariable,
  editSessionVariable,
  subscribeVariables,
  variablesSnapshot,
} from '../properties/quickcalc-variables.ts';
import type { CalcVariable, CalcVariableError } from '../properties/quickcalc-variables.ts';

/** Enter submits the field; an IME composition Enter confirms the candidate instead. */
function submitOnEnter(event: React.KeyboardEvent<HTMLInputElement>, action: () => void): void {
  if (event.key !== 'Enter' || event.nativeEvent.isComposing || event.nativeEvent.keyCode === 229) return;
  event.preventDefault();
  action();
}

/** A collapsible panel header used by all four function areas. */
export function QuickCalcPanelHeader({
  titleKey,
  open,
  onToggle,
  children,
}: {
  readonly titleKey: string;
  readonly open: boolean;
  readonly onToggle: () => void;
  readonly children?: React.ReactNode;
}) {
  const { t } = useI18n();
  return (
    <div className="quickcalc__section-head">
      <button
        type="button"
        className="quickcalc__section-toggle"
        aria-expanded={open}
        title={t(open ? 'quickcalc.panel.collapse' : 'quickcalc.panel.expand')}
        onClick={onToggle}
      >
        <span className="quickcalc__section-title">{t(titleKey)}</span>
        <Icon name={open ? 'chevronUp' : 'chevronDown'} size={12} />
      </button>
      {children}
    </div>
  );
}

// --- History ---------------------------------------------------------------

export function QuickCalcHistoryPanel({ entries, onRecall }: {
  readonly entries: readonly CalcHistoryEntry[];
  readonly onRecall: (entry: CalcHistoryEntry) => void;
}) {
  const { t } = useI18n();
  return (
    <section className="quickcalc__history" aria-label={t('quickcalc.history.title')}>
      {entries.length === 0 ? (
        <p className="quickcalc__empty">{t('quickcalc.history.empty')}</p>
      ) : (
        <ol className="quickcalc__history-list">
          {entries.map((entry, index) => (
            <li key={`${index}-${entry.expression}-${entry.result}`}>
              <button
                type="button"
                className="quickcalc__history-item"
                onClick={() => onRecall(entry)}
                title={`${t('quickcalc.history.recall_hint')}: ${entry.expression} = ${entry.result}`}
              >
                <span className="quickcalc__history-expr">{entry.expression}</span>
                <span className="quickcalc__history-result">= {entry.result}</span>
              </button>
            </li>
          ))}
        </ol>
      )}
    </section>
  );
}

// --- Units Conversion ------------------------------------------------------

export function QuickCalcUnitsPanel({
  open,
  onToggle,
}: {
  readonly open: boolean;
  readonly onToggle: () => void;
}) {
  const { t } = useI18n();
  const [categoryId, setCategoryId] = useState<UnitCategoryId>('length');
  const [fromId, setFromId] = useState('m');
  const [toId, setToId] = useState('m');
  const [valueText, setValueText] = useState('1');
  const units = unitsForCategory(categoryId);
  const parsed = parseUnitInput(valueText);
  const converted = parsed === null ? null : convertUnit(categoryId, fromId, toId, parsed);
  const resultText = valueText.trim() === ''
    ? ''
    : converted === null
      ? t('quickcalc.units.invalid')
      : formatUnitValue(converted);

  function onCategoryChange(next: UnitCategoryId): void {
    setCategoryId(next);
    const nextUnits = unitsForCategory(next);
    const base = nextUnits[0]?.id ?? '';
    setFromId(base);
    setToId(base);
  }

  return (
    <section className="quickcalc__section quickcalc__units" aria-label={t('quickcalc.units.title')}>
      <QuickCalcPanelHeader titleKey="quickcalc.units.title" open={open} onToggle={onToggle} />
      {open ? (
        <div className="quickcalc__unit-grid">
          <label className="quickcalc__field">
            <span>{t('quickcalc.units.type')}</span>
            <select
              value={categoryId}
              onChange={event => onCategoryChange(event.target.value as UnitCategoryId)}
            >
              {UNIT_CATEGORIES.map(category => (
                <option key={category.id} value={category.id}>{t(category.labelKey)}</option>
              ))}
            </select>
          </label>
          <label className="quickcalc__field">
            <span>{t('quickcalc.units.from')}</span>
            <select value={fromId} onChange={event => setFromId(event.target.value)}>
              {units.map(unit => (
                <option key={unit.id} value={unit.id}>{unit.label}</option>
              ))}
            </select>
          </label>
          <label className="quickcalc__field">
            <span>{t('quickcalc.units.to')}</span>
            <select value={toId} onChange={event => setToId(event.target.value)}>
              {units.map(unit => (
                <option key={unit.id} value={unit.id}>{unit.label}</option>
              ))}
            </select>
          </label>
          <label className="quickcalc__field">
            <span>{t('quickcalc.units.value')}</span>
            <input
              value={valueText}
              inputMode="decimal"
              autoComplete="off"
              spellCheck={false}
              aria-invalid={valueText.trim() !== '' && converted === null ? true : undefined}
              onChange={event => setValueText(event.target.value)}
            />
          </label>
          <label className="quickcalc__field quickcalc__field--result">
            <span>{t('quickcalc.units.result')}</span>
            <output
              className={[
                'quickcalc__unit-result',
                valueText.trim() !== '' && converted === null ? 'is-invalid' : '',
              ].filter(Boolean).join(' ')}
              aria-live="polite"
              title={resultText !== '' ? resultText : undefined}
            >
              <span className="quickcalc__unit-result-text">{resultText}</span>
            </output>
          </label>
        </div>
      ) : null}
    </section>
  );
}

// --- Variables -------------------------------------------------------------

export function QuickCalcVariablesPanel({
  open,
  onToggle,
  onInsert,
}: {
  readonly open: boolean;
  readonly onToggle: () => void;
  readonly onInsert: (name: string) => void;
}) {
  const { t } = useI18n();
  const variables = useSyncExternalStore(subscribeVariables, variablesSnapshot, variablesSnapshot);
  const [name, setName] = useState('');
  const [value, setValue] = useState('');
  const [error, setError] = useState<CalcVariableError | null>(null);
  const [editing, setEditing] = useState<string | null>(null);
  const [editName, setEditName] = useState('');
  const [editValue, setEditValue] = useState('');

  function errorText(code: CalcVariableError): string {
    switch (code) {
      case 'name_invalid': return t('quickcalc.variables.error.name_invalid');
      case 'name_reserved': return t('quickcalc.variables.error.name_reserved');
      case 'name_duplicate': return t('quickcalc.variables.error.name_duplicate');
      case 'value_invalid': return t('quickcalc.variables.error.value_invalid');
      default: return t('quickcalc.variables.error.missing');
    }
  }

  function submitAdd(): void {
    const result = addSessionVariable(name, value);
    if (result) {
      setError(result);
      return;
    }
    setName('');
    setValue('');
    setError(null);
  }

  function startEdit(variable: CalcVariable): void {
    setEditing(variable.name);
    setEditName(variable.name);
    setEditValue(formatCalcNumber(variable.value));
    setError(null);
  }

  function submitEdit(): void {
    if (editing === null) return;
    const result = editSessionVariable(editing, editName, editValue);
    if (result) {
      setError(result);
      return;
    }
    setEditing(null);
    setError(null);
  }

  function remove(variable: CalcVariable): void {
    deleteSessionVariable(variable.name);
    if (editing !== null && editing.toLowerCase() === variable.name.toLowerCase()) setEditing(null);
    setError(null);
  }

  return (
    <section className="quickcalc__section quickcalc__variables" aria-label={t('quickcalc.variables.title')}>
      <QuickCalcPanelHeader titleKey="quickcalc.variables.title" open={open} onToggle={onToggle}>
        <div className="quickcalc__var-tools">
          <button
            type="button"
            className="quickcalc__tool"
            disabled
            title={t('quickcalc.variables.organize_pending')}
            aria-label={t('quickcalc.variables.organize')}
          >
            <Icon name="list" size={13} />
          </button>
          <button
            type="button"
            className="quickcalc__tool"
            disabled
            title={t('quickcalc.variables.retrieve_pending')}
            aria-label={t('quickcalc.variables.retrieve')}
          >
            <Icon name="reference" size={13} />
          </button>
        </div>
      </QuickCalcPanelHeader>
      {open ? (
        <>
          {variables.length === 0 ? (
            <p className="quickcalc__empty">{t('quickcalc.variables.empty')}</p>
          ) : (
            <ul className="quickcalc__var-list">
              {variables.map(variable => (
                <li key={variable.name} className="quickcalc__var-row">
                  {editing !== null && editing.toLowerCase() === variable.name.toLowerCase() ? (
                    <div className="quickcalc__var-edit">
                      <input
                        aria-label={t('quickcalc.variables.name')}
                        value={editName}
                        autoComplete="off"
                        spellCheck={false}
                        onChange={event => setEditName(event.target.value)}
                        onKeyDown={event => submitOnEnter(event, submitEdit)}
                      />
                      <input
                        aria-label={t('quickcalc.variables.value')}
                        value={editValue}
                        inputMode="text"
                        autoComplete="off"
                        spellCheck={false}
                        onChange={event => setEditValue(event.target.value)}
                        onKeyDown={event => submitOnEnter(event, submitEdit)}
                      />
                      <button type="button" className="quickcalc__link" onClick={submitEdit}>
                        {t('quickcalc.variables.save')}
                      </button>
                      <button type="button" className="quickcalc__link" onClick={() => { setEditing(null); setError(null); }}>
                        {t('quickcalc.variables.cancel')}
                      </button>
                    </div>
                  ) : (
                    <>
                      <button
                        type="button"
                        className="quickcalc__var-name"
                        onClick={() => onInsert(variable.name)}
                        title={`${t('quickcalc.variables.insert')}: ${variable.name}`}
                      >
                        {variable.name}
                      </button>
                      <span className="quickcalc__var-value" title={`= ${formatCalcNumber(variable.value)}`}>
                        = {formatCalcNumber(variable.value)}
                      </span>
                      <button type="button" className="quickcalc__link" onClick={() => startEdit(variable)}>
                        {t('quickcalc.variables.edit')}
                      </button>
                      <button type="button" className="quickcalc__link" onClick={() => remove(variable)}>
                        {t('quickcalc.variables.delete')}
                      </button>
                    </>
                  )}
                </li>
              ))}
            </ul>
          )}
          <div className="quickcalc__var-add">
            <input
              aria-label={t('quickcalc.variables.name')}
              placeholder={t('quickcalc.variables.name')}
              value={name}
              autoComplete="off"
              spellCheck={false}
              onChange={event => setName(event.target.value)}
              onKeyDown={event => submitOnEnter(event, submitAdd)}
            />
            <input
              aria-label={t('quickcalc.variables.value')}
              placeholder={t('quickcalc.variables.value')}
              value={value}
              autoComplete="off"
              spellCheck={false}
              onChange={event => setValue(event.target.value)}
              onKeyDown={event => submitOnEnter(event, submitAdd)}
            />
            <button type="button" className="quickcalc__link" onClick={submitAdd}>
              {t('quickcalc.variables.add')}
            </button>
          </div>
          {error ? <p className="quickcalc__error" role="alert">{errorText(error)}</p> : null}
          <div className="quickcalc__var-pending">
            <span>{t('quickcalc.variables.pending')}</span>
            {PENDING_SAMPLE_VARIABLES.map(sample => (
              <span key={sample} className="quickcalc__pending-chip" title={t('quickcalc.variables.pending_hint')}>
                {sample}
              </span>
            ))}
          </div>
        </>
      ) : null}
    </section>
  );
}
