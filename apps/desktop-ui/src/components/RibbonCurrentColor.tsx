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
import {
  currentColorCommand,
  currentColorLabel,
  currentColorValue,
} from '../properties/current-properties.ts';

export function RibbonCurrentColor() {
  const { t } = useI18n();
  const shell = useShell();
  const aci = shell.status?.currentProperties?.colorAci ?? null;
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
    <div className={['ribbon-color', open ? 'is-open' : ''].filter(Boolean).join(' ')}>
      <button
        ref={triggerRef}
        type="button"
        className="ribbon-color__trigger"
        aria-label={t('ribbon.current_color')}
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
            const command = currentColorCommand(picked);
            if (command !== null) void shell.submitCommand(command);
            close(true);
          }}
          onClose={({ restoreFocus }) => close(restoreFocus === true)}
        />,
        document.body,
      ) : null}
    </div>
  );
}
