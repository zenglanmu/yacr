// View Options dialog (`View Options...` in the palette menu, and the palette
// header's own button).
//
// One compact form, in the reference layout: a dark image-size preview on the
// left of the `Image size` label and stepped slider, then the `View style`
// radios (`Icon only`, `Icon with text`, `List view`), the `Apply to` combo
// (`Current Palette`, `All Palettes`) and `OK` / `Cancel`. Every control is
// real and the choice redraws the Blocks tab behind the dialog: the icon views
// draw the block glyph at the chosen stop's pixel size and the tiles grow with
// it, `List view` swaps the grid for the shared row list. The preview is drawn
// with CSS only (no image asset): its dark square is `--tp-preview-px` (the
// stop's real glyph size), and the style decides whether a short text bar sits
// under it, beside it, or not at all.
//
// The choice is a host-backed user preference (`toolPalettesView` in the host's
// preference file, read through `cad_settings` and written through
// `cad_set_setting`). `OK` awaits the write and the read-back confirmation:
// only an accepted **and** confirmed value closes the dialog; a refusal keeps
// the dialog and its draft open and shows the host error in place. `Cancel` and
// Escape close without calling `onOk`, so nothing is written. When the host
// snapshot omits the preference (an older host), `hostPersists` is false and
// the commit stays session-only — the OK tooltip says so instead of pretending
// the choice was saved.
import React, { useCallback, useEffect, useRef, useState } from 'react';
import { Button } from './primitives.tsx';
import { ToolPalettesDialogShell } from './ToolPalettesDialogShell.tsx';
import { useI18n } from '../context.ts';
import {
  TOOL_PALETTES_APPLY_TO,
  TOOL_PALETTES_ICON_PX,
  TOOL_PALETTES_IMAGE_SIZES,
  TOOL_PALETTES_VIEW_STYLES,
  toolPalettesShowsText,
  viewOptionsDraft,
  viewOptionsOk,
} from '../tools/tool-palettes.ts';
import { toolPalettesWriteErrorCode } from '../tools/tool-palettes-prefs.ts';
import type {
  ToolPalettesApplyTo,
  ToolPalettesImageSize,
  ToolPalettesViewState,
  ToolPalettesViewStyle,
} from '../tools/tool-palettes.ts';

/** The result of one `OK` commit; the dialog closes only on `ok`. */
export type ToolPalettesViewOptionsCommit =
  | { readonly ok: true }
  | { readonly ok: false; readonly error: string };

export interface ToolPalettesViewOptionsDialogProps {
  /** The state the palette is currently drawing with (the draft's seed). */
  readonly applied: ToolPalettesViewState;
  /**
   * `OK`: write this state to the host preference (or the session when the host
   * does not report one) and resolve after the host confirms or refuses.
   */
  readonly onOk: (next: ToolPalettesViewState) => Promise<ToolPalettesViewOptionsCommit>;
  /** `Cancel`, Escape, the title-bar close and a backdrop press (no write). */
  readonly onClose: () => void;
  /** Whether the host reports and persists `toolPalettesView`. */
  readonly hostPersists: boolean;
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
  hostPersists,
}: ToolPalettesViewOptionsDialogProps) {
  const { t } = useI18n();
  const okRef = useRef<HTMLButtonElement | null>(null);
  const alive = useRef(true);
  const busy = useRef(false);
  const [draft, setDraft] = useState<ToolPalettesViewState>(() => viewOptionsDraft(applied));
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const sizeIndex = Math.max(0, TOOL_PALETTES_IMAGE_SIZES.indexOf(draft.size));
  const iconPx = TOOL_PALETTES_ICON_PX[draft.size];

  useEffect(() => {
    alive.current = true;
    return () => { alive.current = false; };
  }, []);

  /**
   * Close only while no write is in flight. The shell owns Escape, the backdrop
   * and the title-bar close, so guarding this one callback keeps all three from
   * abandoning a commit whose host result has not arrived yet.
   */
  const requestClose = useCallback((): void => {
    if (!busy.current) onClose();
  }, [onClose]);

  function setStyle(style: ToolPalettesViewStyle): void {
    if (busy.current) return;
    setError(null);
    setDraft(current => ({ ...current, style }));
  }

  function setSize(index: number): void {
    if (busy.current) return;
    const size = TOOL_PALETTES_IMAGE_SIZES[index];
    if (size === undefined) return;
    setError(null);
    setDraft(current => ({ ...current, size }));
  }

  function setApplyTo(value: string): void {
    if (busy.current) return;
    const applyTo = TOOL_PALETTES_APPLY_TO.find(item => item === value);
    if (applyTo === undefined) return;
    setError(null);
    setDraft(current => ({ ...current, applyTo }));
  }

  async function submit(): Promise<void> {
    if (busy.current) return;
    busy.current = true;
    setPending(true);
    setError(null);
    let result: ToolPalettesViewOptionsCommit;
    try {
      result = await onOk(viewOptionsOk(draft));
    } catch (caught) {
      result = { ok: false, error: String(caught ?? '') };
    }
    busy.current = false;
    if (!alive.current) return;
    setPending(false);
    if (!result.ok) {
      // The dialog stays open with the draft intact and names the host reason.
      setError(result.error);
      return;
    }
    onClose();
  }

  // The OK tooltip names what the commit will really do: save when the host
  // persists the preference, apply to this session only on an older host.
  const okTitle = hostPersists
    ? t('toolpalettes.view.ok_hint', { px: iconPx })
    : t('toolpalettes.view.ok_hint_session', { px: iconPx });

  return (
    <ToolPalettesDialogShell
      title={t('toolpalettes.view.title')}
      icon="grid"
      testId="tool-palettes-view-options"
      initialFocus={okRef}
      onClose={requestClose}
      footer={
        <>
          <Button
            ref={okRef}
            variant="solid"
            size="sm"
            title={pending ? t('linux.busy') : okTitle}
            disabled={pending}
            aria-busy={pending}
            onClick={() => { void submit(); }}
          >
            {t('toolpalettes.view.ok')}
          </Button>
          <Button
            variant="ghost"
            size="sm"
            title={pending ? t('linux.busy') : t('toolpalettes.view.cancel')}
            disabled={pending}
            onClick={requestClose}
          >
            {t('toolpalettes.view.cancel')}
          </Button>
        </>
      }
    >
      <div className="tool-palettes-view__size">
        <div
          className="tool-palettes-view__preview"
          data-view-style={draft.style}
          data-image-size={draft.size}
          data-px={iconPx}
          style={{ '--tp-preview-px': `${iconPx}px` } as React.CSSProperties}
          aria-hidden="true"
        >
          <span className="tool-palettes-view__preview-icon" />
          {toolPalettesShowsText(draft) ? (
            <span className="tool-palettes-view__preview-label" />
          ) : null}
        </div>
        <div className="tool-palettes-dialog__field">
          <label
            className="tool-palettes-dialog__label"
            htmlFor="tool-palettes-view-size"
            title={t('toolpalettes.view.image_size')}
          >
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
            disabled={pending}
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
                title={t(SIZE_LABEL_KEYS[size])}
              >
                {t(SIZE_LABEL_KEYS[size])}
              </span>
            ))}
          </div>
        </div>
      </div>

      <fieldset className="tool-palettes-view__styles">
        <legend className="tool-palettes-dialog__label" title={t('toolpalettes.view.style')}>
          {t('toolpalettes.view.style')}
        </legend>
        {TOOL_PALETTES_VIEW_STYLES.map(style => (
          <label
            key={style}
            className="tool-palettes-dialog__radio"
            title={t(STYLE_LABEL_KEYS[style])}
          >
            <input
              type="radio"
              name="tool-palettes-view-style"
              value={style}
              checked={draft.style === style}
              disabled={pending}
              onChange={() => setStyle(style)}
            />
            {t(STYLE_LABEL_KEYS[style])}
          </label>
        ))}
      </fieldset>

      <div className="tool-palettes-dialog__field">
        <label
          className="tool-palettes-dialog__label"
          htmlFor="tool-palettes-view-apply-to"
          title={t('toolpalettes.view.apply_to')}
        >
          {t('toolpalettes.view.apply_to')}
        </label>
        <select
          id="tool-palettes-view-apply-to"
          className="tool-palettes-dialog__control"
          value={draft.applyTo}
          disabled={pending}
          onChange={event => setApplyTo(event.currentTarget.value)}
        >
          {TOOL_PALETTES_APPLY_TO.map(applyTo => (
            <option key={applyTo} value={applyTo}>{t(APPLY_TO_LABEL_KEYS[applyTo])}</option>
          ))}
        </select>
      </div>

      {error !== null ? (
        <p
          className="tool-palettes-dialog__error"
          role="alert"
          data-error-code={toolPalettesWriteErrorCode(error)}
          title={error}
        >
          {t('toolpalettes.view.write_failed', { error })}
        </p>
      ) : null}
    </ToolPalettesDialogShell>
  );
}
