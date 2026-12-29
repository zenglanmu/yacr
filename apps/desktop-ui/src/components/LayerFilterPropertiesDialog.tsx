// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Layer Filter Properties dialog: AutoCAD 2024's Layer Properties Manager
// property-filter editor reached from the Filters pane's `New Property Filter`
// button and the Filter List shortcut menu's `New Properties Filter` /
// `Properties` entries.
//
// Layout follows the official 2024 reference screenshot: the title, `Filter
// name` text field, the `Filter definition` line list (Property / Operator /
// Value columns plus row add/remove buttons), the `Filter preview` grid and
// `Named Filters` (Current select, Save As..., Delete Current Filter List),
// then OK / Cancel / Help. Help stays disabled with a short unavailable title;
// the session-only scope is announced through the dialog's accessible note.
//
// Semantics: conditions inside one definition line are ANDed; separate lines
// are ORed. The preview and the Filters pane both evaluate the same pure
// `matchesUserFilter` model over the real session `LayerRow` list
// (`sharedLayersStore()`), never over invented sample rows.
//
// User filters live in the session-only store (`sharedUserFilterStore()`),
// which never calls the host or persists to `.ymodel`; the dialog says so in
// its accessible session note. OK creates or updates and closes, Cancel/Escape/backdrop
// close without saving, Save As... creates another named filter in the
// session, and Delete Current Filter List removes the loaded session filter.
//
// The dialog is portalled to `document.body` (`.palette-window` clips and
// transforms its children), installs a capture-phase Escape handler so the
// shell does not also cancel a tool behind it, focuses the live name field on
// open, and the Filters pane hands focus back to the trigger/panel on close.
import React, { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { sharedLayersStore } from '../layers/shared-store.ts';
import { layerSwatch } from '../layers/layer-attributes.ts';
import {
  LAYER_FILTER_OPERATORS,
  LAYER_USER_FILTER_PROPERTIES,
  layerColorToken,
  layerFilterOperatorSpec,
  layerFilterPropertySpec,
  parseBooleanValue,
  previewUserFilter,
  sharedUserFilterStore,
  userFilterErrorKey,
  validateUserFilterDefinition,
  validateUserFilterName,
} from '../layers/layer-user-filter.ts';
import type {
  LayerFilterCondition,
  LayerFilterOperatorId,
  LayerFilterPropertyId,
  LayerUserFilter,
  LayerUserFilterErrorCode,
  LayerUserFilterRow,
} from '../layers/layer-user-filter.ts';
import {
  LAYER_FILTER_PROPERTIES_DEFINITION_COLUMNS,
  LAYER_FILTER_PROPERTIES_PREVIEW_COLUMNS,
} from '../layers/layer-filter-menu.ts';
import './layer-filter-properties.css';

const PREVIEW_LIMIT = 10;

let draftCounter = 0;
function nextDraftId(prefix: string): string {
  draftCounter += 1;
  return `${prefix}-${draftCounter}`;
}

function newDraftCondition(property: LayerFilterPropertyId = 'name'): LayerFilterCondition {
  const spec = layerFilterPropertySpec(property);
  return {
    id: nextDraftId('condition'),
    property,
    operator: spec?.operators[0] ?? 'equals',
    value: spec?.kind === 'boolean' ? 'True' : '',
  };
}

function newDraftRow(): LayerUserFilterRow {
  return { id: nextDraftId('row'), conditions: [newDraftCondition('name')] };
}

function cloneRows(rows: readonly LayerUserFilterRow[]): LayerUserFilterRow[] {
  return rows.map(row => ({
    id: row.id,
    conditions: row.conditions.map(condition => ({ ...condition })),
  }));
}

export interface LayerFilterPropertiesDialogProps {
  /** Cancel / Escape / backdrop: close the dialog and return focus. */
  readonly onClose: () => void;
  /** The session user filter to edit; `null`/absent starts a new filter. */
  readonly initialFilterId?: string | null;
  /** Called after OK commits the session filter (create or update). */
  readonly onSaved?: (filter: LayerUserFilter) => void;
}

export function LayerFilterPropertiesDialog({
  onClose,
  initialFilterId = null,
  onSaved,
}: LayerFilterPropertiesDialogProps) {
  const { t } = useI18n();
  const layerStore = sharedLayersStore();
  const layersState = useSyncExternalStore(layerStore.subscribe, layerStore.getState);
  const userStore = sharedUserFilterStore();
  const userState = useSyncExternalStore(userStore.subscribe, userStore.getState);
  const dialogRef = useRef<HTMLElement | null>(null);
  const nameRef = useRef<HTMLInputElement | null>(null);

  const initialFilter = initialFilterId === null
    ? null
    : userState.filters.find(filter => filter.id === initialFilterId) ?? null;
  const [editingId, setEditingId] = useState<string | null>(initialFilter ? initialFilter.id : null);
  const [name, setName] = useState(initialFilter ? initialFilter.name : '');
  const [rows, setRows] = useState<LayerUserFilterRow[]>(
    () => (initialFilter ? cloneRows(initialFilter.rows) : [newDraftRow()]),
  );
  const [submitError, setSubmitError] = useState<LayerUserFilterErrorCode | null>(null);

  // Initial focus lands on the live name field; the section itself is
  // programmatically focusable so assistive tech can announce the dialog.
  useEffect(() => {
    nameRef.current?.focus?.({ preventScroll: true });
  }, []);

  // Escape closes the dialog; capture phase keeps the shell's tool cancel from
  // also firing on the same press. An IME composition owns its Escape.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key !== 'Escape') return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  const nameError = validateUserFilterName(name, userState.filters, editingId);
  const saveAsNameError = validateUserFilterName(name, userState.filters, null);
  const definitionError = validateUserFilterDefinition(rows);
  const canSave = nameError === null && definitionError === null;
  const canSaveAs = saveAsNameError === null && definitionError === null;
  const preview = useMemo(
    () => previewUserFilter(layersState.layers, { rows }, PREVIEW_LIMIT),
    [layersState.layers, rows],
  );
  const namedValue = editingId !== null && userState.filters.some(filter => filter.id === editingId)
    ? editingId
    : '';

  const replaceCondition = (
    rowId: string,
    conditionId: string,
    update: (condition: LayerFilterCondition) => LayerFilterCondition,
  ) => {
    setSubmitError(null);
    setRows(current => current.map(row => (row.id !== rowId ? row : {
      ...row,
      conditions: row.conditions.map(condition => (condition.id === conditionId ? update(condition) : condition)),
    })));
  };

  const onPropertyChange = (rowId: string, conditionId: string, property: LayerFilterPropertyId) => {
    replaceCondition(rowId, conditionId, condition => {
      if (condition.property === property) return condition;
      const spec = layerFilterPropertySpec(property);
      const operator = spec && spec.operators.includes(condition.operator)
        ? condition.operator
        : (spec?.operators[0] ?? 'equals');
      const value = spec?.kind === 'boolean' ? 'True' : '';
      return { ...condition, property, operator, value };
    });
  };

  const onOperatorChange = (rowId: string, conditionId: string, operator: LayerFilterOperatorId) => {
    replaceCondition(rowId, conditionId, condition => ({ ...condition, operator }));
  };

  const onValueChange = (rowId: string, conditionId: string, value: string) => {
    replaceCondition(rowId, conditionId, condition => ({ ...condition, value }));
  };

  const addRow = () => {
    setSubmitError(null);
    setRows(current => [...current, newDraftRow()]);
  };

  const removeRow = (rowId: string) => {
    setSubmitError(null);
    setRows(current => current.filter(row => row.id !== rowId));
  };

  const addCondition = (rowId: string) => {
    setSubmitError(null);
    setRows(current => current.map(row => (row.id === rowId
      ? { ...row, conditions: [...row.conditions, newDraftCondition('name')] }
      : row)));
  };

  const removeCondition = (rowId: string, conditionId: string) => {
    setSubmitError(null);
    setRows(current => current.flatMap(row => {
      if (row.id !== rowId) return [row];
      const conditions = row.conditions.filter(condition => condition.id !== conditionId);
      return conditions.length > 0 ? [{ ...row, conditions }] : [];
    }));
  };

  const commit = () => {
    if (!canSave) return;
    const result = editingId === null
      ? userStore.create({ name, rows })
      : userStore.update(editingId, { name, rows });
    if (result.kind === 'error') {
      setSubmitError(result.code);
      return;
    }
    onSaved?.(result.filter);
    onClose();
  };

  const saveAs = () => {
    if (!canSaveAs) return;
    const result = userStore.create({ name, rows });
    if (result.kind === 'error') {
      setSubmitError(result.code);
      return;
    }
    setSubmitError(null);
    setEditingId(result.filter.id);
    setName(result.filter.name);
    setRows(cloneRows(result.filter.rows));
  };

  const deleteCurrent = () => {
    if (editingId === null) return;
    userStore.remove(editingId);
    setSubmitError(null);
    setEditingId(null);
    setName('');
    setRows([newDraftRow()]);
  };

  const loadNamed = (id: string) => {
    setSubmitError(null);
    if (id.length === 0) {
      setEditingId(null);
      setName('');
      setRows([newDraftRow()]);
      return;
    }
    const filter = userState.filters.find(entry => entry.id === id);
    if (!filter) return;
    setEditingId(filter.id);
    setName(filter.name);
    setRows(cloneRows(filter.rows));
  };

  const okBlocked = nameError ?? definitionError;
  const sessionNoteId = 'layer-filter-properties-session';

  return createPortal(
    <div
      className="layer-filter-props__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        ref={dialogRef}
        className="layer-filter-props"
        role="dialog"
        aria-modal="true"
        aria-labelledby="layer-filter-properties-title"
        aria-describedby={sessionNoteId}
        tabIndex={-1}
        data-testid="layer-filter-properties-dialog"
      >
        <header className="layer-filter-props__head">
          <h2 id="layer-filter-properties-title">
            <Icon name="filter" size={15} />
            {t('layers.filter_props.title')}
          </h2>
        </header>
        <div className="layer-filter-props__body">
          <p
            id={sessionNoteId}
            className="layer-filter-props__session"
            data-session-only="true"
          >
            {t('layers.filter_props.session_note')}
          </p>

          <div className="layer-filter-props__field">
            <label className="layer-filter-props__label" htmlFor="layer-filter-properties-name">
              {t('layers.filter_props.filter_name')}
            </label>
            <input
              id="layer-filter-properties-name"
              ref={nameRef}
              className="layer-filter-props__name"
              type="text"
              value={name}
              placeholder={t('layers.filter_props.filter_name_sample')}
              aria-invalid={nameError !== null ? true : undefined}
              aria-describedby={sessionNoteId}
              onChange={event => { setSubmitError(null); setName(event.target.value); }}
            />
            {nameError !== null ? (
              <p className="layer-filter-props__error" role="alert">{t(userFilterErrorKey(nameError))}</p>
            ) : null}
          </div>

          <section className="layer-filter-props__section" aria-labelledby="layer-filter-properties-definition-label">
            <h3 id="layer-filter-properties-definition-label" className="layer-filter-props__label">
              {t('layers.filter_props.filter_definition')}
            </h3>
            <div className="layer-filter-props__grid-wrap">
              <table
                className="layer-filter-props__grid layer-filter-props__grid--definition"
                aria-label={t('layers.filter_props.filter_definition')}
                data-testid="layer-filter-props-definition"
              >
                <thead>
                  <tr>
                    {LAYER_FILTER_PROPERTIES_DEFINITION_COLUMNS.map(column => (
                      <th key={column.id} scope="col">{t(column.labelKey)}</th>
                    ))}
                    <th scope="col">{t('layers.filter_props.column.actions')}</th>
                  </tr>
                </thead>
                {rows.map((row, rowIndex) => (
                  <tbody key={row.id} data-definition-row={row.id}>
                    {rowIndex > 0 ? (
                      <tr className="layer-filter-props__logic-row">
                        <td colSpan={4}>{t('layers.filter_props.logic_or')}</td>
                      </tr>
                    ) : null}
                    {row.conditions.map(condition => {
                      const spec = layerFilterPropertySpec(condition.property);
                      const kind = spec?.kind ?? 'text';
                      const operators = spec?.operators ?? ['equals', 'not_equals'];
                      return (
                        <tr key={condition.id} data-condition-row={condition.id}>
                          <td>
                            <select
                              className="layer-filter-props__control"
                              value={condition.property}
                              aria-label={t('layers.filter_props.control.property_aria')}
                              onChange={event => onPropertyChange(row.id, condition.id, event.target.value as LayerFilterPropertyId)}
                            >
                              {LAYER_USER_FILTER_PROPERTIES.map(option => (
                                <option key={option.id} value={option.id}>{t(option.labelKey)}</option>
                              ))}
                            </select>
                          </td>
                          <td>
                            <select
                              className="layer-filter-props__control layer-filter-props__control--operator"
                              value={condition.operator}
                              aria-label={t('layers.filter_props.control.operator_aria')}
                              onChange={event => onOperatorChange(row.id, condition.id, event.target.value as LayerFilterOperatorId)}
                            >
                              {operators.map(operatorId => {
                                const option = layerFilterOperatorSpec(operatorId);
                                if (!option) return null;
                                return (
                                  <option key={option.id} value={option.id}>{t(option.labelKey)}</option>
                                );
                              })}
                            </select>
                          </td>
                          <td>
                            {kind === 'boolean' ? (
                              <select
                                className="layer-filter-props__control"
                                value={parseBooleanValue(condition.value) === false ? 'False' : 'True'}
                                aria-label={t('layers.filter_props.control.value_aria')}
                                onChange={event => onValueChange(row.id, condition.id, event.target.value)}
                              >
                                <option value="True">{t('layers.filter_props.value.true')}</option>
                                <option value="False">{t('layers.filter_props.value.false')}</option>
                              </select>
                            ) : (
                              <input
                                className="layer-filter-props__control"
                                type="text"
                                inputMode={kind === 'number' ? 'decimal' : undefined}
                                value={condition.value}
                                aria-label={t('layers.filter_props.control.value_aria')}
                                onChange={event => onValueChange(row.id, condition.id, event.target.value)}
                              />
                            )}
                          </td>
                          <td className="layer-filter-props__row-actions">
                            <Button
                              variant="ghost"
                              size="xs"
                              icon="minus"
                              iconSize={12}
                              title={t('layers.filter_props.row.condition_remove_aria')}
                              aria-label={t('layers.filter_props.row.condition_remove_aria')}
                              onClick={() => removeCondition(row.id, condition.id)}
                            />
                          </td>
                        </tr>
                      );
                    })}
                    <tr className="layer-filter-props__line-tools">
                      <td colSpan={4}>
                        <Button
                          variant="ghost"
                          size="xs"
                          icon="plus"
                          iconSize={12}
                          title={t('layers.filter_props.row.add_condition_aria')}
                          aria-label={t('layers.filter_props.row.add_condition_aria')}
                          onClick={() => addCondition(row.id)}
                        >
                          {t('layers.filter_props.row.add_condition')}
                        </Button>
                        <Button
                          variant="ghost"
                          size="xs"
                          icon="minus"
                          iconSize={12}
                          title={t('layers.filter_props.row.remove_line_aria')}
                          aria-label={t('layers.filter_props.row.remove_line_aria')}
                          onClick={() => removeRow(row.id)}
                        >
                          {t('layers.filter_props.row.remove_line')}
                        </Button>
                      </td>
                    </tr>
                  </tbody>
                ))}
              </table>
            </div>
            {definitionError !== null ? (
              <p className="layer-filter-props__error" role="alert">{t(userFilterErrorKey(definitionError))}</p>
            ) : null}
            {submitError !== null ? (
              <p className="layer-filter-props__error" role="alert">{t(userFilterErrorKey(submitError))}</p>
            ) : null}
            <div className="layer-filter-props__rows-tools">
              <Button
                variant="ghost"
                size="xs"
                icon="plus"
                iconSize={12}
                title={t('layers.filter_props.row.add_aria')}
                aria-label={t('layers.filter_props.row.add_aria')}
                onClick={addRow}
              >
                {t('layers.filter_props.row.add')}
              </Button>
            </div>
          </section>

          <section className="layer-filter-props__section" aria-labelledby="layer-filter-properties-preview-label">
            <h3 id="layer-filter-properties-preview-label" className="layer-filter-props__label">
              {t('layers.filter_props.filter_preview')}
            </h3>
            {preview.valid ? (
              <>
                <p
                  className="layer-filter-props__preview-summary"
                  role="status"
                  data-preview-count={preview.matched}
                >
                  {t('layers.filter_props.preview_count', { matched: preview.matched, total: preview.total })}
                </p>
                {preview.matched === 0 ? (
                  <p className="layer-filter-props__preview-empty" data-preview-empty="true">
                    {t('layers.filter_props.preview_empty')}
                  </p>
                ) : (
                  <>
                    <div className="layer-filter-props__grid-wrap">
                      <table
                        className="layer-filter-props__grid layer-filter-props__grid--preview"
                        aria-label={t('layers.filter_props.filter_preview')}
                        data-testid="layer-filter-props-preview"
                      >
                        <thead>
                          <tr>
                            {LAYER_FILTER_PROPERTIES_PREVIEW_COLUMNS.map(column => (
                              <th key={column.id} scope="col">{t(column.labelKey)}</th>
                            ))}
                          </tr>
                        </thead>
                        <tbody>
                          {preview.matchedRows.map(row => {
                            const swatch = layerSwatch(row);
                            const token = layerColorToken(row);
                            return (
                              <tr key={row.name} data-preview-row={row.name}>
                                <td className="layer-filter-props__status-cell">
                                  <span
                                    className="layer-filter-props__status"
                                    data-current={row.current ? 'true' : undefined}
                                    aria-hidden="true"
                                  />
                                </td>
                                <td className="layer-filter-props__name-cell">{row.name}</td>
                                <td>{t(row.off !== true ? 'layers.filter_props.state.on' : 'layers.filter_props.state.off')}</td>
                                <td>{t(row.frozen ? 'layers.filter_props.state.frozen' : 'layers.filter_props.state.thawed')}</td>
                                <td>{t(row.locked ? 'layers.filter_props.state.locked' : 'layers.filter_props.state.unlocked')}</td>
                                <td>{t(row.plottable ? 'layers.filter_props.state.plotted' : 'layers.filter_props.state.not_plotted')}</td>
                                <td>
                                  <span className="layer-filter-props__color-cell">
                                    <span
                                      className="layer-filter-props__swatch"
                                      style={{ background: swatch.color }}
                                      aria-hidden="true"
                                    />
                                    <span>{token || '—'}</span>
                                  </span>
                                </td>
                              </tr>
                            );
                          })}
                        </tbody>
                      </table>
                    </div>
                    {preview.truncated ? (
                      <p className="layer-filter-props__preview-note">
                        {t('layers.filter_props.preview_truncated', {
                          shown: preview.matchedRows.length,
                          total: preview.matched,
                        })}
                      </p>
                    ) : null}
                  </>
                )}
              </>
            ) : (
              <p className="layer-filter-props__preview-empty" data-preview-incomplete="true">
                {t('layers.filter_props.preview_incomplete')}
              </p>
            )}
          </section>

          <section className="layer-filter-props__section" aria-labelledby="layer-filter-properties-named-label">
            <h3 id="layer-filter-properties-named-label" className="layer-filter-props__label">
              {t('layers.filter_props.named_filters')}
            </h3>
            <div className="layer-filter-props__named">
              <label className="layer-filter-props__named-current" htmlFor="layer-filter-properties-named">
                <span>{t('layers.filter_props.named_current')}</span>
                <select
                  id="layer-filter-properties-named"
                  className="layer-filter-props__named-select"
                  value={namedValue}
                  aria-label={t('layers.filter_props.named_current_aria')}
                  onChange={event => loadNamed(event.target.value)}
                >
                  <option value="">{t('layers.filter_props.named_none')}</option>
                  {userState.filters.map(filter => (
                    <option key={filter.id} value={filter.id}>{filter.name}</option>
                  ))}
                </select>
              </label>
              <div className="layer-filter-props__named-actions">
                <Button
                  variant="ghost"
                  size="xs"
                  disabled={!canSaveAs}
                  title={saveAsNameError !== null ? t(userFilterErrorKey(saveAsNameError)) : undefined}
                  onClick={saveAs}
                >
                  {t('layers.filter_props.save_as')}
                </Button>
                <Button
                  variant="ghost"
                  size="xs"
                  disabled={editingId === null}
                  onClick={deleteCurrent}
                >
                  {t('layers.filter_props.delete_current')}
                </Button>
              </div>
            </div>
          </section>
        </div>
        <footer className="layer-filter-props__footer">
          <Button
            variant="solid"
            size="xs"
            className="layer-filter-props__ok"
            disabled={!canSave}
            title={okBlocked !== null ? t(userFilterErrorKey(okBlocked)) : undefined}
            onClick={commit}
          >
            {t('layers.filter_props.ok')}
          </Button>
          <Button
            variant="ghost"
            size="xs"
            className="layer-filter-props__cancel"
            onClick={onClose}
          >
            {t('layers.filter_props.cancel')}
          </Button>
          <span className="layer-filter-props__spacer" />
          <Button
            variant="ghost"
            size="xs"
            className="layer-filter-props__help"
            disabled
            data-pending="true"
            title={t('layers.filter_props.pending.help')}
          >
            {t('layers.filter_props.help')}
          </Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
