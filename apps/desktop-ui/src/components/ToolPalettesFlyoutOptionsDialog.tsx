// Flyout Options dialog, read-only.
//
// The reference dialog lists the checked shapes a tool's flyout offers with
// `OK`/`Cancel`. In this build every tool the palette owns is a block tool that
// arms INSERT directly and the host has no per-tool command flyout, so the list
// has no data behind it: `TOOL_PALETTES_FLYOUT_SHAPES` is empty and the dialog
// renders its empty state instead of borrowing the reference's shape names, which
// belong to another product's tool catalog.
//
// The menu entry still exists because the reference menu has it and a missing
// entry reads as a regression; opening it explains the gap in one sentence rather
// than doing nothing.
import React, { useRef } from 'react';
import { Button } from './primitives.tsx';
import { ToolPalettesDialogShell } from './ToolPalettesDialogShell.tsx';
import { useI18n } from '../context.ts';
import { TOOL_PALETTES_FLYOUT_SHAPES } from '../tools/tool-palettes.ts';

export interface ToolPalettesFlyoutOptionsDialogProps {
  readonly onClose: () => void;
}

export function ToolPalettesFlyoutOptionsDialog({
  onClose,
}: ToolPalettesFlyoutOptionsDialogProps) {
  const { t } = useI18n();
  const closeRef = useRef<HTMLButtonElement | null>(null);
  const pendingTitle = t('toolpalettes.tool_properties.pending');
  const shapes = TOOL_PALETTES_FLYOUT_SHAPES;

  return (
    <ToolPalettesDialogShell
      title={t('toolpalettes.flyout.title')}
      icon="more"
      testId="tool-palettes-flyout-options"
      initialFocus={closeRef}
      onClose={onClose}
      footer={
        <Button
          ref={closeRef}
          variant="solid"
          size="sm"
          title={t('toolpalettes.flyout.close_button')}
          onClick={onClose}
        >
          {t('toolpalettes.flyout.close_button')}
        </Button>
      }
    >
      <div className="tool-palettes-dialog__field">
        <span className="tool-palettes-dialog__label">{t('toolpalettes.flyout.available')}</span>
        {shapes.length === 0 ? (
          <div
            className="tool-palettes-dialog__shapes is-empty"
            role="group"
            aria-label={t('toolpalettes.flyout.available')}
            title={pendingTitle}
            data-pending="true"
          >
            <p className="tool-palettes-dialog__empty">{t('toolpalettes.flyout.empty')}</p>
          </div>
        ) : (
          <ul className="tool-palettes-dialog__shapes" aria-label={t('toolpalettes.flyout.available')}>
            {shapes.map(shape => (
              <li key={shape.id} className="tool-palettes-dialog__radio">
                <input type="checkbox" checked readOnly aria-label={t(shape.labelKey)} />
                <span
                  className="tool-palettes-dialog__shape-label"
                  title={t(shape.labelKey)}
                >
                  {t(shape.labelKey)}
                </span>
              </li>
            ))}
          </ul>
        )}
      </div>
    </ToolPalettesDialogShell>
  );
}
