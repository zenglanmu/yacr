// AutoCAD 2024's Lineweight dialog for the layers palette's Lineweight cell.
//
// The list is derived from the host's `cad_status.currentProperties.lineweightOptions`
// (the session/CELWEIGHT grammar: `ByLayer`, `ByBlock`, `Default` and millimetre
// strings). A layer record stores DXF's 1/100 mm integer, so every option is
// converted to the layer grammar (`layerLineweightOptions`): `ByLayer` and
// `Default` stay symbolic, `0.35` becomes `35`, `ByBlock` is dropped (the layer
// model has no such variant), and out-of-range/non-convertible entries are never
// offered. The `Original:` / `New:` preview reads the row's current stored value
// and the selected option; nothing is mirrored locally.
//
// OK writes the 1/100 mm string through the row's existing property-write
// callback (`cad_set_layer_property` key `lineweight`); the palette's store
// read-back stays authoritative and a host refusal uses its existing error line.
// Help is disabled with pending copy because no Help viewer is wired.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Button } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import type { CadCurrentProperties } from '../cad/cad-status-types.ts';
import {
  layerLineweightOptions,
  lineweightDisplayLabel,
} from '../layers/layer-attributes.ts';
import './layer-attribute-dialogs.css';

export interface LineweightDialogProps {
  /** The layer the dialog addresses (reported as `data-layer`). */
  readonly layerName: string;
  /** The layer's current stored lineweight, verbatim from the host. */
  readonly current: string;
  /** A write is in flight: selection and OK are unavailable. */
  readonly busy: boolean;
  /** OK: the chosen layer-grammar value (`ByLayer`, `Default`, or 1/100 mm). */
  readonly onCommit: (value: string) => void;
  /** Cancel, Escape or a backdrop press. */
  readonly onClose: () => void;
}

const NONE = '\u2014';

/** A proportional sample stroke for a real numeric weight (not a fabricated value). */
function samplePixels(hundredths: number): number {
  return Math.max(1, Math.min(6, Math.round((hundredths / 100) * 6)));
}

export function LineweightDialog({
  layerName,
  current,
  busy,
  onCommit,
  onClose,
}: LineweightDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const currentProps = (shell.status?.currentProperties ?? null) as CadCurrentProperties | null;
  const options = layerLineweightOptions(currentProps?.lineweightOptions);
  const [selected, setSelected] = useState<string | null>(() => {
    const match = options.find(entry => entry.value === current);
    return match ? match.value : null;
  });
  const rowRefs = useRef(new Map<string, HTMLButtonElement>());
  const cancelRef = useRef<HTMLButtonElement | null>(null);
  const focusedOnce = useRef(false);
  const selectedOption = options.find(entry => entry.value === selected) ?? null;
  const originalLabel = lineweightDisplayLabel(current) || NONE;

  // A host refresh while the dialog is open can drop an option; a selection the
  // list no longer offers is cleared instead of kept invisibly.
  useEffect(() => {
    if (selected !== null && options.some(entry => entry.value === selected)) return;
    const match = options.find(entry => entry.value === current);
    setSelected(match ? match.value : null);
  }, [options, selected, current]);

  // Initial focus: the current weight when it is offered, else the first row,
  // else Cancel (the only enabled footer button when the list is empty).
  useEffect(() => {
    if (focusedOnce.current) return;
    focusedOnce.current = true;
    const firstRow = rowRefs.current.values().next().value as HTMLButtonElement | undefined;
    const target = (selected !== null ? rowRefs.current.get(selected) : undefined)
      ?? firstRow
      ?? cancelRef.current;
    target?.focus?.({ preventScroll: true });
  }, [selected]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  const commit = () => {
    if (busy || selected === null) return;
    onCommit(selected);
  };

  return createPortal(
    <div
      className="layer-attr-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
      onClick={event => event.stopPropagation()}
      onContextMenu={event => event.stopPropagation()}
      onKeyDown={event => event.stopPropagation()}
    >
      <section
        className="layer-attr-dialog layer-lineweight-dialog"
        data-layer={layerName}
        role="dialog"
        aria-modal="true"
        aria-labelledby="lineweight-dialog-title"
        aria-describedby="lineweight-dialog-pending-note"
      >
        <header className="layer-attr-dialog__head">
          <h2 id="lineweight-dialog-title">{t('layers.lineweight_dialog.title')}</h2>
        </header>
        <div className="layer-attr-dialog__body">
          <p className="layer-attr-dialog__label">{t('layers.lineweight_dialog.lineweights')}</p>
          {options.length === 0 ? (
            <div className="layer-lineweight-dialog__list is-empty">
              <p className="layer-attr-dialog__empty">{t('layers.lineweight_dialog.empty')}</p>
            </div>
          ) : (
            <div
              className="layer-lineweight-dialog__list"
              role="group"
              aria-label={t('layers.lineweight_dialog.lineweights')}
            >
              {options.map(entry => {
                const active = selected === entry.value;
                return (
                  <button
                    key={entry.value}
                    ref={node => {
                      if (node) rowRefs.current.set(entry.value, node);
                      else rowRefs.current.delete(entry.value);
                    }}
                    type="button"
                    className={['layer-lineweight-dialog__row', active ? 'is-selected' : ''].filter(Boolean).join(' ')}
                    aria-pressed={active}
                    title={entry.label}
                    disabled={busy}
                    onClick={() => setSelected(entry.value)}
                    onDoubleClick={() => { if (!busy) onCommit(entry.value); }}
                  >
                    {entry.hundredths !== null ? (
                      <span
                        className="layer-lineweight-dialog__sample"
                        style={{ borderTopWidth: `${samplePixels(entry.hundredths)}px` }}
                        aria-hidden="true"
                      />
                    ) : (
                      <span className="layer-lineweight-dialog__sample is-symbol" aria-hidden="true" />
                    )}
                    <span className="layer-lineweight-dialog__value">{entry.label}</span>
                  </button>
                );
              })}
            </div>
          )}
          <div className="layer-lineweight-dialog__preview">
            <p>
              <span className="layer-lineweight-dialog__preview-label">
                {t('layers.lineweight_dialog.original')}
              </span>
              <span className="layer-lineweight-dialog__preview-value">{originalLabel}</span>
            </p>
            <p>
              <span className="layer-lineweight-dialog__preview-label">
                {t('layers.lineweight_dialog.new')}
              </span>
              <span className="layer-lineweight-dialog__preview-value">
                {selectedOption ? selectedOption.label : NONE}
              </span>
            </p>
          </div>
          {current !== '' && !options.some(entry => entry.value === current) ? (
            <p className="layer-attr-dialog__note">
              {t('layers.lineweight_dialog.current_missing', { value: lineweightDisplayLabel(current) })}
            </p>
          ) : null}
          <p id="lineweight-dialog-pending-note" className="layer-attr-dialog__note">
            {t('layers.attribute_dialog.help_pending')}
          </p>
        </div>
        <footer className="layer-attr-dialog__footer">
          <Button
            variant="ghost"
            size="sm"
            disabled={selected === null || busy}
            onClick={commit}
          >
            {t('dialog.options.ok')}
          </Button>
          <Button variant="ghost" size="sm" ref={cancelRef} onClick={onClose}>
            {t('dialog.options.cancel')}
          </Button>
          <Button
            variant="ghost"
            size="sm"
            disabled
            title={t('layers.attribute_dialog.help_pending')}
            aria-describedby="lineweight-dialog-pending-note"
          >
            {t('layers.attribute_dialog.help')}
          </Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
