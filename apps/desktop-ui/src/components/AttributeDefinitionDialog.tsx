// Attribute Definition dialog (bare `ATTDEF`).
//
// The layout follows the reference two-column form: the left column holds the
// `Mode` group (Invisible / Constant / Verify / Preset / Lock position /
// Multiple lines) over the `Insertion Point` group (Specify on-screen plus
// X / Y / Z), and the right column holds the `Attribute` group (Tag / Prompt /
// Default, plus the block the host command needs) over the `Text Settings`
// group (one combined Justification, Text style, Annotative, Text height,
// Rotation, Boundary width). `Align below previous attribute definition` sits
// below the columns, and the footer is `OK` / `Cancel` / `Help`.
//
// Real: the block choice (`cad_status.blocks`, named definitions only), Tag,
// Prompt, Default, the six mode flags (Invisible / Constant / Verify / Preset /
// Lock position / Multiple lines), Justification (`JUSTIFY`), Text style
// (`STYLE`), the Annotative switch, Text height, Rotation, Boundary width (only
// while Multiple lines is on), and Position X/Y/Z. `OK` assembles the typed
// `ATTDEF …` line and submits it through the one command funnel, then closes;
// the host re-validates the block, the tag, the text style and the document and
// its verdict is what the command line shows. This dialog reports no success of
// its own.
//
// Disabled (never submitting): `Specify on-screen` (no pick flow), the
// `Insert Field` button beside `Default`, the pick buttons beside `Text height`,
// `Rotation` and `Boundary width`, `Align below previous attribute definition`
// and `Help`.
import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import {
  ATTDEF_ALIGN_BELOW_PENDING_KEY,
  ATTDEF_HELP_PENDING_KEY,
  ATTDEF_SPECIFY_ON_SCREEN_PENDING_KEY,
  ATTRIBUTE_DEFINITION_AXES,
  ATTRIBUTE_DEFINITION_JUSTIFICATION_OPTIONS,
  ATTRIBUTE_DEFINITION_MODES,
  attributeDefinitionBlockOptions,
  attributeDefinitionCommand,
  attributeDefinitionDraftFor,
  attributeDefinitionJustificationSelection,
  attributeDefinitionJustificationValue,
  attributeDefinitionTextStyles,
} from '../cad/attribute-definition.ts';
import type { AttributeDefinitionDraft } from '../cad/attribute-definition.ts';
import './attribute-definition-dialog.css';

export interface AttributeDefinitionDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function AttributeDefinitionDialog({ onClose }: AttributeDefinitionDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const closeRef = useRef<HTMLButtonElement | null>(null);
  const status = shell.status as CadStatus | null;
  const options = useMemo(() => attributeDefinitionBlockOptions(status), [status]);
  const textStyles = useMemo(() => attributeDefinitionTextStyles(status), [status]);
  const [draft, setDraft] = useState<AttributeDefinitionDraft>(() => attributeDefinitionDraftFor(status));
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  // A freshly opened form is incomplete by definition (no tag yet); the refusal
  // sentence only appears once the user has actually edited something, so the
  // first paint is not an error.
  const [touched, setTouched] = useState(false);

  useConfirmDialogFocus({ dialog: dialogRef, initial: closeRef }, onClose);

  // A poll can add or rename block definitions: keep the chosen block while it
  // still exists, otherwise move to the first real choice. Never keep a name the
  // drawing no longer has (the host would refuse it as `unknown_block`).
  useEffect(() => {
    if (options.length === 0) {
      if (draft.block !== '') setDraft(current => ({ ...current, block: '' }));
      return;
    }
    if (!options.some(option => option.name === draft.block)) {
      setDraft(current => ({ ...current, block: options[0].name }));
    }
  }, [options, draft.block]);

  const plan = attributeDefinitionCommand(draft);
  const admitted = plan.kind === 'command' && shell.canCommand(plan.command);
  const shellBusy = busy || shell.pending;
  const hasDocument = (status?.documentLabel ?? null) !== null;

  const set = useCallback(<K extends keyof AttributeDefinitionDraft>(
    key: K,
    value: AttributeDefinitionDraft[K],
  ) => {
    setTouched(true);
    setDraft(current => ({ ...current, [key]: value }) as AttributeDefinitionDraft);
  }, []);

  const setJustification = useCallback((value: string) => {
    const next = attributeDefinitionJustificationSelection(value);
    if (next === null) return;
    setTouched(true);
    setDraft(current => ({ ...current, hAlign: next.hAlign, vAlign: next.vAlign }));
  }, []);

  const emptyReason = !hasDocument
    ? t('attdef.empty.no_document')
    : options.length === 0
      ? t('attdef.empty.no_blocks')
      : null;

  const okTitle = emptyReason !== null
    ? emptyReason
    : plan.kind === 'refused'
      ? t(plan.reasonKey)
      : !admitted
        ? t('attdef.error.not_admitted')
        : shellBusy
          ? t('linux.busy')
          : t('attdef.ok_hint');
  const canOk = emptyReason === null && plan.kind === 'command' && admitted && !shellBusy;

  async function ok(): Promise<void> {
    if (shellBusy) return;
    if (plan.kind === 'refused') {
      setError(t(plan.reasonKey));
      return;
    }
    if (!shell.canCommand(plan.command)) {
      setError(t('attdef.error.not_admitted'));
      return;
    }
    setError(null);
    setBusy(true);
    try {
      // The one command funnel: the host validates and writes (or refuses) and
      // its answer is what the command line reports. A successful submit closes
      // the form; nothing here claims the attribute was created.
      await shell.submitCommand(plan.command);
      onClose();
    } catch (reason) {
      setError(t('attdef.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  return createPortal(
    <div
      className="attdef-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="attdef-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="attdef-dialog-heading"
        data-testid="attribute-definition-dialog"
      >
        <div className="attdef-dialog__head">
          <h2 id="attdef-dialog-heading">
            <Icon name="properties" size={13} />
            <span>{t('attdef.title')}</span>
          </h2>
          <IconButton
            ref={closeRef}
            icon="close"
            size="xs"
            label={t('attdef.cancel')}
            onClick={onClose}
          />
        </div>

        <div className="attdef-dialog__body">
          <div className="attdef-dialog__columns">
            <div className="attdef-dialog__column" data-column="left">
              <fieldset className="attdef-dialog__group" data-group="mode">
                <legend className="attdef-dialog__legend">{t('attdef.group.mode')}</legend>
                <div className="attdef-dialog__checks">
                  {ATTRIBUTE_DEFINITION_MODES.map(mode => (
                    <label key={mode.id} className="attdef-dialog__check">
                      <input
                        type="checkbox"
                        checked={draft[mode.id]}
                        onChange={event => set(mode.id, event.target.checked)}
                      />
                      <span>{t(mode.labelKey)}</span>
                    </label>
                  ))}
                </div>
              </fieldset>

              <fieldset className="attdef-dialog__group" data-group="insertion_point">
                <legend className="attdef-dialog__legend">{t('attdef.group.insertion_point')}</legend>
                <label
                  className="attdef-dialog__check"
                  data-pending="true"
                  title={t(ATTDEF_SPECIFY_ON_SCREEN_PENDING_KEY)}
                >
                  <input type="checkbox" checked={false} readOnly disabled />
                  <span>{t('attdef.field.specify_on_screen')}</span>
                </label>
                <div className="attdef-dialog__axes">
                  {ATTRIBUTE_DEFINITION_AXES.map(field => (
                    <div key={field.axis} className="attdef-dialog__axis">
                      <label className="attdef-dialog__label" htmlFor={field.id}>
                        {t(field.labelKey)}
                      </label>
                      <input
                        id={field.id}
                        className="attdef-dialog__control"
                        inputMode="decimal"
                        value={draft[field.axis]}
                        disabled={shellBusy}
                        onChange={event => set(field.axis, event.target.value)}
                      />
                    </div>
                  ))}
                </div>
              </fieldset>
            </div>

            <div className="attdef-dialog__column" data-column="right">
              <fieldset className="attdef-dialog__group" data-group="attribute">
                <legend className="attdef-dialog__legend">{t('attdef.group.attribute')}</legend>
                <div className="attdef-dialog__row">
                  <label className="attdef-dialog__label" htmlFor="attdef-tag">
                    {t('attdef.field.tag')}
                  </label>
                  <input
                    id="attdef-tag"
                    className="attdef-dialog__control"
                    value={draft.tag}
                    disabled={shellBusy}
                    onChange={event => set('tag', event.target.value)}
                  />
                </div>
                <div className="attdef-dialog__row">
                  <label className="attdef-dialog__label" htmlFor="attdef-prompt">
                    {t('attdef.field.prompt')}
                  </label>
                  <input
                    id="attdef-prompt"
                    className="attdef-dialog__control"
                    value={draft.prompt}
                    disabled={shellBusy}
                    onChange={event => set('prompt', event.target.value)}
                  />
                </div>
                <div className="attdef-dialog__row attdef-dialog__row--button">
                  <label className="attdef-dialog__label" htmlFor="attdef-default">
                    {t('attdef.field.default')}
                  </label>
                  <input
                    id="attdef-default"
                    className="attdef-dialog__control"
                    value={draft.defaultValue}
                    disabled={shellBusy}
                    onChange={event => set('defaultValue', event.target.value)}
                  />
                  <IconButton
                    icon="text"
                    size="xs"
                    label={t('attdef.action.insert_field')}
                    title={t('attdef.unavailable')}
                    disabled
                    data-testid="attdef-insert-field"
                  />
                </div>
                {/* The reference form targets the current block implicitly; the
                    command needs the block name, so the real choice stays
                    visible as the group's last row. */}
                <div className="attdef-dialog__row">
                  <label className="attdef-dialog__label" htmlFor="attdef-block">
                    {t('attdef.field.block')}
                  </label>
                  <select
                    id="attdef-block"
                    className="attdef-dialog__control"
                    value={draft.block}
                    disabled={options.length === 0 || shellBusy}
                    title={options.length === 0 ? emptyReason ?? undefined : t('attdef.field.block_hint')}
                    onChange={event => set('block', event.target.value)}
                  >
                    {options.length === 0 ? <option value="">—</option> : null}
                    {options.map(option => (
                      <option key={option.name} value={option.name}>
                        {`${option.name} (${option.memberCount})`}
                      </option>
                    ))}
                  </select>
                </div>
              </fieldset>

              <fieldset className="attdef-dialog__group" data-group="text_settings">
                <legend className="attdef-dialog__legend">{t('attdef.group.text_settings')}</legend>
                <div className="attdef-dialog__row">
                  <label className="attdef-dialog__label" htmlFor="attdef-justification">
                    {t('attdef.field.justification')}
                  </label>
                  <select
                    id="attdef-justification"
                    className="attdef-dialog__control"
                    value={attributeDefinitionJustificationValue(draft.hAlign, draft.vAlign)}
                    disabled={shellBusy}
                    onChange={event => setJustification(event.target.value)}
                  >
                    {ATTRIBUTE_DEFINITION_JUSTIFICATION_OPTIONS.map(option => (
                      <option key={option.value} value={option.value}>{t(option.labelKey)}</option>
                    ))}
                  </select>
                </div>
                <div className="attdef-dialog__row">
                  <label className="attdef-dialog__label" htmlFor="attdef-text-style">
                    {t('attdef.field.text_style')}
                  </label>
                  <select
                    id="attdef-text-style"
                    className="attdef-dialog__control"
                    value={draft.textStyle}
                    disabled={shellBusy}
                    onChange={event => set('textStyle', event.target.value)}
                  >
                    {!textStyles.includes(draft.textStyle) ? (
                      <option value={draft.textStyle}>{draft.textStyle === '' ? '—' : draft.textStyle}</option>
                    ) : null}
                    {textStyles.map(name => <option key={name} value={name}>{name}</option>)}
                  </select>
                </div>
                <label
                  className="attdef-dialog__check"
                  title={t('attdef.field.annotative')}
                >
                  <input
                    type="checkbox"
                    checked={draft.annotative}
                    disabled={shellBusy}
                    onChange={event => set('annotative', event.target.checked)}
                  />
                  <span>{t('attdef.field.annotative')}</span>
                </label>
                <div className="attdef-dialog__row attdef-dialog__row--button">
                  <label className="attdef-dialog__label" htmlFor="attdef-height">
                    {t('attdef.field.height')}
                  </label>
                  <input
                    id="attdef-height"
                    className="attdef-dialog__control"
                    inputMode="decimal"
                    value={draft.height}
                    disabled={shellBusy}
                    onChange={event => set('height', event.target.value)}
                  />
                  <IconButton
                    icon="select"
                    size="xs"
                    label={t('attdef.action.pick_height')}
                    title={t('attdef.unavailable')}
                    disabled
                    data-testid="attdef-pick-height"
                  />
                </div>
                <div className="attdef-dialog__row attdef-dialog__row--button">
                  <label className="attdef-dialog__label" htmlFor="attdef-rotation">
                    {t('attdef.field.rotation')}
                  </label>
                  <input
                    id="attdef-rotation"
                    className="attdef-dialog__control"
                    inputMode="decimal"
                    value={draft.rotation}
                    disabled={shellBusy}
                    onChange={event => set('rotation', event.target.value)}
                  />
                  <IconButton
                    icon="select"
                    size="xs"
                    label={t('attdef.action.pick_rotation')}
                    title={t('attdef.unavailable')}
                    disabled
                    data-testid="attdef-pick-rotation"
                  />
                </div>
                <div className="attdef-dialog__row attdef-dialog__row--button">
                  <label className="attdef-dialog__label" htmlFor="attdef-boundary-width">
                    {t('attdef.field.boundary_width')}
                  </label>
                  <input
                    id="attdef-boundary-width"
                    className="attdef-dialog__control"
                    inputMode="decimal"
                    value={draft.wrapWidth}
                    disabled={shellBusy || !draft.multipleLines}
                    title={!draft.multipleLines ? t('attdef.hint.boundary_width') : undefined}
                    onChange={event => set('wrapWidth', event.target.value)}
                  />
                  <IconButton
                    icon="select"
                    size="xs"
                    label={t('attdef.action.pick_width')}
                    title={t('attdef.unavailable')}
                    disabled
                    data-testid="attdef-pick-width"
                  />
                </div>
              </fieldset>
            </div>
          </div>

          <label
            className="attdef-dialog__check attdef-dialog__align-below"
            data-pending="true"
            title={t(ATTDEF_ALIGN_BELOW_PENDING_KEY)}
          >
            <input type="checkbox" checked={false} readOnly disabled />
            <span>{t('attdef.field.align_below')}</span>
          </label>

          {emptyReason !== null ? (
            <p className="attdef-dialog__empty" data-testid="attdef-empty">{emptyReason}</p>
          ) : null}

          {plan.kind === 'refused' && touched ? (
            <p className="attdef-dialog__note" role="status">{t(plan.reasonKey)}</p>
          ) : null}
          {error !== null ? <p className="attdef-dialog__error" role="alert">{error}</p> : null}
        </div>

        <div className="attdef-dialog__footer">
          <span className="attdef-dialog__footer-gap" />
          <Button size="xs" disabled={!canOk} title={okTitle} onClick={() => { void ok(); }}>
            {t('attdef.ok')}
          </Button>
          <Button size="xs" onClick={onClose}>
            {t('attdef.cancel')}
          </Button>
          <Button size="xs" disabled data-pending="true" title={t(ATTDEF_HELP_PENDING_KEY)}>
            {t('attdef.help')}
          </Button>
        </div>
      </div>
    </div>,
    document.body,
  );
}
