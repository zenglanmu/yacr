// Edit Attribute dialog (the Block Attribute Manager's `Edit...` layer).
//
// Rendered inside the manager card so the manager's focus trap covers it (the
// manager's Escape handler closes this layer first). The form is seeded from the
// manager's real definition row: Tag (locked on a constant attribute), Prompt,
// Default and the six modes `AttributeFlags` really stores. `OK` assembles the
// typed `BATTMAN EDIT <block> <tag> ...` line from only the changed fields and
// submits it through the one command funnel, then closes; the host re-validates
// the block, the tag's uniqueness, the constant restrictions and the reference
// migration and its verdict is what the command line reports. Nothing here
// claims a successful write.
//
// Pending (visible, disabled): `Multiple lines` — the build stores no multi-line
// flag, so it is a disabled placeholder with its own pending sentence. The
// manager's real session switch "Apply changes to existing references" gates
// `BATTMAN APPLY`; the note below states what really happens here (a tag rename
// migrates every reference value in the same transaction; prompt/default/mode
// live on the definition and reach references through Apply or ATTSYNC).
import React, { useState } from 'react';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import type { CadBlockAttributeDefinitionStatus } from '../cad/cad-status.ts';
import {
  BLOCK_ATTRIBUTE_EDIT_MODES,
  battmanEditCommand,
  blockAttributeEditDraftFor,
} from '../cad/block-attribute-dialog.ts';
import type {
  BlockAttributeEditDraft,
  BlockAttributeEditModeField,
} from '../cad/block-attribute-dialog.ts';
import './block-attribute-dialogs.css';

export interface EditAttributeDialogProps {
  /** The selected block's stored name (the manager only opens Edit for a named block). */
  readonly block: string;
  /** The selected definition row, seeded from the host projection. */
  readonly definition: CadBlockAttributeDefinitionStatus;
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function EditAttributeDialog({ block, definition, onClose }: EditAttributeDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const [draft, setDraft] = useState<BlockAttributeEditDraft>(() =>
    blockAttributeEditDraftFor(definition));
  const [touched, setTouched] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const constant = definition.flags.constant;
  const shellBusy = busy || shell.pending;
  const plan = battmanEditCommand(block, definition, draft);
  const admitted = plan.kind === 'command' && shell.canCommand(plan.command);
  const constantTitle = t('block_attribute.edit.constant_locked');

  function setText(key: 'tag' | 'prompt' | 'defaultValue', value: string): void {
    setTouched(true);
    setDraft(current => ({ ...current, [key]: value }));
  }

  function setFlag(id: BlockAttributeEditModeField['id'], value: boolean): void {
    setTouched(true);
    setDraft(current => ({ ...current, [id]: value }));
  }

  const okTitle = shellBusy
    ? t('linux.busy')
    : plan.kind === 'refused'
      ? t(plan.reasonKey)
      : !admitted
        ? t('block_attribute.error.not_admitted')
        : t('block_attribute.edit.ok_hint');
  const canOk = plan.kind === 'command' && admitted && !shellBusy;

  async function ok(): Promise<void> {
    if (shellBusy) return;
    if (plan.kind === 'refused') {
      setError(t(plan.reasonKey));
      return;
    }
    if (!shell.canCommand(plan.command)) {
      setError(t('block_attribute.error.not_admitted'));
      return;
    }
    setError(null);
    setBusy(true);
    try {
      // The one funnel: the host validates and writes (or refuses) and its
      // answer is what the command line reports. A successful submit closes the
      // layer; nothing here claims the definition was written.
      await shell.submitCommand(plan.command);
      onClose();
    } catch (reason) {
      setError(t('block_attribute.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div
      className="block-attribute-settings block-attribute-edit"
      role="dialog"
      aria-modal="true"
      aria-labelledby="block-attribute-edit-heading"
      data-testid="block-attribute-edit"
    >
      <div className="block-attribute-dialog__head">
        <h2 id="block-attribute-edit-heading">
          <Icon name="properties" size={13} />
          <span>{t('block_attribute.edit.title')}</span>
        </h2>
        <IconButton
          icon="close"
          size="xs"
          label={t('block_attribute.cancel')}
          onClick={onClose}
        />
      </div>

      <div className="block-attribute-settings__body">
        <div className="block-attribute-edit__identity">
          <strong>{block}</strong>
          <span>{definition.tag}</span>
        </div>

        <fieldset className="block-attribute-settings__group">
          <legend>{t('block_attribute.edit.group.attribute')}</legend>
          <div className="block-attribute-editor__fields">
            <label className="block-attribute-editor__field">
              <span>{t('block_attribute.field.tag')}</span>
              <input
                className="block-attribute-dialog__control"
                value={draft.tag}
                disabled={constant || shellBusy}
                title={constant ? constantTitle : undefined}
                autoFocus={!constant}
                onChange={event => setText('tag', event.target.value)}
              />
            </label>
            <label className="block-attribute-editor__field">
              <span>{t('block_attribute.field.prompt')}</span>
              <input
                className="block-attribute-dialog__control"
                value={draft.prompt}
                disabled={shellBusy}
                autoFocus={constant}
                onChange={event => setText('prompt', event.target.value)}
              />
            </label>
            <label className="block-attribute-editor__field">
              <span>{t('block_attribute.field.default')}</span>
              <input
                className="block-attribute-dialog__control"
                value={draft.defaultValue}
                disabled={shellBusy}
                onChange={event => setText('defaultValue', event.target.value)}
              />
            </label>
          </div>
        </fieldset>

        <fieldset className="block-attribute-settings__group">
          <legend>{t('block_attribute.edit.group.modes')}</legend>
          <div className="block-attribute-settings__grid">
            {BLOCK_ATTRIBUTE_EDIT_MODES.map(mode => (
              <label
                key={mode.id}
                className="block-attribute-settings__check"
                title={constant ? constantTitle : undefined}
              >
                <input
                  type="checkbox"
                  checked={draft[mode.id]}
                  disabled={constant || shellBusy}
                  onChange={event => setFlag(mode.id, event.target.checked)}
                />
                <span>{t(mode.labelKey)}</span>
              </label>
            ))}
            <label
              className="block-attribute-settings__check"
              data-pending="true"
              title={t('block_attribute.edit.pending.multiple_lines')}
              aria-describedby="block-attribute-edit-pending"
            >
              <input type="checkbox" checked={false} disabled readOnly />
              <span>{t('block_attribute.field.multiple_lines')}</span>
            </label>
          </div>
          {constant ? (
            <p className="block-attribute-dialog__note">{constantTitle}</p>
          ) : null}
        </fieldset>

        <p id="block-attribute-edit-pending" className="block-attribute-dialog__pending">
          {t('block_attribute.edit.pending')}
        </p>
        <p className="block-attribute-dialog__note">
          {t('block_attribute.edit.apply_existing_note')}
        </p>
        {touched && plan.kind === 'refused' ? (
          <p className="block-attribute-dialog__error" role="alert">{t(plan.reasonKey)}</p>
        ) : null}
        {error !== null ? (
          <p className="block-attribute-dialog__error" role="alert">{error}</p>
        ) : null}
      </div>

      <div className="block-attribute-dialog__footer">
        <span className="block-attribute-dialog__footer-gap" />
        <Button
          size="xs"
          disabled={!canOk}
          title={okTitle}
          onClick={() => { void ok(); }}
        >
          {t('block_attribute.ok')}
        </Button>
        <Button size="xs" onClick={onClose} title={t('block_attribute.cancel')}>
          {t('block_attribute.cancel')}
        </Button>
      </div>
    </div>
  );
}
