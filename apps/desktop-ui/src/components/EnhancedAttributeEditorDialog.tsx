// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Enhanced Attribute Editor dialog (bare `EATTEDIT`).
//
// The layout follows the reference editor: `Block:`/`Tag:` at the top with the
// `Select block` affordance, the `Attribute`/`Text Options`/`Properties` tab
// strip, and the `Apply`/`OK`/`Cancel`/`Help` footer.
//
// Real: the `Attribute` tab edits the value, the `Text Options` tab edits the
// host-projected text style/justification/height/rotation/width factor/oblique
// angle/boundary width/annotative flag/backwards/upside-down flag, and the
// `Properties` tab edits layer/color/linetype/lineweight. `Apply`/`OK` submit
// one typed `EATTEDIT` line through the one command funnel; the host
// re-validates the block, the tag, the constant/locked rules, the
// style/justify tokens and the selection, and its verdict is what appears on
// the command line — this dialog reports no success of its own.
//
// Pending (visible, disabled): `Select block`, `Plot style`, and `Help`. A
// constant attribute's row is listed but stays read-only with the host's own
// reason. When an older host omits the `text`/`properties` row, those tabs stay
// a disabled pending state.
import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import type {
  CadAttributeAlignH,
  CadAttributeAlignV,
  CadInsertAttributePropertiesStatus,
  CadStatus,
} from '../cad/cad-status.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import {
  ATTRIBUTE_ALIGN_H_OPTIONS,
  ATTRIBUTE_ALIGN_V_OPTIONS,
  ATTRIBUTE_PROPERTY_FIELDS,
  ENHANCED_ATTRIBUTE_EDITOR_TABS,
  attributeValueEditable,
  blockAttributeBlockLabel,
  blockAttributeModel,
  enhancedAttributeDraftFor,
  enhancedAttributeRowCommand,
  enhancedAttributeRows,
  enhancedAttributeValueForInput,
} from '../cad/block-attribute-dialog.ts';
import type {
  EnhancedAttributeDraft,
  EnhancedAttributeEditorTabId,
} from '../cad/block-attribute-dialog.ts';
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
  const [draft, setDraft] = useState<EnhancedAttributeDraft | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useConfirmDialogFocus({ dialog: dialogRef, initial: closeRef }, onClose);

  const status = shell.status as CadStatus | null;
  const model = blockAttributeModel(status);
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

  // Re-seed the draft whenever the active row (or its host echo) changes. The
  // key is the row's real content, not the poll object identity, so a 60 Hz
  // status poll never overwrites an in-progress edit.
  const rowKey = activeRow === null
    ? ''
    : JSON.stringify([
      activeRow.value,
      activeRow.text ?? null,
      activeRow.properties ?? null,
      activeRow.flags.annotative,
      activeRow.flags.multipleLines === true,
    ]);
  useEffect(() => {
    if (activeRow === null) {
      setDraft(null);
      return;
    }
    setDraft(enhancedAttributeDraftFor(activeRow));
  }, [activeTag, rowKey]);

  const patchDraft = useCallback((patch: Partial<EnhancedAttributeDraft>) => {
    setDraft(current => (current === null ? current : { ...current, ...patch }));
  }, []);

  const plan = activeRow === null || insert === null || draft === null || !editable
    ? null
    : enhancedAttributeRowCommand(insert.block, activeRow.tag, activeRow, draft);
  const dirty = plan !== null
    && (plan.kind === 'command'
      || (plan.kind === 'refused' && plan.reasonKey !== 'block_attribute.refusal.no_change'));
  const admitted = plan?.kind === 'command' && shell.canCommand(plan.command);

  const styleOptions = useMemo(() => {
    const names: string[] = [];
    const seen = new Set<string>();
    const add = (name: string | null | undefined): void => {
      const trimmed = (name ?? '').trim();
      if (trimmed === '' || seen.has(trimmed)) return;
      seen.add(trimmed);
      names.push(trimmed);
    };
    for (const name of status?.currentProperties?.textStyleOptions ?? []) add(name);
    add(status?.currentProperties?.textStyle);
    for (const style of status?.textStyles ?? []) add(style.name);
    add(draft?.textStyle);
    return names;
  }, [status, draft?.textStyle]);

  const linetypeOptions = status?.currentProperties?.linetypeOptions ?? [];
  const lineweightOptions = status?.currentProperties?.lineweightOptions ?? [];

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
  const text = activeRow?.text ?? null;
  const properties = activeRow?.properties ?? null;
  const controlsDisabled = !editable || shellBusy;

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
                          <span role="cell">
                            {row.flags.multipleLines === true
                              ? enhancedAttributeValueForInput(row.value)
                              : row.value}
                          </span>
                        </button>
                      );
                    })}
                  </div>

                  <div className="block-attribute-editor__value">
                    <label htmlFor="enhanced-attribute-editor-value">
                      {t('block_attribute.editor.value')}
                    </label>
                    {activeRow?.flags.multipleLines === true ? (
                      <textarea
                        id="enhanced-attribute-editor-value"
                        className="block-attribute-dialog__control"
                        rows={3}
                        value={draft?.value ?? ''}
                        disabled={controlsDisabled || draft === null}
                        title={!editable && activeRow !== null ? t('block_attribute.editor.constant') : undefined}
                        onChange={event => patchDraft({ value: event.target.value })}
                      />
                    ) : (
                      <input
                        id="enhanced-attribute-editor-value"
                        className="block-attribute-dialog__control"
                        value={draft?.value ?? ''}
                        disabled={controlsDisabled || draft === null}
                        title={!editable && activeRow !== null ? t('block_attribute.editor.constant') : undefined}
                        onChange={event => patchDraft({ value: event.target.value })}
                      />
                    )}
                  </div>
                  {!editable && activeRow !== null ? (
                    <p className="block-attribute-dialog__note">{t('block_attribute.editor.constant')}</p>
                  ) : null}
                </>
              )}
            </>
          ) : tab === 'textOptions' ? (
            <>
              {text !== null && draft !== null ? (
                <TextOptionsEditor
                  draft={draft}
                  disabled={controlsDisabled}
                  styleOptions={styleOptions}
                  onChange={patchDraft}
                />
              ) : (
                <p className="block-attribute-dialog__pending">
                  {t('block_attribute.editor.no_text_data')}
                </p>
              )}
            </>
          ) : (
            <>
              {properties !== null && draft !== null ? (
                <PropertiesEditor
                  properties={properties}
                  draft={draft}
                  disabled={controlsDisabled}
                  linetypeOptions={linetypeOptions}
                  lineweightOptions={lineweightOptions}
                  onChange={patchDraft}
                />
              ) : (
                <p className="block-attribute-dialog__pending">
                  {t('block_attribute.editor.no_properties_data')}
                </p>
              )}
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

/** The real Text Options editors (style, justification, metrics, annotative). */
function TextOptionsEditor({
  draft,
  disabled,
  styleOptions,
  onChange,
}: {
  readonly draft: EnhancedAttributeDraft;
  readonly disabled: boolean;
  readonly styleOptions: readonly string[];
  readonly onChange: (patch: Partial<EnhancedAttributeDraft>) => void;
}) {
  const { t } = useI18n();
  const hasCurrentStyle = draft.textStyle !== '' && styleOptions.includes(draft.textStyle);
  return (
    <div className="block-attribute-editor__fields">
      <label className="block-attribute-editor__field" htmlFor="enhanced-attribute-editor-style">
        <span>{t('block_attribute.field.text_style')}</span>
        <select
          id="enhanced-attribute-editor-style"
          className="block-attribute-dialog__control"
          value={draft.textStyle}
          disabled={disabled}
          onChange={event => onChange({ textStyle: event.target.value })}
        >
          {!hasCurrentStyle ? (
            <option value={draft.textStyle}>{draft.textStyle === '' ? '—' : draft.textStyle}</option>
          ) : null}
          {styleOptions.map(name => <option key={name} value={name}>{name}</option>)}
        </select>
      </label>
      <label className="block-attribute-editor__field" htmlFor="enhanced-attribute-editor-align-h">
        <span>{t('block_attribute.editor.justify_h')}</span>
        <select
          id="enhanced-attribute-editor-align-h"
          className="block-attribute-dialog__control"
          value={draft.hAlign}
          disabled={disabled}
          onChange={event => onChange({ hAlign: event.target.value as CadAttributeAlignH })}
        >
          {ATTRIBUTE_ALIGN_H_OPTIONS.map(option => (
            <option key={option.value} value={option.value}>{t(option.labelKey)}</option>
          ))}
        </select>
      </label>
      <label className="block-attribute-editor__field" htmlFor="enhanced-attribute-editor-align-v">
        <span>{t('block_attribute.editor.justify_v')}</span>
        <select
          id="enhanced-attribute-editor-align-v"
          className="block-attribute-dialog__control"
          value={draft.vAlign}
          disabled={disabled}
          onChange={event => onChange({ vAlign: event.target.value as CadAttributeAlignV })}
        >
          {ATTRIBUTE_ALIGN_V_OPTIONS.map(option => (
            <option key={option.value} value={option.value}>{t(option.labelKey)}</option>
          ))}
        </select>
      </label>
      <label className="block-attribute-editor__field" htmlFor="enhanced-attribute-editor-height">
        <span>{t('block_attribute.field.height')}</span>
        <input
          id="enhanced-attribute-editor-height"
          className="block-attribute-dialog__control"
          inputMode="decimal"
          value={draft.height}
          disabled={disabled}
          onChange={event => onChange({ height: event.target.value })}
        />
      </label>
      <label className="block-attribute-editor__field" htmlFor="enhanced-attribute-editor-width-factor">
        <span>{t('block_attribute.field.width_factor')}</span>
        <input
          id="enhanced-attribute-editor-width-factor"
          className="block-attribute-dialog__control"
          inputMode="decimal"
          value={draft.widthFactor}
          disabled={disabled}
          onChange={event => onChange({ widthFactor: event.target.value })}
        />
      </label>
      <label className="block-attribute-editor__field" htmlFor="enhanced-attribute-editor-rotation">
        <span>{t('block_attribute.field.rotation')}</span>
        <input
          id="enhanced-attribute-editor-rotation"
          className="block-attribute-dialog__control"
          inputMode="decimal"
          value={draft.rotation}
          disabled={disabled}
          onChange={event => onChange({ rotation: event.target.value })}
        />
      </label>
      <label className="block-attribute-editor__field" htmlFor="enhanced-attribute-editor-oblique">
        <span>{t('block_attribute.field.oblique_angle')}</span>
        <input
          id="enhanced-attribute-editor-oblique"
          className="block-attribute-dialog__control"
          inputMode="decimal"
          value={draft.oblique}
          disabled={disabled}
          onChange={event => onChange({ oblique: event.target.value })}
        />
      </label>
      <label className="block-attribute-editor__field" htmlFor="enhanced-attribute-editor-wrap">
        <span>{t('block_attribute.field.boundary_width')}</span>
        <input
          id="enhanced-attribute-editor-wrap"
          className="block-attribute-dialog__control"
          inputMode="decimal"
          value={draft.wrapWidth}
          disabled={disabled}
          onChange={event => onChange({ wrapWidth: event.target.value })}
        />
      </label>
      <label className="block-attribute-editor__field block-attribute-editor__check">
        <span>{t('block_attribute.field.annotative')}</span>
        <input
          type="checkbox"
          checked={draft.annotative}
          disabled={disabled}
          onChange={event => onChange({ annotative: event.target.checked })}
        />
      </label>
      <label className="block-attribute-editor__field block-attribute-editor__check">
        <span>{t('block_attribute.field.backwards')}</span>
        <input
          id="enhanced-attribute-editor-backwards"
          type="checkbox"
          checked={draft.backwards}
          disabled={disabled}
          onChange={event => onChange({ backwards: event.target.checked })}
        />
      </label>
      <label className="block-attribute-editor__field block-attribute-editor__check">
        <span>{t('block_attribute.field.upside_down')}</span>
        <input
          id="enhanced-attribute-editor-upside-down"
          type="checkbox"
          checked={draft.upsideDown}
          disabled={disabled}
          onChange={event => onChange({ upsideDown: event.target.checked })}
        />
      </label>
      <p className="block-attribute-dialog__note" title={t('block_attribute.field.boundary_width')}>
        {t('block_attribute.editor.wrap_hint')}
      </p>
    </div>
  );
}

/** The real Properties editors (layer, color, linetype, lineweight). */
function PropertiesEditor({
  properties,
  draft,
  disabled,
  linetypeOptions,
  lineweightOptions,
  onChange,
}: {
  readonly properties: CadInsertAttributePropertiesStatus;
  readonly draft: EnhancedAttributeDraft;
  readonly disabled: boolean;
  readonly linetypeOptions: readonly string[];
  readonly lineweightOptions: readonly string[];
  readonly onChange: (patch: Partial<EnhancedAttributeDraft>) => void;
}) {
  const { t } = useI18n();
  return (
    <div className="block-attribute-editor__fields">
      <datalist id="enhanced-attribute-editor-linetype-options">
        {linetypeOptions.map(option => <option key={option} value={option} />)}
      </datalist>
      <datalist id="enhanced-attribute-editor-lineweight-options">
        {lineweightOptions.map(option => <option key={option} value={option} />)}
      </datalist>
      <label className="block-attribute-editor__field" htmlFor="enhanced-attribute-editor-layer">
        <span>{t('block_attribute.field.layer')}</span>
        <input
          id="enhanced-attribute-editor-layer"
          className="block-attribute-dialog__control"
          value={draft.layer}
          disabled={disabled}
          title={properties.layer === null ? t('block_attribute.editor.layer_unresolved') : undefined}
          onChange={event => onChange({ layer: event.target.value })}
        />
      </label>
      <label className="block-attribute-editor__field" htmlFor="enhanced-attribute-editor-color">
        <span>{t('block_attribute.field.color')}</span>
        <input
          id="enhanced-attribute-editor-color"
          className="block-attribute-dialog__control"
          value={draft.color}
          disabled={disabled}
          title={t('block_attribute.editor.color_hint')}
          onChange={event => onChange({ color: event.target.value })}
        />
      </label>
      <label className="block-attribute-editor__field" htmlFor="enhanced-attribute-editor-linetype">
        <span>{t('block_attribute.field.linetype')}</span>
        <input
          id="enhanced-attribute-editor-linetype"
          className="block-attribute-dialog__control"
          list="enhanced-attribute-editor-linetype-options"
          value={draft.linetype}
          disabled={disabled}
          onChange={event => onChange({ linetype: event.target.value })}
        />
      </label>
      <label className="block-attribute-editor__field" htmlFor="enhanced-attribute-editor-lineweight">
        <span>{t('block_attribute.field.lineweight')}</span>
        <input
          id="enhanced-attribute-editor-lineweight"
          className="block-attribute-dialog__control"
          list="enhanced-attribute-editor-lineweight-options"
          value={draft.lineweight}
          disabled={disabled}
          onChange={event => onChange({ lineweight: event.target.value })}
        />
      </label>
    </div>
  );
}
