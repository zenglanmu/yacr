// Entity Info tray body in the reference default-tray shape: a bold summary,
// Info / Controls tabs, a left preview tile with the mapped official fields on
// the right, and the remaining real selection rows in a scrollable list.
//
// Every value comes from the host's validated selection block. Fields the host
// did not report render as empty disabled boxes with a neutral title; controls
// without a real command stay disabled instead of showing made-up values. The
// existing Properties action remains the one edit route.
import React, { useId, useRef, useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import type { IconName } from '../../icons.tsx';
import {
  ENTITY_INFO_TABS,
  entityInfoAttributes,
  entityInfoFieldTitleKey,
  entityInfoFields,
  entityInfoPreview,
  entityInfoSummary,
  entityInfoTabForKey,
  entityInfoTabLabelKey,
} from './entity-info.ts';
import type { EntityInfoTab } from './entity-info.ts';
import './concept-entity-info.css';

const EMPTY_VALUE = '\u2014';

// The four official Toggle glyphs are shown disabled until the host exposes
// real visibility / lock / shadow switches for the selection.
const TOGGLE_ICONS: readonly IconName[] = ['eye', 'lock', 'sun', 'view'];

export function EntityInfoPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const [tab, setTab] = useState<EntityInfoTab>('info');
  const baseId = useId();
  const tabRefs = useRef<Record<EntityInfoTab, HTMLButtonElement | null>>({ info: null, controls: null });
  const documentLabel = shell.status?.documentLabel ?? null;
  const selection = shell.status?.selection;

  if (documentLabel === null) {
    return <p className="concept-entityinfo__empty">{t('concept.entity_info.no_document')}</p>;
  }
  if (!selection || selection.empty) {
    return <p className="concept-entityinfo__empty">{t('concept.entity_info.empty')}</p>;
  }

  const fields = entityInfoFields(selection.rows);
  const attributes = entityInfoAttributes(t, selection.rows);
  const preview = entityInfoPreview(selection.rows);
  const summary = entityInfoSummary(selection);
  const subject = summary.subject
    ?? t(summary.count > 1 ? 'concept.entity_info.subject_entities' : 'concept.entity_info.subject_entity');
  const summaryText = t('concept.entity_info.summary', {
    subject,
    count: t('concept.entity_info.count', { count: summary.count }),
  });
  const hasRows = selection.rows.length > 0;

  const onTabKeyDown = (event: React.KeyboardEvent<HTMLButtonElement>) => {
    const next = entityInfoTabForKey(tab, event.key);
    if (next === null) return;
    event.preventDefault();
    setTab(next);
    tabRefs.current[next]?.focus();
  };

  return (
    <div className="concept-entityinfo">
      <p className="concept-entityinfo__summary">{summaryText}</p>
      <div className="concept-entityinfo__tabs" role="tablist" aria-label={t('concept.entity_info.tabs_label')}>
        {ENTITY_INFO_TABS.map(entry => {
          const selected = entry === tab;
          return (
            <button
              key={entry}
              ref={node => { tabRefs.current[entry] = node; }}
              type="button"
              role="tab"
              id={`${baseId}-tab-${entry}`}
              className="concept-entityinfo__tab"
              aria-selected={selected}
              aria-controls={`${baseId}-panel-${entry}`}
              tabIndex={selected ? 0 : -1}
              onClick={() => setTab(entry)}
              onKeyDown={onTabKeyDown}
            >
              <Icon name={entry === 'info' ? 'info' : 'properties'} size={14} />
              <span>{t(entityInfoTabLabelKey(entry))}</span>
            </button>
          );
        })}
      </div>
      {tab === 'info' ? (
        <div
          className="concept-entityinfo__panel"
          role="tabpanel"
          id={`${baseId}-panel-info`}
          aria-labelledby={`${baseId}-tab-info`}
        >
          {hasRows ? (
            <>
              <div className="concept-entityinfo__grid">
                <div
                  className="concept-entityinfo__preview"
                  aria-label={t('concept.entity_info.preview')}
                  title={preview.kind === 'color' ? preview.color ?? undefined : t('concept.entity_info.preview')}
                >
                  {preview.kind === 'color' ? (
                    <span className="concept-entityinfo__swatch" style={{ background: preview.color ?? undefined }} />
                  ) : (
                    <Icon name="view" size={26} />
                  )}
                </div>
                <div className="concept-entityinfo__fields">
                  {fields.map(field => {
                    const empty = field.state !== 'value';
                    const title = field.state === 'value'
                      ? field.value ?? undefined
                      : t(entityInfoFieldTitleKey(field.state) ?? 'concept.entity_info.unavailable');
                    return (
                      <label key={field.id} className="concept-entityinfo__row">
                        <span className="concept-entityinfo__label">{t(field.labelKey)}</span>
                        <input
                          type="text"
                          className={`concept-entityinfo__field${empty ? ' is-empty' : ''}`}
                          value={field.state === 'value' ? field.value ?? '' : EMPTY_VALUE}
                          readOnly
                          disabled
                          aria-disabled="true"
                          title={title}
                        />
                      </label>
                    );
                  })}
                  <div className="concept-entityinfo__row">
                    <span className="concept-entityinfo__label">{t('concept.entity_info.field_toggles')}</span>
                    <span className="concept-entityinfo__toggles" title={t('concept.entity_info.control_unavailable')}>
                      {TOGGLE_ICONS.map(name => (
                        <button
                          key={name}
                          type="button"
                          className="concept-entityinfo__toggle"
                          disabled
                          aria-disabled="true"
                          aria-label={t('concept.entity_info.control_unavailable')}
                          title={t('concept.entity_info.control_unavailable')}
                        >
                          <Icon name={name} size={14} />
                        </button>
                      ))}
                    </span>
                  </div>
                </div>
              </div>
              {attributes.length > 0 ? (
                <>
                  <h3 className="concept-entityinfo__section">{t('concept.entity_info.more_attributes')}</h3>
                  <ul className="concept-entityinfo__list">
                    {attributes.map(attribute => {
                      const empty = attribute.value === null;
                      const title = empty
                        ? t(attribute.mixed ? 'concept.entity_info.mixed' : 'concept.entity_info.unavailable')
                        : attribute.value ?? undefined;
                      return (
                        <li key={attribute.key} className="concept-entityinfo__row">
                          <span className="concept-entityinfo__label" title={attribute.label}>{attribute.label}</span>
                          <span className={`concept-entityinfo__value${empty ? ' is-empty' : ''}`} title={title}>
                            {attribute.value ?? EMPTY_VALUE}
                          </span>
                        </li>
                      );
                    })}
                  </ul>
                </>
              ) : null}
            </>
          ) : (
            <p className="concept-entityinfo__empty">{t('concept.entity_info.no_rows')}</p>
          )}
        </div>
      ) : (
        <div
          className="concept-entityinfo__panel"
          role="tabpanel"
          id={`${baseId}-panel-controls`}
          aria-labelledby={`${baseId}-tab-controls`}
        >
          <p className="concept-entityinfo__empty">{t('concept.entity_info.controls_empty')}</p>
        </div>
      )}
      <button
        type="button"
        className="concept-panel__action concept-entityinfo__open"
        onClick={() => shell.runAction('properties')}
      >
        {t('concept.entity_info.open')}
      </button>
    </div>
  );
}
