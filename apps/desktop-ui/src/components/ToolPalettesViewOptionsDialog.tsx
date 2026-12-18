// View Options dialog (`View Options...` in the palette menu, and the palette
// header's own button).
//
// The reference dialog carries exactly three controls — `Image size` (a stepped
// slider), `View style` (`Icon only`, `Icon with text`, `List view`) and
// `Apply to` (`Current Palette`, `All Palettes`) — with `OK` and `Cancel`. All
// three are real here, and the choice really redraws the Blocks tab behind the
// dialog: the icon views draw the block glyph at the chosen stop's pixel size and
// the tiles grow with it, `List view` swaps the grid for the shared row list.
//
// Nothing in this dialog is a placeholder, and its two facts about scope are
// stated rather than implied: the choice lives in this session only (there is no
// palette display-setting channel to persist it through), and with one palette in
// this build both `Apply to` values name that same palette.
//
// `OK` publishes the draft and closes; `Cancel` and Escape close and drop it —
// nothing reaches the palette until `OK`, which is what makes the cancel path a
// rollback instead of a re-run.
import React, { useRef, useState } from 'react';
import { Button } from './primitives.tsx';
import { ToolPalettesDialogShell } from './ToolPalettesDialogShell.tsx';
import { useI18n } from '../context.ts';
import {
  TOOL_PALETTES_APPLY_TO,
  TOOL_PALETTES_ICON_PX,
  TOOL_PALETTES_IMAGE_SIZES,
  TOOL_PALETTES_VIEW_STYLES,
  viewOptionsDraft,
  viewOptionsOk,
} from '../tools/tool-palettes.ts';
import type {
  ToolPalettesApplyTo,
  ToolPalettesImageSize,
  ToolPalettesViewState,
  ToolPalettesViewStyle,
} from '../tools/tool-palettes.ts';

export interface ToolPalettesViewOptionsDialogProps {
  /** The state the palette is currently drawing with (the draft's seed). */
  readonly applied: ToolPalettesViewState;
  /** `OK`: apply this state to the palette, then close. */
  readonly onOk: (next: ToolPalettesViewState) => void;
  /** `Cancel`, Escape, the title-bar close and a backdrop press. */
  readonly onClose: () => void;
}

/** The i18n key of each view style's radio label, in the reference order. */
const STYLE_LABEL_KEYS: Readonly<Record<ToolPalettesViewStyle, string>> = Object.freeze({
  iconOnly: 'toolpalettes.view.style.icon_only',
  iconWithText: 'toolpalettes.view.style.icon_with_text',
  list: 'toolpalettes.view.style.list',
});

/** The i18n key of each image-size stop, in the slider's direction. */
const SIZE_LABEL_KEYS: Readonly<Record<ToolPalettesImageSize, string>> = Object.freeze({
  small: 'toolpalettes.view.size.small',
  medium: 'toolpalettes.view.size.medium',
  large: 'toolpalettes.view.size.large',
});

/** The i18n key of each `Apply to` value. */
const APPLY_TO_LABEL_KEYS: Readonly<Record<ToolPalettesApplyTo, string>> = Object.freeze({
  currentPalette: 'toolpalettes.view.apply_to.current',
  allPalettes: 'toolpalettes.view.apply_to.all',
});

export function ToolPalettesViewOptionsDialog({
  applied,
  onOk,
  onClose,
}: ToolPalettesViewOptionsDialogProps) {
  const { t } = useI18n();
  const okRef = useRef<HTMLButtonElement | null>(null);
  const [draft, setDraft] = useState<ToolPalettesViewState>(() => viewOptionsDraft(applied));
  const sizeIndex = Math.max(0, TOOL_PALETTES_IMAGE_SIZES.indexOf(draft.size));
  const iconPx = TOOL_PALETTES_ICON_PX[draft.size];

  function setStyle(style: ToolPalettesViewStyle): void {
    setDraft(current => ({ ...current, style }));
  }

  function setSize(index: number): void {
    const size = TOOL_PALETTES_IMAGE_SIZES[index];
    if (size === undefined) return;
    setDraft(current => ({ ...current, size }));
  }

  function setApplyTo(applyTo: ToolPalettesApplyTo): void {
    setDraft(current => ({ ...current, applyTo }));
  }

  const okTitle = t('toolpalettes.view.ok_hint', { px: iconPx });

  return (
    <ToolPalettesDialogShell
      title={t('toolpalettes.view.title')}
      icon="grid"
      testId="tool-palettes-view-options"
      initialFocus={okRef}
      onClose={onClose}
      footer={
        <>
          <Button
            ref={okRef}
            variant="solid"
            size="sm"
            title={okTitle}
            onClick={() => onOk(viewOptionsOk(draft))}
          >
            {t('toolpalettes.view.ok')}
          </Button>
          <Button variant="ghost" size="sm" onClick={onClose}>
            {t('toolpalettes.view.cancel')}
          </Button>
        </>
      }
    >
      <div className="tool-palettes-dialog__field">
        <label className="tool-palettes-dialog__label" htmlFor="tool-palettes-view-size">
          {t('toolpalettes.view.image_size')}
        </label>
        <input
          id="tool-palettes-view-size"
          className="tool-palettes-dialog__slider"
          type="range"
          min={0}
          max={TOOL_PALETTES_IMAGE_SIZES.length - 1}
          step={1}
          value={sizeIndex}
          aria-valuetext={t(SIZE_LABEL_KEYS[draft.size])}
          onChange={event => setSize(Number(event.currentTarget.value))}
        />
        <div className="tool-palettes-dialog__ticks" aria-hidden="true">
          {TOOL_PALETTES_IMAGE_SIZES.map(size => (
            <span
              key={size}
              className={['tool-palettes-dialog__tick', size === draft.size ? 'is-active' : '']
                .filter(Boolean).join(' ')}
              data-px={TOOL_PALETTES_ICON_PX[size]}
            >
              {t(SIZE_LABEL_KEYS[size])}
            </span>
          ))}
        </div>
      </div>

      <fieldset className="tool-palettes-dialog__group">
        <legend className="tool-palettes-dialog__label">{t('toolpalettes.view.style')}</legend>
        {TOOL_PALETTES_VIEW_STYLES.map(style => (
          <label key={style} className="tool-palettes-dialog__radio">
            <input
              type="radio"
              name="tool-palettes-view-style"
              value={style}
              checked={draft.style === style}
              onChange={() => setStyle(style)}
            />
            {t(STYLE_LABEL_KEYS[style])}
          </label>
        ))}
      </fieldset>

      <div className="tool-palettes-dialog__field">
        <label className="tool-palettes-dialog__label" htmlFor="tool-palettes-view-apply-to">
          {t('toolpalettes.view.apply_to')}
        </label>
        <select
          id="tool-palettes-view-apply-to"
          className="tool-palettes-dialog__control"
          value={draft.applyTo}
          onChange={event => setApplyTo(event.currentTarget.value as ToolPalettesApplyTo)}
        >
          {TOOL_PALETTES_APPLY_TO.map(applyTo => (
            <option key={applyTo} value={applyTo}>{t(APPLY_TO_LABEL_KEYS[applyTo])}</option>
          ))}
        </select>
      </div>

      <p className="tool-palettes-dialog__note">{t('toolpalettes.view.one_palette')}</p>
      <p className="tool-palettes-dialog__note">{t('toolpalettes.view.note')}</p>
    </ToolPalettesDialogShell>
  );
}
