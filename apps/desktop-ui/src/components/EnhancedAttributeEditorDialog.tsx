// Enhanced Attribute Editor dialog (bare `EATTEDIT`).
//
// The layout follows the reference editor: `Block:`/`Tag:` at the top with the
// `Select block` affordance, the `Attribute`/`Text Options`/`Properties` tab
// strip, and the `Apply`/`OK`/`Cancel`/`Help` footer.
//
// Real: the `Attribute` tab lists the selected `INSERT`'s stored values
// (`Tag`/`Prompt`/`Value`) from `cad_status.blockAttributes.selectedInsert`, a
// non-constant row's `Value` is editable, and `Apply`/`OK` submit the typed
// `EATTEDIT <block> <TAG>=<value>` line through the one command funnel. The host
// re-validates the block, the tag, the constant/locked rules and the selection,
// and its verdict is what appears on the command line — this dialog reports no
// success of its own.
//
// Pending (visible, disabled): `Select block` (a host-driven pick this chrome
// cannot request), every `Text Options` and `Properties` field (this build
// projects no attribute text metrics or entity properties), and `Help`. A
// constant attribute's value is fixed at definition time, so its row is listed
// but its `Value` stays read-only with the host's own reason.
import React, { useCallback, useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import {
  ATTRIBUTE_PROPERTY_FIELDS,
  ATTRIBUTE_TEXT_OPTION_FIELDS,
  ENHANCED_ATTRIBUTE_EDITOR_TABS,
  attributeValueEditable,
  blockAttributeBlockLabel,
  blockAttributeModel,
  enhancedAttributeEditCommand,
  enhancedAttributeRows,
} from '../cad/block-attribute-dialog.ts';
import type { EnhancedAttributeEditorTabId } from '../cad/block-attribute-dialog.ts';
import './block-attribute-dialogs.css';

export interface EnhancedAttributeEditorDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function EnhancedAttributeEditorDialog({ onClose }: EnhancedAttributeEditorDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const closeRef = useRef<HTMLButtonElement | null>(null);
  const [tab, setTab] = useState<EnhancedAttributeEditorTabId>('attribute');
  const [tag, setTag] = useState<string | null>(null);
  const [draft, setDraft] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useConfirmDialogFocus({ dialog: dialogRef, initial: closeRef }, onClose);

  const model = blockAttributeModel(shell.status as CadStatus | null);
  const insert = model.selectedInsert;
  const rows = enhancedAttributeRows(model);
  // A poll can change the selection or its values: keep the chosen tag while it
  // still exists, otherwise move to the first real row. Never invent a tag.
  const activeTag = tag !== null && rows.some(row => row.row.tag === tag)
    ? tag
    : rows[0]?.row.tag ?? null;
  const activeRow = rows.find(row => row.row.tag === activeTag)?.row ?? null;
  const editable = activeRow !== null && attributeValueEditable(activeRow);
  const pendingTitle = t('block_attribute.pending.hint');
  const shellBusy = busy || shell.pending;

  // Re-seed the editable draft whenever the active row changes. Seeding on the
  // stored value (rather than only on the tag) means a host echo of a written
  // value lands in the field instead of leaving a stale draft behind.
  useEffect(() => {
    setDraft(activeRow?.value ?? '');
  }, [activeTag, activeRow?.value]);

  const dirty = editable && activeRow !== null && draft !== activeRow.value;
  const plan = activeRow === null || !editable || insert === null
    ? null
    : enhancedAttributeEditCommand(insert.block, activeRow.tag, draft);
  const admitted = plan?.kind === 'command' && shell.canCommand(plan.command);

  const blockLabel = insert === null
    ? '—'
    : blockAttributeBlockLabel({ name: insert.block, blockId: insert.blockId });
  const selectedInsertLabel = insert === null
    ? (model.hasDocument ? t('block_attribute.editor.no_insert') : t('block_attribute.empty.no_document'))
    : insert.attributes.length === 0
      ? t('block_attribute.editor.empty.no_values')
      : null;

  const applyTitle = activeRow === null || insert === null
    ? t('block_attribute.editor.empty.no_selection')
    : !editable
      ? t('block_attribute.editor.constant')
      : !dirty
        ? t('block_attribute.editor.apply_clean')
        : shellBusy
          ? t('linux.busy')
          : plan?.kind === 'refused'
            ? t(plan.reasonKey)
            : admitted
              ? t('block_attribute.editor.apply_hint')
              : t('block_attribute.error.not_admitted');

  const write = useCallback(async (): Promise<boolean> => {
    if (activeRow === null || insert === null || !editable || plan === null) return false;
    if (plan.kind === 'refused') {
      setError(t(plan.reasonKey));
      return false;
    }
    if (!shell.canCommand(plan.command)) {
      setError(t('block_attribute.error.not_admitted'));
      return false;
    }
    setError(null);
    setBusy(true);
    try {
      await shell.submitCommand(plan.command);
      return true;
    } catch (reason) {
      setError(t('block_attribute.error.failed', { reason: reasonText(reason) }));
      return false;
    } finally {
      setBusy(false);
    }
  }, [activeRow, insert, editable, plan, shell, t]);

  async function apply(): Promise<void> {
    if (!dirty || shellBusy) return;
    await write();
  }

  async function ok(): Promise<void> {
    if (shellBusy) return;
    if (dirty && !(await write())) return;
    onClose();
  }

  const canApply = dirty && admitted === true && !shellBusy;

  return createPortal(
    <div
      className="block-attribute-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="block-attribute-dialog block-attribute-dialog--editor"
        role="dialog"
        aria-modal="true"
        aria-labelledby="enhanced-attribute-editor-heading"
        data-testid="enhanced-attribute-editor"
      >
        <div className="block-attribute-dialog__head">
          <h2 id="enhanced-attribute-editor-heading">
            <Icon name="properties" size={13} />
            <span>{t('block_attribute.editor.title')}</span>
          </h2>
          <IconButton
            ref={closeRef}
            icon="close"
            size="xs"
            label={t('block_attribute.close')}
            onClick={onClose}
          />
        </div>

        <div className="block-attribute-editor__identity">
          <div className="block-attribute-editor__identity-text">
            <span>{t('block_attribute.editor.block')} <strong>{blockLabel}</strong></span>
            <span>{t('block_attribute.editor.tag')} <strong>{activeRow?.tag ?? '—'}</strong></span>
          </div>
          <Button
            icon="select"
            size="xs"
            disabled
            data-pending="true"
            title={pendingTitle}
            aria-describedby="block-attribute-editor-pending"
          >
            {t('block_attribute.editor.select_block')}
          </Button>
        </div>

        <div className="block-attribute-dialog__tabs" role="tablist"
          aria-label={t('block_attribute.editor.tabs_label')}>
          {ENHANCED_ATTRIBUTE_EDITOR_TABS.map(entry => {
            const selected = entry.id === tab;
            return (
              <button
                key={entry.id}
                type="button"
                role="tab"
                id={`enhanced-attribute-editor-tab-${entry.id}`}
                aria-selected={selected}
                aria-controls="enhanced-attribute-editor-panel"
                tabIndex={selected ? 0 : -1}
                className={['block-attribute-dialog__tab', selected ? 'is-active' : ''].filter(Boolean).join(' ')}
                onClick={() => setTab(entry.id)}
              >
                {t(entry.labelKey)}
              </button>
            );
          })}
        </div>

        <div
          className="block-attribute-dialog__body block-attribute-dialog__body--editor"
          id="enhanced-attribute-editor-panel"
          role="tabpanel"
          aria-labelledby={`enhanced-attribute-editor-tab-${tab}`}
        >
          {tab === 'attribute' ? (
            <>
              {selectedInsertLabel !== null ? (
                <p className="block-attribute-dialog__empty" data-testid="enhanced-attribute-editor-empty">
                  {selectedInsertLabel}
                </p>
              ) : (
                <>
                  <div
                    className="block-attribute-editor__table"
                    role="table"
                    aria-label={t('block_attribute.editor.list_label')}
                  >
                    <div className="block-attribute-editor__row block-attribute-editor__row--head" role="row">
                      <span role="columnheader">{t('block_attribute.editor.column.tag')}</span>
                      <span role="columnheader">{t('block_attribute.editor.column.prompt')}</span>
                      <span role="columnheader">{t('block_attribute.editor.column.value')}</span>
                    </div>
                    {rows.map(({ row, duplicateTag }, index) => {
                      const selected = row.tag === activeTag;
                      return (
                        <button
                          key={`${row.tag}:${index}`}
                          type="button"
                          role="row"
                          aria-selected={selected}
                          className={['block-attribute-editor__row', 'block-attribute-editor__row--select',
                            selected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                          data-duplicate={duplicateTag ? 'true' : undefined}
                          title={duplicateTag ? t('block_attribute.duplicate_tag') : undefined}
                          onClick={() => setTag(row.tag)}
                        >
                          <span role="cell">{row.tag}</span>
                          <span role="cell">{row.prompt ?? ''}</span>
                          <span role="cell">{row.value}</span>
                        </button>
                      );
                    })}
                  </div>

                  <div className="block-attribute-editor__value">
                    <label htmlFor="enhanced-attribute-editor-value">
                      {t('block_attribute.editor.value')}
                    </label>
                    <input
                      id="enhanced-attribute-editor-value"
                      className="block-attribute-dialog__control"
                      value={draft}
                      disabled={!editable || shellBusy}
                      title={!editable && activeRow !== null ? t('block_attribute.editor.constant') : undefined}
                      onChange={event => setDraft(event.target.value)}
                    />
                  </div>
                  {!editable && activeRow !== null ? (
                    <p className="block-attribute-dialog__note">{t('block_attribute.editor.constant')}</p>
                  ) : null}
                </>
              )}
            </>
          ) : tab === 'textOptions' ? (
            <>
              <PendingFieldGrid fields={ATTRIBUTE_TEXT_OPTION_FIELDS} />
              <p className="block-attribute-dialog__pending">
                {t('block_attribute.editor.pending.text_options')}
              </p>
            </>
          ) : (
            <>
              <PendingFieldGrid fields={ATTRIBUTE_PROPERTY_FIELDS} />
              <p className="block-attribute-dialog__pending">
                {t('block_attribute.editor.pending.properties')}
              </p>
            </>
          )}

          <p id="block-attribute-editor-pending" className="block-attribute-dialog__pending">
            {t('block_attribute.editor.pending')}
          </p>
          {error !== null ? <p className="block-attribute-dialog__error" role="alert">{error}</p> : null}
        </div>

        <div className="block-attribute-dialog__footer">
          <span className="block-attribute-dialog__footer-gap" />
          <Button
            size="xs"
            disabled={!canApply}
            title={applyTitle}
            onClick={() => { void apply(); }}
          >
            {t('block_attribute.apply')}
          </Button>
          <Button size="xs" onClick={() => { void ok(); }} title={t('block_attribute.editor.ok_hint')}>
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
    </div>,
    document.body,
  );
}

/** The disabled Text Options / Properties placeholders (label + empty field). */
function PendingFieldGrid({
  fields,
}: {
  readonly fields: readonly { readonly id: string; readonly labelKey: string; readonly pendingKey: string }[];
}) {
  const { t } = useI18n();
  return (
    <div className="block-attribute-editor__fields">
      {fields.map(field => (
        <label
          key={field.id}
          className="block-attribute-editor__field"
          data-pending="true"
          title={t(field.pendingKey)}
        >
          <span>{t(field.labelKey)}</span>
          <input className="block-attribute-dialog__control" type="text" value="" disabled readOnly />
        </label>
      ))}
    </div>
  );
}
