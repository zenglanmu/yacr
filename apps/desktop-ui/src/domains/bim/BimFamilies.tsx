// The BIM Families tray panel.
//
// The list is the host's own `cad_status.bimFamilies` projection (imported RVT /
// IFC family definitions and their types/parameters). It keeps no local family
// store and never paints an optimistic selection: pressing "Select instances"
// runs `selectBimFamilyType`, which queries `cad_bim_query` and then sends one
// `cad_select_entities` request; the next status push is the real selection.
//
// Pressing a type name fills the edit section with that family/type and its
// first editable parameter; "Update Parameter" dispatches the host's
// `FAMILYTYPEEDIT <family> <type> <parameter> <value>` line on the shell's one
// command funnel. The value field reads the host projection while untouched and
// falls back to it after dispatch, so the next `bimFamilies` status push is
// what shows the stored value; nothing is written locally.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { bimFamiliesOf } from '../../cad/cad-status-shape.ts';
import { selectBimFamilyType } from '../../bim/family-select.ts';
import {
  familySelectErrorText,
  familyViews,
} from './family-model.ts';
import type { FamilyTypeView } from './family-model.ts';
import {
  editableFamilyParameterNames,
  familyParameterCurrentValue,
  familyTypeDeleteCommand,
  familyTypeEditCommand,
  familyTypeEditSelection,
  familyTypeRenameCommand,
  findFamilyTypeView,
  isFamilyEditValue,
  isFamilyTypeManageField,
  isRequiredFamilyEditField,
} from './family-edit-model.ts';
import './families.css';

export function BimFamiliesBody() {
  const { t } = useI18n();
  const shell = useShell();
  const families = familyViews(bimFamiliesOf(shell.status));
  const hasDocument = typeof shell.status?.documentLabel === 'string';
  const [busyType, setBusyType] = useState<string | null>(null);
  const [error, setError] = useState<{ readonly typeId: string; readonly text: string } | null>(null);

  // The edit fields start empty and are filled from the picked type row; the
  // family/type/parameter text stays editable. `valueDraft` is null until the
  // user types a value, so the field shows the live status value otherwise.
  const [family, setFamily] = useState('');
  const [typeName, setTypeName] = useState('');
  const [parameter, setParameter] = useState('');
  const [valueDraft, setValueDraft] = useState<string | null>(null);
  const [newTypeName, setNewTypeName] = useState('');

  const selectType = (typeId: string) => {
    if (busyType !== null) return;
    setBusyType(typeId);
    setError(null);
    void selectBimFamilyType(invoke, typeId).then(result => {
      setBusyType(null);
      if (result.kind === 'error') {
        setError({ typeId, text: familySelectErrorText(t, result.reason) });
      }
    });
  };

  const matchingType = findFamilyTypeView(families, family, typeName);
  const parameterNames = matchingType === null
    ? []
    : editableFamilyParameterNames(matchingType.parameters);
  const currentValue = matchingType === null
    ? null
    : familyParameterCurrentValue(matchingType.parameters, parameter);
  const value = valueDraft ?? currentValue ?? '';
  const editCommand = familyTypeEditCommand({ family, typeName, parameter, value });
  const editStarted = family !== '' || typeName !== '' || parameter !== '' || value !== '';
  const editInvalid = editCommand === null && editStarted;
  const familyInvalid = editStarted && !isRequiredFamilyEditField(family);
  const typeInvalid = editStarted && !isRequiredFamilyEditField(typeName);
  const parameterInvalid = editStarted && !isRequiredFamilyEditField(parameter);
  const valueInvalid = !isFamilyEditValue(value);
  // The manage controls reuse the current family/type fields. Rename keeps the
  // model command valid for an unchanged name so the host still owns the write
  // rules, but the panel disables the no-op button locally.
  const deleteCommand = familyTypeDeleteCommand({ family, typeName });
  const renameCommand = familyTypeRenameCommand({ family, typeName, newName: newTypeName });
  const renameSameName = typeName.trim() !== ''
    && newTypeName.trim() === typeName.trim();
  const newTypeInvalid = newTypeName !== '' && !isFamilyTypeManageField(newTypeName);

  const pickType = (familyName: string, type: FamilyTypeView) => {
    const selection = familyTypeEditSelection(familyName, type);
    setFamily(selection.family);
    setTypeName(selection.typeName);
    setParameter(selection.parameter);
    setValueDraft(null);
  };

  return (
    <div className="bim-families">
      <p className="concept-panel__hint">{t('bim.families.hint')}</p>
      <section className="bim-families__edit" aria-label={t('bim.family.edit.title')}>
        <h4 className="bim-families__edit-title">{t('bim.family.edit.title')}</h4>
        <div className="bim-families__edit-fields">
          <label className="bim-families__edit-field">
            <span>{t('bim.family.edit.family')}</span>
            <input
              className="bim-families__edit-input bim-families__edit-family"
              type="text"
              value={family}
              title={t('bim.family.edit.family')}
              aria-label={t('bim.family.edit.family')}
              aria-invalid={familyInvalid ? true : undefined}
              onChange={event => {
                setFamily(event.currentTarget.value);
                setValueDraft(null);
              }}
            />
          </label>
          <label className="bim-families__edit-field">
            <span>{t('bim.family.edit.type')}</span>
            <input
              className="bim-families__edit-input bim-families__edit-type"
              type="text"
              value={typeName}
              title={t('bim.family.edit.type')}
              aria-label={t('bim.family.edit.type')}
              aria-invalid={typeInvalid ? true : undefined}
              onChange={event => {
                setTypeName(event.currentTarget.value);
                setValueDraft(null);
              }}
            />
          </label>
          <label className="bim-families__edit-field">
            <span>{t('bim.family.edit.parameter')}</span>
            <input
              className="bim-families__edit-input bim-families__edit-parameter"
              type="text"
              list="bim-families-edit-parameter-options"
              value={parameter}
              title={t('bim.family.edit.parameter')}
              aria-label={t('bim.family.edit.parameter')}
              aria-invalid={parameterInvalid ? true : undefined}
              onChange={event => {
                setParameter(event.currentTarget.value);
                setValueDraft(null);
              }}
            />
          </label>
          <label className="bim-families__edit-field">
            <span>{t('bim.family.edit.value')}</span>
            <input
              className="bim-families__edit-input bim-families__edit-value"
              type="text"
              value={value}
              title={t('bim.family.edit.value')}
              aria-label={t('bim.family.edit.value')}
              aria-invalid={valueInvalid ? true : undefined}
              onChange={event => setValueDraft(event.currentTarget.value)}
            />
          </label>
        </div>
        <datalist id="bim-families-edit-parameter-options">
          {parameterNames.map(name => (
            <option key={name} value={name} />
          ))}
        </datalist>
        <div className="bim-families__edit-actions">
          <button
            type="button"
            className="concept-panel__action bim-families__edit-apply"
            title={editCommand === null ? t('bim.family.edit.invalid') : t('bim.family.edit.apply')}
            disabled={editCommand === null}
            onClick={() => {
              if (editCommand === null) return;
              shell.runCommand(editCommand);
              setValueDraft(null);
            }}
          >
            {t('bim.family.edit.apply')}
          </button>
        </div>
        {editInvalid ? (
          <p className="concept-panel__hint bim-families__error" role="alert">
            {t('bim.family.edit.invalid')}
          </p>
        ) : null}
      </section>
      <section
        className="bim-families__manage"
        aria-label={`${t('bim.families.rename_type')} / ${t('bim.families.delete_type')}`}
      >
        <h4 className="bim-families__manage-title">{t('bim.families.rename_type')}</h4>
        <label className="bim-families__manage-field">
          <span>{t('bim.families.new_type_name')}</span>
          <input
            className="bim-families__edit-input bim-families__manage-input"
            value={newTypeName}
            title={t('bim.families.new_type_name')}
            aria-label={t('bim.families.new_type_name')}
            aria-invalid={newTypeInvalid ? true : undefined}
            onChange={event => setNewTypeName(event.currentTarget.value)}
          />
        </label>
        <div className="bim-families__manage-actions">
          <button
            type="button"
            className="concept-panel__action bim-families__manage-rename"
            title={t('bim.families.rename_type')}
            disabled={renameCommand === null || renameSameName}
            onClick={() => {
              if (renameCommand === null || renameSameName) return;
              shell.runCommand(renameCommand);
            }}
          >
            {t('bim.families.rename_type')}
          </button>
          <button
            type="button"
            className="concept-panel__action bim-families__manage-delete"
            title={t('bim.families.delete_type')}
            disabled={deleteCommand === null}
            onClick={() => {
              if (deleteCommand === null) return;
              shell.runCommand(deleteCommand);
            }}
          >
            {t('bim.families.delete_type')}
          </button>
        </div>
      </section>
      {!hasDocument && families.length === 0 ? (
        <p className="concept-panel__hint bim-families__empty" role="status">
          {t('bim.dock.browser.no_document')}
        </p>
      ) : families.length === 0 ? (
        <p className="concept-panel__hint bim-families__empty" role="status">
          {t('bim.families.empty')}
        </p>
      ) : (
        <ul className="bim-families__list">
          {families.map(familyView => (
            <li
              className="bim-families__family"
              key={`${familyView.source}:${familyView.name}`}
              data-family={familyView.name}
            >
              <div className="bim-families__family-head">
                <span className="bim-families__name" title={familyView.name}>{familyView.name}</span>
                <span className="bim-families__meta">
                  {t('bim.families.types')}: {familyView.types.length}
                  {familyView.category === null ? '' : ` · ${t('bim.families.category')}: ${familyView.category}`}
                  {' · '}
                  {t('bim.families.source')}: {familyView.source.toUpperCase()}
                </span>
              </div>
              <ul className="bim-families__types">
                {familyView.types.map(type => (
                  <li
                    className="bim-families__type"
                    key={type.id}
                    data-family-type={type.id}
                  >
                    <div className="bim-families__type-head">
                      <button
                        type="button"
                        className="bim-families__type-name bim-families__pick"
                        aria-pressed={family === familyView.name && typeName === type.name}
                        title={`${t('bim.family.edit.title')} ${type.name}`}
                        onClick={() => pickType(familyView.name, type)}
                      >
                        {type.name}
                      </button>
                      <span className="bim-families__meta">
                        {t('bim.families.instances')}: {type.instanceCount}
                        {' · '}
                        {t('bim.families.parameters')}: {type.parameterCount}
                      </span>
                      <button
                        type="button"
                        className="concept-panel__action"
                        disabled={type.instanceCount === 0 || busyType !== null}
                        title={t('bim.families.select_hint')}
                        aria-label={`${t('bim.families.select')} ${type.name}`}
                        onClick={() => selectType(type.id)}
                      >
                        {t('bim.families.select')}
                      </button>
                    </div>
                    {type.instanceCount === 0 ? (
                      <p className="concept-panel__hint">{t('bim.families.no_instances')}</p>
                    ) : null}
                    {error?.typeId === type.id ? (
                      <p className="concept-panel__hint bim-families__error" role="alert">
                        {error.text}
                      </p>
                    ) : null}
                    {type.parameters.length === 0 ? null : (
                      <details className="bim-families__params">
                        <summary>
                          {t('bim.families.parameters')} ({type.parameterCount})
                        </summary>
                        <ul className="bim-families__param-list">
                          {type.shownParameters.map((param, index) => (
                            <li
                              className="bim-families__param"
                              key={`${param.group}:${param.name}:${index}`}
                            >
                              <span className="bim-families__param-group">{param.group}</span>
                              <span className="bim-families__param-name">{param.name}</span>
                              <span className="bim-families__param-value">{param.value}</span>
                            </li>
                          ))}
                        </ul>
                        {type.moreParameters > 0 ? (
                          <p className="concept-panel__hint">
                            {t('bim.families.more_parameters', { count: type.moreParameters })}
                          </p>
                        ) : null}
                      </details>
                    )}
                  </li>
                ))}
              </ul>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
