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
import React, { useEffect, useId, useRef, useState, useSyncExternalStore } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import type { IconName } from '../../icons.tsx';
import { invoke } from '../../host/invoke.ts';
import { createLayersStore } from '../../layers/layers.ts';
import type { LayersStore } from '../../layers/layers.ts';
import {
  ENTITY_INFO_TABS,
  ENTITY_INFO_TAG_CONFIRM_MS,
  ENTITY_INFO_TAG_CONFIRM_POLLS,
  entityInfoAttributes,
  entityInfoFieldTitleKey,
  entityInfoFields,
  entityInfoPreview,
  entityInfoSummary,
  entityInfoTabForKey,
  entityInfoTabLabelKey,
  entityInfoTagErrorReason,
  entityInfoTagFailureText,
  entityInfoTagField,
  entityInfoTagMessageKey,
  entityInfoTagSettlement,
  entityInfoTagStatusError,
} from './entity-info.ts';
import type {
  EntityInfoAttribute,
  EntityInfoTagFailure,
  EntityInfoTagWrite,
  EntityInfoTab,
} from './entity-info.ts';
import {
  ENTITY_INFO_ATTR_CONFIRM_MS,
  ENTITY_INFO_ATTR_CONFIRM_POLLS,
  entityInfoAttributeCommit,
  entityInfoAttributeFailureText,
  entityInfoAttributeField,
  entityInfoAttributeSettlement,
} from './entity-info-attributes.ts';
import type {
  EntityInfoAttributeFailure,
  EntityInfoAttributeWrite,
} from './entity-info-attributes.ts';
import './concept-entity-info.css';

const EMPTY_VALUE = '\u2014';

// The four official Toggle glyphs are shown disabled until the host exposes
// real visibility / lock / shadow switches for the selection.
const TOGGLE_ICONS: readonly IconName[] = ['eye', 'lock', 'sun', 'view'];

let entityInfoLayers: LayersStore | null = null;

/** The Entity Info panel's own host-backed layer store (separate from Tags). */
export function entityInfoLayersStore(): LayersStore {
  if (entityInfoLayers === null) entityInfoLayers = createLayersStore(invoke);
  return entityInfoLayers;
}

function tagWriteKey(write: EntityInfoTagWrite | null): string | null {
  if (write === null) return null;
  return `${write.documentLabel ?? ''}\u0000${write.selectionKey ?? ''}\u0000${write.target}`;
}

function attrWriteKey(write: EntityInfoAttributeWrite | null): string | null {
  if (write === null) return null;
  return [
    write.documentLabel ?? '',
    write.selectionKey ?? '',
    write.key,
    write.target,
  ].join('\u0000');
}

export function EntityInfoPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const [tab, setTab] = useState<EntityInfoTab>('info');
  const baseId = useId();
  const tabRefs = useRef<Record<EntityInfoTab, HTMLButtonElement | null>>({ info: null, controls: null });
  const store = entityInfoLayersStore();
  const layersState = useSyncExternalStore(store.subscribe, store.getState);
  const [tagWrite, setTagWrite] = useState<EntityInfoTagWrite | null>(null);
  const [tagFailure, setTagFailure] = useState<EntityInfoTagFailure | null>(null);
  const [attrWrite, setAttrWrite] = useState<EntityInfoAttributeWrite | null>(null);
  const [attrFailure, setAttrFailure] = useState<EntityInfoAttributeFailure | null>(null);
  const [drafts, setDrafts] = useState<Record<string, string>>({});
  const documentLabel = shell.status?.documentLabel ?? null;
  const selection = shell.status?.selection;
  const selectionKey = typeof shell.status?.selectionKey === 'string' ? shell.status.selectionKey : null;
  const identityRef = useRef({ documentLabel, selectionKey });
  const tagWriteRef = useRef<EntityInfoTagWrite | null>(null);
  const attrWriteRef = useRef<EntityInfoAttributeWrite | null>(null);
  const identityKey = `${documentLabel ?? ''}\u0000${selectionKey ?? ''}`;
  identityRef.current = { documentLabel, selectionKey };
  tagWriteRef.current = tagWrite;
  attrWriteRef.current = attrWrite;
  const activeTagWriteKey = tagWriteKey(tagWrite);
  const activeAttrWriteKey = attrWriteKey(attrWrite);

  useEffect(() => {
    if (documentLabel !== null) void store.load();
  }, [store, documentLabel]);

  useEffect(() => {
    if (tagWrite === null) return;
    const settlement = entityInfoTagSettlement(
      tagWrite,
      {
        documentLabel,
        selectionKey,
        rows: selection?.rows ?? [],
        error: shell.status?.error ?? null,
      },
      ENTITY_INFO_TAG_CONFIRM_POLLS,
    );
    if (settlement.kind === 'waiting') {
      setTagWrite({ ...tagWrite, polls: tagWrite.polls + 1 });
      return;
    }
    setTagWrite(null);
    if (settlement.kind === 'confirmed') setTagFailure(null);
    else if (settlement.kind === 'refused') setTagFailure({ kind: 'host', reason: settlement.reason });
    else if (settlement.kind === 'unconfirmed') setTagFailure({ kind: 'unconfirmed', reason: null });
  }, [shell.status]);

  useEffect(() => {
    if (activeTagWriteKey === null) return;
    const timer = setTimeout(() => {
      const current = tagWriteRef.current;
      if (current === null || tagWriteKey(current) !== activeTagWriteKey) return;
      setTagWrite(null);
      setTagFailure({ kind: 'unconfirmed', reason: null });
    }, ENTITY_INFO_TAG_CONFIRM_MS);
    return () => { clearTimeout(timer); };
  }, [activeTagWriteKey]);

  // A different selection or document abandons any queued attribute write and
  // its draft: nothing from the previous target may settle against the new one.
  useEffect(() => {
    setAttrWrite(null);
    setAttrFailure(null);
    setDrafts({});
  }, [identityKey]);

  useEffect(() => {
    if (attrWrite === null) return;
    const settlement = entityInfoAttributeSettlement(
      attrWrite,
      {
        documentLabel,
        selectionKey,
        rows: selection?.rows ?? [],
        error: shell.status?.error ?? null,
      },
      ENTITY_INFO_ATTR_CONFIRM_POLLS,
    );
    if (settlement.kind === 'waiting') {
      setAttrWrite({ ...attrWrite, polls: attrWrite.polls + 1 });
      return;
    }
    setAttrWrite(null);
    if (settlement.kind === 'confirmed') {
      setAttrFailure(null);
      setDrafts(previous => {
        if (!(attrWrite.key in previous)) return previous;
        const next = { ...previous };
        delete next[attrWrite.key];
        return next;
      });
    } else if (settlement.kind === 'refused') {
      setAttrFailure({
        kind: 'host',
        key: attrWrite.key,
        reason: settlement.reason,
        target: attrWrite.target,
      });
    } else if (settlement.kind === 'unconfirmed') {
      setAttrFailure({
        kind: 'unconfirmed',
        key: attrWrite.key,
        reason: null,
        target: attrWrite.target,
      });
    } else {
      setAttrFailure(null);
      setDrafts({});
    }
  }, [shell.status]);

  useEffect(() => {
    if (activeAttrWriteKey === null) return;
    const timer = setTimeout(() => {
      const current = attrWriteRef.current;
      if (current === null || attrWriteKey(current) !== activeAttrWriteKey) return;
      setAttrWrite(null);
      setAttrFailure({
        kind: 'unconfirmed',
        key: current.key,
        reason: null,
        target: current.target,
      });
    }, ENTITY_INFO_ATTR_CONFIRM_MS);
    return () => { clearTimeout(timer); };
  }, [activeAttrWriteKey]);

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

  const tag = entityInfoTagField(selection.rows, layersState);
  const tagBusy = tagWrite !== null;
  const tagReason = tag.readError ?? '';
  const localizeTag = (key: string | null): string | null => {
    if (key === null) return null;
    return key === 'concept.entity_info.tag_read_failed'
      ? t(key, { reason: tagReason })
      : t(key);
  };
  const tagTitle = tagBusy
    ? t('concept.entity_info.tag_busy')
    : tag.editable
      ? tag.display ?? undefined
      : localizeTag(tag.titleKey) ?? tag.display ?? undefined;
  const tagMessage = tag.readError !== null
    ? t('concept.entity_info.tag_read_failed', { reason: tag.readError })
    : localizeTag(entityInfoTagMessageKey(tag.status));
  const tagFailureMessage = entityInfoTagFailureText(t, tagFailure);
  const tagSwatch = tag.choices.find(option => option.name === tag.current)?.color ?? null;

  const scheduleTagWrite = async (name: string) => {
    if (documentLabel === null || tagWrite !== null || !tag.editable) return;
    if (name === '' || name === tag.current) return;
    const started = { documentLabel, selectionKey };
    const errorAtStart = entityInfoTagStatusError(shell.status?.error ?? null);
    setTagFailure(null);
    setTagWrite({ target: name, documentLabel, selectionKey, errorAtStart, polls: 0 });
    let result: { readonly kind?: unknown; readonly code?: unknown } | null = null;
    try {
      result = (await shell.applySelectedProperty('layer', name)) as {
        readonly kind?: unknown;
        readonly code?: unknown;
      };
    } catch (error) {
      result = { kind: 'refused', code: entityInfoTagErrorReason(error) };
    }
    const identity = identityRef.current;
    if (identity.documentLabel !== started.documentLabel || identity.selectionKey !== started.selectionKey) return;
    if (result?.kind === 'accepted') return;
    const reason = result?.kind === 'refused' && typeof result.code === 'string' && result.code.trim() !== ''
      ? result.code.trim()
      : 'property.write_failed';
    setTagWrite(null);
    setTagFailure({ kind: 'host', reason });
  };

  const clearDraft = (key: string) => {
    setDrafts(previous => {
      if (!(key in previous)) return previous;
      const next = { ...previous };
      delete next[key];
      return next;
    });
  };

  const changeDraft = (key: string, value: string) => {
    setDrafts(previous => ({ ...previous, [key]: value }));
    setAttrFailure(previous => (previous !== null && previous.key === key ? null : previous));
  };

  const resetDraft = (key: string) => {
    clearDraft(key);
    setAttrFailure(previous => (previous !== null && previous.key === key ? null : previous));
  };

  // One attribute write at a time, queued through the existing selected-property
  // channel. The draft is never written into the host value: the row below
  // keeps showing the host's value until the host echoes the target.
  const submitAttribute = async (key: string, draft: string) => {
    if (documentLabel === null || attrWriteRef.current !== null) return;
    const attribute = attributes.find(entry => entry.key === key);
    if (attribute === undefined) return;
    const field = entityInfoAttributeField(attribute);
    const commit = entityInfoAttributeCommit(field, draft);
    if (commit.kind === 'skip') {
      if (commit.reason === 'unchanged') {
        clearDraft(key);
        setAttrFailure(previous => (previous !== null && previous.key === key ? null : previous));
      }
      return;
    }
    if (commit.kind === 'invalid') {
      setAttrFailure({ kind: 'invalid', key, reason: commit.code, target: draft });
      return;
    }
    const started = { documentLabel, selectionKey };
    const errorAtStart = entityInfoTagStatusError(shell.status?.error ?? null);
    const write: EntityInfoAttributeWrite = {
      key,
      target: commit.value,
      documentLabel,
      selectionKey,
      errorAtStart,
      polls: 0,
    };
    setAttrFailure(null);
    attrWriteRef.current = write;
    setAttrWrite(write);
    let result: { readonly kind?: unknown; readonly code?: unknown } | null = null;
    try {
      result = (await shell.applySelectedProperty(key, commit.value)) as {
        readonly kind?: unknown;
        readonly code?: unknown;
      };
    } catch (error) {
      result = { kind: 'refused', code: entityInfoTagErrorReason(error) };
    }
    const identity = identityRef.current;
    if (identity.documentLabel !== started.documentLabel || identity.selectionKey !== started.selectionKey) return;
    if (result?.kind === 'accepted') return;
    const reason = result?.kind === 'refused' && typeof result.code === 'string' && result.code.trim() !== ''
      ? result.code.trim()
      : 'property.write_failed';
    attrWriteRef.current = null;
    setAttrWrite(null);
    setAttrFailure({ kind: 'host', key, reason, target: commit.value });
  };

  const commitAttributeOnBlur = (attribute: EntityInfoAttribute, draft: string) => {
    if (attrWriteRef.current !== null) return;
    if (attrFailure !== null && attrFailure.key === attribute.key && attrFailure.target === draft) return;
    const field = entityInfoAttributeField(attribute);
    if (!field.editable || field.value === null) return;
    if (draft === field.value) {
      clearDraft(attribute.key);
      return;
    }
    void submitAttribute(attribute.key, draft);
  };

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
                    if (field.id === 'tag') {
                      const tagDisabled = !tag.editable || tagBusy;
                      return (
                        <div key={field.id} className="concept-entityinfo__tag-field">
                          <label className="concept-entityinfo__row">
                            <span className="concept-entityinfo__label">{t(field.labelKey)}</span>
                            <span className="concept-entityinfo__tag-control">
                              {tagSwatch !== null ? (
                                <span
                                  className="concept-entityinfo__tag-swatch"
                                  style={{ background: tagSwatch }}
                                  title={tagSwatch}
                                  aria-hidden="true"
                                />
                              ) : null}
                              <select
                                id={`${baseId}-tag`}
                                className={`concept-entityinfo__field concept-entityinfo__tag${tag.current === null ? ' is-empty' : ''}`}
                                value={tag.current ?? ''}
                                disabled={tagDisabled}
                                aria-disabled={tagDisabled ? 'true' : undefined}
                                aria-busy={tagBusy ? 'true' : undefined}
                                aria-label={t(field.labelKey)}
                                title={tagTitle}
                                onChange={event => { void scheduleTagWrite(event.currentTarget.value); }}
                              >
                                {tag.current === null ? <option value="">{EMPTY_VALUE}</option> : null}
                                {tag.choices.map(option => (
                                  <option key={option.name} value={option.name}>{option.name}</option>
                                ))}
                              </select>
                            </span>
                          </label>
                          {tagMessage !== null ? (
                            <p className="concept-entityinfo__tag-message">
                              {tagMessage}
                              {tag.readError !== null || tag.status === 'read_failed' || tag.status === 'waiting' ? (
                                <button
                                  type="button"
                                  className="concept-entityinfo__tag-retry"
                                  onClick={() => { void store.load(); }}
                                >
                                  {t('concept.entity_info.tag_retry')}
                                </button>
                              ) : null}
                            </p>
                          ) : null}
                          {tagFailureMessage !== null ? (
                            <p
                              className="concept-entityinfo__tag-message is-error"
                              role="alert"
                              title={tagFailure?.reason ?? undefined}
                            >
                              {tagFailureMessage}
                            </p>
                          ) : null}
                        </div>
                      );
                    }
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
                      const field = entityInfoAttributeField(attribute);
                      if (field.editable && field.value !== null) {
                        const busy = attrWrite !== null;
                        const rowBusy = attrWrite?.key === attribute.key;
                        const draft = drafts[attribute.key] ?? field.value;
                        const failure = attrFailure !== null && attrFailure.key === attribute.key
                          ? attrFailure
                          : null;
                        const failureText = entityInfoAttributeFailureText(t, failure);
                        const title = busy
                          ? t('concept.entity_info.attr_busy')
                          : failure?.reason ?? field.value;
                        const inputId = `${baseId}-attr-${attribute.key}`;
                        return (
                          <li key={attribute.key} className="concept-entityinfo__attr-field">
                            <div className="concept-entityinfo__row">
                              <label
                                className="concept-entityinfo__label"
                                htmlFor={inputId}
                                title={attribute.label}
                              >
                                {attribute.label}
                              </label>
                              {field.control === 'select' ? (
                                <select
                                  id={inputId}
                                  className="concept-entityinfo__field concept-entityinfo__attr-input"
                                  value={field.value}
                                  disabled={busy}
                                  aria-disabled={busy ? 'true' : undefined}
                                  aria-busy={rowBusy ? 'true' : undefined}
                                  aria-label={attribute.label}
                                  title={title}
                                  onChange={event => {
                                    void submitAttribute(attribute.key, event.currentTarget.value);
                                  }}
                                >
                                  {field.choices.map(choice => (
                                    <option key={choice} value={choice}>{choice}</option>
                                  ))}
                                </select>
                              ) : (
                                <input
                                  id={inputId}
                                  type="text"
                                  className="concept-entityinfo__field concept-entityinfo__attr-input"
                                  value={draft}
                                  disabled={busy}
                                  aria-disabled={busy ? 'true' : undefined}
                                  aria-busy={rowBusy ? 'true' : undefined}
                                  aria-label={attribute.label}
                                  title={title}
                                  spellCheck={false}
                                  autoComplete="off"
                                  onChange={event => {
                                    changeDraft(attribute.key, event.currentTarget.value);
                                  }}
                                  onBlur={event => {
                                    commitAttributeOnBlur(attribute, event.currentTarget.value);
                                  }}
                                  onKeyDown={event => {
                                    if (event.key === 'Enter') {
                                      event.preventDefault();
                                      void submitAttribute(attribute.key, event.currentTarget.value);
                                    } else if (event.key === 'Escape') {
                                      event.preventDefault();
                                      resetDraft(attribute.key);
                                    }
                                  }}
                                />
                              )}
                            </div>
                            {failureText !== null ? (
                              <p
                                className="concept-entityinfo__attr-message is-error"
                                role="alert"
                                title={failure?.reason ?? undefined}
                              >
                                {failureText}
                                {failure?.kind === 'unconfirmed' ? (
                                  <button
                                    type="button"
                                    className="concept-entityinfo__attr-retry"
                                    onClick={() => {
                                      void submitAttribute(attribute.key, failure.target ?? draft);
                                    }}
                                  >
                                    {t('concept.entity_info.attr_retry')}
                                  </button>
                                ) : null}
                              </p>
                            ) : null}
                          </li>
                        );
                      }
                      const empty = attribute.value === null;
                      const title = field.titleKey !== null
                        ? t(field.titleKey)
                        : empty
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
