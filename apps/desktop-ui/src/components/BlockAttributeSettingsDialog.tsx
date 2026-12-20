// Block Attribute Settings dialog (the manager's `Settings...` layer).
//
// The `Apply changes to existing references` checkbox is a **real** session
// switch: it reads the host's `cad_status.blockAttributes.applyChangesToExistingReferences`
// value and writes the typed `BATTMAN SETTINGS APPLY ON|OFF` line through the
// same command funnel as every other command. The host stores it in the
// session only (nothing is written to the drawing or persisted to disk), and
// `BATTMAN APPLY` refuses while it is off; `ATTSYNC` ignores the switch. An
// older host that omits the value leaves the checkbox disabled with its pending
// sentence instead of guessing a state.
//
// The `Display in list` checkboxes, `Select All`/`Clear All`, `Emphasize
// duplicate tags` and `Help` remain disabled placeholders: no per-column
// display state, duplicate-tag emphasis switch or help content is modelled.
// `OK`/`Cancel` only close the layer; the Apply-changes write is immediate.
import React, { useState } from 'react';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import {
  BLOCK_ATTRIBUTE_SETTINGS_FIELDS,
  battmanApplySettingsCommand,
  blockAttributeApplyExistingSetting,
  blockAttributeModel,
} from '../cad/block-attribute-dialog.ts';

export interface BlockAttributeSettingsDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function BlockAttributeSettingsDialog({ onClose }: BlockAttributeSettingsDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const pendingTitle = t('block_attribute.settings.disabled_hint');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const model = blockAttributeModel(shell.status as CadStatus | null);
  const applySetting = blockAttributeApplyExistingSetting(model);
  const shellBusy = busy || shell.pending;
  const applyTitle = applySetting === null
    ? t('block_attribute.settings.apply_existing_unavailable')
    : shellBusy
      ? t('linux.busy')
      : t('block_attribute.settings.apply_existing_hint');

  async function toggleApply(next: boolean): Promise<void> {
    if (applySetting === null || shellBusy) return;
    const command = battmanApplySettingsCommand(next);
    if (!shell.canCommand(command)) {
      setError(t('block_attribute.error.not_admitted'));
      return;
    }
    setError(null);
    setBusy(true);
    try {
      // The one funnel: the host stores the session switch and the next status
      // poll projects the new value; this dialog keeps no local mirror.
      await shell.submitCommand(command);
    } catch (reason) {
      setError(t('block_attribute.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div
      className="block-attribute-settings"
      role="dialog"
      aria-labelledby="block-attribute-settings-heading"
      data-testid="block-attribute-settings"
    >
      <div className="block-attribute-dialog__head">
        <h2 id="block-attribute-settings-heading">
          <Icon name="properties" size={13} />
          <span>{t('block_attribute.settings.title')}</span>
        </h2>
        <IconButton
          icon="close"
          size="xs"
          label={t('block_attribute.close')}
          onClick={onClose}
        />
      </div>

      <div className="block-attribute-settings__body">
        <fieldset className="block-attribute-settings__group" disabled>
          <legend>{t('block_attribute.settings.display')}</legend>
          <div className="block-attribute-settings__grid">
            {BLOCK_ATTRIBUTE_SETTINGS_FIELDS.map(field => (
              <label
                key={field.id}
                className="block-attribute-settings__check"
                title={pendingTitle}
                data-pending="true"
              >
                <input
                  type="checkbox"
                  checked={field.checked}
                  disabled
                  readOnly
                  data-locked={field.locked ? 'true' : undefined}
                />
                <span>{t(field.labelKey)}</span>
              </label>
            ))}
          </div>
        </fieldset>

        <div className="block-attribute-settings__actions">
          <Button size="xs" disabled data-pending="true" title={pendingTitle}>
            {t('block_attribute.settings.select_all')}
          </Button>
          <Button size="xs" disabled data-pending="true" title={pendingTitle}>
            {t('block_attribute.settings.clear_all')}
          </Button>
        </div>

        <label className="block-attribute-settings__check" title={pendingTitle} data-pending="true">
          <input type="checkbox" checked disabled readOnly />
          <span>{t('block_attribute.settings.emphasize')}</span>
        </label>
        <label className="block-attribute-settings__check" title={applyTitle}>
          <input
            type="checkbox"
            checked={applySetting ?? false}
            disabled={applySetting === null || shellBusy}
            data-testid="block-attribute-settings-apply-existing"
            onChange={event => { void toggleApply(event.target.checked); }}
          />
          <span>{t('block_attribute.settings.apply_existing')}</span>
        </label>
        <p className="block-attribute-dialog__note">
          {t('block_attribute.settings.apply_existing_session_note')}
        </p>

        <p className="block-attribute-dialog__pending">
          {t('block_attribute.settings.pending')}
        </p>
        {error !== null ? (
          <p className="block-attribute-dialog__error" role="alert">{error}</p>
        ) : null}
      </div>

      <div className="block-attribute-dialog__footer">
        <span className="block-attribute-dialog__footer-gap" />
        <Button size="xs" onClick={onClose} title={t('block_attribute.ok_hint')}>
          {t('block_attribute.ok')}
        </Button>
        <Button size="xs" onClick={onClose}>
          {t('block_attribute.cancel')}
        </Button>
        <Button size="xs" disabled data-pending="true" title={pendingTitle}>
          {t('block_attribute.help')}
        </Button>
      </div>
    </div>
  );
}
