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
// status push is the real list and the real applied set.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import {
  normalizedActiveViewFilters,
  normalizedViewFilterName,
  viewFilterAddCommand,
  viewFilterClearCommand,
  viewFilterInputError,
  viewFilterIsActive,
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
  const normalizedName = normalizedViewFilterName(name);
  const addCommand = viewFilterAddCommand(name, category, parameter, value);
  const applyCommand = viewFilterNameCommand('APPLY', name);
  const deleteCommand = viewFilterNameCommand('DELETE', name);
  const clearCommand = viewFilterClearCommand();
  const error = viewFilterInputError(name, category, parameter, value);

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
            aria-label={t('bim.viewfilters.name')}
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
            aria-label={t('bim.viewfilters.category')}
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
            aria-label={t('bim.viewfilters.parameter')}
            onChange={event => setParameter(event.currentTarget.value)}
          />
        </label>
        <label className="bim-viewfilters__field">
          <span>{t('bim.viewfilters.value')}</span>
          <input
            className="bim-viewfilters__value"
            type="text"
            value={value}
            aria-label={t('bim.viewfilters.value')}
            onChange={event => setValue(event.currentTarget.value)}
          />
        </label>
      </div>
      <div className="bim-viewfilters__list-wrap">
        {filters.length === 0 ? (
          <p className="concept-panel__hint bim-viewfilters__empty">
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
          disabled={addCommand === null}
          onClick={() => {
            if (addCommand !== null) shell.runCommand(addCommand);
          }}
        >
          {t('bim.viewfilters.add')}
        </button>
        <button
          type="button"
          className="concept-panel__action bim-viewfilters__apply"
          disabled={applyCommand === null}
          onClick={() => {
            if (applyCommand !== null) shell.runCommand(applyCommand);
          }}
        >
          {t('bim.viewfilters.apply')}
        </button>
        <button
          type="button"
          className="concept-panel__action bim-viewfilters__delete"
          disabled={deleteCommand === null}
          onClick={() => {
            if (deleteCommand !== null) shell.runCommand(deleteCommand);
          }}
        >
          {t('bim.viewfilters.delete')}
        </button>
        <button
          type="button"
          className="concept-panel__action bim-viewfilters__clear"
          onClick={() => shell.runCommand(clearCommand)}
        >
          {t('bim.viewfilters.clear')}
        </button>
      </div>
      {error === null ? null : (
        <p className="concept-panel__hint bim-viewfilters__error" role="alert">{t(error)}</p>
      )}
    </div>
  );
}
