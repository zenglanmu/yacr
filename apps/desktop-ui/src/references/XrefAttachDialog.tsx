// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Attach dialog for the real XREF Attach action, shared by the References
// panel and the classic external-references panel.
//
// The layout follows the official Attach External Reference dialog: Name and
// Browse... at the top, then three columns (Preview / Reference Type on the
// left, Scale / Insertion point in the middle, Path type / Rotation / Block
// Unit on the right), Found in / Saved path details (the saved path is also
// the editable path field, so a path can still be typed or pasted), and the
// Hide Details + OK / Cancel / Help footer. Controls the host command can
// really carry are live: name, path, Attachment/Overlay, per-axis Scale X/Y/Z
// with the Uniform Scale link (Y/Z follow X and are disabled while checked),
// rotation angle and insertion X/Y/Z. Controls whose host model does not exist
// are rendered in their official shape but disabled, with a short neutral
// reason in the title attribute. The typed fields are validated locally
// (required, finite numbers, quotable name/path). `Path type` is live (Full
// path / Relative path / No path) and is sent as `PATHTYPE`. The dialog reads
// the source drawing through `cad_xref_attach_info` after a short debounce on
// path/path-type changes: Found in / Saved path show the host's real resolved
// path when available (otherwise the lexical derivation), and Block Unit shows
// the real source unit/factor read-only, with an unknown unit or old host
// leaving the factor blank and the fields disabled. Preview draws the source's
// real model-space linework as inline SVG paths (from the host's bounded
// wireframe preview), or shows a short neutral no-preview/loading sentence when
// there is no drawable geometry or the host has no preview. While the attach
// command is in flight it waits; on
// failure the host's own words (or the local catalog key) are shown verbatim
// and the typed inputs stay in place; on success the controller closes and
// resets the dialog and the panel already renders the host's refreshed rows.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { IconButton } from '../components/primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import { canPickFile, pickFile } from '../files/pick-file.ts';
import { useConfirmDialogFocus } from '../components/confirm-focus.ts';
import {
  attachInputRefusals, attachPathRefusalKey, parseXrefPathType,
} from './xref-attach.ts';
import type {
  AttachFailure, AttachInputRefusalKey, XrefAttachInput, XrefPathType,
} from './xref-attach.ts';
import {
  attachBlockUnitDisplay, attachPathInfoDisplay, attachUnitLabelKey, formatAttachFactor, readXrefAttachInfo,
  XREF_ATTACH_INFO_DEBOUNCE_MS,
} from './xref-attach-info.ts';
import type { XrefAttachInfoState } from './xref-attach-info.ts';
import { attachPreviewDisplay } from './xref-preview.ts';
import type { XrefAttachPhase } from './use-xref-attach.ts';
import './xref-detach.css';

export interface XrefAttachDialogProps {
  readonly phase: XrefAttachPhase;
  readonly failure: AttachFailure | null;
  readonly pending: boolean;
  readonly name: string;
  readonly path: string;
  readonly pathType: XrefPathType;
  readonly overlay: boolean;
  readonly scaleX: string;
  readonly scaleY: string;
  readonly scaleZ: string;
  readonly uniformScale: boolean;
  readonly rotation: string;
  readonly insertX: string;
  readonly insertY: string;
  readonly insertZ: string;
  readonly onNameChange: (value: string) => void;
  readonly onPathChange: (value: string) => void;
  readonly onPathTypeChange: (value: XrefPathType) => void;
  readonly onOverlayChange: (value: boolean) => void;
  readonly onScaleXChange: (value: string) => void;
  readonly onScaleYChange: (value: string) => void;
  readonly onScaleZChange: (value: string) => void;
  readonly onUniformScaleChange: (value: boolean) => void;
  readonly onRotationChange: (value: string) => void;
  readonly onInsertXChange: (value: string) => void;
  readonly onInsertYChange: (value: string) => void;
  readonly onInsertZChange: (value: string) => void;
  readonly onConfirm: () => void;
  readonly onClose: () => void;
}

export function XrefAttachDialog({
  phase,
  failure,
  pending,
  name,
  path,
  pathType,
  overlay,
  scaleX,
  scaleY,
  scaleZ,
  uniformScale,
  rotation,
  insertX,
  insertY,
  insertZ,
  onNameChange,
  onPathChange,
  onPathTypeChange,
  onOverlayChange,
  onScaleXChange,
  onScaleYChange,
  onScaleZChange,
  onUniformScaleChange,
  onRotationChange,
  onInsertXChange,
  onInsertYChange,
  onInsertZChange,
  onConfirm,
  onClose,
}: XrefAttachDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const canPick = canPickFile(shell);
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const nameRef = useRef<HTMLInputElement | null>(null);
  const safeRef = useRef<HTMLButtonElement | null>(null);
  useConfirmDialogFocus({ dialog: dialogRef, initial: nameRef }, onClose);
  const [detailsOpen, setDetailsOpen] = useState(true);
  const [browseError, setBrowseError] = useState<string | null>(null);
  const [browsing, setBrowsing] = useState(false);
  const [infoState, setInfoState] = useState<XrefAttachInfoState>({
    phase: 'idle', answer: null,
  });
  const infoSeq = useRef(0);
  const submitting = phase === 'submitting';
  const failed = phase === 'failed';
  const input: XrefAttachInput = {
    name, path, pathType, overlay, scaleX, scaleY, scaleZ, uniformScale,
    rotation, insertX, insertY, insertZ,
  };
  const refusals = attachInputRefusals(input);
  const pathInfo = attachPathInfoDisplay(infoState, { path, pathType });
  const blockUnit = attachBlockUnitDisplay(infoState, { path, pathType });
  const previewDisplay = attachPreviewDisplay(infoState, { path, pathType });
  const unitLabelKey = blockUnit.available ? attachUnitLabelKey(blockUnit.unit) : null;
  const unitText = unitLabelKey === null ? '—' : t(unitLabelKey);
  const factorText = blockUnit.factor === null ? '—' : formatAttachFactor(blockUnit.factor);
  const unitHint = infoState.phase === 'loading'
    ? t('references.attach.unit_loading')
    : t('references.attach.unit_unavailable');
  const noneValue = t('references.attach.none_value');
  const localFailureKey = failed && failure !== null && failure.kind === 'local'
    ? failure.key
    : null;
  const invalid = (key: AttachInputRefusalKey | null): true | undefined =>
    localFailureKey !== null && key !== null && localFailureKey === key ? true : undefined;
  const confirmLabel = submitting
    ? t('references.attach.submitting_button')
    : failed
      ? t('references.attach.retry')
      : t('references.attach.confirm_button');
  const safeLabel = submitting
    ? t('references.attach.close')
    : t('references.attach.cancel');
  // Read source unit/path information after a short debounce, never on every
  // keystroke. A local refusal (empty/control/quote) never reaches the host;
  // stale answers are ignored by sequence and a failure falls back to the
  // lexical path display with Block Unit disabled.
  useEffect(() => {
    infoSeq.current += 1;
    const seq = infoSeq.current;
    const trimmed = path.trim();
    if (trimmed.length === 0 || attachPathRefusalKey(path) !== null) {
      setInfoState({ phase: 'idle', answer: null });
      return undefined;
    }
    setInfoState({ phase: 'idle', answer: null });
    const timer = setTimeout(() => {
      if (infoSeq.current !== seq) return;
      setInfoState({ phase: 'loading', answer: null });
      void readXrefAttachInfo(invoke, trimmed, pathType)
        .then(answer => {
          if (infoSeq.current !== seq) return;
          setInfoState({ phase: 'ready', answer });
        })
        .catch(() => {
          if (infoSeq.current !== seq) return;
          setInfoState({ phase: 'error', answer: null });
        });
    }, XREF_ATTACH_INFO_DEBOUNCE_MS);
    return () => {
      clearTimeout(timer);
      infoSeq.current += 1;
    };
  }, [path, pathType]);
  const browse = async () => {
    if (!canPick || submitting || browsing) return;
    setBrowsing(true);
    setBrowseError(null);
    try {
      const picked = await pickFile(invoke, {
        title: t('references.attach.browse_title'),
        extensions: ['dwg', 'dxf'],
      });
      if (picked !== null) onPathChange(picked);
    } catch (error) {
      setBrowseError(error instanceof Error ? error.message : String(error));
    } finally {
      setBrowsing(false);
    }
  };
  return createPortal(
    <div
      className="xref-detach__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="xref-detach xref-attach"
        role="dialog"
        aria-modal="true"
        aria-labelledby="xref-attach-heading"
        tabIndex={-1}
      >
        <header className="xref-detach__head">
          <h2 id="xref-attach-heading">
            <Icon name="reference" size={14} />
            {t('references.attach.title')}
          </h2>
          <IconButton icon="close" size="xs" label={t('resources.close')} onClick={onClose} />
        </header>
        <div className="xref-detach__body xref-attach__body">
          <div className="xref-attach__row">
            <label htmlFor="xref-attach-name">{t('references.attach.name_label')}</label>
            <div className="xref-attach__name-line">
              <input
                ref={nameRef}
                id="xref-attach-name"
                className="xref-detach__input"
                type="text"
                value={name}
                spellCheck={false}
                autoComplete="off"
                disabled={submitting}
                title={t('references.attach.name_hint')}
                aria-invalid={invalid(refusals.name)}
                onChange={event => onNameChange(event.target.value)}
              />
              <span className="xref-attach__name-arrow" aria-hidden="true" />
              <button
                type="button"
                className="xref-attach__browse"
                disabled={submitting || browsing || !canPick}
                title={canPick
                  ? t('references.attach.browse_title')
                  : t('references.attach.browse_unavailable')}
                onClick={() => { void browse(); }}
              >
                {t('references.attach.browse_label')}
              </button>
            </div>
          </div>
          {browseError !== null ? (
            <p className="xref-detach__error" role="alert">{browseError}</p>
          ) : null}
          <div className="xref-attach__columns">
            <section className="xref-attach__column">
              <fieldset className="xref-attach__group">
                <legend>{t('references.attach.preview_group')}</legend>
                {previewDisplay.kind === 'preview' ? (
                  <div className="xref-attach__preview xref-attach__preview--drawing">
                    <svg
                      className="xref-attach__preview-svg"
                      viewBox={previewDisplay.model.viewBox}
                      preserveAspectRatio="xMidYMid meet"
                      role="img"
                      aria-label={t(previewDisplay.ariaLabelKey)}
                    >
                      {previewDisplay.model.paths.map((shape, index) => (
                        <path
                          key={index}
                          d={shape.d}
                          fill="none"
                          stroke="currentColor"
                          strokeWidth={1}
                          vectorEffect="non-scaling-stroke"
                        />
                      ))}
                    </svg>
                    {previewDisplay.truncatedKey !== null ? (
                      <p className="xref-attach__preview-status" role="status">
                        {t(previewDisplay.truncatedKey)}
                      </p>
                    ) : null}
                  </div>
                ) : (
                  <div className="xref-attach__preview xref-attach__preview--empty" role="status">
                    <span>{t(previewDisplay.messageKey)}</span>
                  </div>
                )}
              </fieldset>
              <fieldset className="xref-attach__group">
                <legend>{t('references.attach.type_label')}</legend>
                <label className="xref-attach__radio">
                  <input
                    type="radio"
                    name="xref-attach-type"
                    checked={!overlay}
                    disabled={submitting}
                    onChange={() => onOverlayChange(false)}
                  />
                  {t('references.attach.type_attachment')}
                </label>
                <label className="xref-attach__radio">
                  <input
                    type="radio"
                    name="xref-attach-type"
                    checked={overlay}
                    disabled={submitting}
                    onChange={() => onOverlayChange(true)}
                  />
                  {t('references.attach.type_overlay')}
                </label>
              </fieldset>
              <label
                className="xref-attach__check is-disabled"
                title={t('references.attach.geographic_reason')}
              >
                <input type="checkbox" defaultChecked={false} disabled />
                {t('references.attach.locate_geographic')}
              </label>
            </section>
            <section className="xref-attach__column">
              <fieldset className="xref-attach__group">
                <legend>{t('references.attach.scale_label')}</legend>
                <label
                  className="xref-attach__check is-disabled"
                  title={t('references.attach.onscreen_reason')}
                >
                  <input type="checkbox" defaultChecked={false} disabled />
                  {t('references.attach.specify_onscreen')}
                </label>
                <div className="xref-attach__axis">
                  <label htmlFor="xref-attach-scale-x">{t('references.attach.scale_x_label')}</label>
                  <input
                    id="xref-attach-scale-x"
                    className="xref-detach__input"
                    type="text"
                    inputMode="decimal"
                    value={scaleX}
                    spellCheck={false}
                    autoComplete="off"
                    disabled={submitting}
                    aria-invalid={invalid(refusals.scaleX)}
                    onChange={event => onScaleXChange(event.target.value)}
                  />
                </div>
                <div className="xref-attach__axis">
                  <label htmlFor="xref-attach-scale-y">{t('references.attach.scale_y_label')}</label>
                  <input
                    id="xref-attach-scale-y"
                    className="xref-detach__input"
                    type="text"
                    inputMode="decimal"
                    value={scaleY}
                    spellCheck={false}
                    autoComplete="off"
                    disabled={submitting || uniformScale}
                    aria-invalid={invalid(refusals.scaleY)}
                    onChange={event => onScaleYChange(event.target.value)}
                  />
                </div>
                <div className="xref-attach__axis">
                  <label htmlFor="xref-attach-scale-z">{t('references.attach.scale_z_label')}</label>
                  <input
                    id="xref-attach-scale-z"
                    className="xref-detach__input"
                    type="text"
                    inputMode="decimal"
                    value={scaleZ}
                    spellCheck={false}
                    autoComplete="off"
                    disabled={submitting || uniformScale}
                    aria-invalid={invalid(refusals.scaleZ)}
                    onChange={event => onScaleZChange(event.target.value)}
                  />
                </div>
                <label className="xref-attach__check">
                  <input
                    type="checkbox"
                    checked={uniformScale}
                    disabled={submitting}
                    onChange={event => onUniformScaleChange(event.target.checked)}
                  />
                  {t('references.attach.scale_uniform_label')}
                </label>
              </fieldset>
              <fieldset className="xref-attach__group">
                <legend>{t('references.attach.insert_label')}</legend>
                <label
                  className="xref-attach__check is-disabled"
                  title={t('references.attach.onscreen_reason')}
                >
                  <input type="checkbox" defaultChecked={false} disabled />
                  {t('references.attach.specify_onscreen')}
                </label>
                <div className="xref-attach__axis">
                  <label htmlFor="xref-attach-insert-x">{t('references.attach.insert_x_label')}</label>
                  <input
                    id="xref-attach-insert-x"
                    className="xref-detach__input"
                    type="text"
                    inputMode="decimal"
                    value={insertX}
                    spellCheck={false}
                    autoComplete="off"
                    disabled={submitting}
                    aria-invalid={invalid(refusals.insertX)}
                    onChange={event => onInsertXChange(event.target.value)}
                  />
                </div>
                <div className="xref-attach__axis">
                  <label htmlFor="xref-attach-insert-y">{t('references.attach.insert_y_label')}</label>
                  <input
                    id="xref-attach-insert-y"
                    className="xref-detach__input"
                    type="text"
                    inputMode="decimal"
                    value={insertY}
                    spellCheck={false}
                    autoComplete="off"
                    disabled={submitting}
                    aria-invalid={invalid(refusals.insertY)}
                    onChange={event => onInsertYChange(event.target.value)}
                  />
                </div>
                <div className="xref-attach__axis">
                  <label htmlFor="xref-attach-insert-z">{t('references.attach.insert_z_label')}</label>
                  <input
                    id="xref-attach-insert-z"
                    className="xref-detach__input"
                    type="text"
                    inputMode="decimal"
                    value={insertZ}
                    spellCheck={false}
                    autoComplete="off"
                    disabled={submitting}
                    aria-invalid={invalid(refusals.insertZ)}
                    onChange={event => onInsertZChange(event.target.value)}
                  />
                </div>
              </fieldset>
            </section>
            <section className="xref-attach__column">
              <fieldset className="xref-attach__group">
                <legend>{t('references.attach.path_type_group')}</legend>
                <select
                  id="xref-attach-path-type"
                  className="xref-detach__input"
                  disabled={submitting}
                  value={pathType}
                  title={t('references.attach.path_type_hint')}
                  aria-label={t('references.attach.path_type_group')}
                  onChange={event => {
                    const next = parseXrefPathType(event.target.value);
                    if (next !== null) onPathTypeChange(next);
                  }}
                >
                  <option value="full">{t('references.attach.path_type_full')}</option>
                  <option value="relative">{t('references.attach.path_type_relative')}</option>
                  <option value="none">{t('references.attach.path_type_none')}</option>
                </select>
              </fieldset>
              <fieldset className="xref-attach__group">
                <legend>{t('references.attach.rotation_label')}</legend>
                <label
                  className="xref-attach__check is-disabled"
                  title={t('references.attach.onscreen_reason')}
                >
                  <input type="checkbox" defaultChecked={false} disabled />
                  {t('references.attach.specify_onscreen')}
                </label>
                <div className="xref-attach__axis">
                  <label htmlFor="xref-attach-rotation">{t('references.attach.angle_label')}</label>
                  <input
                    id="xref-attach-rotation"
                    className="xref-detach__input"
                    type="text"
                    inputMode="decimal"
                    value={rotation}
                    spellCheck={false}
                    autoComplete="off"
                    disabled={submitting}
                    aria-invalid={invalid(refusals.rotation)}
                    onChange={event => onRotationChange(event.target.value)}
                  />
                </div>
              </fieldset>
              <fieldset className="xref-attach__group">
                <legend>{t('references.attach.block_unit_group')}</legend>
                <div className="xref-attach__axis">
                  <label htmlFor="xref-attach-unit">{t('references.attach.unit_label')}</label>
                  <input
                    id="xref-attach-unit"
                    className="xref-detach__input"
                    type="text"
                    value={unitText}
                    disabled={!blockUnit.available}
                    readOnly
                    title={blockUnit.available ? undefined : unitHint}
                  />
                </div>
                <div className="xref-attach__axis">
                  <label htmlFor="xref-attach-factor">{t('references.attach.factor_label')}</label>
                  <input
                    id="xref-attach-factor"
                    className="xref-detach__input"
                    type="text"
                    value={factorText}
                    disabled={!blockUnit.available}
                    readOnly
                    title={blockUnit.available ? undefined : unitHint}
                  />
                </div>
                {infoState.phase === 'loading' ? (
                  <p className="xref-attach__unit-status" role="status">
                    {t('references.attach.unit_loading')}
                  </p>
                ) : null}
                {infoState.phase === 'error' ? (
                  <p className="xref-attach__unit-status" role="status">
                    {t('references.attach.unit_unavailable')}
                  </p>
                ) : null}
              </fieldset>
            </section>
          </div>
          {detailsOpen ? (
            <div className="xref-attach__details">
              <dl className="xref-detach__paths">
                <dt>{t('references.attach.found_in_label')}</dt>
                <dd>{pathInfo.foundIn ?? noneValue}</dd>
                <dt>{t('references.attach.saved_path_label')}</dt>
                <dd className="xref-attach__saved-path">
                  <input
                    id="xref-attach-path"
                    className="xref-detach__input"
                    type="text"
                    value={path}
                    spellCheck={false}
                    autoComplete="off"
                    disabled={submitting}
                    title={t('references.attach.path_hint')}
                    aria-label={t('references.attach.saved_path_label')}
                    aria-invalid={invalid(refusals.path)}
                    onChange={event => {
                      setBrowseError(null);
                      onPathChange(event.target.value);
                    }}
                  />
                  {pathInfo.savedPath === null || pathInfo.savedPath !== path.trim() ? (
                    <span className="xref-attach__saved-path-value">
                      {pathInfo.savedPath ?? noneValue}
                    </span>
                  ) : null}
                </dd>
              </dl>
            </div>
          ) : null}
          {submitting ? (
            <p className="xref-detach__status" role="status">
              {t('references.attach.submitting', { name: name.trim() })}
            </p>
          ) : null}
          {failed && failure !== null ? (
            <p className="xref-detach__error" role="alert">
              {failure.kind === 'host' ? failure.detail : t(failure.key, failure.params)}
            </p>
          ) : null}
        </div>
        <footer className="xref-detach__foot xref-attach__foot">
          <button
            type="button"
            className="xref-attach__details-toggle"
            aria-expanded={detailsOpen}
            onClick={() => setDetailsOpen(open => !open)}
          >
            {detailsOpen
              ? t('references.attach.hide_details')
              : t('references.attach.show_details')}
          </button>
          <div className="xref-attach__buttons">
            <button
              type="button"
              className="xref-detach__confirm"
              disabled={submitting || pending}
              onClick={onConfirm}
            >
              {confirmLabel}
            </button>
            <button
              ref={safeRef}
              type="button"
              className="xref-detach__cancel"
              onClick={onClose}
            >
              {safeLabel}
            </button>
            <button
              type="button"
              className="xref-attach__help"
              disabled
              title={t('references.attach.help_reason')}
            >
              {t('references.attach.help_label')}
            </button>
          </div>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
