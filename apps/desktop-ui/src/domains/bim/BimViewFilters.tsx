// The BIM view filters panel.
//
// The host owns the document's view-filter store and every refusal. The filter
// list is the host's shell.status.viewFilters projection and the applied
// filters are shell.status.activeViewFilters; this panel keeps no local copy
// and never paints an optimistic list, selection or applied marker. Pressing a
// row fills the name field; the four buttons build
// `VIEWFILTER ADD|APPLY|DELETE|CLEAR` through `./view-filters-model.ts` and
// dispatch on the shell's one command funnel. The optional parameter/value
// pair adds `PARAM <parameter> <value>` to ADD when both are filled. The next
// status push is the real list and the real applied set. While the host is
// loading or has no document open, the list area says so through the shared
// existing state copy and the four command buttons stay disabled.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import {
  normalizedActiveViewFilters,
  normalizedViewFilterName,
  normalizedViewFilterParameter,
  normalizedViewFilterValue,
  viewFilterAddCommand,
  viewFilterCategoryError,
  viewFilterClearCommand,
  viewFilterHasParamToken,
  viewFilterInputError,
  viewFilterIsActive,
  viewFilterNameError,
  viewFilterNameCommand,
} from './view-filters-model.ts';
import './view-filters.css';

export function BimViewFiltersBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [name, setName] = useState('');
  const [category, setCategory] = useState('');
  const [parameter, setParameter] = useState('');
  const [value, setValue] = useState('');
  const rawFilters = shell.status?.viewFilters;
  const filters = Array.isArray(rawFilters)
    ? rawFilters.filter((entry): entry is string => typeof entry === 'string' && entry.trim() !== '')
    : [];
  const activeFilters = normalizedActiveViewFilters(shell.status?.activeViewFilters);
  const loading = shell.status?.loading === true;
  const hasDocument = typeof shell.status?.documentLabel === 'string'
    && shell.status.documentLabel.length > 0
    && !loading;
  const normalizedName = normalizedViewFilterName(name);
  const addCommand = viewFilterAddCommand(name, category, parameter, value);
  const applyCommand = viewFilterNameCommand('APPLY', name);
  const deleteCommand = viewFilterNameCommand('DELETE', name);
  const clearCommand = viewFilterClearCommand();
  const error = viewFilterInputError(name, category, parameter, value);
  const dirty = name !== '' || category !== '' || parameter !== '' || value !== '';
  const nameInvalid = viewFilterNameError(name) !== null
    || viewFilterHasParamToken(name);
  const categoryInvalid = viewFilterCategoryError(category) !== null
    || viewFilterHasParamToken(category);
  const parameterInvalid = parameter.trim() !== ''
    && (normalizedViewFilterParameter(parameter) === null
      || value.trim() === ''
      || viewFilterHasParamToken(parameter));
  const valueInvalid = value.trim() !== ''
    && (normalizedViewFilterValue(value) === null
      || parameter.trim() === ''
      || viewFilterHasParamToken(value));
  const blockedKey = loading ? 'field.loading' : 'bim.dock.browser.no_document';

  return (
    <div className="bim-viewfilters">
      <p className="concept-panel__hint">{t('bim.viewfilters.hint')}</p>
      <div className="bim-viewfilters__fields">
        <label className="bim-viewfilters__field">
          <span>{t('bim.viewfilters.name')}</span>
          <input
            className="bim-viewfilters__name"
            type="text"
            value={name}
            title={t('bim.viewfilters.name')}
            aria-label={t('bim.viewfilters.name')}
            aria-invalid={dirty && nameInvalid ? true : undefined}
            onChange={event => setName(event.currentTarget.value)}
          />
        </label>
        <label className="bim-viewfilters__field">
          <span>{t('bim.viewfilters.category')}</span>
          <input
            className="bim-viewfilters__category"
            type="text"
            value={category}
            placeholder="*"
            title={t('bim.viewfilters.category')}
            aria-label={t('bim.viewfilters.category')}
            aria-invalid={dirty && categoryInvalid ? true : undefined}
            onChange={event => setCategory(event.currentTarget.value)}
          />
        </label>
      </div>
      <div className="bim-viewfilters__fields bim-viewfilters__params">
        <label className="bim-viewfilters__field">
          <span>{t('bim.viewfilters.parameter')}</span>
          <input
            className="bim-viewfilters__parameter"
            type="text"
            value={parameter}
            title={t('bim.viewfilters.parameter')}
            aria-label={t('bim.viewfilters.parameter')}
            aria-invalid={parameterInvalid ? true : undefined}
            onChange={event => setParameter(event.currentTarget.value)}
          />
        </label>
        <label className="bim-viewfilters__field">
          <span>{t('bim.viewfilters.value')}</span>
          <input
            className="bim-viewfilters__value"
            type="text"
            value={value}
            title={t('bim.viewfilters.value')}
            aria-label={t('bim.viewfilters.value')}
            aria-invalid={valueInvalid ? true : undefined}
            onChange={event => setValue(event.currentTarget.value)}
          />
        </label>
      </div>
      <div className="bim-viewfilters__list-wrap">
        {!hasDocument ? (
          <p className="concept-panel__hint bim-viewfilters__empty" role="status">
            {t(blockedKey)}
          </p>
        ) : filters.length === 0 ? (
          <p className="concept-panel__hint bim-viewfilters__empty" role="status">
            {t('bim.viewfilters.empty')}
          </p>
        ) : (
          <ul className="bim-viewfilters__list">
            {filters.map((filter, index) => {
              const applied = viewFilterIsActive(filter, activeFilters);
              return (
                <li
                  className={applied ? 'bim-viewfilters__item is-active' : 'bim-viewfilters__item'}
                  data-applied={applied ? 'true' : undefined}
                  key={`${filter}:${index}`}
                >
                  <button
                    type="button"
                    className="bim-viewfilters__pick"
                    title={filter}
                    aria-pressed={normalizedName === filter}
                    aria-current={applied ? 'true' : undefined}
                    onClick={() => setName(filter)}
                  >
                    {filter}
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </div>
      <div className="bim-viewfilters__actions">
        <button
          type="button"
          className="concept-panel__action bim-viewfilters__add"
          title={!hasDocument
            ? t(blockedKey)
            : addCommand === null ? t('bim.viewfilters.invalid') : t('bim.viewfilters.add')}
          disabled={!hasDocument || addCommand === null}
          onClick={() => {
            if (addCommand !== null) shell.runCommand(addCommand);
          }}
        >
          {t('bim.viewfilters.add')}
        </button>
        <button
          type="button"
          className="concept-panel__action bim-viewfilters__apply"
          title={!hasDocument
            ? t(blockedKey)
            : applyCommand === null ? t('bim.viewfilters.invalid') : t('bim.viewfilters.apply')}
          disabled={!hasDocument || applyCommand === null}
          onClick={() => {
            if (applyCommand !== null) shell.runCommand(applyCommand);
          }}
        >
          {t('bim.viewfilters.apply')}
        </button>
        <button
          type="button"
          className="concept-panel__action bim-viewfilters__delete"
          title={!hasDocument
            ? t(blockedKey)
            : deleteCommand === null ? t('bim.viewfilters.invalid') : t('bim.viewfilters.delete')}
          disabled={!hasDocument || deleteCommand === null}
          onClick={() => {
            if (deleteCommand !== null) shell.runCommand(deleteCommand);
          }}
        >
          {t('bim.viewfilters.delete')}
        </button>
        <button
          type="button"
          className="concept-panel__action bim-viewfilters__clear"
          title={!hasDocument ? t(blockedKey) : t('bim.viewfilters.clear')}
          disabled={!hasDocument}
          onClick={() => {
            if (hasDocument) shell.runCommand(clearCommand);
          }}
        >
          {t('bim.viewfilters.clear')}
        </button>
      </div>
      {error !== null && dirty ? (
        <p className="concept-panel__hint bim-viewfilters__error" role="alert">{t(error)}</p>
      ) : null}
    </div>
  );
}
