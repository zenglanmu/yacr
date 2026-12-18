// Object Selection Filters: AutoCAD's filter-by-property dialog (bare `FILTER`).
//
// Layout follows the AutoCAD 2024 Object Selection Filters dialog: the filter
// list at the top, the left `Select Filter` group (Filter Property List,
// expression/display field, X / Y / Z coordinate parameters, Add to List,
// Substitute, Add Selected Object), the right Edit Item / Delete / Clear List
// row and the `Named Filters` group (Current, Save As..., Delete Current Filter
// List), with Apply / Cancel / Help at the bottom.
//
// This host has no dialog-style filter builder and no named-filter (filter.nfl)
// store, and the Rust command refuses named filters (`filter.named_unsupported`).
// Every builder and named-filter control is therefore a disabled placeholder
// (`disabled` + `data-pending="true"`) with a pending title, and Apply is never
// enabled: the dialog never fabricates a filter or a selection. The real entry
// point stays the command line — `FILTER <expr>` with the host's structured
// AND/OR/XOR/NOT grammar. Cancel (and the header close, Escape or a backdrop
// press) closes the dialog.
//
// Portalled to `document.body` like the other dialogs so a palette's
// transform/overflow cannot clip the modal; focus starts on Cancel (Apply is
// disabled) and returns to the opener on close.
import React, { useMemo, useRef } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import {
  SELECTION_FILTER_AXIS_HINT_KEY,
  SELECTION_FILTER_AXIS_OPERATOR,
  SELECTION_FILTER_AXIS_ROWS,
  SELECTION_FILTER_APPLY_HINT_KEY,
  SELECTION_FILTER_BUILDER_HINT_KEY,
  SELECTION_FILTER_CURRENT_NONE_KEY,
  SELECTION_FILTER_EXPRESSION_HINT_KEY,
  SELECTION_FILTER_EXPRESSION_SAMPLE,
  SELECTION_FILTER_HELP_PENDING_KEY,
  SELECTION_FILTER_LIST_EMPTY_KEY,
  SELECTION_FILTER_LOADING_KEY,
  SELECTION_FILTER_NAME_MAX,
  SELECTION_FILTER_NAMED_HINT_KEY,
  SELECTION_FILTER_NO_DOCUMENT_KEY,
  SELECTION_FILTER_OPERATORS,
  SELECTION_FILTER_PENDING_HINT_KEY,
  SELECTION_FILTER_PENDING_NOTE_KEY,
  SELECTION_FILTER_PROPERTIES,
  SELECTION_FILTER_SAVE_AS_PLACEHOLDER_KEY,
  selectionFilterButton,
  selectionFilterDialogModel,
} from '../cad/selection-filter-dialog.ts';
import type { SelectionFilterButtonId } from '../cad/selection-filter-dialog.ts';
import './object-selection-filters.css';

export interface ObjectSelectionFiltersDialogProps {
  readonly onClose: () => void;
}

export function ObjectSelectionFiltersDialog({ onClose }: ObjectSelectionFiltersDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const cancelRef = useRef<HTMLButtonElement | null>(null);
  // The dialog needs no document to open; the model only states whether a ready
  // drawing exists (for the notice) and pins `applyEnabled` to `false`.
  const model = useMemo(
    () => selectionFilterDialogModel(shell.status),
    [shell.status?.documentLabel, shell.status?.loading],
  );

  // Modal mechanics shared with the other dialogs: focus Cancel on open (Apply
  // is disabled), keep Tab inside the card, Escape closes and focus returns to
  // the opener.
  useConfirmDialogFocus({ dialog: dialogRef, initial: cancelRef }, onClose);

  const pendingTitle = t(SELECTION_FILTER_PENDING_HINT_KEY);
  const label = (id: SelectionFilterButtonId) => t(selectionFilterButton(id).labelKey);
  const pendingTitleFor = (id: SelectionFilterButtonId): string | undefined =>
    selectionFilterButton(id).pending ? pendingTitle : undefined;

  return createPortal(
    <div
      className="selection-filter__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="selection-filter"
        role="dialog"
        aria-modal="true"
        aria-labelledby="selection-filter-heading"
        data-testid="selection-filter-dialog"
        tabIndex={-1}
      >
        <header className="selection-filter__head">
          <h2 id="selection-filter-heading">
            <Icon name="filter" size={15} />
            {t('selection_filter.title')}
          </h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('dialog.options.close')}
            onClick={onClose}
          />
        </header>
        <div className="selection-filter__body">
          <p id="selection-filter-pending-note" className="selection-filter__pending" role="note">
            {t(SELECTION_FILTER_PENDING_NOTE_KEY)}
          </p>
          {!model.hasDocument ? (
            <p className="selection-filter__notice" role="status">
              {model.loading ? t(SELECTION_FILTER_LOADING_KEY) : t(SELECTION_FILTER_NO_DOCUMENT_KEY)}
            </p>
          ) : null}

          <section
            className="selection-filter__filter-list"
            aria-labelledby="selection-filter-list-heading"
          >
            <h3 id="selection-filter-list-heading" className="selection-filter__section-title">
              {t('selection_filter.list.label')}
            </h3>
            <div
              id="selection-filter-list"
              className="selection-filter__list"
              role="listbox"
              aria-labelledby="selection-filter-list-heading"
              aria-disabled="true"
              data-pending="true"
            >
              <p className="selection-filter__list-empty">{t(SELECTION_FILTER_LIST_EMPTY_KEY)}</p>
            </div>
          </section>

          <div className="selection-filter__columns">
            <fieldset className="selection-filter__group selection-filter__group--select">
              <legend className="selection-filter__group-title">
                {t('selection_filter.group.select')}
              </legend>
              <p id="selection-filter-builder-hint" className="selection-filter__hint">
                {t(SELECTION_FILTER_BUILDER_HINT_KEY)}
              </p>
              <span id="selection-filter-property-label" className="selection-filter__label">
                {t('selection_filter.property_list')}
              </span>
              <div
                className="selection-filter__properties"
                role="listbox"
                aria-labelledby="selection-filter-property-label"
                aria-disabled="true"
                aria-describedby="selection-filter-builder-hint"
                data-pending="true"
              >
                <div className="selection-filter__property-heading" role="presentation">
                  {t('selection_filter.properties_heading')}
                </div>
                {SELECTION_FILTER_PROPERTIES.map(row => (
                  <button
                    key={row.id}
                    type="button"
                    role="option"
                    aria-selected={false}
                    className="selection-filter__option"
                    disabled
                    data-pending="true"
                    title={pendingTitle}
                  >
                    {t(row.labelKey)}
                  </button>
                ))}
                <div className="selection-filter__property-heading" role="presentation">
                  {t('selection_filter.operators_heading')}
                </div>
                {SELECTION_FILTER_OPERATORS.map(row => (
                  <button
                    key={row.id}
                    type="button"
                    role="option"
                    aria-selected={false}
                    className="selection-filter__option"
                    disabled
                    data-pending="true"
                    title={pendingTitle}
                  >
                    {t(row.labelKey)}
                  </button>
                ))}
              </div>
              <div className="selection-filter__expression">
                <label className="selection-filter__label" htmlFor="selection-filter-expression">
                  {t('selection_filter.expression_label')}
                </label>
                <textarea
                  id="selection-filter-expression"
                  className="selection-filter__control selection-filter__expression-field"
                  value={SELECTION_FILTER_EXPRESSION_SAMPLE}
                  rows={2}
                  readOnly
                  disabled
                  data-pending="true"
                  title={pendingTitle}
                  aria-describedby="selection-filter-expression-hint"
                  spellCheck={false}
                />
                <p id="selection-filter-expression-hint" className="selection-filter__hint">
                  {t(SELECTION_FILTER_EXPRESSION_HINT_KEY)}
                </p>
              </div>
              <div className="selection-filter__select-row">
                <select
                  id="selection-filter-property-select"
                  className="selection-filter__control"
                  defaultValue=""
                  disabled
                  data-pending="true"
                  title={pendingTitle}
                  aria-label={t('selection_filter.property_list')}
                >
                  <option value="">{t('selection_filter.property_list')}</option>
                </select>
                <Button disabled data-pending="true" title={pendingTitleFor('select')}>
                  {label('select')}
                </Button>
              </div>
              {SELECTION_FILTER_AXIS_ROWS.map(row => (
                <div key={row.id} className="selection-filter__axis">
                  <label
                    className="selection-filter__axis-label"
                    htmlFor={`selection-filter-axis-${row.id}`}
                  >
                    {t(row.labelKey)}
                  </label>
                  <select
                    className="selection-filter__control selection-filter__axis-op"
                    defaultValue={SELECTION_FILTER_AXIS_OPERATOR}
                    disabled
                    data-pending="true"
                    title={pendingTitle}
                    aria-label={`${t(row.labelKey)} ${SELECTION_FILTER_AXIS_OPERATOR}`}
                  >
                    <option value={SELECTION_FILTER_AXIS_OPERATOR}>
                      {SELECTION_FILTER_AXIS_OPERATOR}
                    </option>
                  </select>
                  <input
                    id={`selection-filter-axis-${row.id}`}
                    className="selection-filter__control selection-filter__axis-value"
                    type="text"
                    defaultValue=""
                    disabled
                    data-pending="true"
                    title={pendingTitle}
                  />
                </div>
              ))}
              <p className="selection-filter__hint">{t(SELECTION_FILTER_AXIS_HINT_KEY)}</p>
              <div className="selection-filter__actions">
                <Button disabled data-pending="true" title={pendingTitleFor('add_to_list')}>
                  {label('add_to_list')}
                </Button>
                <Button disabled data-pending="true" title={pendingTitleFor('substitute')}>
                  {label('substitute')}
                </Button>
              </div>
              <Button
                className="selection-filter__wide"
                disabled
                data-pending="true"
                title={pendingTitleFor('add_selected_object')}
              >
                {label('add_selected_object')}
              </Button>
            </fieldset>

            <div className="selection-filter__management">
              <div className="selection-filter__list-actions">
                <Button disabled data-pending="true" title={pendingTitleFor('edit_item')}>
                  {label('edit_item')}
                </Button>
                <Button disabled data-pending="true" title={pendingTitleFor('delete')}>
                  {label('delete')}
                </Button>
                <Button disabled data-pending="true" title={pendingTitleFor('clear_list')}>
                  {label('clear_list')}
                </Button>
              </div>
              <fieldset className="selection-filter__group selection-filter__group--named">
                <legend className="selection-filter__group-title">
                  {t('selection_filter.group.named')}
                </legend>
                <p id="selection-filter-named-hint" className="selection-filter__hint">
                  {t(SELECTION_FILTER_NAMED_HINT_KEY)}
                </p>
                <div className="selection-filter__named-row">
                  <label className="selection-filter__label" htmlFor="selection-filter-current">
                    {t('selection_filter.current')}
                  </label>
                  <select
                    id="selection-filter-current"
                    className="selection-filter__control"
                    defaultValue=""
                    disabled
                    data-pending="true"
                    title={pendingTitle}
                    aria-describedby="selection-filter-named-hint"
                  >
                    <option value="">{t(SELECTION_FILTER_CURRENT_NONE_KEY)}</option>
                  </select>
                </div>
                <div className="selection-filter__named-row">
                  <label className="selection-filter__label" htmlFor="selection-filter-save-as">
                    {t('selection_filter.save_as')}
                  </label>
                  <input
                    id="selection-filter-save-as"
                    className="selection-filter__control"
                    type="text"
                    defaultValue=""
                    maxLength={SELECTION_FILTER_NAME_MAX}
                    placeholder={t(SELECTION_FILTER_SAVE_AS_PLACEHOLDER_KEY)}
                    disabled
                    data-pending="true"
                    title={pendingTitle}
                    aria-describedby="selection-filter-named-hint"
                  />
                </div>
                <Button
                  className="selection-filter__wide"
                  disabled
                  data-pending="true"
                  title={pendingTitleFor('delete_current_filter_list')}
                >
                  {label('delete_current_filter_list')}
                </Button>
              </fieldset>
            </div>
          </div>
        </div>
        <footer className="selection-filter__footer">
          <span id="selection-filter-apply-hint" className="selection-filter__footer-hint">
            {t(SELECTION_FILTER_APPLY_HINT_KEY)}
          </span>
          <Button
            variant="solid"
            icon="check"
            iconSize={14}
            disabled
            data-pending="true"
            title={`${pendingTitle} ${t(SELECTION_FILTER_APPLY_HINT_KEY)}`}
            aria-describedby="selection-filter-apply-hint"
          >
            {label('apply')}
          </Button>
          <Button ref={cancelRef} onClick={onClose}>
            {label('cancel')}
          </Button>
          <Button
            disabled
            data-pending="true"
            title={t(SELECTION_FILTER_HELP_PENDING_KEY)}
            aria-describedby="selection-filter-help-hint"
          >
            {label('help')}
          </Button>
          <span id="selection-filter-help-hint" className="sr-only">
            {t(SELECTION_FILTER_HELP_PENDING_KEY)}
          </span>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
