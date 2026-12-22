// The local Quick Properties customization dialog opened by the palette's
// Customize button.
//
// It edits the host-owned `quickPropertiesCustomization` root preference through
// the ordinary `cad_settings` / `cad_set_setting` seam: read on open, a local
// draft while editing, one JSON-string write on Save, then a read-back that
// must match before the dialog closes. A refusal (or a stale read-back) keeps
// the dialog open and shows the host's own text; nothing is reported saved
// without confirmation.
//
// This is **not** a CUIx editor: no CUI file is read or written. The user-facing
// body never says so; the boundary stays in this comment and in the tests. The
// object-type selection mirrors the Quick Properties "Edit Object Type List"
// dialog and edits the same `supportedTypes` rows the host projects. Block
// Reference's Custom and Attributes category and Synchronize with Rollover
// Tooltips stay disabled because this build models neither dynamic
// properties/attributes as selection rows nor a rollover tooltip subsystem.
import React, { useEffect, useMemo, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import { readSettings, writeSetting } from '../options/options.ts';
import { propertyRowLabel } from '../properties/property-labels.ts';
import {
  quickPropertiesCustomizationConfig,
  quickPropertiesCustomizationDraft,
  quickPropertiesCustomizationFromSettings,
  quickPropertiesCustomizationPayload,
  quickPropertiesTypeLabelKey,
  resetQuickPropertiesGeneralOverrides,
  restoreDefaultQuickPropertiesDraft,
  sameQuickPropertiesCustomizationConfig,
  toggleQuickPropertiesGeneral,
  toggleQuickPropertiesTypeKey,
} from '../properties/quick-properties-custom.ts';
import type {
  QuickPropertiesCustomizationDraft,
  QuickPropertiesCustomizationProjection,
} from '../properties/quick-properties-custom.ts';
import './quick-properties-customize.css';

/** The `cad_set_setting` key for the root customization object. */
export const QUICK_PROPERTIES_CUSTOMIZATION_SETTING = 'quickPropertiesCustomization';

export interface QuickPropertiesCustomizeDialogProps {
  readonly onClose: () => void;
}

type LoadState = 'loading' | 'ready' | 'unavailable' | 'failed';

export function QuickPropertiesCustomizeDialog({ onClose }: QuickPropertiesCustomizeDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const [loadState, setLoadState] = useState<LoadState>('loading');
  const [projection, setProjection] = useState<QuickPropertiesCustomizationProjection | null>(null);
  const [draft, setDraft] = useState<QuickPropertiesCustomizationDraft | null>(null);
  const [selectedType, setSelectedType] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [confirmRestore, setConfirmRestore] = useState(false);
  const [objectTypesOpen, setObjectTypesOpen] = useState(false);
  const [objectTypesDraft, setObjectTypesDraft] = useState<readonly string[]>([]);

  useEffect(() => {
    let alive = true;
    void (async () => {
      const read = await readSettings(invoke);
      if (!alive) return;
      if (read.kind !== 'ok') {
        setLoadState('failed');
        setError(read.kind === 'failed' ? read.error : 'cad_waiting');
        return;
      }
      const parsed = quickPropertiesCustomizationFromSettings(read.settings);
      if (parsed === null) {
        setLoadState('unavailable');
        return;
      }
      setProjection(parsed);
      const initialDraft = quickPropertiesCustomizationDraft(parsed);
      setDraft(initialDraft);
      setSelectedType(initialDraft.types.find(entry => entry.enabled)?.type ?? null);
      setLoadState('ready');
    })();
    return () => { alive = false; };
  }, []);

  const typeLabel = useMemo(() => (type: string): string => {
    const key = quickPropertiesTypeLabelKey(type);
    return key === null ? type : t(key);
  }, [t]);

  const selectedEntry = draft?.types.find(entry => entry.type === selectedType) ?? null;
  const visibleTypes = draft === null
    ? []
    : draft.types.filter(entry => entry.enabled);

  function update(next: QuickPropertiesCustomizationDraft) {
    setDraft(next);
    setError(null);
  }

  function openObjectTypes() {
    if (draft === null) return;
    setObjectTypesDraft(draft.types.filter(entry => entry.enabled).map(entry => entry.type));
    setObjectTypesOpen(true);
  }

  function applyObjectTypes() {
    if (draft === null) return;
    const enabled = new Set(objectTypesDraft);
    const types = draft.types.map(entry => ({ ...entry, enabled: enabled.has(entry.type) }));
    update({ ...draft, types });
    if (selectedType === null || !enabled.has(selectedType)) {
      setSelectedType(types.find(entry => entry.enabled)?.type ?? null);
    }
    setObjectTypesOpen(false);
  }

  async function save() {
    if (projection === null || draft === null || busy) return;
    setBusy(true);
    setError(null);
    try {
      const payload = quickPropertiesCustomizationPayload(projection, draft);
      const result = await writeSetting(invoke, QUICK_PROPERTIES_CUSTOMIZATION_SETTING, payload);
      if (result.kind !== 'accepted') {
        // The host's own refusal code/text is shown verbatim.
        setError(t('quick_properties.customize.save_failed', { reason: result.code }));
        return;
      }
      const intended = quickPropertiesCustomizationConfig(projection, draft);
      // Writes are queued for the owner thread, so the immediate re-read may
      // still be the previous snapshot. Poll briefly for the read-back that
      // matches the intended config; never report saved before it matches.
      let lastReason: string | null = null;
      for (let attempt = 0; attempt < 12; attempt += 1) {
        if (attempt > 0) {
          await new Promise(resolve => { setTimeout(resolve, 80); });
        }
        const read = await readSettings(invoke);
        if (read.kind === 'failed') {
          lastReason = read.error;
          continue;
        }
        if (read.kind !== 'ok') continue;
        const saved = quickPropertiesCustomizationFromSettings(read.settings);
        if (saved !== null && sameQuickPropertiesCustomizationConfig(intended, saved)) {
          onClose();
          return;
        }
        const hostError = String(shell.status?.error ?? '');
        if (hostError.length > 0) lastReason = hostError;
      }
      setError(t('quick_properties.customize.save_failed', {
        reason: lastReason ?? t('quick_properties.customize.readback_mismatch'),
      }));
    } catch (reason) {
      setError(t('quick_properties.customize.save_failed', { reason: String(reason ?? '') }));
    } finally {
      setBusy(false);
    }
  }

  const canEdit = loadState === 'ready' && projection !== null && draft !== null;

  return createPortal(
    <>
      <div
        className="quick-properties-customize__backdrop"
        onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
      >
        <section
          className="quick-properties-customize"
          role="dialog"
          aria-modal="true"
          aria-labelledby="quick-properties-customize-title"
          data-testid="quick-properties-customize"
        >
          <header className="quick-properties-customize__head">
            <h2 id="quick-properties-customize-title">{t('quick_properties.customize.title')}</h2>
            <IconButton icon="close" size="xs" label={t('dialog.options.cancel')} onClick={onClose} />
          </header>
          <div className="quick-properties-customize__body">
            {loadState === 'loading' ? (
              <p className="quick-properties-customize__note">{t('quick_properties.customize.loading')}</p>
            ) : null}
            {loadState === 'failed' ? (
              <p className="quick-properties-customize__error" role="alert">{error}</p>
            ) : null}
            {loadState === 'unavailable' ? (
              <p className="quick-properties-customize__notice" role="status">
                {t('quick_properties.customize.unavailable')}
              </p>
            ) : null}
            {canEdit && projection !== null && draft !== null ? (
              <>
                {projection.rejected ? (
                  <p className="quick-properties-customize__notice" role="status">
                    {t('quick_properties.customize.rejected')}
                  </p>
                ) : null}
                <div className="quick-properties-customize__columns">
                  <div className="quick-properties-customize__pane">
                    <div className="quick-properties-customize__pane-head">
                      <h3>{t('quick_properties.customize.objects')}</h3>
                      <Button variant="ghost" size="xs" onClick={openObjectTypes}>
                        {t('quick_properties.customize.edit_object_type_list')}
                      </Button>
                    </div>
                    <ul className="quick-properties-customize__types">
                      {visibleTypes.map(entry => (
                        <li key={entry.type} className="quick-properties-customize__type">
                          <button
                            type="button"
                            className="quick-properties-customize__type-select"
                            aria-pressed={selectedType === entry.type}
                            onClick={() => setSelectedType(entry.type)}
                          >
                            {typeLabel(entry.type)}
                          </button>
                        </li>
                      ))}
                    </ul>
                    {visibleTypes.length === 0 ? (
                      <p className="quick-properties-customize__note">
                        {t('quick_properties.customize.no_object_types')}
                      </p>
                    ) : null}
                  </div>
                  <div className="quick-properties-customize__pane">
                    <h3>
                      {t('quick_properties.customize.properties')}
                      {selectedType !== null ? ` — ${typeLabel(selectedType)}` : ''}
                    </h3>
                    {selectedEntry ? (
                      <ul className="quick-properties-customize__keys">
                        {projection.candidateKeys.map(key => (
                          <li key={key}>
                            <label className="quick-properties-customize__check">
                              <input
                                type="checkbox"
                                checked={selectedEntry.keys.includes(key)}
                                onChange={event => {
                                  update(toggleQuickPropertiesTypeKey(
                                    projection, draft, selectedEntry.type, key, event.target.checked,
                                  ));
                                }}
                              />
                              <span>{propertyRowLabel(t, key)}</span>
                            </label>
                          </li>
                        ))}
                      </ul>
                    ) : null}
                    {selectedType === 'AcDbBlockReference' ? (
                      <div className="quick-properties-customize__unavailable" data-unavailable="true">
                        <label
                          className="quick-properties-customize__check"
                          title={t('quick_properties.customize.unavailable')}
                        >
                          <input type="checkbox" disabled />
                          <span>{t('quick_properties.customize.block_custom_title')}</span>
                        </label>
                      </div>
                    ) : null}
                    <h3>{t('quick_properties.customize.general')}</h3>
                    <p className="quick-properties-customize__note">
                      {t('quick_properties.customize.general_note')}
                    </p>
                    <ul className="quick-properties-customize__keys">
                      {projection.generalKeys.map(key => (
                        <li key={key}>
                          <label className="quick-properties-customize__check">
                            <input
                              type="checkbox"
                              checked={draft.general.includes(key)}
                              onChange={event => {
                                update(toggleQuickPropertiesGeneral(
                                  projection, draft, key, event.target.checked,
                                ));
                              }}
                            />
                            <span>{propertyRowLabel(t, key)}</span>
                          </label>
                        </li>
                      ))}
                    </ul>
                    <Button
                      variant="ghost"
                      size="xs"
                      onClick={() => {
                        update(resetQuickPropertiesGeneralOverrides(projection, draft));
                      }}
                    >
                      {t('quick_properties.customize.reset_overrides')}
                    </Button>
                  </div>
                </div>
                <div className="quick-properties-customize__actions">
                  <Button
                    variant="ghost"
                    size="xs"
                    onClick={() => setConfirmRestore(true)}
                  >
                    {t('quick_properties.customize.restore_default')}
                  </Button>
                  <Button
                    variant="ghost"
                    size="xs"
                    disabled
                    title={t('quick_properties.customize.unavailable')}
                  >
                    {t('quick_properties.customize.sync_rollover')}
                  </Button>
                </div>
                {error !== null ? (
                  <p className="quick-properties-customize__error" role="alert">{error}</p>
                ) : null}
              </>
            ) : null}
          </div>
          <footer className="quick-properties-customize__footer">
            <Button onClick={onClose}>{t('dialog.options.cancel')}</Button>
            <Button
              variant="solid"
              disabled={!canEdit || busy}
              onClick={() => { void save(); }}
            >
              {t('quick_properties.customize.save')}
            </Button>
          </footer>
        </section>
      </div>
      {confirmRestore && canEdit && projection !== null ? (
        <div
          className="quick-properties-restore__backdrop"
          onPointerDown={event => { if (event.target === event.currentTarget) setConfirmRestore(false); }}
        >
          <section
            className="quick-properties-restore"
            role="dialog"
            aria-modal="true"
            aria-labelledby="quick-properties-restore-title"
            data-testid="quick-properties-restore"
          >
            <header className="quick-properties-restore__head">
              <h2 id="quick-properties-restore-title">
                {t('quick_properties.customize.restore_title')}
              </h2>
            </header>
            <div className="quick-properties-restore__body">
              <Icon name="alert" size={26} className="quick-properties-restore__icon" />
              <p className="quick-properties-restore__prompt">
                {t('quick_properties.customize.restore_confirm')}
              </p>
              <button
                type="button"
                className="quick-properties-restore__choice"
                onClick={() => {
                  update(restoreDefaultQuickPropertiesDraft(projection));
                  setConfirmRestore(false);
                }}
              >
                <span className="quick-properties-restore__arrow" aria-hidden="true">→</span>
                <span className="quick-properties-restore__choice-text">
                  <span className="quick-properties-restore__choice-label">
                    {t('quick_properties.customize.restore_confirm_yes')}
                  </span>
                  <span className="quick-properties-restore__choice-note">
                    {t('quick_properties.customize.restore_lost_note')}
                  </span>
                </span>
              </button>
              <button
                type="button"
                className="quick-properties-restore__choice"
                onClick={() => setConfirmRestore(false)}
              >
                <span className="quick-properties-restore__arrow" aria-hidden="true">→</span>
                <span className="quick-properties-restore__choice-text">
                  <span className="quick-properties-restore__choice-label">
                    {t('quick_properties.customize.restore_confirm_no')}
                  </span>
                </span>
              </button>
            </div>
            <footer className="quick-properties-restore__footer">
              <label
                className="quick-properties-restore__always"
                title={t('quick_properties.customize.unavailable')}
              >
                <input type="checkbox" disabled />
                <span>{t('quick_properties.customize.restore_always')}</span>
              </label>
            </footer>
          </section>
        </div>
      ) : null}
      {objectTypesOpen && draft !== null ? (
        <div
          className="quick-properties-object-types__backdrop"
          onPointerDown={event => { if (event.target === event.currentTarget) setObjectTypesOpen(false); }}
        >
          <section
            className="quick-properties-object-types"
            role="dialog"
            aria-modal="true"
            aria-labelledby="quick-properties-object-types-title"
            data-testid="quick-properties-object-types"
          >
            <header className="quick-properties-object-types__head">
              <h2 id="quick-properties-object-types-title">
                {t('quick_properties.customize.edit_object_type_list')}
              </h2>
              <IconButton
                icon="close"
                size="xs"
                label={t('dialog.options.close')}
                onClick={() => setObjectTypesOpen(false)}
              />
            </header>
            <ul className="quick-properties-object-types__list">
              {draft.types.map(entry => (
                <li key={entry.type}>
                  <label className="quick-properties-customize__check">
                    <input
                      type="checkbox"
                      checked={objectTypesDraft.includes(entry.type)}
                      onChange={event => {
                        const checked = event.target.checked;
                        setObjectTypesDraft(previous => (
                          checked
                            ? [...previous, entry.type]
                            : previous.filter(type => type !== entry.type)
                        ));
                      }}
                    />
                    <span>{typeLabel(entry.type)}</span>
                  </label>
                </li>
              ))}
            </ul>
            <footer className="quick-properties-object-types__footer">
              <Button variant="solid" size="xs" onClick={applyObjectTypes}>
                {t('dialog.options.ok')}
              </Button>
              <Button size="xs" onClick={() => setObjectTypesOpen(false)}>
                {t('dialog.options.cancel')}
              </Button>
            </footer>
          </section>
        </div>
      ) : null}
    </>,
    document.body,
  );
}
