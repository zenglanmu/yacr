// The Home > Properties panel's current-colour combo (AutoCAD's Properties
// ribbon panel head): a swatch + value trigger that opens the shared
// ColorChooser, and writes the one host-backed `COLOR` command the session
// stores. It only reads `cad_status.currentProperties.colorAci`; without a
// document (or on an older host) it renders nothing rather than a fake ByLayer.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { useI18n, useShell } from '../context.ts';
import { colorSwatch } from '../color/color-value.ts';
import { ColorChooser } from './ColorChooser.tsx';
import type { ColorAnchorRect } from './ColorChooser.tsx';
import type { CadCurrentProperties } from '../cad/cad-status-types.ts';
import { colorPickIsCurrent } from '../ribbon/gallery.ts';
import {
  currentColorCommand,
  currentColorLabel,
  currentColorValue,
  currentLinetypeCommand,
  currentLineweightCommand,
} from '../properties/current-properties.ts';

export function RibbonCurrentColor() {
  const { t } = useI18n();
  const shell = useShell();
  const statusProps = (shell.status?.currentProperties ?? null) as CadCurrentProperties | null;
  const aci = statusProps?.colorAci ?? null;
  const [open, setOpen] = useState(false);
  const [anchorRect, setAnchorRect] = useState<ColorAnchorRect | null>(null);
  const triggerRef = useRef<HTMLButtonElement | null>(null);

  useEffect(() => {
    if (aci === null) {
      setOpen(false);
      setAnchorRect(null);
    }
  }, [aci]);

  if (aci === null) return null;
  const value = currentColorValue(aci);
  const swatch = colorSwatch(value);
  const label = currentColorLabel(t, aci);
  const currentProps = statusProps;
  const linetype = currentProps?.linetype;
  const linetypeOptions = currentProps?.linetypeOptions ?? [];
  const lineweight = currentProps?.lineweight;
  const lineweightOptions = currentProps?.lineweightOptions ?? [];

  const close = (restoreFocus: boolean) => {
    setOpen(false);
    setAnchorRect(null);
    if (restoreFocus) triggerRef.current?.focus?.({ preventScroll: true });
  };

  const toggle = () => {
    if (open) {
      close(false);
      return;
    }
    const rect = triggerRef.current?.getBoundingClientRect?.();
    setAnchorRect(rect
      ? { left: rect.left, top: rect.top, bottom: rect.bottom }
      : { left: 0, top: 0, bottom: 0 });
    setOpen(true);
  };

  return (
    <div className={['ribbon-props', 'ribbon-color', open ? 'is-open' : ''].filter(Boolean).join(' ')}>
      <div className="ribbon-props__row">
        <button
          ref={triggerRef}
          type="button"
          className="ribbon-color__trigger ribbon-props__control"
          aria-label={`${t('ribbon.current_color')} ${label}`}
          title={t('ribbon.current_color.hint')}
          aria-haspopup="dialog"
          aria-expanded={open}
          onClick={toggle}
        >
          <span
            className={['ribbon-color__swatch', swatch.hex ? '' : 'is-symbolic'].filter(Boolean).join(' ')}
            style={swatch.hex ? { backgroundColor: swatch.hex } : undefined}
            aria-hidden="true"
          />
          <span className="ribbon-color__value">{label}</span>
          <Icon name="chevronDown" size={11} />
        </button>
        {open && anchorRect ? createPortal(
          <ColorChooser
            anchorRect={anchorRect}
            trigger={triggerRef.current}
            value={value}
            symbols={['ByLayer', 'ByBlock']}
            onPick={picked => {
              if (!colorPickIsCurrent(aci, picked)) {
                const command = currentColorCommand(picked);
                if (command !== null) void shell.submitCommand(command);
              }
              close(true);
            }}
            onClose={({ restoreFocus }) => close(restoreFocus === true)}
          />,
          document.body,
        ) : null}
      </div>
      {typeof linetype === 'string' && linetypeOptions.length > 0 ? (
        <select
          className="ribbon-props__control ribbon-props__select"
          aria-label={t('properties.row.linetype')}
          title={t('ribbon.current_linetype.hint')}
          value={linetype}
          onChange={event => {
            const command = currentLinetypeCommand(event.target.value);
            if (command !== null) void shell.submitCommand(command);
          }}
        >
          {linetypeOptions.map(option => (
            <option key={option} value={option}>{option}</option>
          ))}
        </select>
      ) : null}
      {typeof lineweight === 'string' && lineweightOptions.length > 0 ? (
        <select
          className="ribbon-props__control ribbon-props__select"
          aria-label={t('properties.row.lineweight')}
          title={t('ribbon.current_lineweight.hint')}
          value={lineweight}
          onChange={event => {
            const command = currentLineweightCommand(event.target.value);
            if (command !== null) void shell.submitCommand(command);
          }}
        >
          {lineweightOptions.map(option => (
            <option key={option} value={option}>{option}</option>
          ))}
        </select>
      ) : null}
    </div>
  );
}
