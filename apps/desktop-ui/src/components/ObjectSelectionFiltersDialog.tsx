// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Object Selection Filters: AutoCAD's filter-by-property dialog (bare `FILTER`).
//
// Layout follows the AutoCAD 2024 Object Selection Filters dialog: the filter
// list at the top, the left `Select Filter` group (Filter Property List,
// expression/display field, X / Y / Z coordinate parameters, Add to List,
// Substitute, Add Selected Object), the right Edit Item / Delete / Clear List
// row and the `Named Filters` group (Current, Save As..., Delete Current Filter
// List), with Apply / Cancel / Help at the bottom.
//
// The builder is real: the 10 official property rows map to the host's 10
// canonical `SelectionProperty` words, the comparison dropdown is the host's
// closed operator set (`parse_selection_operator`), and the list builds one
// top-level AND / OR / XOR expression (`parse_filter_request`). `Apply`
// submits the generated `FILTER <expr>` line through the one command funnel
// (`shell.submitCommand`), so host admission, the selection write and every
// named refusal stay the host's. The live list is dialog-local state; the
// unnamed working list is never stored in a file.
//
// Still disabled pending placeholders (never fabricated): named filters
// (`filter.nfl` is host file I/O, refused as `filter.named_unsupported`), the
// nested Begin/End logical-operator rows (the builder emits one top-level
// group), X / Y / Z coordinate parameters (the host FILTER grammar has no
// coordinate predicates), `Select...` (no host value enumeration),
// `Add Selected Object` and `Help`.
//
// Portalled to `document.body` like the other dialogs so a palette's
// transform/overflow cannot clip the modal; focus starts on Cancel and returns
// to the opener on close.
import React, { useCallback, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import { DOCUMENT_SCOPED_COMMANDS } from '../commands/gating.ts';
import { BUSY_KEY, NO_DOCUMENT_KEY, unavailableReasonKey } from '../commands/commands.ts';
import {
  SELECTION_FILTER_AXIS_HINT_KEY,
  SELECTION_FILTER_AXIS_OPERATOR,
  SELECTION_FILTER_AXIS_ROWS,
  SELECTION_FILTER_APPLY_HINT_KEY,
  SELECTION_FILTER_BUILDER_HINT_KEY,
  SELECTION_FILTER_COMPARATORS,
  SELECTION_FILTER_CURRENT_NONE_KEY,
  SELECTION_FILTER_DEFAULT_LOGIC,
  SELECTION_FILTER_DEFAULT_OPERATOR,
  SELECTION_FILTER_DEFAULT_PROPERTY,
  SELECTION_FILTER_EXPRESSION_HINT_KEY,
  SELECTION_FILTER_EXPRESSION_SAMPLE,
  SELECTION_FILTER_HELP_PENDING_KEY,
  SELECTION_FILTER_LIST_EMPTY_KEY,
  SELECTION_FILTER_LOADING_KEY,
  SELECTION_FILTER_LOGIC_HINT_KEY,
  SELECTION_FILTER_LOGIC_LABEL_KEY,
  SELECTION_FILTER_LOGIC_OPTIONS,
  SELECTION_FILTER_NAME_MAX,
  SELECTION_FILTER_NAMED_HINT_KEY,
  SELECTION_FILTER_NO_DOCUMENT_KEY,
  SELECTION_FILTER_OPERATORS,
  SELECTION_FILTER_OPERATOR_LABEL_KEY,
  SELECTION_FILTER_PENDING_HINT_KEY,
  SELECTION_FILTER_PENDING_NOTE_KEY,
  SELECTION_FILTER_PROPERTIES,
  SELECTION_FILTER_SAVE_AS_PLACEHOLDER_KEY,
  SELECTION_FILTER_SELECT_ITEM_HINT_KEY,
  SELECTION_FILTER_SUBMIT_FAILED_KEY,
  SELECTION_FILTER_VALUE_HINT_KEY,
  SELECTION_FILTER_VALUE_LABEL_KEY,
  SELECTION_FILTER_VALUE_PLACEHOLDER_KEY,
  addSelectionFilterTerm,
  clearSelectionFilterTerms,
  deleteSelectionFilterTerm,
  selectionFilterButtonState,
  selectionFilterButtonStates,
  selectionFilterDialogModel,
  selectionFilterExpression,
  selectionFilterLogicForCount,
  selectionFilterSelectionAfterDelete,
  selectionFilterTerm,
  selectionFilterTermAt,
  selectionFilterTermError,
  selectionFilterTermText,
  substituteSelectionFilterTerm,
} from '../cad/selection-filter-dialog.ts';
import type {
  SelectionFilterButtonId,
  SelectionFilterLogic,
  SelectionFilterTerm,
} from '../cad/selection-filter-dialog.ts';
import './object-selection-filters.css';

export interface ObjectSelectionFiltersDialogProps {
  readonly onClose: () => void;
}

export function ObjectSelectionFiltersDialog({ onClose }: ObjectSelectionFiltersDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const cancelRef = useRef<HTMLButtonElement | null>(null);
  const propertyRefs = useRef<Array<HTMLButtonElement | null>>([]);
  const filterItemRefs = useRef<Array<HTMLButtonElement | null>>([]);

  const [terms, setTerms] = useState<readonly SelectionFilterTerm[]>(() => clearSelectionFilterTerms());
  const [selectedIndex, setSelectedIndex] = useState<number | null>(null);
  const [property, setProperty] = useState<string>(SELECTION_FILTER_DEFAULT_PROPERTY);
  const [operator, setOperator] = useState<string>(SELECTION_FILTER_DEFAULT_OPERATOR);
  const [value, setValue] = useState('');
  const [logic, setLogic] = useState<SelectionFilterLogic>(SELECTION_FILTER_DEFAULT_LOGIC);
  const [busy, setBusy] = useState(false);
  const [submitError, setSubmitError] = useState<string | null>(null);

  const model = useMemo(
    () => selectionFilterDialogModel(shell.status),
    [shell.status?.documentLabel, shell.status?.loading],
  );

  const requestClose = useCallback(() => {
    if (busy) return;
    onClose();
  }, [busy, onClose]);

  // Modal mechanics shared with the other dialogs: focus Cancel on open, keep
  // Tab inside the card, let Escape request a close (blocked while submitting)
  // and return focus to the opener on unmount.
  useConfirmDialogFocus({ dialog: dialogRef, initial: cancelRef }, requestClose);

  const pendingTitle = t(SELECTION_FILTER_PENDING_HINT_KEY);
  const busyTitle = busy ? t(BUSY_KEY) : undefined;
  const wildcard = operator === '*';
  const draftErrorKey = selectionFilterTermError({ property, operator, value });
  const draftTerm = draftErrorKey === null ? selectionFilterTerm({ property, operator, value }) : null;
  const expression = selectionFilterExpression(terms, logic);
  const selectedTerm = selectionFilterTermAt(terms, selectedIndex);
  const buttons = selectionFilterButtonStates({
    hasDocument: model.hasDocument,
    termValid: draftTerm !== null,
    selectedIndex,
    terms,
    logic,
  });
  const button = (id: SelectionFilterButtonId) => selectionFilterButtonState(buttons, id);
  const label = (id: SelectionFilterButtonId) => t(button(id).labelKey);
  const pendingTitleFor = (id: SelectionFilterButtonId): string | undefined =>
    button(id).pending ? pendingTitle : undefined;

  // The local refusal when the host funnel would not admit the generated line
  // (no drawing, busy host, unknown router command). Never submitted silently.
  const refusal = useMemo(() => {
    const command = expression.command;
    if (command === null) return null;
    if (shell.canCommand(command)) return null;
    if (DOCUMENT_SCOPED_COMMANDS.includes('FILTER') && shell.status && !shell.loading && !model.hasDocument) {
      return t(NO_DOCUMENT_KEY, { command: t('draw.kind.filter') });
    }
    return t(unavailableReasonKey('FILTER', { status: shell.status, pending: shell.pending }), {
      command: t('draw.kind.filter'),
    });
  }, [expression.command, shell, t, model.hasDocument]);

  const draftError = draftErrorKey === null ? null : t(draftErrorKey);
  const localDraftError = draftErrorKey === 'selection_filter.error.quote' ? draftError : null;
  const footerHint = submitError
    ?? refusal
    ?? (expression.errorKey === null ? t(SELECTION_FILTER_APPLY_HINT_KEY) : t(expression.errorKey));

  function addToList() {
    const term = draftTerm;
    if (term === null) return;
    const next = addSelectionFilterTerm(terms, term);
    setTerms(next);
    setSelectedIndex(next.length - 1);
    setLogic(current => selectionFilterLogicForCount(current, next.length));
    setSubmitError(null);
  }

  function substituteSelected() {
    const term = draftTerm;
    if (term === null || selectedIndex === null) return;
    setTerms(substituteSelectionFilterTerm(terms, selectedIndex, term));
    setSubmitError(null);
  }

  function editSelected() {
    const term = selectedTerm;
    if (term === null) return;
    setProperty(term.property);
    setOperator(term.operator);
    setValue(term.operator === '*' ? '' : term.value);
    setSubmitError(null);
  }

  function deleteSelected() {
    if (selectedIndex === null) return;
    const next = deleteSelectionFilterTerm(terms, selectedIndex);
    setTerms(next);
    setSelectedIndex(selectionFilterSelectionAfterDelete(selectedIndex, selectedIndex, next.length));
    setLogic(current => selectionFilterLogicForCount(current, next.length));
    setSubmitError(null);
  }

  function clearList() {
    setTerms(clearSelectionFilterTerms());
    setSelectedIndex(null);
    setLogic('AND');
    setSubmitError(null);
  }

  function changeProperty(next: string) {
    setProperty(next);
    setSubmitError(null);
  }

  function changeOperator(next: string) {
    setOperator(next);
    setSubmitError(null);
  }

  function changeValue(next: string) {
    setValue(next);
    setSubmitError(null);
  }

  // Single-select listboxes move both selection and focus with the arrow keys
  // (the same pattern Quick Select uses); Tab otherwise lands on one option.
  function onPropertyKeyDown(
    event: React.KeyboardEvent<HTMLButtonElement>,
    command: string,
  ) {
    if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return;
    const index = SELECTION_FILTER_PROPERTIES.findIndex(row => row.command === command);
    if (index < 0) return;
    const count = SELECTION_FILTER_PROPERTIES.length;
    const next = event.key === 'ArrowDown' ? (index + 1) % count
      : event.key === 'ArrowUp' ? (index - 1 + count) % count
        : event.key === 'Home' ? 0 : count - 1;
    const row = SELECTION_FILTER_PROPERTIES[next];
    if (row === undefined) return;
    event.preventDefault();
    changeProperty(row.command);
    propertyRefs.current[next]?.focus({ preventScroll: true });
  }

  function onFilterItemKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, index: number) {
    if (terms.length === 0) return;
    if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return;
    const count = terms.length;
    const next = event.key === 'ArrowDown' ? (index + 1) % count
      : event.key === 'ArrowUp' ? (index - 1 + count) % count
        : event.key === 'Home' ? 0 : count - 1;
    event.preventDefault();
    setSelectedIndex(next);
    setSubmitError(null);
    filterItemRefs.current[next]?.focus({ preventScroll: true });
  }

  async function applyFilter() {
    const command = expression.command;
    if (!model.hasDocument || command === null || refusal !== null || busy) return;
    setBusy(true);
    setSubmitError(null);
    try {
      await shell.submitCommand(command);
      onClose();
    } catch (error) {
      setSubmitError(t(SELECTION_FILTER_SUBMIT_FAILED_KEY, {
        reason: error instanceof Error ? error.message : String(error ?? ''),
      }));
    } finally {
      setBusy(false);
    }
  }

  return createPortal(
    <div
      className="selection-filter__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}
    >
      <div
        ref={dialogRef}
        className="selection-filter"
        role="dialog"
        aria-modal="true"
        aria-labelledby="selection-filter-heading"
        aria-describedby="selection-filter-pending-note"
        aria-busy={busy}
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
            title={busy ? t(BUSY_KEY) : t('dialog.options.close')}
            disabled={busy}
            onClick={requestClose}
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
            >
              {terms.length === 0 ? (
                <p className="selection-filter__list-empty" role="presentation">
                  {t(SELECTION_FILTER_LIST_EMPTY_KEY)}
                </p>
              ) : (
                terms.map((term, index) => (
                  <button
                    key={`${index}-${term.property}-${term.operator}-${term.value}`}
                    type="button"
                    role="option"
                    aria-selected={selectedIndex === index}
                    tabIndex={selectedIndex === index || (selectedIndex === null && index === 0) ? 0 : -1}
                    ref={element => { filterItemRefs.current[index] = element; }}
                    className="selection-filter__list-item"
                    title={selectionFilterTermText(term)}
                    onClick={() => { setSelectedIndex(index); setSubmitError(null); }}
                    onKeyDown={event => onFilterItemKeyDown(event, index)}
                  >
                    <span className="selection-filter__list-index">{index + 1}.</span>
                    <span className="selection-filter__list-term">{selectionFilterTermText(term)}</span>
                  </button>
                ))
              )}
            </div>
            <div className="selection-filter__logic-row">
              <label className="selection-filter__label" htmlFor="selection-filter-logic">
                {t(SELECTION_FILTER_LOGIC_LABEL_KEY)}
              </label>
              <select
                id="selection-filter-logic"
                className="selection-filter__control selection-filter__logic-select"
                value={logic}
                disabled={terms.length < 2 || busy}
                aria-describedby="selection-filter-logic-hint"
                onChange={event => { setLogic(event.target.value as SelectionFilterLogic); setSubmitError(null); }}
              >
                {SELECTION_FILTER_LOGIC_OPTIONS.map(row => (
                  <option key={row.id} value={row.id} disabled={row.id === 'XOR' && terms.length !== 2}>
                    {t(row.labelKey)}
                  </option>
                ))}
              </select>
              <p id="selection-filter-logic-hint" className="selection-filter__hint">
                {t(SELECTION_FILTER_LOGIC_HINT_KEY)}
              </p>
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
                aria-describedby="selection-filter-builder-hint"
              >
                <div className="selection-filter__property-heading" role="presentation">
                  {t('selection_filter.properties_heading')}
                </div>
                {SELECTION_FILTER_PROPERTIES.map((row, index) => (
                  <button
                    key={row.id}
                    type="button"
                    role="option"
                    aria-selected={property === row.command}
                    tabIndex={property === row.command ? 0 : -1}
                    ref={element => { propertyRefs.current[index] = element; }}
                    className={[
                      'selection-filter__option',
                      property === row.command ? 'is-selected' : '',
                    ].filter(Boolean).join(' ')}
                    disabled={busy}
                    title={t(row.labelKey)}
                    onClick={() => changeProperty(row.command)}
                    onKeyDown={event => onPropertyKeyDown(event, row.command)}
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
                  value={expression.command ?? ''}
                  placeholder={SELECTION_FILTER_EXPRESSION_SAMPLE}
                  rows={2}
                  readOnly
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
                  value={property}
                  disabled={busy}
                  aria-label={t('selection_filter.property_list')}
                  onChange={event => changeProperty(event.target.value)}
                >
                  {SELECTION_FILTER_PROPERTIES.map(row => (
                    <option key={row.id} value={row.command}>{t(row.labelKey)}</option>
                  ))}
                </select>
                <Button disabled data-pending="true" title={pendingTitleFor('select')}>
                  {label('select')}
                </Button>
              </div>
              <div className="selection-filter__condition-row">
                <div className="selection-filter__field">
                  <label
                    className="selection-filter__label"
                    htmlFor="selection-filter-operator-select"
                  >
                    {t(SELECTION_FILTER_OPERATOR_LABEL_KEY)}
                  </label>
                  <select
                    id="selection-filter-operator-select"
                    className="selection-filter__control"
                    value={operator}
                    disabled={busy}
                    onChange={event => changeOperator(event.target.value)}
                  >
                    {SELECTION_FILTER_COMPARATORS.map(row => (
                      <option key={row.id} value={row.token}>{t(row.labelKey)}</option>
                    ))}
                  </select>
                </div>
                <div className="selection-filter__field">
                  <label className="selection-filter__label" htmlFor="selection-filter-value">
                    {t(SELECTION_FILTER_VALUE_LABEL_KEY)}
                  </label>
                  <input
                    id="selection-filter-value"
                    className="selection-filter__control"
                    type="text"
                    value={wildcard ? '*' : value}
                    placeholder={wildcard ? '*' : t(SELECTION_FILTER_VALUE_PLACEHOLDER_KEY)}
                    autoComplete="off"
                    spellCheck={false}
                    disabled={busy || wildcard}
                    aria-invalid={localDraftError !== null ? true : undefined}
                    aria-describedby="selection-filter-value-hint"
                    onChange={event => changeValue(event.target.value)}
                  />
                </div>
              </div>
              {localDraftError !== null ? (
                <p id="selection-filter-value-hint" className="selection-filter__error" role="alert">
                  {localDraftError}
                </p>
              ) : (
                <p id="selection-filter-value-hint" className="selection-filter__hint">
                  {t(SELECTION_FILTER_VALUE_HINT_KEY)}
                </p>
              )}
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
                <Button
                  disabled={!button('add_to_list').enabled || busy}
                  title={button('add_to_list').enabled ? undefined : (draftError ?? pendingTitleFor('add_to_list'))}
                  onClick={addToList}
                >
                  {label('add_to_list')}
                </Button>
                <Button
                  disabled={!button('substitute').enabled || busy}
                  title={button('substitute').enabled
                    ? undefined
                    : (selectedTerm === null ? t(SELECTION_FILTER_SELECT_ITEM_HINT_KEY) : (draftError ?? pendingTitleFor('substitute')))}
                  onClick={substituteSelected}
                >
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
                <Button
                  disabled={!button('edit_item').enabled || busy}
                  title={button('edit_item').enabled ? undefined : t(SELECTION_FILTER_SELECT_ITEM_HINT_KEY)}
                  onClick={editSelected}
                >
                  {label('edit_item')}
                </Button>
                <Button
                  disabled={!button('delete').enabled || busy}
                  title={button('delete').enabled ? undefined : t(SELECTION_FILTER_SELECT_ITEM_HINT_KEY)}
                  onClick={deleteSelected}
                >
                  {label('delete')}
                </Button>
                <Button
                  disabled={!button('clear_list').enabled || busy}
                  title={button('clear_list').enabled ? undefined : t(SELECTION_FILTER_LIST_EMPTY_KEY)}
                  onClick={clearList}
                >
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
          {submitError !== null ? (
            <p className="selection-filter__error" role="alert">{submitError}</p>
          ) : null}
        </div>
        <footer className="selection-filter__footer">
          <span id="selection-filter-apply-hint" className="selection-filter__footer-hint">
            {footerHint}
          </span>
          <Button
            variant="solid"
            icon="check"
            iconSize={14}
            disabled={!button('apply').enabled || refusal !== null || busy}
            title={busy ? busyTitle : (button('apply').enabled && refusal === null ? undefined : footerHint)}
            aria-busy={busy || undefined}
            aria-describedby="selection-filter-apply-hint"
            onClick={() => { void applyFilter(); }}
          >
            {label('apply')}
          </Button>
          <Button ref={cancelRef} disabled={busy} title={busyTitle} onClick={requestClose}>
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
