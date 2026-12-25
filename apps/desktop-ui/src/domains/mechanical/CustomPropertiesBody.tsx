// Custom Properties content body for the mechanical Task Pane drawer.
//
// It reuses the shipped Model Info File helpers and edits the real document
// metadata the host reports in `cad_status.documentProperties`: the five named
// `DWGPROPS` summary fields plus the document's custom string properties. Every
// apply line goes through the shared `shell.submitCommand` funnel, then the
// draft clears so the next host status re-seeds it. No new IPC, command,
// storage key or fabricated property is added; a missing document or missing
// `documentProperties` block keeps the form disabled. A document label change
// discards the old draft and invalidates an in-flight apply before it can send
// another line to the new document.
import { useEffect, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import { useI18n, useShell } from '../../context.ts';
import type { Translator } from '../../i18n.ts';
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
} from '../concept/model-info-file.ts';
import type { ModelInfoFileEditDraft, ModelInfoFileField } from '../concept/model-info-file.ts';
import './mechanical-taskpane-custom-properties.css';

function reasonText(reason: unknown): string {
  return reason instanceof Error ? reason.message : String(reason ?? '');
}

function PropertyGroup({
  titleKey,
  t,
  children,
}: {
  readonly titleKey: string;
  readonly t: Translator;
  readonly children: ReactNode;
}) {
  return (
    <section
      className="sw-taskpane__custom-properties-group"
      aria-label={t(titleKey)}
    >
      <h3 className="sw-taskpane__custom-properties-group-title">{t(titleKey)}</h3>
      {children}
    </section>
  );
}

export function CustomPropertiesBody() {
  const { t } = useI18n();
  const shell = useShell();
  const rawLabel = shell.status?.documentLabel;
  const documentLabel = typeof rawLabel === 'string' && rawLabel.trim().length > 0
    ? rawLabel
    : null;
  const rawProperties = shell.status?.documentProperties;
  const propertiesAvailable = rawProperties !== null && rawProperties !== undefined;
  const hasDocument = documentLabel !== null && !shell.status?.loading;
  const snapshot = modelInfoFileSnapshot({
    documentLabel,
    documentProperties: rawProperties ?? null,
  });
  const editable = modelInfoFileEditable(hasDocument && propertiesAvailable, snapshot);
  const [draft, setDraft] = useState<ModelInfoFileEditDraft | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [newName, setNewName] = useState('');
  const [newValue, setNewValue] = useState('');
  const [addError, setAddError] = useState<string | null>(null);
  const applyToken = useRef(0);
  const documentLabelRef = useRef(documentLabel);

  // A different document (including the first real document after the welcome
  // page) starts from its own status snapshot: discard the previous draft and
  // invalidate any apply that is still awaiting a host echo.
  useEffect(() => {
    documentLabelRef.current = documentLabel;
    applyToken.current += 1;
    setDraft(null);
    setBusy(false);
    setError(null);
    setNewName('');
    setNewValue('');
    setAddError(null);
  }, [documentLabel]);

  const active = snapshot === null ? null : draft ?? modelInfoFileDraft(snapshot);
  const plan = modelInfoFilePlan(snapshot, active);
  const disabled = busy || !editable || active === null;
  const applyDisabled = modelInfoFileApplyDisabled(editable, plan, busy);
  const unavailableTitle = t('concept.model_info.unavailable');
  const unavailableKey = !hasDocument
    ? 'concept.model_info.file.empty'
    : !propertiesAvailable || snapshot === null
      ? 'concept.model_info.file.unavailable'
      : null;
  const applyTitle = applyDisabled
    ? unavailableKey !== null
      ? t(unavailableKey)
      : plan !== null && plan.errorKey !== null
        ? t(plan.errorKey)
        : plan !== null && !plan.changed
          ? t('concept.model_info.file.apply_no_changes')
          : unavailableTitle
    : undefined;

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

  // The same sequential shared-funnel apply as the Model Info File page. A
  // rejected submission keeps the draft and shows the host's original reason;
  // a document switch stops the remaining lines before they reach the new
  // document, and the next host status re-seeds the fields.
  async function applyProperties() {
    if (!plan || plan.errorKey !== null || !plan.changed || busy) return;
    const token = applyToken.current + 1;
    applyToken.current = token;
    const labelAtStart = documentLabelRef.current;
    setBusy(true);
    setError(null);
    setAddError(null);
    try {
      for (const line of plan.commands) {
        if (applyToken.current !== token || documentLabelRef.current !== labelAtStart) return;
        await shell.submitCommand(line);
      }
      if (applyToken.current !== token || documentLabelRef.current !== labelAtStart) return;
      setDraft(null);
      setNewName('');
      setNewValue('');
    } catch (reason) {
      if (applyToken.current !== token || documentLabelRef.current !== labelAtStart) return;
      setError(t('concept.model_info.file.error.failed', { reason: reasonText(reason) }));
    } finally {
      if (applyToken.current === token) setBusy(false);
    }
  }

  const addedRows = active?.added ?? [];
  const removedRows = active?.removed ?? [];

  return (
    <section
      className="sw-taskpane__custom-properties"
      aria-label={t('mechanical.taskpane.custom_properties')}
    >
      {unavailableKey !== null ? (
        <p className="sw-taskpane__custom-properties-empty">{t(unavailableKey)}</p>
      ) : null}
      <PropertyGroup titleKey="concept.model_info.file.group" t={t}>
        {MODEL_INFO_FILE_FIELDS.map(field => (
          <label key={field.id} className="sw-taskpane__custom-properties-field">
            <span className="sw-taskpane__custom-properties-field-label">
              {t(field.labelKey)}
            </span>
            <input
              type="text"
              className="sw-taskpane__custom-properties-input"
              value={active?.fields[field.id] ?? ''}
              disabled={disabled}
              title={disabled ? unavailableTitle : undefined}
              aria-label={t(field.labelKey)}
              onChange={event => updateField(field.id, event.target.value)}
            />
          </label>
        ))}
      </PropertyGroup>
      {snapshot !== null ? (
        <PropertyGroup titleKey="concept.model_info.file.custom" t={t}>
          {snapshot.custom.map(row => {
            const removed = removedRows.includes(row.name);
            return (
              <div
                key={row.name}
                className={`sw-taskpane__custom-properties-row${removed ? ' is-removed' : ''}`}
              >
                <label className="sw-taskpane__custom-properties-field">
                  <span
                    className="sw-taskpane__custom-properties-field-label"
                    title={row.name}
                  >
                    {row.name}
                  </span>
                  <input
                    type="text"
                    className="sw-taskpane__custom-properties-input"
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
                    className="sw-taskpane__custom-properties-button sw-taskpane__custom-properties-button--compact"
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
                    className="sw-taskpane__custom-properties-button sw-taskpane__custom-properties-button--compact"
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
            <div key={`added:${row.name}`} className="sw-taskpane__custom-properties-row">
              <label className="sw-taskpane__custom-properties-field">
                <span
                  className="sw-taskpane__custom-properties-field-label"
                  title={row.name}
                >
                  {row.name}
                </span>
                <input
                  type="text"
                  className="sw-taskpane__custom-properties-input"
                  value={row.value}
                  readOnly
                  disabled
                  aria-label={row.name}
                />
              </label>
              <button
                type="button"
                className="sw-taskpane__custom-properties-button sw-taskpane__custom-properties-button--compact"
                disabled={disabled}
                title={disabled ? unavailableTitle : undefined}
                aria-label={t('concept.model_info.file.custom_remove_label', { name: row.name })}
                onClick={() => removeCustomProperty(row.name)}
              >
                {t('concept.model_info.file.custom_remove')}
              </button>
            </div>
          ))}
          <div className="sw-taskpane__custom-properties-add">
            <input
              type="text"
              className="sw-taskpane__custom-properties-input"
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
              className="sw-taskpane__custom-properties-input"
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
              className="sw-taskpane__custom-properties-button sw-taskpane__custom-properties-button--compact"
              disabled={disabled}
              title={disabled ? unavailableTitle : undefined}
              onClick={addCustomProperty}
            >
              {t('concept.model_info.file.custom_add')}
            </button>
          </div>
          {addError !== null ? (
            <p className="sw-taskpane__custom-properties-error" role="alert">{addError}</p>
          ) : null}
          <p className="sw-taskpane__custom-properties-hint">
            {t('concept.model_info.file.custom_note')}
          </p>
        </PropertyGroup>
      ) : null}
      {plan !== null && plan.errorKey !== null ? (
        <p className="sw-taskpane__custom-properties-error" role="alert">{t(plan.errorKey)}</p>
      ) : null}
      {error !== null ? (
        <p className="sw-taskpane__custom-properties-error" role="alert">{error}</p>
      ) : null}
      <div className="sw-taskpane__custom-properties-actions">
        <button
          type="button"
          className="sw-taskpane__custom-properties-button sw-taskpane__custom-properties-button--primary"
          disabled={applyDisabled}
          title={applyTitle}
          aria-busy={busy || undefined}
          onClick={() => { void applyProperties(); }}
        >
          {t('concept.model_info.file.apply')}
        </button>
        <p className="sw-taskpane__custom-properties-apply-note">
          {t('concept.model_info.file.apply_note')}
        </p>
      </div>
    </section>
  );
}
