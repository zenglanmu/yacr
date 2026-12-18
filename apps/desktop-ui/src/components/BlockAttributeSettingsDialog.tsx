// Block Attribute Settings dialog (the manager's `Settings...` layer).
//
// A presentational shell: it renders the reference dialog's fields (the
// `Display in list` checkboxes, `Select All`/`Clear All`, `Emphasize duplicate
// tags`, `Apply changes to existing references` and the footer) with the
// reference's default checked state, and nothing else.
//
// Every control is a **disabled placeholder** in this build: no per-column
// display state, no duplicate-tag emphasis switch and no apply-to-existing
// references flag is modelled or stored, so there is nothing honest to write.
// Attribute visibility is the separate session `ATTDISP` setting, which this
// dialog does not own. `OK`/`Cancel` only close the layer; `Help` is pending.
import React from 'react';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { BLOCK_ATTRIBUTE_SETTINGS_FIELDS } from '../cad/block-attribute-dialog.ts';

export interface BlockAttributeSettingsDialogProps {
  readonly onClose: () => void;
}

export function BlockAttributeSettingsDialog({ onClose }: BlockAttributeSettingsDialogProps) {
  const { t } = useI18n();
  const pendingTitle = t('block_attribute.settings.disabled_hint');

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
        <label className="block-attribute-settings__check" title={pendingTitle} data-pending="true">
          <input type="checkbox" checked disabled readOnly />
          <span>{t('block_attribute.settings.apply_existing')}</span>
        </label>

        <p className="block-attribute-dialog__pending">
          {t('block_attribute.settings.pending')}
        </p>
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
