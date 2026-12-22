// The Model Info > File page: the five real summary fields and the document's
// custom string properties.
//
// Every edit lives in one local draft seeded from the host's
// `cad_status.documentProperties`: field text, inline custom values, stored
// custom rows marked for removal and staged new rows. Apply sends only the
// changed `DWGPROPS` lines through the shared submit funnel and then clears
// the draft so the next host status re-seeds it. Adding or removing a row is
// local until Apply; closing the window or switching category discards it.
import React, { useState } from 'react';
import { useShell } from '../../context.ts';
import type { Translator } from '../../i18n.ts';
import { modelInfoFile } from './model-info.ts';
import type { ModelInfoFileSource, ModelInfoValueRow } from './model-info.ts';
import {
  MODEL_INFO_FILE_FIELDS,
  modelInfoAddCustom,
  modelInfoFileApplyDisabled,
  modelInfoFileDraft,
  modelInfoFileEditable,
  modelInfoFilePlan,
  modelInfoFileSnapshot,
  modelInfoRemoveCustom,
  modelInfoRestoreCustom,
} from './model-info-file.ts';
import type { ModelInfoFileEditDraft, ModelInfoFileField } from './model-info-file.ts';

function FileGroup({
  titleKey,
  t,
  children,
}: {
  readonly titleKey: string;
  readonly t: Translator;
  readonly children: React.ReactNode;
}) {
  return (
    <section className="concept-model-info__group" aria-label={t(titleKey)}>
      <h3 className="concept-model-info__group-title">{t(titleKey)}</h3>
      {children}
    </section>
  );
}

function ReadonlyFileRow({ row, t }: { readonly row: ModelInfoValueRow; readonly t: Translator }) {
  const text = row.available
    ? row.valueKey !== undefined
      ? t(row.valueKey)
      : row.value ?? ''
    : '';
  const title = row.available
    ? t('concept.model_info.read_only')
    : t('concept.model_info.unavailable');
  return (
    <div className="concept-model-info__field">
      <span className="concept-model-info__field-label">{t(row.labelKey)}</span>
      <input
        type="text"
        className="concept-model-info__input"
        value={text}
        readOnly
        disabled
        title={title}
        aria-label={t(row.labelKey)}
      />
    </div>
  );
}

function reasonText(reason: unknown): string {
  return reason instanceof Error ? reason.message : String(reason ?? '');
}

export function ConceptModelInfoFilePage({
  t,
  source,
}: {
  readonly t: Translator;
  readonly source: ModelInfoFileSource | null;
}) {
  const shell = useShell();
  const snapshot = modelInfoFileSnapshot(source);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;
  const [draft, setDraft] = useState<ModelInfoFileEditDraft | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [newName, setNewName] = useState('');
  const [newValue, setNewValue] = useState('');
  const [addError, setAddError] = useState<string | null>(null);
  const active = snapshot === null ? null : draft ?? modelInfoFileDraft(snapshot);
  const plan = modelInfoFilePlan(snapshot, active);
  const editable = modelInfoFileEditable(hasDocument, snapshot);
  const disabled = busy || !editable || active === null;
  const applyDisabled = modelInfoFileApplyDisabled(editable, plan, busy);
  const unavailableTitle = t('concept.model_info.unavailable');
  const applyTitle = applyDisabled
    ? !hasDocument
      ? t('concept.model_info.file.empty')
      : snapshot === null
        ? t('concept.model_info.file.unavailable')
        : plan !== null && plan.errorKey !== null
          ? t(plan.errorKey)
          : plan !== null && !plan.changed
            ? t('concept.model_info.file.apply_no_changes')
            : unavailableTitle
    : undefined;
  const nameRow = modelInfoFile(source).rows.find(row => row.id === 'name') ?? null;

  function updateField(field: ModelInfoFileField, value: string) {
    if (!snapshot) return;
    setDraft(previous => {
      const base = previous ?? modelInfoFileDraft(snapshot);
      return base === null ? previous : { ...base, fields: { ...base.fields, [field]: value } };
    });
    setError(null);
  }

  function updateCustom(name: string, value: string) {
    if (!snapshot) return;
    setDraft(previous => {
      const base = previous ?? modelInfoFileDraft(snapshot);
      return base === null
        ? previous
        : { ...base, customValues: { ...base.customValues, [name]: value } };
    });
    setError(null);
  }

  function addCustomProperty() {
    if (!snapshot || disabled || active === null) return;
    const result = modelInfoAddCustom(snapshot, active, newName, newValue);
    if (!result.ok) {
      setAddError(t(result.errorKey));
      return;
    }
    setDraft(result.draft);
    setNewName('');
    setNewValue('');
    setAddError(null);
    setError(null);
  }

  function removeCustomProperty(name: string) {
    if (!snapshot || disabled || active === null) return;
    setDraft(modelInfoRemoveCustom(snapshot, active, name));
    setAddError(null);
    setError(null);
  }

  function restoreCustomProperty(name: string) {
    if (!snapshot || disabled || active === null) return;
    setDraft(modelInfoRestoreCustom(active, name));
    setAddError(null);
    setError(null);
  }

  // Mirror the Units page: sequential real `DWGPROPS ...` lines through the
  // shared submit funnel. A thrown rejection keeps the draft (including the
  // staged adds/removals) and shows the original reason; lines already sent
  // stay applied (the host is the authority). The page never writes a
  // submitted value into its own fields: clearing the draft lets the next host
  // status re-seed them.
  async function applyFile() {
    if (!plan || plan.errorKey !== null || !plan.changed || busy) return;
    setBusy(true);
    setError(null);
    setAddError(null);
    try {
      for (const line of plan.commands) await shell.submitCommand(line);
      setDraft(null);
      setNewName('');
      setNewValue('');
    } catch (reason) {
      setError(t('concept.model_info.file.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  const addedRows = active?.added ?? [];
  const removedRows = active?.removed ?? [];

  return (
    <>
      {!hasDocument ? (
        <p className="concept-model-info__empty">{t('concept.model_info.file.empty')}</p>
      ) : snapshot === null ? (
        <p className="concept-model-info__empty">{t('concept.model_info.file.unavailable')}</p>
      ) : null}
      <FileGroup titleKey="concept.model_info.file.group" t={t}>
        {nameRow ? <ReadonlyFileRow row={nameRow} t={t} /> : null}
        {MODEL_INFO_FILE_FIELDS.map(field => (
          <label key={field.id} className="concept-model-info__field">
            <span className="concept-model-info__field-label">{t(field.labelKey)}</span>
            <input
              type="text"
              className="concept-model-info__input"
              value={active?.fields[field.id] ?? ''}
              disabled={disabled}
              title={disabled ? unavailableTitle : undefined}
              aria-label={t(field.labelKey)}
              onChange={event => updateField(field.id, event.target.value)}
            />
          </label>
        ))}
      </FileGroup>
      {snapshot !== null ? (
        <FileGroup titleKey="concept.model_info.file.custom" t={t}>
          {snapshot.custom.map(row => {
            const removed = removedRows.includes(row.name);
            return (
              <div
                key={row.name}
                className={`concept-model-info__custom-row${removed ? ' is-removed' : ''}`}
              >
                <label className="concept-model-info__field">
                  <span className="concept-model-info__field-label" title={row.name}>
                    {row.name}
                  </span>
                  <input
                    type="text"
                    className="concept-model-info__input"
                    value={active?.customValues[row.name] ?? row.value}
                    disabled={disabled || removed}
                    title={disabled ? unavailableTitle : undefined}
                    aria-label={row.name}
                    onChange={event => updateCustom(row.name, event.target.value)}
                  />
                </label>
                {removed ? (
                  <button
                    type="button"
                    className="concept-model-info__button concept-model-info__button--compact"
                    disabled={disabled}
                    title={disabled ? unavailableTitle : undefined}
                    aria-label={t('concept.model_info.file.custom_undo_label', { name: row.name })}
                    onClick={() => restoreCustomProperty(row.name)}
                  >
                    {t('concept.model_info.file.custom_undo')}
                  </button>
                ) : (
                  <button
                    type="button"
                    className="concept-model-info__button concept-model-info__button--compact"
                    disabled={disabled}
                    title={disabled ? unavailableTitle : undefined}
                    aria-label={t('concept.model_info.file.custom_remove_label', { name: row.name })}
                    onClick={() => removeCustomProperty(row.name)}
                  >
                    {t('concept.model_info.file.custom_remove')}
                  </button>
                )}
              </div>
            );
          })}
          {addedRows.map(row => (
            <div key={`added:${row.name}`} className="concept-model-info__custom-row">
              <label className="concept-model-info__field">
                <span className="concept-model-info__field-label" title={row.name}>
                  {row.name}
                </span>
                <input
                  type="text"
                  className="concept-model-info__input"
                  value={row.value}
                  readOnly
                  disabled
                  aria-label={row.name}
                />
              </label>
              <button
                type="button"
                className="concept-model-info__button concept-model-info__button--compact"
                disabled={disabled}
                title={disabled ? unavailableTitle : undefined}
                aria-label={t('concept.model_info.file.custom_remove_label', { name: row.name })}
                onClick={() => removeCustomProperty(row.name)}
              >
                {t('concept.model_info.file.custom_remove')}
              </button>
            </div>
          ))}
          <div className="concept-model-info__custom-add">
            <input
              type="text"
              className="concept-model-info__input"
              value={newName}
              disabled={disabled}
              title={disabled ? unavailableTitle : undefined}
              placeholder={t('concept.model_info.file.custom_name')}
              aria-label={t('concept.model_info.file.custom_name')}
              onChange={event => {
                setNewName(event.target.value);
                setAddError(null);
              }}
            />
            <input
              type="text"
              className="concept-model-info__input"
              value={newValue}
              disabled={disabled}
              title={disabled ? unavailableTitle : undefined}
              placeholder={t('concept.model_info.file.custom_value')}
              aria-label={t('concept.model_info.file.custom_value')}
              onChange={event => {
                setNewValue(event.target.value);
                setAddError(null);
              }}
            />
            <button
              type="button"
              className="concept-model-info__button concept-model-info__button--compact"
              disabled={disabled}
              title={disabled ? unavailableTitle : undefined}
              onClick={addCustomProperty}
            >
              {t('concept.model_info.file.custom_add')}
            </button>
          </div>
          {addError !== null ? (
            <p className="concept-model-info__error" role="alert">{addError}</p>
          ) : null}
          <p className="concept-model-info__hint">{t('concept.model_info.file.custom_note')}</p>
        </FileGroup>
      ) : null}
      {plan !== null && plan.errorKey !== null ? (
        <p className="concept-model-info__error" role="alert">{t(plan.errorKey)}</p>
      ) : null}
      {error !== null ? <p className="concept-model-info__error" role="alert">{error}</p> : null}
      <div className="concept-model-info__units-actions">
        <button
          type="button"
          className="concept-model-info__button concept-model-info__button--primary"
          disabled={applyDisabled}
          title={applyTitle}
          aria-busy={busy || undefined}
          onClick={() => { void applyFile(); }}
        >
          {t('concept.model_info.file.apply')}
        </button>
        <p className="concept-model-info__apply-note">
          {t('concept.model_info.file.apply_note')}
        </p>
      </div>
    </>
  );
}
