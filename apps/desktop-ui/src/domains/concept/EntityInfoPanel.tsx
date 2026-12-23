// Entity Info tray body in the reference default-tray shape: a bold summary,
// Info / Controls tabs, a left preview tile with the mapped official fields on
// the right, and the remaining real selection rows in a scrollable list.
//
// Every value comes from the host's validated selection block. The Tag field is
// a real editor: its choice list is the host's layer table (read through this
// panel's own layers store), its current value is the selection's `layer` row,
// and a pick queues the existing selection-property write with the bare layer
// name. Other official fields stay read-only placeholders when the host does
// not deliver a writable row; controls without a real command stay disabled.
// The four display attributes in "Other Attributes" (color, linetype,
// lineweight, transparency) use the same property write: their editor shows a
// real option picker only for the host row's own list and settles against the
// host's echoed row, never against an optimistic value.
import { useId } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { invoke } from '../../host/invoke.ts';
import { createLayersStore } from '../../layers/layers.ts';
import type { LayersStore } from '../../layers/layers.ts';
import {
  ENTITY_INFO_TABS,
  entityInfoTabLabelKey,
} from './entity-info.ts';
import { EntityInfoAttributes } from './EntityInfoControls.tsx';
import {
  EntityInfoFieldValue,
  EntityInfoTagField,
  EntityInfoToggles,
} from './EntityInfoFields.tsx';
import { useEntityInfoData } from './useEntityInfoData.ts';
import './concept-entity-info.css';

let entityInfoLayers: LayersStore | null = null;

/** The Entity Info panel's own host-backed layer store (separate from Tags). */
export function entityInfoLayersStore(): LayersStore {
  if (entityInfoLayers === null) entityInfoLayers = createLayersStore(invoke);
  return entityInfoLayers;
}

export function EntityInfoPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const baseId = useId();
  const store = entityInfoLayersStore();
  const {
    tab,
    setTab,
    tabRefs,
    documentLabel,
    selection,
    fields,
    attributes,
    preview,
    summaryText,
    hasRows,
    tag,
    tagWrite,
    tagFailure,
    attrWrite,
    attrFailure,
    drafts,
    scheduleTagWrite,
    submitAttribute,
    changeDraft,
    commitAttributeOnBlur,
    resetDraft,
    onTabKeyDown,
  } = useEntityInfoData({ t, shell, store });

  if (documentLabel === null) {
    return <p className="concept-entityinfo__empty">{t('concept.entity_info.no_document')}</p>;
  }
  if (!selection || selection.empty) {
    return <p className="concept-entityinfo__empty">{t('concept.entity_info.empty')}</p>;
  }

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
                  {fields.map(field => (
                    field.id === 'tag' ? (
                      <EntityInfoTagField
                        key={field.id}
                        baseId={baseId}
                        field={field}
                        tag={tag}
                        tagBusy={tagWrite !== null}
                        tagFailure={tagFailure}
                        onTagChange={name => { void scheduleTagWrite(name); }}
                        onRetry={() => { void store.load(); }}
                      />
                    ) : (
                      <EntityInfoFieldValue key={field.id} field={field} />
                    )
                  ))}
                  <EntityInfoToggles />
                </div>
              </div>
              {attributes.length > 0 ? (
                <EntityInfoAttributes
                  attributes={attributes}
                  baseId={baseId}
                  attrWrite={attrWrite}
                  attrFailure={attrFailure}
                  drafts={drafts}
                  onSubmit={submitAttribute}
                  onChange={changeDraft}
                  onBlur={commitAttributeOnBlur}
                  onReset={resetDraft}
                />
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
