// Split out of `BimDock.tsx` (piece 2) to keep both files within the 500-line gate.
//
// The Properties palette body, its live family Type Selector and the
// collapsible Palette shell shared by both palettes. The Project Browser body
// (tabs, search, keyboard, zoom) lives in its own split sibling
// `project-browser.tsx`. Properties come only from the host's
// `cad_status.selection` rows; the Type Selector options come only from the
// host's `cad_status.bimFamilies` projection and a pick dispatches `SETTYPE`.
import { Fragment, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';
import { propertyGroupLabel } from '../../properties/property-labels.ts';
import type { CadSelection, CadSelectionRow } from '../../cad/cad-status.ts';
import { bimFamiliesOf } from '../../cad/cad-status-shape.ts';
import { invoke } from '../../host/invoke.ts';
import { propertyEditMessage, setSelectedProperty } from '../../properties/properties.ts';
import { EMPTY_VALUE, groupSelectionRows, selectionValue } from './dock-model.ts';
import {
  EMPTY_BIM_PSET_COLLAPSED,
  bimPsetIsCollapsed,
  bimPsetSectionId,
  bimPsetToggleCollapsed,
  groupBimPsetRows,
  psetParameterLabel,
} from './properties-groups.ts';
import type { BimPsetCollapsedState } from './properties-groups.ts';
import {
  EMPTY_BIM_PROPERTY_EDITS,
  bimPropertyAcceptedEntry,
  bimPropertyCommit,
  bimPropertyDraftEntry,
  bimPropertyEditEntry,
  bimPropertyEditView,
  bimPropertyEditor,
  bimPropertyErrorEntry,
  bimPropertyLabel,
  bimPropertyPendingEntry,
  bimPropertyRefusedEntry,
  bimPropertyScope,
  bimPropertyStatusError,
  clearBimPropertyEdit,
  setBimPropertyEdit,
} from './bim-properties-edit.ts';
import type {
  BimPropertyEditState,
  BimPropertyRowLike,
} from './bim-properties-edit.ts';
import {
  typeSelectorCommand,
  typeSelectorCurrentValue,
  typeSelectorOptions,
  typeSelectorSelection,
  typeSelectorValue,
} from './type-selector-model.ts';
import type { TypeSelectorOption } from './type-selector-model.ts';
import {
  EMPTY_TYPE_PARAMETER_DRAFTS,
  TYPE_PARAMETER_INVALID_KEY,
  clearTypeParameterDraft,
  typeParameterDraft,
  typeParameterDraftInput,
  typeParameterEdit,
  typePropertyInfo,
  typePropertyKey,
} from './properties-type-model.ts';
import type { TypeParameterDraftState } from './properties-type-model.ts';
import './dock.css';

/**
 * The Type Selector row: a select over the loaded family types reported by the
 * host. Picking one dispatches `SETTYPE <family> <type>` through the shell's
 * one command funnel; the controlled value comes from the current `bim_type`
 * row (or the empty placeholder when nothing matches). No local status write.
 */
function TypeSelector({
  options,
  currentTypeLabel,
  disabled,
}: {
  readonly options: readonly TypeSelectorOption[];
  readonly currentTypeLabel: string | null;
  readonly disabled: boolean;
}) {
  const { t } = useI18n();
  const shell = useShell();
  const pending = t('bim.dock.properties.type_selector_pending');
  const value = typeSelectorCurrentValue(currentTypeLabel, options);
  return (
    <div className="bim-dock__type">
      <label className="bim-dock__caption" htmlFor="bim-dock-type-selector">
        {t('bim.dock.properties.type_selector')}
      </label>
      <select
        id="bim-dock-type-selector"
        className="bim-dock__type-field"
        value={value}
        disabled={disabled}
        title={pending}
        aria-label={t('bim.dock.properties.type_selector')}
        aria-describedby="bim-dock-type-pending"
        onChange={event => {
          if (disabled) return;
          const selection = typeSelectorSelection(event.currentTarget.value, options);
          if (selection === null) return;
          const command = typeSelectorCommand(selection.family, selection.type);
          if (command === null) return;
          shell.runCommand(command);
        }}
      >
        <option value="" disabled>{t('bim.dock.properties.type_selector_value')}</option>
        {options.map(option => {
          const optionValue = typeSelectorValue(option.family, option.type);
          return <option key={optionValue} value={optionValue}>{option.label}</option>;
        })}
      </select>
      <p className="bim-dock__hint" id="bim-dock-type-pending">{pending}</p>
    </div>
  );
}

/**
 * The Properties palette body.
 *
 * `cad_status.selection` is the only property source. Rows keep the host's own
 * `group`/`key`/`value` metadata; the browser labels them through the shared
 * property catalog. An editable, non-mixed row renders the control its `kind`
 * names and queues one write through the existing selected-property channel;
 * read-only and mixed rows keep the plain value span. The Type Selector lists
 * the host's loaded family types and dispatches `SETTYPE` for the current
 * selection; the "Type Properties" section shows the matching loaded type's
 * real parameter rows from
 * `cad_status.bimFamilies` and lets the user edit one parameter value at a
 * time. Typed values live only in a transient draft keyed by the selected
 * `(family, type)` and parameter name; "Update Parameter" dispatches
 * `FAMILYTYPEEDIT` and clears that draft so the next host status push is what
 * the field shows. No local status write and no optimistic value.
 */
export function BimPropertiesBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [draftState, setDraftState] = useState<TypeParameterDraftState>(
    EMPTY_TYPE_PARAMETER_DRAFTS,
  );
  // Instance-row drafts live beside the type-parameter drafts: only the user's
  // input is local, the host's next `cad_status.selection.rows` is always what
  // an untouched or successfully queued row shows. The ref mirrors the state so
  // event handlers (Enter followed by blur) see the latest entry synchronously.
  const [rowEdits, setRowEdits] = useState<BimPropertyEditState>(
    EMPTY_BIM_PROPERTY_EDITS,
  );
  const rowEditsRef = useRef<BimPropertyEditState>(EMPTY_BIM_PROPERTY_EDITS);
  // Which pset sub-sections the user folded away. Purely local, keyed by the
  // owning host group plus the pset name, never persisted and never written to
  // the host status; every pset starts expanded.
  const [collapsedPsets, setCollapsedPsets] = useState<BimPsetCollapsedState>(
    EMPTY_BIM_PSET_COLLAPSED,
  );
  const selection = (shell.status?.selection ?? null) as CadSelection | null;
  const empty = selection === null || selection.empty || selection.count === 0;
  const groups = empty ? [] : groupBimPsetRows(groupSelectionRows(selection.rows));
  const selectionScope = bimPropertyScope(
    { documentLabel: shell.status?.documentLabel, selectionKey: shell.status?.selectionKey },
    selection,
  );
  const statusError = bimPropertyStatusError(shell.status?.error ?? null);
  const typeRow = empty ? undefined : selection.rows.find(row => row.key === 'bim_type');
  const typeValue = typeRow !== undefined
    && !typeRow.mixed
    && typeof typeRow.value === 'string'
    && typeRow.value.trim() !== ''
    ? typeRow.value
    : null;
  const options = typeSelectorOptions(bimFamiliesOf(shell.status));
  const typeInfo = typePropertyInfo(
    bimFamiliesOf(shell.status),
    typeValue,
    { empty, mixed: typeRow?.mixed === true },
  );
  const typeKey = typeInfo === null ? '' : typePropertyKey(typeInfo);
  const typeParameterInvalid = typeInfo !== null && typeInfo.parameters.some(parameter => {
    const draft = typeParameterDraft(draftState, typeKey, parameter.name);
    return typeParameterEdit(typeInfo, parameter, draft).invalid;
  });
  // `SETTYPE` takes two fields, so its bare name is not an admitted command
  // line. Gate the select on the real quoted command for a loaded option; the
  // host command admission (`admitCommandText`) checks the argument grammar.
  const typeDisabled = empty
    || options.length === 0
    || !options.some(option => {
      const command = typeSelectorCommand(option.family, option.type);
      return command !== null && shell.canCommand(command);
    });

  function writeRowEdits(next: BimPropertyEditState) {
    if (next === rowEditsRef.current) return;
    rowEditsRef.current = next;
    setRowEdits(next);
  }

  function changeRow(row: BimPropertyRowLike, value: string) {
    writeRowEdits(setBimPropertyEdit(
      rowEditsRef.current,
      row.key,
      bimPropertyDraftEntry(selectionScope, row, value),
    ));
  }

  function clearRow(key: string) {
    writeRowEdits(clearBimPropertyEdit(rowEditsRef.current, key));
  }

  function cancelRow(row: BimPropertyRowLike) {
    clearRow(row.key);
  }

  // One row write through the existing selected-property channel:
  // the commit contract decides skip/invalid/send, a synchronous refusal keeps
  // the typed text with its localized code, and an accepted write only clears
  // the draft so the next `cad_status` push shows the new host value.
  async function submitRow(row: BimPropertyRowLike, submitted?: string) {
    const view = bimPropertyEditView(rowEditsRef.current, row, selectionScope, statusError);
    if (view.pending) return;
    const draft = submitted !== undefined ? submitted : view.draft;
    const check = bimPropertyCommit(row, draft);
    if (check.kind === 'skip') {
      if (check.reason === 'unchanged' || check.reason === 'read_only') clearRow(row.key);
      return;
    }
    if (check.kind === 'invalid') {
      writeRowEdits(setBimPropertyEdit(
        rowEditsRef.current,
        row.key,
        bimPropertyErrorEntry(selectionScope, row, draft ?? '', check.code),
      ));
      return;
    }
    writeRowEdits(setBimPropertyEdit(
      rowEditsRef.current,
      row.key,
      bimPropertyPendingEntry(selectionScope, row, check.value, statusError),
    ));
    const result = await setSelectedProperty(invoke, check.key, check.value);
    const latest = bimPropertyEditEntry(rowEditsRef.current, row.key, selectionScope);
    if (latest === undefined || latest.sent !== check.value) return;
    if (result.kind === 'refused') {
      writeRowEdits(setBimPropertyEdit(
        rowEditsRef.current,
        row.key,
        bimPropertyRefusedEntry(latest, result.code),
      ));
      return;
    }
    writeRowEdits(setBimPropertyEdit(
      rowEditsRef.current,
      row.key,
      bimPropertyAcceptedEntry(latest),
    ));
  }

  function blurRow(row: BimPropertyRowLike) {
    const view = bimPropertyEditView(rowEditsRef.current, row, selectionScope, statusError);
    if (view.pending || view.error !== null) return;
    void submitRow(row);
  }

  // One row inside a host group's plain block or a pset block. The pset
  // heading text is source data (never a catalog key); inside a pset block the
  // visible label drops the redundant `{pset}.` prefix while the full source
  // label stays in the tooltip/accessible name. The row keeps its existing
  // editor and error/mixed rendering, independent of section collapse state.
  function renderRow(row: CadSelectionRow, pset: string | null) {
    const label = bimPropertyLabel(t, row);
    const psetLabel = psetParameterLabel(row, pset);
    const display = psetLabel.display !== null && psetLabel.display !== ''
      ? psetLabel.display
      : label;
    const title = psetLabel.full ?? label;
    const editor = bimPropertyEditor(row, t);
    if (editor.kind === 'value') {
      const value = selectionValue(row);
      return (
        <li className="bim-dock__row" key={row.key}>
          <span className="bim-dock__row-label" title={title}>{display}</span>
          <span
            className={[
              'bim-dock__row-value',
              value === EMPTY_VALUE ? 'is-empty' : '',
            ].filter(Boolean).join(' ')}
            title={row.mixed ? t('bim.dock.properties.mixed') : (row.value ?? undefined)}
          >
            {value}
          </span>
        </li>
      );
    }
    const view = bimPropertyEditView(
      rowEdits,
      row,
      selectionScope,
      statusError,
    );
    const current = view.draft ?? (row.mixed ? '' : row.value ?? '');
    const message = view.error === null
      ? null
      : propertyEditMessage(view.error, t);
    const fieldId = `bim-dock-row-${row.key}`;
    const errorId = message ? `${fieldId}-error` : undefined;
    const editLabel = t('properties.value.edit', { property: label });
    const fieldTitle = view.pending
      ? t('properties.edit.pending')
      : (message ? message.code : (current === '' ? undefined : current));
    return (
      <li className="bim-dock__row is-editable" key={row.key}>
        <label className="bim-dock__row-label" htmlFor={fieldId} title={title}>{display}</label>
        <div
          className={[
            'bim-dock__row-edit',
            view.pending ? 'is-pending' : '',
          ].filter(Boolean).join(' ')}
          aria-busy={view.pending ? true : undefined}
        >
          {editor.kind === 'select' ? (
            <select
              id={fieldId}
              className="bim-dock__row-edit-field"
              value={current}
              disabled={view.pending}
              aria-label={editLabel}
              aria-invalid={view.error !== null ? true : undefined}
              aria-describedby={errorId}
              title={fieldTitle}
              onChange={event => {
                void submitRow(row, event.currentTarget.value);
              }}
            >
              {editor.choices.map(choice => (
                <option key={choice.value} value={choice.value}>
                  {choice.label}
                </option>
              ))}
            </select>
          ) : (
            <input
              id={fieldId}
              className="bim-dock__row-edit-field"
              type="text"
              inputMode="decimal"
              value={current}
              disabled={view.pending}
              autoComplete="off"
              spellCheck={false}
              placeholder={display}
              aria-label={editLabel}
              aria-invalid={view.error !== null ? true : undefined}
              aria-describedby={errorId}
              title={fieldTitle}
              onChange={event => changeRow(row, event.currentTarget.value)}
              onKeyDown={event => {
                if (event.nativeEvent.isComposing || event.keyCode === 229) return;
                if (event.key === 'Escape') {
                  event.preventDefault();
                  event.stopPropagation();
                  cancelRow(row);
                  return;
                }
                if (event.key === 'Enter') {
                  event.preventDefault();
                  void submitRow(row);
                }
              }}
              onBlur={() => blurRow(row)}
            />
          )}
          {message ? (
            <p
              className="bim-dock__row-edit-error"
              id={errorId}
              role="alert"
              title={message.code}
            >
              {message.text}
            </p>
          ) : null}
        </div>
      </li>
    );
  }

  return (
    <div className="bim-dock__properties">
      <TypeSelector
        options={options}
        currentTypeLabel={typeValue}
        disabled={typeDisabled}
      />

      <h4 className="bim-dock__section-title">{t('bim.dock.properties.instance')}</h4>
      {empty ? (
        <p className="bim-dock__hint">{t('bim.dock.properties.no_selection')}</p>
      ) : (
        <>
          <p className="bim-dock__hint bim-dock__count">
            {t('bim.dock.properties.count', { count: selection.count })}
          </p>
          {groups.length === 0 ? (
            <p className="bim-dock__hint">{t('bim.dock.properties.no_rows')}</p>
          ) : groups.map(group => (
            <section className="bim-dock__group" key={group.group}>
              {/* Groups are always expanded today; the right-aligned glyph keeps
                  the reference band without adding a new interaction. */}
              <div className="bim-dock__group-title">
                <span className="bim-dock__group-label">{propertyGroupLabel(t, group.group)}</span>
                <Icon name="chevronUp" size={11} />
              </div>
              <ul className="bim-dock__rows">
                {group.blocks.map((block, index) => {
                  const pset = block.pset;
                  if (pset === null) {
                    return (
                      <Fragment key={`${group.group}:plain:${index}`}>
                        {block.rows.map(row => renderRow(row, null))}
                      </Fragment>
                    );
                  }
                  const collapsed = bimPsetIsCollapsed(collapsedPsets, group.group, pset);
                  const listId = bimPsetSectionId(group.group, pset, index);
                  return (
                    <Fragment key={`${group.group}:${pset}:${index}`}>
                      <li className="bim-dock__pset-head">
                        <h5 className="bim-dock__pset-title">
                          <button
                            type="button"
                            className="bim-dock__pset-toggle"
                            aria-expanded={!collapsed}
                            aria-controls={collapsed ? undefined : listId}
                            onClick={() => {
                              setCollapsedPsets(current => bimPsetToggleCollapsed(
                                current,
                                group.group,
                                pset,
                              ));
                            }}
                          >
                            <Icon name={collapsed ? 'chevronRight' : 'chevronDown'} size={11} />
                            <span className="bim-dock__pset-label">{pset}</span>
                          </button>
                        </h5>
                      </li>
                      {collapsed ? null : (
                        <li className="bim-dock__pset-body">
                          <ul className="bim-dock__pset-rows" id={listId}>
                            {block.rows.map(row => renderRow(row, pset))}
                          </ul>
                        </li>
                      )}
                    </Fragment>
                  );
                })}
              </ul>
            </section>
          ))}
        </>
      )}

      <section className="bim-dock__type-section">
        <h4 className="bim-dock__section-title">{t('bim.dock.properties.type')}</h4>
        {typeInfo === null ? (
          <p className="bim-dock__pending" role="status">{t('bim.dock.properties.type_pending')}</p>
        ) : (
          <>
            <p
              className="bim-dock__caption"
              title={`${typeInfo.family}: ${typeInfo.type}`}
            >
              {`${typeInfo.family}: ${typeInfo.type}`}
            </p>
            {typeInfo.parameters.length === 0 ? (
              <p className="bim-dock__pending" role="status">
                {t('bim.dock.properties.type_pending')}
              </p>
            ) : (
              <>
                <ul className="bim-dock__type-params">
                  {typeInfo.parameters.map(parameter => {
                    const draft = typeParameterDraft(draftState, typeKey, parameter.name);
                    const edit = typeParameterEdit(typeInfo, parameter, draft);
                    const canApply = edit.command !== null
                      && shell.canCommand(edit.command);
                    const apply = () => {
                      if (edit.command === null || !shell.canCommand(edit.command)) return;
                      shell.runCommand(edit.command);
                      setDraftState(current => clearTypeParameterDraft(
                        current,
                        typeKey,
                        parameter.name,
                      ));
                    };
                    return (
                      <li
                        className="bim-dock__type-param"
                        key={`${parameter.group}:${parameter.name}`}
                      >
                        <span
                          className="bim-dock__type-param-label"
                          title={parameter.name}
                        >
                          {parameter.name}
                        </span>
                        <div className="bim-dock__type-param-edit">
                          <input
                            className="bim-dock__type-param-value"
                            type="text"
                            value={edit.value}
                            placeholder={t('bim.family.edit.value')}
                            aria-label={parameter.name}
                            aria-invalid={edit.invalid}
                            title={edit.value}
                            autoComplete="off"
                            spellCheck={false}
                            onChange={event => {
                              const value = event.currentTarget.value;
                              setDraftState(current => typeParameterDraftInput(
                                current,
                                typeKey,
                                parameter,
                                value,
                              ));
                            }}
                            onKeyDown={event => {
                              if (event.nativeEvent.isComposing || event.keyCode === 229) return;
                              if (event.key === 'Escape') {
                                event.preventDefault();
                                event.stopPropagation();
                                setDraftState(current => clearTypeParameterDraft(
                                  current,
                                  typeKey,
                                  parameter.name,
                                ));
                                return;
                              }
                              if (event.key === 'Enter') {
                                event.preventDefault();
                                apply();
                              }
                            }}
                          />
                          <button
                            type="button"
                            className="bim-dock__type-param-apply"
                            disabled={!canApply}
                            aria-label={`${t('bim.family.edit.apply')}: ${parameter.name}`}
                            onClick={apply}
                          >
                            {t('bim.family.edit.apply')}
                          </button>
                        </div>
                      </li>
                    );
                  })}
                </ul>
                {typeParameterInvalid ? (
                  <p className="bim-dock__type-param-error" role="alert">
                    {t(TYPE_PARAMETER_INVALID_KEY)}
                  </p>
                ) : null}
              </>
            )}
          </>
        )}
        <button
          type="button"
          className="bim-dock__action"
          onClick={() => shell.runAction(SHELL_ACTIONS.properties)}
        >
          {t('bim.dock.properties.open')}
        </button>
      </section>
    </div>
  );
}

/** One collapsible palette with a real title bar and chevron. */
function Palette({
  id,
  titleKey,
  open,
  onToggle,
  onClose,
  children,
}: {
  readonly id: string;
  readonly titleKey: string;
  readonly open: boolean;
  readonly onToggle: (id: string) => void;
  /** The dock-level hide control; only the first palette carries it. */
  readonly onClose?: () => void;
  readonly children: ReactNode;
}) {
  const { t } = useI18n();
  const toggleLabel = t(open ? 'bim.dock.tree.collapse' : 'bim.dock.tree.expand');
  return (
    <section
      className="bim-dock__palette"
      data-palette={id}
      data-open={open ? 'true' : 'false'}
      aria-label={t(titleKey)}
    >
      <div className="bim-dock__palette-head">
        <button
          type="button"
          className="bim-dock__palette-toggle"
          aria-expanded={open}
          onClick={() => onToggle(id)}
        >
          <Icon name={open ? 'chevronDown' : 'chevronRight'} size={13} />
          <span className="bim-dock__palette-title">{t(titleKey)}</span>
          <span className="bim-dock__visually-hidden">{toggleLabel}</span>
        </button>
        {onClose === undefined ? null : (
          <button
            type="button"
            className="bim-dock__hide"
            aria-label={t('domain.tray_hide')}
            title={t('domain.tray_hide')}
            onClick={onClose}
          >
            <Icon name="close" size={13} />
          </button>
        )}
      </div>
      {open ? <div className="bim-dock__palette-body">{children}</div> : null}
    </section>
  );
}
export { Palette, TypeSelector };
