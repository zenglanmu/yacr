// The Entity Info panel's read state, layer-table store subscription, queued
// tag and attribute writes, settlement effects, identity reset, tab keyboard
// state and derived rows, split out of `EntityInfoPanel.tsx`.
//
// This hook owns the six panel state slots, the four refs, the six effects and
// the one layer-store read. The panel keeps the module-level layers store
// factory, the `useId` base id, the empty-state branches, the JSX and the
// Properties action. Every write still goes through the existing selected
// property channel and settles only against the host's echoed row.
import { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import type {
  Dispatch,
  KeyboardEvent as ReactKeyboardEvent,
  RefObject,
  SetStateAction,
} from 'react';
import type { CadSelection } from '../../cad/selection-wire.ts';
import type { ShellValue } from '../../context.ts';
import type { Translator } from '../../i18n.ts';
import type { LayersStore } from '../../layers/layers.ts';
import {
  ENTITY_INFO_TAG_CONFIRM_MS,
  ENTITY_INFO_TAG_CONFIRM_POLLS,
  entityInfoAttributes,
  entityInfoFields,
  entityInfoPreview,
  entityInfoSummary,
  entityInfoTabForKey,
  entityInfoTagErrorReason,
  entityInfoTagField,
  entityInfoTagSettlement,
  entityInfoTagStatusError,
} from './entity-info.ts';
import type {
  EntityInfoAttribute,
  EntityInfoField,
  EntityInfoPreview,
  EntityInfoTab,
  EntityInfoTagFailure,
  EntityInfoTagField as EntityInfoTagFieldModel,
  EntityInfoTagWrite,
} from './entity-info.ts';
import {
  ENTITY_INFO_ATTR_CONFIRM_MS,
  ENTITY_INFO_ATTR_CONFIRM_POLLS,
  entityInfoAttributeCommit,
  entityInfoAttributeField,
  entityInfoAttributeSettlement,
} from './entity-info-attributes.ts';
import type {
  EntityInfoAttributeFailure,
  EntityInfoAttributeWrite,
} from './entity-info-attributes.ts';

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

/** The translator, shell snapshot and panel-owned layer store the hook reads. */
export interface EntityInfoDataOptions {
  readonly t: Translator;
  readonly shell: ShellValue;
  readonly store: LayersStore;
}

/** The panel state, derived rows and every handler the Entity Info body renders. */
export interface EntityInfoDataController {
  readonly tab: EntityInfoTab;
  readonly setTab: Dispatch<SetStateAction<EntityInfoTab>>;
  readonly tabRefs: RefObject<Record<EntityInfoTab, HTMLButtonElement | null>>;
  readonly documentLabel: string | null;
  readonly selection: CadSelection | null | undefined;
  readonly fields: readonly EntityInfoField[];
  readonly attributes: readonly EntityInfoAttribute[];
  readonly preview: EntityInfoPreview;
  readonly summaryText: string;
  readonly hasRows: boolean;
  readonly tag: EntityInfoTagFieldModel;
  readonly tagWrite: EntityInfoTagWrite | null;
  readonly tagFailure: EntityInfoTagFailure | null;
  readonly attrWrite: EntityInfoAttributeWrite | null;
  readonly attrFailure: EntityInfoAttributeFailure | null;
  readonly drafts: Record<string, string>;
  readonly scheduleTagWrite: (name: string) => Promise<void>;
  readonly submitAttribute: (key: string, draft: string) => Promise<void>;
  readonly changeDraft: (key: string, value: string) => void;
  readonly commitAttributeOnBlur: (attribute: EntityInfoAttribute, draft: string) => void;
  readonly resetDraft: (key: string) => void;
  readonly onTabKeyDown: (event: ReactKeyboardEvent<HTMLButtonElement>) => void;
}

/**
 * The Entity Info panel's state and data logic: tab selection and roving
 * focus, the layer-table read, tag/attribute write queues, draft cleanup and
 * the settlement effects that settle only against the host's echoed rows.
 */
export function useEntityInfoData({
  t,
  shell,
  store,
}: EntityInfoDataOptions): EntityInfoDataController {
  const [tab, setTab] = useState<EntityInfoTab>('info');
  const tabRefs = useRef<Record<EntityInfoTab, HTMLButtonElement | null>>({ info: null, controls: null });
  const layersState = useSyncExternalStore(store.subscribe, store.getState);
  const [tagWrite, setTagWrite] = useState<EntityInfoTagWrite | null>(null);
  const [tagFailure, setTagFailure] = useState<EntityInfoTagFailure | null>(null);
  const [attrWrite, setAttrWrite] = useState<EntityInfoAttributeWrite | null>(null);
  const [attrFailure, setAttrFailure] = useState<EntityInfoAttributeFailure | null>(null);
  const [drafts, setDrafts] = useState<Record<string, string>>({});
  const documentLabel: string | null = shell.status?.documentLabel ?? null;
  const selection: CadSelection | null | undefined = shell.status?.selection;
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

  const rows = selection?.rows ?? [];
  const fields = entityInfoFields(rows);
  const attributes = entityInfoAttributes(t, rows);
  const preview = entityInfoPreview(rows);
  const summary = selection === null || selection === undefined
    ? { subject: null, count: 0 }
    : entityInfoSummary(selection);
  const subject = summary.subject
    ?? t(summary.count > 1 ? 'concept.entity_info.subject_entities' : 'concept.entity_info.subject_entity');
  const summaryText = t('concept.entity_info.summary', {
    subject,
    count: t('concept.entity_info.count', { count: summary.count }),
  });
  const hasRows = rows.length > 0;

  const tag = entityInfoTagField(rows, layersState);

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

  const onTabKeyDown = (event: ReactKeyboardEvent<HTMLButtonElement>) => {
    const next = entityInfoTabForKey(tab, event.key);
    if (next === null) return;
    event.preventDefault();
    setTab(next);
    tabRefs.current[next]?.focus();
  };

  return {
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
  };
}
