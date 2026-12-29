// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// ColorChooser / ColorField: the in-DOM colour chooser both palettes open.
//
// One overlay inside this same React tree — no second Tauri window (superseded by
// ADR 0023 for exactly this reason). It is portalled to `document.body` because the
// floating palette window animates with a transform and clips its children with
// `overflow: hidden`; a `position: fixed` chooser inside that window would be
// anchored to the palette and clipped away. From `body` it is fixed to the
// viewport, measured against its trigger's rect and placed by `placeContextMenu`'s
// flip-then-clamp rule, so it paints above the palette windows and the CAD
// partition on both carriers. It is opaque chrome with no backdrop: a press
// outside is not swallowed, it closes the chooser and still does whatever it would
// have done (a CAD pick, a field, a drag).
//
// What it offers is exactly what the write path accepts, never more:
//
//   * the symbolic entries the **caller** passes (`ByLayer`, `ByBlock` for an
//     entity colour; none for a layer colour, whose grammar refuses both by name);
//   * the standard indexed palette (ACI `1..=255`) as a swatch grid, written as
//     `aci:N` — the very string the host projects, so one parser and no new value
//     form;
//   * optionally a free-form entry, normalised by the caller's own grammar check
//     (the layer palette passes the layer grammar's `#RRGGBB`/`aci:N` routing). The
//     properties palette passes none, because its colour row already *is* the text
//     entry: that field stays the fallback for anything the grid cannot say.
//
// It never writes: `onPick(value)` hands the chosen spelling to the surface that
// owns the write channel (the properties palette's one `shell.applySelectedProperty`
// path, the layers store's single-flight `setProperty`). A host refusal therefore
// surfaces through that surface's existing error line, not through a new toast.
//
// The popover carries the 2024 Select Color tabs in their official order: `Index
// Color` (the existing symbolic entries, ACI grid and optional free-form entry),
// `True Color` (RGB fields plus the derived HSL fields and a preview, writing a
// lowercase `#rrggbb` only through the caller's own `custom` grammar) and `Color
// Books` (an explicitly disabled placeholder: this build has no colour-book
// model, so no book or swatch is listed). It stays an anchored popover, not the
// official modal dialog: no backdrop and no OK/Cancel/Help row.
//
// Keyboard and dismissal are the app's popover rules: `Escape` closes and hands
// focus back to the trigger, a press outside closes, `window` blur/resize and a
// scroll of anything but the chooser itself close it (no drifting anchor). The grid
// is a single tab stop with a roving cursor — arrows, Home/End — the same rule the
// layers list follows, so 255 swatches never become 255 tab stops.
import React, { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { IconButton, Button } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { placeContextMenu } from '../commands/context-menu.ts';
import type { MenuPlacement } from '../commands/context-menu.ts';
import type { ComposingKeyEvent } from './key-events.ts';
import { nextFocusIndex } from '../layers/layers.ts';
import {
  COLOR_GRID,
  COLOR_GRID_COLUMNS,
  aciChoice,
  colorSwatch,
  isSelectedSymbol,
  selectedAciIndex,
  swatchCursor,
  symbolLabelKey,
} from '../color/color-value.ts';
import {
  formatRgbCsv,
  hexToRgb,
  hslToRgb,
  parseHslFields,
  parseRgbFields,
  rgbToHex,
  rgbToHsl,
  supportsTrueColor,
  trueColorPick,
} from '../color/true-color.ts';

/** Gap between the trigger and the chooser, in CSS px. */
const CHOOSER_GAP = 4;

/** The Select Color tabs, in the official 2024 order. */
const CHOOSER_TABS = [
  { id: 'index', labelKey: 'color.tab.index' },
  { id: 'true', labelKey: 'color.tab.true' },
  { id: 'books', labelKey: 'color.tab.books' },
] as const;

type ChooserTab = (typeof CHOOSER_TABS)[number]['id'];

/** What a readout says when the current value names no colour/index. */
const NO_READOUT = '—';

/** The trigger's viewport rect at open time: the chooser's anchor. */
export interface ColorAnchorRect {
  readonly left: number;
  readonly top: number;
  readonly bottom: number;
}

/** What the open chooser needs from the surface that owns it. */
export interface ColorChooserProps {
  /** The trigger's rect at open time (the trigger is the anchor, not an ancestor). */
  readonly anchorRect: ColorAnchorRect;
  /** The trigger itself: a press on it toggles the chooser instead of closing it. */
  readonly trigger: HTMLElement | null;
  /** The surface's current wire value: what the chooser marks as selected. */
  readonly value: string;
  /** The symbolic entries this write path accepts, in order (may be empty). */
  readonly symbols: readonly string[];
  /**
   * The free-form entry's grammar check: the wire value `text` means, or `''` when
   * this surface would not accept it. Omit to render no field at all.
   */
  readonly custom?: (text: string) => string;
  /** One chosen value, already in the surface's own grammar. */
  readonly onPick: (value: string) => void;
  /** `restoreFocus` is `true` when the keyboard closed it. */
  readonly onClose: (options: { readonly restoreFocus?: boolean }) => void;
}

/**
 * The chooser surface itself: the symbolic entries, the indexed palette and the
 * optional free-form entry.
 *
 * @param anchorRect the trigger's rect (measured by [`ColorField`] on open)
 * @param trigger    the trigger element (a press on it is not "outside")
 * @param value      the current wire value, shown as the selected control
 * @param symbols    the symbolic entries this surface's grammar takes
 * @param custom     optional `text -> wire value` check for the free-form entry
 * @param onPick     receives one chosen wire value; the surface writes it
 * @param onClose    receives `{restoreFocus}` (true: focus goes back to the trigger)
 */
export function ColorChooser({
  anchorRect,
  trigger,
  value,
  symbols,
  custom,
  onPick,
  onClose,
}: ColorChooserProps) {
  const { t } = useI18n();
  const rootRef = useRef<HTMLDivElement | null>(null);
  const swatchRefs = useRef<Array<HTMLButtonElement | null>>([]);
  const tabRefs = useRef<Array<HTMLButtonElement | null>>([]);
  // `null` until measured: the first frame is invisible, so the chooser never
  // flashes at an unclamped position.
  const [placed, setPlaced] = useState<MenuPlacement | null>(null);
  const [tab, setTab] = useState<ChooserTab>('index');
  const selected = selectedAciIndex(value);
  // The roving cursor: one tab stop. It starts on the current colour when the value
  // is an index, else on the first swatch, so opening with the keyboard lands
  // somewhere meaningful and the arrows work immediately.
  const [cursor, setCursor] = useState(() => {
    const at = COLOR_GRID.findIndex(cell => cell.index === selected);
    return at === -1 ? 0 : at;
  });
  // The free-form entry's draft: the surface's own value until the user types.
  const [draft, setDraft] = useState(value);
  // True Color's drafts are the fields as typed, so an invalid channel can be
  // shown and refused locally instead of being coerced into a value.
  const [rgbFields, setRgbFields] = useState(() => {
    const hex = colorSwatch(value).hex;
    const rgb = hex ? hexToRgb(hex) : null;
    return rgb
      ? { r: String(rgb.r), g: String(rgb.g), b: String(rgb.b) }
      : { r: '0', g: '0', b: '0' };
  });
  const [hslFields, setHslFields] = useState(() => {
    const hex = colorSwatch(value).hex;
    const rgb = (hex ? hexToRgb(hex) : null) ?? { r: 0, g: 0, b: 0 };
    const hsl = rgbToHsl(rgb);
    return { h: String(hsl.h), s: String(hsl.s), l: String(hsl.l) };
  });

  // Measure once per open; a locale change that resizes the labels re-measures the
  // same way the shortcut menu does.
  useLayoutEffect(() => {
    const node = rootRef.current;
    if (!node) return;
    const rect = node.getBoundingClientRect();
    const size = { width: rect.width, height: rect.height };
    const viewport = { width: window.innerWidth, height: window.innerHeight };
    const below = placeContextMenu({
      anchor: { x: anchorRect.left, y: anchorRect.bottom + CHOOSER_GAP },
      size,
      viewport,
    });
    // `placeContextMenu` flips a box that would overflow the window. Flipped, it is
    // anchored to the trigger's bottom edge, which would cover the trigger the user
    // just pressed — so it is re-placed against the trigger's **top** edge instead.
    // Same helper, one extra call: still one flip-then-clamp rule in the app.
    const flipped = below.top < anchorRect.top;
    setPlaced(flipped
      ? placeContextMenu({
        anchor: { x: anchorRect.left, y: anchorRect.top - CHOOSER_GAP - size.height },
        size,
        viewport,
      })
      : below);
  }, [anchorRect, symbols, custom, t, tab]);

  // Focus lands on the current swatch (the roving tab stop), not on the container:
  // the grid is the reason the chooser exists and its arrows need focus. Mount only;
  // later cursor moves are the grid's own focus calls.
  useEffect(() => {
    const node = swatchRefs.current[cursor] ?? rootRef.current;
    node?.focus?.({ preventScroll: true });
  }, []);

  // The chooser owns Escape while it is open, and stops it: the shell's global
  // Escape (a tool cancel, a field blur) must not also fire for the same press.
  const onKeyDown = (event: ComposingKeyEvent<HTMLDivElement>) => {
    if (event.isComposing || event.keyCode === 229) return;
    if (event.key !== 'Escape') return;
    event.preventDefault();
    event.stopPropagation();
    onClose({ restoreFocus: true });
  };

  // A press outside closes the chooser but is **not** prevented: it reaches
  // whatever is underneath (the CAD partition forwards it as before) — exactly the
  // shortcut menu's rule. The trigger counts as inside, so its own click toggles the
  // chooser rather than closing and reopening it.
  useEffect(() => {
    const inside = (target: EventTarget | null): boolean => {
      if (!target || typeof target !== 'object') return false;
      const node = target as Node;
      if (rootRef.current?.contains(node)) return true;
      return Boolean(trigger?.contains?.(node));
    };
    const dismiss = () => onClose({ restoreFocus: false });
    const onPointerDown = (event: PointerEvent) => { if (!inside(event.target)) dismiss(); };
    // A chooser taller than the window scrolls inside itself, and that scroll must
    // not dismiss it; a scroll of anything else moves the anchor out from under it.
    const onScroll = (event: Event) => { if (!inside(event.target)) dismiss(); };
    document.addEventListener('pointerdown', onPointerDown, true);
    window.addEventListener('blur', dismiss);
    window.addEventListener('resize', dismiss);
    window.addEventListener('scroll', onScroll, true);
    return () => {
      document.removeEventListener('pointerdown', onPointerDown, true);
      window.removeEventListener('blur', dismiss);
      window.removeEventListener('resize', dismiss);
      window.removeEventListener('scroll', onScroll, true);
    };
  }, [onClose, trigger]);

  // Tab out of the chooser closes it: an open popover whose focus sits elsewhere
  // would be a stranded surface. Focus moving to the trigger is not "out" — the
  // trigger's own press is what closes it then.
  const onBlur = (event: React.FocusEvent<HTMLDivElement>) => {
    const next = event.relatedTarget;
    if (next && event.currentTarget.contains(next as Node)) return;
    if (next && trigger?.contains?.(next as Node)) return;
    onClose({ restoreFocus: false });
  };

  const focusSwatch = (index: number) => {
    setCursor(index);
    swatchRefs.current[index]?.focus?.({ preventScroll: true });
  };

  const onGridKeyDown = (event: ComposingKeyEvent<HTMLDivElement>) => {
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    const next = swatchCursor(cursor, event.key, COLOR_GRID_COLUMNS, COLOR_GRID.length);
    if (next === null) return;
    event.preventDefault();
    event.stopPropagation();
    focusSwatch(next);
  };

  // One committed entry is one write. The caller's grammar check normalises the
  // typed text; an unchanged value closes without a write (the host's own no-op
  // rule), and a value the surface would refuse sends nothing at all.
  const normalized = custom ? custom(draft) : '';
  const applyCustom = () => {
    if (!custom) return;
    const next = custom(draft);
    if (!next) return;
    if (next.toLowerCase() === String(value ?? '').trim().toLowerCase()) {
      onClose({ restoreFocus: true });
      return;
    }
    onPick(next);
  };

  // The Index tab's readouts are derived from the current wire value, never from
  // the swatch under the pointer: a symbolic/unparsed value shows the em dash.
  const currentSwatch = colorSwatch(value);
  const currentRgb = currentSwatch.hex ? hexToRgb(currentSwatch.hex) : null;
  const rgbReadout = formatRgbCsv(currentRgb) || NO_READOUT;
  const indexReadout = selected !== null ? String(selected) : NO_READOUT;

  // True Color is only usable when the caller's own grammar accepts `#rrggbb`;
  // both the availability probe and the final hand-off go through that check.
  const trueColorEnabled = supportsTrueColor(custom);
  const rgbDraft = parseRgbFields(rgbFields);
  const trueHex = rgbDraft ? rgbToHex(rgbDraft.r, rgbDraft.g, rgbDraft.b) : null;
  const trueColorNext = trueHex ? trueColorPick(custom, trueHex) : '';
  const hslDraft = parseHslFields(hslFields);
  const trueColorValid = trueColorEnabled && rgbDraft !== null && hslDraft !== null
    && trueColorNext !== '';
  const previewHex = trueColorEnabled && trueHex ? trueHex : '';

  const onRgbChange = (channel: 'r' | 'g' | 'b', text: string) => {
    const next = { ...rgbFields, [channel]: text };
    setRgbFields(next);
    const rgb = parseRgbFields(next);
    if (rgb) {
      const hsl = rgbToHsl(rgb);
      setHslFields({ h: String(hsl.h), s: String(hsl.s), l: String(hsl.l) });
    }
  };

  const onHslChange = (channel: 'h' | 's' | 'l', text: string) => {
    const next = { ...hslFields, [channel]: text };
    setHslFields(next);
    const hsl = parseHslFields(next);
    if (hsl) {
      const rgb = hslToRgb(hsl);
      setRgbFields({ r: String(rgb.r), g: String(rgb.g), b: String(rgb.b) });
    }
  };

  // One committed True Color entry is one write, through the caller's grammar.
  const applyTrueColor = () => {
    if (!trueColorValid || !trueHex) return;
    const next = trueColorPick(custom, trueHex);
    if (!next) return;
    if (next.toLowerCase() === String(value ?? '').trim().toLowerCase()) {
      onClose({ restoreFocus: true });
      return;
    }
    onPick(next);
  };

  // Tabs are one roving tab stop too: arrows move between them, Home/End jump.
  const focusTab = (index: number) => {
    setTab(CHOOSER_TABS[index].id);
    tabRefs.current[index]?.focus?.({ preventScroll: true });
  };

  const onTabKeyDown = (event: ComposingKeyEvent<HTMLButtonElement>, index: number) => {
    if (event.isComposing || event.keyCode === 229) return;
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    let next: number | null = null;
    if (event.key === 'ArrowRight') next = nextFocusIndex(index, 1, CHOOSER_TABS.length);
    else if (event.key === 'ArrowLeft') next = nextFocusIndex(index, -1, CHOOSER_TABS.length);
    else if (event.key === 'Home') next = 0;
    else if (event.key === 'End') next = CHOOSER_TABS.length - 1;
    if (next === null) return;
    event.preventDefault();
    event.stopPropagation();
    focusTab(next);
  };

  const symbolicId = 'color-chooser-symbolic';
  const paletteId = 'color-chooser-palette';
  const customId = 'color-chooser-custom';
  const customHintId = 'color-chooser-custom-hint';
  const hslGroupId = 'color-chooser-hsl';
  const rgbGroupId = 'color-chooser-rgb';

  return (
    <div
      ref={rootRef}
      className={['color-chooser', placed ? '' : 'is-unplaced'].filter(Boolean).join(' ')}
      role="dialog"
      aria-label={t('color.title')}
      tabIndex={-1}
      style={{ left: `${placed?.left ?? 0}px`, top: `${placed?.top ?? 0}px` }}
      onKeyDown={onKeyDown}
      onBlur={onBlur}
      data-yacr-color-chooser="dom"
    >
      <div className="color-chooser__head">
        <span className="color-chooser__title">{t('color.title')}</span>
        <IconButton
          icon="close"
          size="xs"
          label={t('color.close')}
          onClick={() => onClose({ restoreFocus: true })}
        />
      </div>

      <div className="color-chooser__tabs" role="tablist" aria-label={t('color.tabs.label')}>
        {CHOOSER_TABS.map((entry, index) => (
          <button
            key={entry.id}
            ref={node => { tabRefs.current[index] = node; }}
            type="button"
            role="tab"
            id={`color-chooser-tab-${entry.id}`}
            className="color-chooser__tab"
            aria-selected={tab === entry.id}
            aria-controls={`color-chooser-panel-${entry.id}`}
            tabIndex={tab === entry.id ? 0 : -1}
            onClick={() => setTab(entry.id)}
            onKeyDown={event => onTabKeyDown(event, index)}
          >
            {t(entry.labelKey)}
          </button>
        ))}
      </div>

      <div
        className="color-chooser__panel"
        role="tabpanel"
        id={`color-chooser-panel-${tab}`}
        aria-labelledby={`color-chooser-tab-${tab}`}
      >
        {tab === 'index' ? (
          <>
            {symbols.length > 0 ? (
              <>
                <p className="color-chooser__label" id={symbolicId}>{t('color.symbolic')}</p>
                <div className="color-chooser__symbols" role="group" aria-labelledby={symbolicId}>
                  {symbols.map(symbol => {
                    const key = symbolLabelKey(symbol);
                    return (
                      <button
                        key={symbol}
                        type="button"
                        className="color-chooser__symbol"
                        aria-pressed={isSelectedSymbol(value, symbol)}
                        onClick={() => onPick(symbol)}
                      >
                        {/* An unknown token is shown verbatim, never relabelled. */}
                        {key ? t(key) : symbol}
                      </button>
                    );
                  })}
                </div>
              </>
            ) : null}

            <p className="color-chooser__label" id={paletteId}>{t('color.palette')}</p>
            <div
              className="color-chooser__grid"
              role="group"
              aria-labelledby={paletteId}
              onKeyDown={onGridKeyDown}
            >
              {COLOR_GRID.map(cell => (
                <button
                  key={cell.index}
                  type="button"
                  ref={node => { swatchRefs.current[cell.index - 1] = node; }}
                  className="color-chooser__swatch"
                  style={{ backgroundColor: cell.hex }}
                  tabIndex={cell.index - 1 === cursor ? 0 : -1}
                  aria-label={t('color.index', { index: cell.index })}
                  aria-pressed={cell.index === selected}
                  title={t('color.index', { index: cell.index })}
                  onClick={() => onPick(aciChoice(cell.index))}
                  onFocus={() => setCursor(cell.index - 1)}
                />
              ))}
            </div>

            <div className="color-chooser__readout" aria-live="polite">
              <span>{t('color.aci_readout', { value: indexReadout })}</span>
              <span>{t('color.rgb_readout', { value: rgbReadout })}</span>
            </div>

            {custom ? (
              <form
                className="color-chooser__custom"
                onSubmit={event => { event.preventDefault(); applyCustom(); }}
              >
                <label className="color-chooser__custom-label" htmlFor={customId}>
                  {t('color.custom_label')}
                </label>
                <div className="color-chooser__custom-row">
                  <input
                    id={customId}
                    className="color-chooser__input"
                    type="text"
                    value={draft}
                    aria-describedby={customHintId}
                    autoComplete="off"
                    spellCheck={false}
                    onChange={event => setDraft(event.target.value)}
                  />
                  <Button
                    type="submit"
                    variant="ghost"
                    size="xs"
                    // Not a value this surface's grammar takes: nothing would be sent. It
                    // stays focusable (a real `disabled` would drop the keyboard) and the
                    // hint below says what the field does take.
                    aria-disabled={normalized === '' || undefined}
                  >
                    {t('color.apply')}
                  </Button>
                </div>
                <p className="color-chooser__hint" id={customHintId}>{t('color.custom_hint')}</p>
              </form>
            ) : null}
          </>
        ) : null}

        {tab === 'true' ? (
          <form
            className="color-chooser__true"
            onSubmit={event => { event.preventDefault(); applyTrueColor(); }}
          >
            {!trueColorEnabled ? (
              <p className="color-chooser__hint color-chooser__unavailable" role="note">
                {t('color.true_color.unavailable')}
              </p>
            ) : null}

            <p className="color-chooser__label" id={hslGroupId}>{t('color.true_color.hsl_group')}</p>
            <div className="color-chooser__channels" role="group" aria-labelledby={hslGroupId}>
              <label className="color-chooser__channel" htmlFor="color-chooser-hue">
                <span className="color-chooser__channel-label">{t('color.true_color.hue')}</span>
                <input
                  id="color-chooser-hue"
                  className="color-chooser__input color-chooser__channel-input"
                  type="text"
                  inputMode="numeric"
                  value={hslFields.h}
                  disabled={!trueColorEnabled}
                  aria-invalid={hslDraft === null ? true : undefined}
                  autoComplete="off"
                  spellCheck={false}
                  onChange={event => onHslChange('h', event.target.value)}
                />
              </label>
              <label className="color-chooser__channel" htmlFor="color-chooser-saturation">
                <span className="color-chooser__channel-label">{t('color.true_color.saturation')}</span>
                <input
                  id="color-chooser-saturation"
                  className="color-chooser__input color-chooser__channel-input"
                  type="text"
                  inputMode="numeric"
                  value={hslFields.s}
                  disabled={!trueColorEnabled}
                  aria-invalid={hslDraft === null ? true : undefined}
                  autoComplete="off"
                  spellCheck={false}
                  onChange={event => onHslChange('s', event.target.value)}
                />
              </label>
              <label className="color-chooser__channel" htmlFor="color-chooser-luminance">
                <span className="color-chooser__channel-label">{t('color.true_color.luminance')}</span>
                <input
                  id="color-chooser-luminance"
                  className="color-chooser__input color-chooser__channel-input"
                  type="text"
                  inputMode="numeric"
                  value={hslFields.l}
                  disabled={!trueColorEnabled}
                  aria-invalid={hslDraft === null ? true : undefined}
                  autoComplete="off"
                  spellCheck={false}
                  onChange={event => onHslChange('l', event.target.value)}
                />
              </label>
            </div>

            <p className="color-chooser__label" id={rgbGroupId}>{t('color.true_color.stored')}</p>
            <div className="color-chooser__channels" role="group" aria-labelledby={rgbGroupId}>
              <label className="color-chooser__channel" htmlFor="color-chooser-red">
                <span className="color-chooser__channel-label">{t('color.true_color.red')}</span>
                <input
                  id="color-chooser-red"
                  className="color-chooser__input color-chooser__channel-input"
                  type="text"
                  inputMode="numeric"
                  value={rgbFields.r}
                  disabled={!trueColorEnabled}
                  aria-invalid={rgbDraft === null ? true : undefined}
                  autoComplete="off"
                  spellCheck={false}
                  onChange={event => onRgbChange('r', event.target.value)}
                />
              </label>
              <label className="color-chooser__channel" htmlFor="color-chooser-green">
                <span className="color-chooser__channel-label">{t('color.true_color.green')}</span>
                <input
                  id="color-chooser-green"
                  className="color-chooser__input color-chooser__channel-input"
                  type="text"
                  inputMode="numeric"
                  value={rgbFields.g}
                  disabled={!trueColorEnabled}
                  aria-invalid={rgbDraft === null ? true : undefined}
                  autoComplete="off"
                  spellCheck={false}
                  onChange={event => onRgbChange('g', event.target.value)}
                />
              </label>
              <label className="color-chooser__channel" htmlFor="color-chooser-blue">
                <span className="color-chooser__channel-label">{t('color.true_color.blue')}</span>
                <input
                  id="color-chooser-blue"
                  className="color-chooser__input color-chooser__channel-input"
                  type="text"
                  inputMode="numeric"
                  value={rgbFields.b}
                  disabled={!trueColorEnabled}
                  aria-invalid={rgbDraft === null ? true : undefined}
                  autoComplete="off"
                  spellCheck={false}
                  onChange={event => onRgbChange('b', event.target.value)}
                />
              </label>
            </div>

            <div className="color-chooser__true-footer">
              <span
                className={['color-chooser__true-preview', previewHex ? '' : 'is-empty']
                  .filter(Boolean).join(' ')}
                style={previewHex ? { backgroundColor: previewHex } : undefined}
                role="img"
                aria-label={t('color.true_color.preview')}
              />
              <div className="color-chooser__true-value">
                <span className="color-chooser__channel-label">{t('color.true_color.hex')}</span>
                <span className="color-chooser__readout-row">{trueHex ?? NO_READOUT}</span>
              </div>
            </div>

            {rgbDraft === null || hslDraft === null ? (
              <p className="color-chooser__hint color-chooser__error" role="alert">
                {t('color.true_color.invalid')}
              </p>
            ) : (
              <p className="color-chooser__hint">{t('color.true_color.hint')}</p>
            )}

            <div className="color-chooser__custom-row">
              <Button
                type="submit"
                variant="ghost"
                size="xs"
                disabled={!trueColorValid}
              >
                {t('color.true_color.apply')}
              </Button>
            </div>
          </form>
        ) : null}

        {tab === 'books' ? (
          <div className="color-chooser__books">
            <p className="color-chooser__label">{t('color.books.color_book')}</p>
            <input
              className="color-chooser__input"
              type="text"
              value=""
              readOnly
              disabled
              aria-label={t('color.books.color_book')}
              placeholder={t('color.books.none')}
            />
            <p className="color-chooser__hint">{t('color.books.pending')}</p>
          </div>
        ) : null}
      </div>
    </div>
  );
}

/** What one colour cell needs from the palette that owns the write channel. */
export interface ColorFieldProps {
  /** The surface's current wire value. */
  readonly value: string;
  /** The trigger's accessible name (catalog copy owned by the caller). */
  readonly label: string;
  /** The symbolic entries this write path accepts (may be empty). */
  readonly symbols?: readonly string[];
  /** Optional free-form grammar check; omitted means no text entry in the popover. */
  readonly custom?: (text: string) => string;
  /** A write is in flight: the trigger is announced unavailable and drops presses. */
  readonly busy?: boolean;
  /**
   * The colour the trigger paints, when it is not the one its wire value names.
   *
   * The layers palette hands in `layerSwatch().color`: the drawing's stored colour,
   * or the name-derived marker when the host reported none. It only affects the
   * painted swatch — what the chooser marks as selected is still `value`.
   */
  readonly paint?: string;
  /** One chosen wire value; the caller writes it through its own channel. */
  readonly onPick: (value: string) => void;
  /** The surface's own editor (the properties row's text field), kept beside it. */
  readonly children?: React.ReactNode;
}

/**
 * A colour cell: the swatch trigger, the caller's own field beside it, and the
 * chooser while it is open.
 *
 * The trigger is a real button with `aria-haspopup`/`aria-expanded`, so a keyboard
 * reaches the chooser with Enter/Space and learns whether it is open. Its swatch
 * paints the value's own colour, and a symbolic value (`ByLayer`/`ByBlock`) is a
 * neutral marker: the trigger never paints a colour the drawing would not store,
 * and the row's own value text is what says which token it is.
 */
export function ColorField({
  value,
  label,
  symbols = [],
  custom,
  busy = false,
  paint,
  onPick,
  children,
}: ColorFieldProps) {
  const { t } = useI18n();
  const [open, setOpen] = useState(false);
  const [anchorRect, setAnchorRect] = useState<ColorAnchorRect | null>(null);
  const triggerRef = useRef<HTMLButtonElement | null>(null);
  const swatch = colorSwatch(value);
  // The painted colour: the caller's own when it hands one in (the layer palette's
  // stored colour or name marker), otherwise the value's own colour. A symbolic
  // value has neither, so the trigger shows the neutral marker instead of a colour
  // the drawing would not store.
  const painted = paint ?? swatch.hex;

  const close = (restore: boolean) => {
    setOpen(false);
    setAnchorRect(null);
    if (restore) triggerRef.current?.focus?.({ preventScroll: true });
  };

  const toggle = () => {
    if (busy) return;
    if (open) {
      close(true);
      return;
    }
    const rect = triggerRef.current?.getBoundingClientRect?.();
    setAnchorRect(rect
      ? { left: rect.left, top: rect.top, bottom: rect.bottom }
      : { left: 0, top: 0, bottom: 0 });
    setOpen(true);
  };

  return (
    <div className="color-field">
      <button
        ref={triggerRef}
        type="button"
        className={['color-field__trigger', painted ? '' : 'is-symbolic'].filter(Boolean).join(' ')}
        style={painted ? { backgroundColor: painted } : undefined}
        aria-label={label}
        aria-haspopup="dialog"
        aria-expanded={open}
        aria-disabled={busy || undefined}
        title={t('color.open')}
        onClick={toggle}
      />
      {children}
      {open && anchorRect ? createPortal(
        <ColorChooser
          anchorRect={anchorRect}
          trigger={triggerRef.current}
          value={value}
          symbols={symbols}
          custom={custom}
          onPick={next => { onPick(next); close(true); }}
          onClose={({ restoreFocus }) => close(restoreFocus === true)}
        />,
        document.body,
      ) : null}
    </div>
  );
}
