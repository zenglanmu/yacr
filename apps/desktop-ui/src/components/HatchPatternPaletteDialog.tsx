// The Hatch Pattern Palette: the pattern library the Hatch Creation `Pattern`
// panel's palette row opens.
//
// Layout follows the reference dialog: the four tabs (`ANSI`, `ISO`,
// `Other Predefined`, `Custom`), the pattern list of the active tab with its
// current selection, a summary of what OK will write, and OK / Cancel / Help
// along the bottom.
//
// Real host data, no invented patterns:
//
//   * the **rows** are `HATCH_PALETTE_PATTERNS` — derived from the one control
//     spec the host already projects (`TOOL_PARAMETER_SPECS.hatchPattern`, the
//     closed 1-based index set with its catalog names), so a row is always a
//     pattern the tool-options strip can pick and the host can resolve;
//   * the **selection and the fill kind** come from `cad_status.tool` through
//     `hatchPatternPaletteState`; nothing is mirrored locally;
//   * a tab this build implements no pattern for (`ISO`, `Other Predefined`,
//     `Custom`) lists **nothing** and shows its own sentence — no placeholder
//     row, no invented name, no hand-drawn thumbnail standing in for host data;
//   * `OK` writes the pick on the one tool-parameter channel the strip uses
//     (`shell.stepToolParameter`, i.e. `cad_set_tool_parameter`); when the live
//     fill kind is not the one the pattern row applies under
//     (`TOOL_PARAMETER_SPECS.hatchPattern.activeWhen`), the plan first switches
//     `hatchPatternType` to that scope code so the pick is effective, and the
//     dialog says so before the user confirms.
//
// `Help` has no context-help body in this build: the button is disabled with the
// shared pending sentence instead of opening an empty page.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  HATCH_PALETTE_PATTERNS,
  hatchPatternPaletteState,
  hatchPatternPaletteWrites,
} from '../ribbon/contextual-hatch-create.ts';
import type {
  HatchPalettePattern,
  HatchPaletteTabId,
  HatchPatternPaletteState,
} from '../ribbon/contextual-hatch-create.ts';
import type { Translator } from '../i18n.ts';
import './hatch-pattern-palette.css';

// --- the chrome-local open state -------------------------------------------
//
// The palette is a chrome surface, not a document state: the ribbon row carries
// the action token `HATCH_PATTERN_PALETTE_ACTION` and the shell routes it to
// `openHatchPatternPalette`. A plain module store (no React) keeps the panel
// table and the dialog independent, exactly like the other chrome panels.

let paletteOpen = false;
let paletteListeners: readonly (() => void)[] = [];

function emitPaletteChange(): void {
  for (const listener of [...paletteListeners]) listener();
}

/** Open the palette (a repeat open is a no-op, never a second dialog). */
export function openHatchPatternPalette(): void {
  if (paletteOpen) return;
  paletteOpen = true;
  emitPaletteChange();
}

/** Close the palette (Cancel, Escape, the backdrop and OK all land here). */
export function closeHatchPatternPalette(): void {
  if (!paletteOpen) return;
  paletteOpen = false;
  emitPaletteChange();
}

/** Whether the palette is open (the store's snapshot). */
export function hatchPatternPaletteOpen(): boolean {
  return paletteOpen;
}

function subscribePalette(listener: () => void): () => void {
  paletteListeners = [...paletteListeners, listener];
  return () => {
    paletteListeners = paletteListeners.filter(entry => entry !== listener);
  };
}

/**
 * The palette's mount point.
 *
 * The chrome mounts this once; it renders the dialog exactly while the store says
 * it is open, so `runAction(HATCH_PATTERN_PALETTE_ACTION)` alone is enough to
 * bring it up.
 */
export function HatchPatternPaletteHost(): React.ReactElement | null {
  const isOpen = React.useSyncExternalStore(
    subscribePalette,
    hatchPatternPaletteOpen,
    hatchPatternPaletteOpen,
  );
  return isOpen ? <HatchPatternPaletteDialog onClose={closeHatchPatternPalette} /> : null;
}

// --- the dialog -------------------------------------------------------------

export interface HatchPatternPaletteDialogProps {
  readonly onClose: () => void;
}

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

/** Keep Tab inside the modal card; Shift+Tab from the first control wraps. */
function trapTabKey(event: KeyboardEvent, node: HTMLElement | null): void {
  if (node === null) return;
  const focusable = Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))
    .filter(element => element.getClientRects().length > 0);
  const first = focusable[0];
  if (first === undefined) {
    event.preventDefault();
    event.stopPropagation();
    node.focus();
    return;
  }
  const last = focusable[focusable.length - 1] ?? first;
  const active = document.activeElement;
  const inside = active !== null && active !== node && node.contains(active);
  if (event.shiftKey && (!inside || active === first)) {
    event.preventDefault();
    event.stopPropagation();
    last.focus({ preventScroll: true });
  } else if (!event.shiftKey && (!inside || active === last)) {
    event.preventDefault();
    event.stopPropagation();
    first.focus({ preventScroll: true });
  }
}

/** One row's display name: the catalog name, or the honest index fallback. */
function patternName(
  t: Translator,
  pattern: HatchPalettePattern,
): string {
  return pattern.nameKey
    ? t(pattern.nameKey)
    : t('ribbon.hatch.palette.unnamed', { index: String(pattern.index) });
}

/** The tab that is actually rendered (the first tab when the id is unknown). */
function tabState(
  state: HatchPatternPaletteState,
  id: HatchPaletteTabId,
): HatchPatternPaletteState['tabs'][number] {
  return state.tabs.find(entry => entry.id === id) ?? state.tabs[0];
}

export function HatchPatternPaletteDialog({ onClose }: HatchPatternPaletteDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const state = useMemo(() => hatchPatternPaletteState(shell.status?.tool), [shell.status?.tool]);
  const [tab, setTab] = useState<HatchPaletteTabId>(() => state.currentTab ?? 'ansi');
  const [picked, setPicked] = useState<number | null>(null);
  const tabRefs = useRef<Record<string, HTMLButtonElement | null>>({});
  const dialogRef = useRef<HTMLElement | null>(null);

  // The pick the dialog would write: the user's choice, else the host's reported
  // pattern. `null` means there is nothing to write (the host reports no pattern
  // and nothing was picked) — never a fabricated default.
  const effective = picked ?? state.currentIndex;
  const active = tabState(state, tab);
  // Names are resolved over the whole library, not just the visible tab: the
  // host's current pattern and the pick may live on different tabs.
  const names = useMemo(
    () => new Map(HATCH_PALETTE_PATTERNS.map(entry => [entry.index, patternName(t, entry)])),
    [t],
  );
  const writes = effective === null
    ? []
    : hatchPatternPaletteWrites(effective, state.patternType);
  const effectiveName = effective === null
    ? null
    : names.get(effective) ?? t('ribbon.hatch.palette.unnamed', { index: String(effective) });
  const currentName = state.currentNameKey === null
    ? t('ribbon.hatch.palette.current_none')
    : t(state.currentNameKey);
  const unchanged = picked !== null && picked === state.currentIndex && state.patternActive;
  const canApply = state.writable && effective !== null && writes.length > 0 && !unchanged;
  const applyTitle = !state.writable
    ? t('ribbon.hatch.palette.no_capture')
    : effective === null || writes.length === 0
      ? t('ribbon.hatch.palette.summary_none')
      : undefined;

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key === 'Tab') {
        trapTabKey(event, dialogRef.current);
        return;
      }
      if (event.key !== 'Escape') return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  // Keyboard entry: the selected pattern when there is one, else the active tab.
  const firstIndex = active.patterns[0]?.index ?? null;
  useEffect(() => {
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    const focusIndex = effective ?? firstIndex;
    const row = focusIndex === null
      ? null
      : dialogRef.current?.querySelector<HTMLElement>(`#hatch-palette-pattern-${focusIndex}`) ?? null;
    if (row instanceof HTMLInputElement && !row.disabled) row.focus({ preventScroll: true });
    else tabRefs.current[active.id]?.focus({ preventScroll: true });
    return () => {
      if (previous === null || !document.contains(previous)) return;
      try {
        previous.focus({ preventScroll: true });
      } catch {
        // The opener may have unmounted with its owner.
      }
    };
    // Focus is placed once, on mount, by design.
  }, []);

  function moveTab(direction: 1 | -1) {
    const ids = state.tabs.map(entry => entry.id);
    const at = ids.indexOf(tab);
    const next = ids[Math.min(ids.length - 1, Math.max(0, at + direction))];
    setTab(next);
    tabRefs.current[next]?.focus();
  }

  function onTabKeyDown(event: React.KeyboardEvent<HTMLDivElement>) {
    if (event.key === 'ArrowRight') {
      event.preventDefault();
      moveTab(1);
    } else if (event.key === 'ArrowLeft') {
      event.preventDefault();
      moveTab(-1);
    } else if (event.key === 'Home') {
      event.preventDefault();
      const first = state.tabs[0];
      setTab(first.id);
      tabRefs.current[first.id]?.focus();
    } else if (event.key === 'End') {
      event.preventDefault();
      const last = state.tabs[state.tabs.length - 1];
      setTab(last.id);
      tabRefs.current[last.id]?.focus();
    }
  }

  function apply(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!canApply) return;
    // The one parameter channel: each entry of the plan is one
    // `cad_set_tool_parameter` write, exactly as a strip step sends it. Order is
    // the plan's order (the scope code first, then the index).
    for (const write of writes) shell.stepToolParameter(write.parameter, write.number);
    onClose();
  }

  return createPortal(
    <div
      className="hatch-palette__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
      onKeyDown={event => event.stopPropagation()}
    >
      <section
        ref={dialogRef}
        className="hatch-palette"
        role="dialog"
        aria-modal="true"
        aria-labelledby="hatch-palette-heading"
        tabIndex={-1}
        data-testid="hatch-pattern-palette"
      >
        <header className="hatch-palette__head">
          <h2 id="hatch-palette-heading"><Icon name="hatch" size={15} />{t('ribbon.hatch.palette.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="hatch-palette__body">
          <p className="hatch-palette__hint">{t('ribbon.hatch.palette.hint')}</p>
          {!state.writable ? (
            <p className="hatch-palette__notice" role="status">{t('ribbon.hatch.palette.no_capture')}</p>
          ) : null}
          <div
            className="hatch-palette__tabs"
            role="tablist"
            aria-label={t('ribbon.hatch.palette.tabs')}
            onKeyDown={onTabKeyDown}
          >
            {state.tabs.map(entry => {
              const selected = entry.id === active.id;
              return (
                <button
                  key={entry.id}
                  ref={node => { tabRefs.current[entry.id] = node; }}
                  type="button"
                  role="tab"
                  id={`hatch-palette-tab-${entry.id}`}
                  aria-selected={selected}
                  aria-controls="hatch-palette-panel"
                  tabIndex={selected ? 0 : -1}
                  className={['hatch-palette__tab', selected ? 'is-active' : ''].filter(Boolean).join(' ')}
                  title={t(entry.labelKey)}
                  onClick={() => setTab(entry.id)}
                >
                  {t(entry.labelKey)}
                  <span className="hatch-palette__count" data-pattern-count={entry.patterns.length}>
                    {entry.patterns.length}
                  </span>
                </button>
              );
            })}
          </div>
          <form id="hatch-palette-form" className="hatch-palette__form" onSubmit={apply}>
            <div
              id="hatch-palette-panel"
              className="hatch-palette__panel"
              role="tabpanel"
              aria-labelledby={`hatch-palette-tab-${active.id}`}
            >
              {active.patterns.length === 0 ? (
                <p className="hatch-palette__empty" role="status" data-tab-empty={active.id}>
                  {t(active.emptyKey)}
                </p>
              ) : (
                <div
                  className="hatch-palette__rows"
                  role="radiogroup"
                  aria-label={t('ribbon.hatch.palette.list')}
                >
                  {active.patterns.map(entry => {
                    const selected = entry.index === effective;
                    const name = patternName(t, entry);
                    return (
                      <label
                        key={entry.index}
                        className={['hatch-palette__row', selected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                        data-pattern-index={entry.index}
                      >
                        <input
                          id={`hatch-palette-pattern-${entry.index}`}
                          type="radio"
                          name="hatch-palette-pattern"
                          value={entry.index}
                          checked={selected}
                          disabled={!state.writable}
                          onChange={() => setPicked(entry.index)}
                        />
                        <span className="hatch-palette__name" title={name}>{name}</span>
                        <span className="hatch-palette__position">
                          {t('ribbon.hatch.palette.index', {
                            index: String(entry.index),
                            total: String(active.patterns.length),
                          })}
                        </span>
                      </label>
                    );
                  })}
                </div>
              )}
            </div>
            <section className="hatch-palette__card" aria-live="polite">
              <h3 className="hatch-palette__section">{t('ribbon.hatch.palette.summary')}</h3>
              <dl className="hatch-palette__details">
                <dt>{t('ribbon.hatch.palette.current')}</dt>
                <dd data-current-pattern={state.currentIndex ?? ''} title={currentName}>{currentName}</dd>
                <dt>{t('ribbon.hatch.palette.selection')}</dt>
                <dd title={effectiveName ?? undefined}>
                  {effectiveName ?? t('ribbon.hatch.palette.current_none')}
                </dd>
              </dl>
              {effective === null || writes.length === 0 ? (
                <p className="hatch-palette__note">{t('ribbon.hatch.palette.summary_none')}</p>
              ) : (
                <ul className="hatch-palette__plan">
                  {writes.map(write => (
                    <li key={write.parameter} data-parameter={write.parameter} data-value={write.number}>
                      {write.parameter === 'hatchPatternType'
                        ? t('ribbon.hatch.palette.summary_type')
                        : t('ribbon.hatch.palette.summary_pattern', {
                          name: effectiveName ?? String(write.number),
                        })}
                    </li>
                  ))}
                </ul>
              )}
              <p className="hatch-palette__note">
                {state.patternType === null
                  ? t('ribbon.hatch.palette.type_unknown')
                  : state.patternActive
                    ? t('ribbon.hatch.palette.type_active')
                    : t('ribbon.hatch.palette.type_switch')}
              </p>
            </section>
            <footer className="hatch-palette__footer">
              <span className="hatch-palette__spacer" />
              <Button
                type="submit"
                variant="solid"
                size="xs"
                icon="check"
                iconSize={13}
                disabled={!canApply}
                title={applyTitle}
              >
                {t('dialog.options.ok')}
              </Button>
              <Button type="button" onClick={onClose}>{t('dialog.options.cancel')}</Button>
              <Button
                type="button"
                disabled
                data-pending="true"
                title={t('dialog.options.help_pending')}
              >
                {t('dialog.options.help')}
              </Button>
            </footer>
          </form>
        </div>
      </section>
    </div>,
    document.body,
  );
}
