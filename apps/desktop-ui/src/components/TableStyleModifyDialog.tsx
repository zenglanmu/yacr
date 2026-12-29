// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Modify Table Style dialog body: the three official tabs (General/Text/Borders).
//
// Rendered inside TableStyleDialog's portal so the Manager, Create New and
// Modify views share one modal shell (title, backdrop, Escape, focus return).
// Every modelled host snapshot field stays an editable control for the selected
// row set (alignment, text style/height/colour, fill, border colour/lineweight,
// double line/spacing, and the six real border-pattern buttons). Only controls
// with no model field (Starting table, Table direction, Cell styles, Format/Type,
// text style chooser, Text angle, border Linetype and the Outside/Inside border
// buttons) remain disabled reference controls carrying `data-pending`.
import React from 'react';
import { Button, IconButton } from './primitives.tsx';
import { ColorField } from './ColorChooser.tsx';
import { useI18n } from '../context.ts';
import {
  TABLE_ALIGNMENT_CODES,
  TABLE_LINEWEIGHT_OPTIONS,
  TABLE_ROW_KEYS,
  tableBorderButtonPatch,
  tableBorderButtonPressed,
  tableRowBorderSpacing,
  tableRowDoubleLine,
  tableRowSetBorderSpacing,
  tableRowSetDoubleLine,
} from '../cad/table-style.ts';
import type {
  TableRowDraft,
  TableRowKey,
  TableStyleDraft,
} from '../cad/table-style.ts';
import {
  TABLE_CELL_DATA_TYPES,
  TABLE_CELL_DATA_TYPE_LABEL_KEYS,
  TABLE_CELL_UNIT_LABEL_KEYS,
  TABLE_CELL_UNIT_TYPES,
  allowedUnitsForDataType,
  parseTableCellDataType,
  parseTableUnitType,
  tableCellFormatSetDataType,
  tableCellFormatSetFormatString,
  tableCellFormatSetUnit,
} from '../cad/table-cell-format.ts';
import {
  TABLE_STYLE_BORDER_BUTTONS,
  TABLE_STYLE_CELL_STYLES,
  TABLE_STYLE_STARTING_TABLE,
  TABLE_STYLE_STYLE_GROUP,
  TABLE_STYLE_TABS,
  TABLE_STYLE_TABLE_DIRECTION,
  tableStyleTab,
} from '../cad/table-style-layout.ts';
import type {
  TableStyleFormRow,
  TableStyleGroup,
  TableStylePendingRow,
  TableStyleRealRow,
  TableStyleTabId,
} from '../cad/table-style-layout.ts';
import type { CadTableStyleStatus } from '../cad/cad-status.ts';

export interface TableStyleModifyDialogProps {
  readonly style: CadTableStyleStatus;
  readonly draft: TableStyleDraft;
  readonly rowKey: TableRowKey;
  readonly linked: boolean;
  readonly textStyleOptions: readonly string[];
  readonly activeTab: TableStyleTabId;
  readonly disabled: boolean;
  readonly busy: boolean;
  readonly preview: React.ReactNode;
  readonly firstTabRef?: React.Ref<HTMLButtonElement>;
  readonly onTabChange: (tab: TableStyleTabId) => void;
  readonly onRowKeyChange: (kind: TableRowKey) => void;
  readonly onPatch: (next: Partial<TableStyleDraft>) => void;
  readonly onPatchRow: (kind: TableRowKey, next: Partial<TableRowDraft>) => void;
  readonly onSubmit: (event: React.FormEvent<HTMLFormElement>) => void;
}

export function TableStyleModifyDialog({
  style,
  draft,
  rowKey,
  linked,
  textStyleOptions,
  activeTab,
  disabled,
  busy,
  preview,
  firstTabRef,
  onTabChange,
  onRowKeyChange,
  onPatch,
  onPatchRow,
  onSubmit,
}: TableStyleModifyDialogProps) {
  const { t } = useI18n();
  const tab = tableStyleTab(activeTab);
  const activeRow = draft.rows[rowKey];

  function handleTabKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, index: number) {
    const last = TABLE_STYLE_TABS.length - 1;
    let next = index;
    if (event.key === 'ArrowRight' || event.key === 'ArrowDown') next = index === last ? 0 : index + 1;
    else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') next = index === 0 ? last : index - 1;
    else if (event.key === 'Home') next = 0;
    else if (event.key === 'End') next = last;
    else return;
    event.preventDefault();
    onTabChange(TABLE_STYLE_TABS[next].id);
    const tabs = event.currentTarget.parentElement?.querySelectorAll<HTMLButtonElement>('[role="tab"]');
    tabs?.[next]?.focus();
  }

  function renderRealRow(row: TableStyleRealRow) {
    if (row.scope === 'style') {
      if (row.field === 'titleShown' || row.field === 'headerShown') {
        const checked = row.field === 'titleShown' ? draft.titleShown : draft.headerShown;
        const id = row.field === 'titleShown' ? 'table-style-title-shown' : 'table-style-header-shown';
        return (
          <label key={row.id} className="table-style__check">
            <input
              id={id}
              type="checkbox"
              checked={checked}
              disabled={disabled}
              onChange={event => {
                if (row.field === 'titleShown') onPatch({ titleShown: event.target.checked });
                else onPatch({ headerShown: event.target.checked });
              }}
            />
            <span>{t(row.labelKey)}</span>
          </label>
        );
      }
      if (row.field === 'name' || row.field === 'description' || row.field === 'horizontalMargin' || row.field === 'verticalMargin') {
        const field = row.field;
        const value = field === 'name' ? draft.name
          : field === 'description' ? draft.description
            : field === 'horizontalMargin' ? draft.horizontalMargin : draft.verticalMargin;
        const id = field === 'name' ? 'table-style-name'
          : field === 'description' ? 'table-style-description'
            : field === 'horizontalMargin' ? 'table-style-margin-horizontal' : 'table-style-margin-vertical';
        const decimal = field === 'horizontalMargin' || field === 'verticalMargin';
        return (
          <label key={row.id} className="table-style__field">
            <span>{t(row.labelKey)}</span>
            <input
              id={id}
              type="text"
              inputMode={decimal ? 'decimal' : undefined}
              value={value}
              autoComplete="off"
              spellCheck={false}
              disabled={disabled}
              onChange={event => onPatch({ [field]: event.target.value })}
            />
            {row.noteKey ? <span className="table-style__mapnote">{t(row.noteKey)}</span> : null}
          </label>
        );
      }
      return null;
    }
    if (row.field === 'format') {
      const format = activeRow.format;
      const dataType = parseTableCellDataType(format.dataType);
      const unitType = parseTableUnitType(format.unitType);
      const unitOptions = dataType !== null ? allowedUnitsForDataType(dataType) : TABLE_CELL_UNIT_TYPES;
      return (
        <div key={row.id} className="table-style__field">
          <span>{t(row.labelKey)}</span>
          <div className="table-style__format">
            <select
              id="table-style-row-format-type"
              value={dataType ?? ''}
              disabled={disabled}
              aria-label={t('table_cell_format.field.data_type')}
              onChange={event => onPatchRow(rowKey, {
                format: tableCellFormatSetDataType(format, event.target.value as Parameters<typeof tableCellFormatSetDataType>[1]),
              })}
            >
              {dataType === null ? <option value="">{format.dataType}</option> : null}
              {TABLE_CELL_DATA_TYPES.map(type => (
                <option key={type} value={type}>{t(TABLE_CELL_DATA_TYPE_LABEL_KEYS[type])}</option>
              ))}
            </select>
            <select
              id="table-style-row-format-unit"
              value={unitType ?? ''}
              disabled={disabled || dataType === null}
              aria-label={t('table_cell_format.field.unit')}
              onChange={event => onPatchRow(rowKey, {
                format: tableCellFormatSetUnit(format, event.target.value as Parameters<typeof tableCellFormatSetUnit>[1]),
              })}
            >
              {unitType === null ? <option value="">{format.unitType}</option> : null}
              {unitOptions.map(unit => (
                <option key={unit} value={unit}>{t(TABLE_CELL_UNIT_LABEL_KEYS[unit])}</option>
              ))}
            </select>
            <input
              id="table-style-row-format-string"
              type="text"
              value={format.formatString}
              spellCheck={false}
              autoComplete="off"
              disabled={disabled}
              aria-label={t('table_cell_format.field.format')}
              placeholder={t('table_cell_format.format_placeholder')}
              onChange={event => onPatchRow(rowKey, {
                format: tableCellFormatSetFormatString(format, event.target.value),
              })}
            />
          </div>
        </div>
      );
    }
    if (row.field === 'alignment') {
      return (
        <label key={row.id} className="table-style__field">
          <span>{t(row.labelKey)}</span>
          <select
            id="table-style-row-align"
            value={activeRow.alignment}
            disabled={disabled}
            onChange={event => onPatchRow(rowKey, { alignment: event.target.value as TableRowDraft['alignment'] })}
          >
            {TABLE_ALIGNMENT_CODES.map(code => (
              <option key={code} value={code}>{code}</option>
            ))}
          </select>
          {row.noteKey ? <span className="table-style__mapnote">{t(row.noteKey)}</span> : null}
        </label>
      );
    }
    if (row.field === 'textStyleName') {
      const options = textStyleOptions.includes(activeRow.textStyleName)
        ? textStyleOptions
        : [activeRow.textStyleName, ...textStyleOptions];
      return (
        <label key={row.id} className="table-style__field">
          <span>{t(row.labelKey)}</span>
          <select
            id="table-style-row-textstyle"
            value={activeRow.textStyleName}
            disabled={disabled}
            onChange={event => onPatchRow(rowKey, { textStyleName: event.target.value })}
          >
            {options.length === 0 ? <option value="">—</option> : null}
            {options.map(name => (
              <option key={name} value={name}>{name}</option>
            ))}
          </select>
          {row.noteKey ? <span className="table-style__mapnote">{t(row.noteKey)}</span> : null}
        </label>
      );
    }
    if (row.field === 'fillColor' || row.field === 'textColor' || row.field === 'borderColor') {
      const field = row.field;
      const value = activeRow[field];
      const symbolic = field === 'fillColor' ? 'NONE' : 'BYLAYER';
      const inputId = field === 'fillColor' ? 'table-style-row-fill-color'
        : field === 'textColor' ? 'table-style-row-text-color' : 'table-style-row-border-color';
      const patchFor = (picked: string): Partial<TableRowDraft> => (
        field === 'fillColor' ? { fillColor: picked }
          : field === 'textColor' ? { textColor: picked }
            : { borderColor: picked }
      );
      return (
        <div key={row.id} className="table-style__field">
          <span>{t(row.labelKey)}</span>
          <div className="table-style__color">
            <ColorField
              value={value === 'MIXED' ? '' : value}
              label={t(row.labelKey)}
              symbols={[symbolic]}
              busy={disabled}
              onPick={picked => onPatchRow(rowKey, patchFor(picked))}
            />
            <span id={inputId} className="table-style__color-value">
              {value === 'MIXED' ? t('table_style.mixed') : value}
            </span>
          </div>
          {row.noteKey ? <span className="table-style__mapnote">{t(row.noteKey)}</span> : null}
        </div>
      );
    }
    if (row.field === 'lineweight') {
      const options: string[] = [];
      if (activeRow.lineweight === 'MIXED') options.push('MIXED');
      else if (!TABLE_LINEWEIGHT_OPTIONS.includes(activeRow.lineweight)) {
        options.push(activeRow.lineweight);
      }
      options.push('BYLAYER', ...TABLE_LINEWEIGHT_OPTIONS);
      return (
        <label key={row.id} className="table-style__field">
          <span>{t(row.labelKey)}</span>
          <select
            id="table-style-row-lineweight"
            value={activeRow.lineweight}
            disabled={disabled}
            onChange={event => onPatchRow(rowKey, { lineweight: event.target.value })}
          >
            {options.map(option => (
              <option key={option} value={option} disabled={option === 'MIXED'}>
                {option === 'MIXED' ? t('table_style.mixed') : option}
              </option>
            ))}
          </select>
          {row.noteKey ? <span className="table-style__mapnote">{t(row.noteKey)}</span> : null}
        </label>
      );
    }
    if (row.field === 'doubleLine') {
      return (
        <label key={row.id} className="table-style__check">
          <input
            id="table-style-row-double-line"
            type="checkbox"
            checked={tableRowDoubleLine(activeRow)}
            disabled={disabled}
            onChange={event => onPatchRow(rowKey, tableRowSetDoubleLine(activeRow, event.target.checked))}
          />
          <span>{t(row.labelKey)}</span>
        </label>
      );
    }
    if (row.field === 'doubleSpacing') {
      return (
        <label key={row.id} className="table-style__field">
          <span>{t(row.labelKey)}</span>
          <input
            id="table-style-row-border-spacing"
            type="text"
            inputMode="decimal"
            value={tableRowBorderSpacing(activeRow)}
            autoComplete="off"
            spellCheck={false}
            disabled={disabled}
            onChange={event => onPatchRow(rowKey, tableRowSetBorderSpacing(activeRow, event.target.value))}
          />
          {row.noteKey ? <span className="table-style__mapnote">{t(row.noteKey)}</span> : null}
        </label>
      );
    }
    return (
      <label key={row.id} className="table-style__field">
        <span>{t(row.labelKey)}</span>
        <input
          id="table-style-row-height"
          type="text"
          inputMode="decimal"
          value={activeRow.textHeight}
          autoComplete="off"
          spellCheck={false}
          disabled={disabled}
          onChange={event => onPatchRow(rowKey, { textHeight: event.target.value })}
        />
      </label>
    );
  }

  function renderPendingRow(row: TableStylePendingRow) {
    const pending = t(row.pendingKey);
    const reference = row.referenceKey !== undefined ? t(row.referenceKey) : (row.referenceValue ?? '');
    if (row.control === 'checkbox') {
      return (
        <label
          key={row.id}
          className="table-style__check table-style__pending"
          data-pending="true"
          title={pending}
        >
          <input
            type="checkbox"
            defaultChecked={row.referenceChecked === true}
            disabled
            data-pending="true"
          />
          <span>{t(row.labelKey)}</span>
        </label>
      );
    }
    if (row.control === 'button-icon') {
      return (
        <div
          key={row.id}
          className="table-style__pending-button"
          data-pending="true"
          title={pending}
        >
          <Button
            size="xs"
            disabled
            data-pending="true"
            title={pending}
            aria-label={t(row.labelKey)}
          >
            ...
          </Button>
        </div>
      );
    }
    if (row.control === 'select') {
      return (
        <label
          key={row.id}
          className="table-style__field table-style__pending"
          data-pending="true"
          title={pending}
        >
          <span>{t(row.labelKey)}</span>
          <select
            value={reference}
            disabled
            data-pending="true"
            title={pending}
            aria-label={t(row.labelKey)}
            onChange={() => undefined}
          >
            <option value={reference}>{reference}</option>
          </select>
        </label>
      );
    }
    return (
      <label
        key={row.id}
        className="table-style__field table-style__pending"
        data-pending="true"
        title={pending}
      >
        <span>{t(row.labelKey)}</span>
        <input
          type="text"
          value={reference}
          readOnly
          disabled
          data-pending="true"
          title={pending}
          aria-label={t(row.labelKey)}
        />
      </label>
    );
  }

  function renderRow(row: TableStyleFormRow) {
    return row.kind === 'real' ? renderRealRow(row) : renderPendingRow(row);
  }

  function renderGroup(groupSpec: TableStyleGroup) {
    return (
      <fieldset key={groupSpec.id} className="table-style__group">
        <legend>{t(groupSpec.titleKey)}</legend>
        <div className="table-style__group-rows">
          {groupSpec.rows.map(renderRow)}
        </div>
      </fieldset>
    );
  }

  return (
    <form
      id="table-style-modify-form"
      className="table-style__modify"
      onSubmit={onSubmit}
      aria-label={t('table_style.modify_title', { name: style.name })}
      aria-busy={busy || undefined}
    >
      <div className="table-style__modify-grid">
        <aside className="table-style__modify-left">
          <fieldset className="table-style__group" data-pending="true">
            <legend>{t(TABLE_STYLE_STARTING_TABLE.titleKey)}</legend>
            <div className="table-style__starting-row">
              <span>{t(TABLE_STYLE_STARTING_TABLE.labelKey)}</span>
              <span className="table-style__icon-actions">
                {TABLE_STYLE_STARTING_TABLE.actions.map(action => (
                  <IconButton
                    key={action.id}
                    icon={action.icon}
                    size="xs"
                    label={t(action.labelKey)}
                    disabled
                    data-pending="true"
                    title={t(TABLE_STYLE_STARTING_TABLE.pendingKey)}
                  />
                ))}
              </span>
            </div>
            <p className="table-style__pending-note" role="status" data-pending="true">
              {t(TABLE_STYLE_STARTING_TABLE.pendingKey)}
            </p>
          </fieldset>
          <fieldset className="table-style__group">
            <legend>{t(TABLE_STYLE_TABLE_DIRECTION.titleKey)}</legend>
            <label className="table-style__field">
              <span>{t(TABLE_STYLE_TABLE_DIRECTION.labelKey)}</span>
              <select
                id="table-style-direction"
                value={draft.direction}
                disabled={disabled}
                aria-label={t(TABLE_STYLE_TABLE_DIRECTION.labelKey)}
                onChange={event => onPatch({
                  direction: event.target.value === 'up' ? 'up' : 'down',
                })}
              >
                {TABLE_STYLE_TABLE_DIRECTION.options.map(option => (
                  <option key={option.value} value={option.value}>{t(option.labelKey)}</option>
                ))}
              </select>
            </label>
          </fieldset>
          <fieldset className="table-style__group">
            <legend>{t(TABLE_STYLE_STYLE_GROUP.titleKey)}</legend>
            <div className="table-style__group-rows">
              {TABLE_STYLE_STYLE_GROUP.rows.map(renderRealRow)}
            </div>
            <p className="table-style__mapnote">{t(TABLE_STYLE_STYLE_GROUP.noteKey)}</p>
          </fieldset>
          {preview}
        </aside>
        <div className="table-style__modify-right">
          <div
            className="table-style__cellstyles"
            data-pending="true"
            title={t(TABLE_STYLE_CELL_STYLES.pendingKey)}
          >
            <label
              className="table-style__field table-style__pending"
              data-pending="true"
              title={t(TABLE_STYLE_CELL_STYLES.pendingKey)}
            >
              <span>{t(TABLE_STYLE_CELL_STYLES.labelKey)}</span>
              <select
                value={t(TABLE_STYLE_CELL_STYLES.referenceKey)}
                disabled
                data-pending="true"
                title={t(TABLE_STYLE_CELL_STYLES.pendingKey)}
                aria-label={t(TABLE_STYLE_CELL_STYLES.labelKey)}
                onChange={() => undefined}
              >
                <option value={t(TABLE_STYLE_CELL_STYLES.referenceKey)}>
                  {t(TABLE_STYLE_CELL_STYLES.referenceKey)}
                </option>
              </select>
            </label>
            <span className="table-style__icon-actions">
              {TABLE_STYLE_CELL_STYLES.actions.map(action => (
                <IconButton
                  key={action.id}
                  icon={action.icon}
                  size="xs"
                  label={t(action.labelKey)}
                  disabled
                  data-pending="true"
                  title={t(TABLE_STYLE_CELL_STYLES.pendingKey)}
                />
              ))}
            </span>
          </div>
          <p className="table-style__pending-note" role="status" data-pending="true">
            {t(TABLE_STYLE_CELL_STYLES.pendingKey)}
          </p>
          <div className="table-style__rowset">
            <span className="table-style__rowset-label">{t('table_style.rows_section')}</span>
            <div
              className="table-style__tabs table-style__rowtabs"
              role="tablist"
              aria-label={t('table_style.rows_section')}
            >
              {TABLE_ROW_KEYS.map(kind => (
                <button
                  key={kind}
                  type="button"
                  role="tab"
                  aria-selected={kind === rowKey}
                  tabIndex={kind === rowKey ? 0 : -1}
                  data-table-row-tab={kind}
                  className={['table-style__tab', kind === rowKey ? 'is-selected' : ''].filter(Boolean).join(' ')}
                  disabled={busy}
                  onClick={() => onRowKeyChange(kind)}
                >
                  {t(`table_style.row.${kind}`)}
                </button>
              ))}
            </div>
          </div>
          <p className="table-style__mapnote">{t('table_style.rows_note')}</p>
          {linked ? <p className="table-style__linked">{t('table_style.row_linked')}</p> : null}
          <div
            className="table-style__tabs"
            role="tablist"
            aria-label={t('table_style.tabs_label')}
          >
            {TABLE_STYLE_TABS.map((spec, index) => {
              const selected = spec.id === tab.id;
              return (
                <button
                  key={spec.id}
                  ref={index === 0 ? firstTabRef : undefined}
                  type="button"
                  id={`table-style-tab-${spec.id}`}
                  className={['table-style__tab', selected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                  role="tab"
                  aria-selected={selected}
                  aria-controls={`table-style-tabpanel-${spec.id}`}
                  tabIndex={selected ? 0 : -1}
                  data-tab-id={spec.id}
                  onClick={() => onTabChange(spec.id)}
                  onKeyDown={event => handleTabKeyDown(event, index)}
                >
                  {t(spec.labelKey)}
                </button>
              );
            })}
          </div>
          <div
            id={`table-style-tabpanel-${tab.id}`}
            className="table-style__tabpanel"
            role="tabpanel"
            aria-labelledby={`table-style-tab-${tab.id}`}
          >
            {tab.groups.map(renderGroup)}
            {tab.showBorderButtons ? (
              <div className="table-style__border-wrap">
                <div
                  className="table-style__border-buttons"
                  role="group"
                  aria-label={t('table_style.borders')}
                >
                  {TABLE_STYLE_BORDER_BUTTONS.map(item => {
                    if (item.kind === 'pending') {
                      const pending = t(item.pendingKey ?? 'table_style.pending.field');
                      return (
                        <Button
                          key={item.id}
                          size="xs"
                          disabled
                          data-pending="true"
                          data-border-button={item.id}
                          title={pending}
                          aria-label={t(item.labelKey)}
                        >
                          {t(item.labelKey)}
                        </Button>
                      );
                    }
                    const pressed = tableBorderButtonPressed(activeRow, item.id);
                    return (
                      <Button
                        key={item.id}
                        size="xs"
                        disabled={disabled || busy}
                        data-border-button={item.id}
                        pressed={pressed}
                        aria-label={t(item.labelKey)}
                        onClick={() => onPatchRow(rowKey, tableBorderButtonPatch(activeRow, item.id))}
                      >
                        {t(item.labelKey)}
                      </Button>
                    );
                  })}
                </div>
                <p className="table-style__mapnote" role="status">
                  {t('table_style.border_hint')}
                </p>
                <p className="table-style__mapnote" role="status">
                  {t('table_style.boundary_note')}
                </p>
              </div>
            ) : null}
            {tab.showCellPreview ? (
              <section
                className="table-style__cell-preview"
                aria-label={t('table_style.cell_style_preview')}
              >
                <h4>{t('table_style.cell_style_preview')}</h4>
                <dl className="table-style__summary">
                  <div className="table-style__summary-row">
                    <dt>{t(`table_style.row.${rowKey}`)}</dt>
                    <dd>{activeRow.textHeight} / {activeRow.textStyleName} / {activeRow.alignment}</dd>
                  </div>
                </dl>
                <p className="table-style__pending-note" role="status" data-pending="true">
                  {t('table_style.cell_style_preview_note')}
                </p>
              </section>
            ) : null}
            <p className="table-style__pending-note" role="status" data-pending="true">
              {t(tab.pendingNoticeKey)}
            </p>
          </div>
        </div>
      </div>
    </form>
  );
}
