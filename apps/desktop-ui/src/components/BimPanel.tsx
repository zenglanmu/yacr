// BIM browse panel: filter → summary → component table (ADR-0042 Phase 3 UI).
//
// It is a non-modal floating palette window on the desktop band and a bottom
// sheet on the compact band — the same component, the same rows, exactly like
// the references and fonts panels. It never takes layout space: the desktop
// window floats in `.palette-layer`, so opening it does not change the CAD
// partition rect and the host never re-presents the drawing.
//
// # Reading the panel top to bottom
//
//  1. **Totals** — the document's BIM component count (`cad_bim_query`'s
//     `summary`, taken from an **unfiltered** answer) and, when a filter is on,
//     the filtered count from the same answer's `total`.
//  2. **Facets** — category / level / type / material chips, each carrying its
//     count. A press filters by that value; a second press removes it. The
//     values are the host's own facet list, never a hard-coded IFC category
//     table.
//  3. **Property filter** — one `pset.property op value` term (eq / ne /
//     contains). The value's kind is inferred as the user types (text / integer
//     / real / bool) and shown as a small tag, so the wire shape is visible.
//  4. **Table** — one row per logical component: category, name, level, type,
//     material, evidence and the `Pset (count)` summary. Pressing a row asks the
//     host to select **all** of the component's geometry rows; one source
//     component split into several meshes is still one row and one press.
//  5. **Pager** — fixed 100-row pages with the host's own total.
//
// # States that are deliberately different
//
//  * `unsupported` — a carrier with no BIM query channel answers
//    `unsupported-runtime: bimQuery`. The panel says so and shows the **raw
//    marker**; it never renders an empty table (that would read as "no BIM
//    data") and never fabricates one.
//  * `waiting` — the host has no session yet (`cad_waiting`): still loading, not
//    an empty drawing.
//  * `empty` — the summary itself says the document has 0 BIM components.
//  * `filtered-empty` — the document has components, the current filter matched
//    none. Its copy offers "clear filters".
//  * `stale` — the host flagged the page as built before a document change; a
//    banner offers a refresh and the rows stay visible, because they are still
//    the best answer available.
//
// Filter changes are debounced by the store (150 ms) and superseded (an older
// reply is discarded), so a burst of typing sends one request and the table
// never jumps back to an earlier result.
import React, { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { invoke } from '../host/invoke.ts';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { ComponentRow, SKELETON_ROWS } from './BimPanelRows.tsx';
import { BimPropertyBar } from './BimPanelFilter.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  BIM_PAGE_SIZE,
  BIM_UNSUPPORTED_MARKER,
  bimFacetActive,
  bimFilterActive,
  bimPageInfo,
  bimDraftValueKind,
  buildBimPropertyFilter,
  bimPropertyDraft,
  EMPTY_BIM_PROPERTY_DRAFT,
  sameBimFilter,
} from '../bim/bim-query.ts';
import type { BimPropertyDraft } from '../bim/bim-query.ts';
import {
  BIM_UNSET_KEY,
  bimEmptyCopy,
  bimFacetGroups,
  bimRowViews,
  bimTotalsView,
} from '../bim/bim-view.ts';
import { createBimStore } from '../bim/bim-store.ts';
import type { BimStore } from '../bim/bim-store.ts';
import { closeBimPanel } from '../bim/panel.ts';

/** Desktop palette window, or the compact bottom sheet. */
export type BimPanelVariant = 'window' | 'floating';

export interface BimPanelProps {
  readonly variant?: BimPanelVariant;
}


export function BimPanel({ variant = 'window' }: BimPanelProps) {
  const { t } = useI18n();
  const shell = useShell();
  const storeRef = useRef<BimStore | null>(null);
  if (!storeRef.current) storeRef.current = createBimStore(invoke);
  const store = storeRef.current;
  const state = useSyncExternalStore(store.subscribe, store.getState);

  const [propertyOpen, setPropertyOpen] = useState(false);
  const [draft, setDraft] = useState<BimPropertyDraft>(EMPTY_BIM_PROPERTY_DRAFT);
  const [draftError, setDraftError] = useState<string | null>(null);
  const rootRef = useRef<HTMLElement | null>(null);
  const listRef = useRef<HTMLUListElement | null>(null);
  const psetRef = useRef<HTMLInputElement | null>(null);
  const propertyTriggerRef = useRef<HTMLButtonElement | null>(null);
  const restorePropertyFocus = useRef(false);

  // Open reads once, and unmounting drops a pending debounce so a closed panel
  // cannot publish.
  useEffect(() => {
    void store.load();
    return () => store.dispose();
  }, [store]);

  // A different drawing is the only honest "the old rows describe another
  // document" signal; the status poll itself must not re-read.
  const documentLabel = shell.documentLabel ?? null;
  const seenDocument = useRef(documentLabel);
  useEffect(() => {
    if (seenDocument.current === documentLabel) return;
    seenDocument.current = documentLabel;
    store.reset();
    void store.load();
  }, [documentLabel, store]);

  // Escape closes the panel while its own tree (or nothing in particular) has
  // the keyboard. A field in the panel stops its own Escape first when it is a
  // one-step cancel (the property form closes instead of the panel). A host
  // dialog or a pending plugin prompt owns Escape, so the panel stands down.
  const popupOwnsEscape = shell.popupOpen || shell.pluginPrompt !== null;
  useEffect(() => {
    if (popupOwnsEscape) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.defaultPrevented || event.isComposing) return;
      const root = rootRef.current;
      const active = document.activeElement;
      if (root && active && active !== document.body && !root.contains(active)) return;
      closeBimPanel();
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [popupOwnsEscape]);

  // A new page or filter starts at the top of the table, not wherever the old
  // list happened to be scrolled.
  const pageOffset = state.page?.offset ?? 0;
  useEffect(() => {
    listRef.current?.scrollTo?.({ top: 0 });
  }, [pageOffset, state.filter]);

  // Focus follows the property form: the first field on open, the trigger on close.
  useEffect(() => {
    if (propertyOpen) {
      psetRef.current?.focus?.();
      return;
    }
    if (!restorePropertyFocus.current) return;
    restorePropertyFocus.current = false;
    propertyTriggerRef.current?.focus?.();
  }, [propertyOpen]);

  const views = useMemo(() => bimRowViews(state.rows), [state.rows]);
  const groups = useMemo(() => bimFacetGroups(state.summary), [state.summary]);
  const filterActive = bimFilterActive(state.filter);
  const totals = bimTotalsView(state.summary?.total ?? null, state.filter, state.page, state.queriedFilter);
  const info = bimPageInfo(state.page?.total ?? 0, state.page?.offset ?? 0, state.page?.limit ?? BIM_PAGE_SIZE);
  const firstRead = (state.phase === 'idle' || state.phase === 'loading') && state.page === null;
  // The host answers "no document" with an empty page (a real answer), so the
  // summary alone cannot tell a BIM-free drawing from no drawing at all. The
  // layout fact (`documentVisible`, which also covers a `dom-canvas` session's
  // relayed identity) can, and it changes only the copy here.
  const emptyCopy = shell.documentVisible
    ? bimEmptyCopy(state.phase, state.filter, state.summary?.total ?? null, state.page?.total ?? 0)
    : { titleKey: 'plot.no_document', hintKey: 'bim.empty_hint' };
  const applied = state.filter.property;
  // The rows on screen belong to this filter. Until a new page answers, the
  // pager is hidden: its numbers describe the old filter, and pressing it would
  // page the new one at an offset it never had.
  const pageIsCurrent = sameBimFilter(state.filter, state.queriedFilter);
  const propertyKind = bimDraftValueKind(draft);
  const floating = variant === 'floating';
  const busy = state.busy;

  const refresh = () => { if (!busy) void store.refresh(); };

  const toggleProperty = () => {
    if (propertyOpen) {
      restorePropertyFocus.current = true;
      setPropertyOpen(false);
      return;
    }
    setDraft(bimPropertyDraft(applied));
    setDraftError(null);
    setPropertyOpen(true);
  };

  const closeProperty = () => {
    setDraftError(null);
    restorePropertyFocus.current = true;
    setPropertyOpen(false);
  };

  const applyProperty = () => {
    const filter = buildBimPropertyFilter(draft);
    if (!filter) {
      setDraftError('bim.property.invalid');
      psetRef.current?.focus?.();
      return;
    }
    setDraftError(null);
    restorePropertyFocus.current = true;
    setPropertyOpen(false);
    store.setFilter({ ...state.filter, property: filter });
  };

  const removeProperty = () => {
    setDraftError(null);
    setDraft(EMPTY_BIM_PROPERTY_DRAFT);
    store.setFilter({ ...state.filter, property: null });
  };

  const onFormKeyDown = (event: React.KeyboardEvent<HTMLFormElement>) => {
    if (event.key !== 'Escape' || event.nativeEvent.isComposing) return;
    event.preventDefault();
    event.stopPropagation();
    closeProperty();
  };

  const wentPrevious = () => {
    if (busy) return;
    store.setPage(Math.max(0, (state.page?.offset ?? 0) - (state.page?.limit ?? BIM_PAGE_SIZE)));
  };

  const goNext = () => {
    if (busy || !info.hasNext) return;
    store.setPage((state.page?.offset ?? 0) + (state.page?.limit ?? BIM_PAGE_SIZE));
  };

  const close = () => closeBimPanel();

  /** Merge one controlled field into the draft and clear a stale validation note. */
  const setDraftEntry = (entry: Partial<BimPropertyDraft>): void => {
    setDraft(current => ({ ...current, ...entry }));
    if (draftError !== null) setDraftError(null);
  };

  return (
    <section
      ref={rootRef}
      className={['palette', 'bim', floating ? 'bim--floating' : '', busy ? 'is-busy' : ''].filter(Boolean).join(' ')}
      aria-label={t('bim.panel')}
      role={floating ? 'dialog' : undefined}
      aria-modal={floating ? true : undefined}
    >
      <header className="palette__head">
        <h2><Icon name="bim" size={15} />{t('bim.panel')}</h2>
        <span className="bim__head-actions">
          <IconButton
            icon="refresh"
            size="xs"
            iconSize={14}
            label={t('bim.refresh')}
            aria-disabled={busy || undefined}
            onClick={refresh}
          />
          <IconButton icon="close" size="xs" label={t('bim.close')} onClick={close} />
        </span>
      </header>

      {state.phase === 'unsupported' ? (
        <div className="palette__body bim__body">
          <div className="bim__notice is-unavailable" role="status">
            <Icon name="alert" size={20} />
            <p className="bim__notice-title">{t('bim.unavailable.title')}</p>
            <p className="bim__notice-detail">{t('bim.unavailable.detail')}</p>
            <code className="bim__marker">{state.error?.reason ?? BIM_UNSUPPORTED_MARKER}</code>
            <Button variant="ghost" size="xs" icon="refresh" iconSize={13} aria-disabled={busy || undefined} onClick={refresh}>
              {t('bim.retry')}
            </Button>
          </div>
        </div>
      ) : null}

      {firstRead ? (
        <div className="palette__body bim__body" aria-busy="true">
          <div className="bim__skeleton" aria-hidden="true">
            <span className="bim__skeleton-total" />
            <span className="bim__skeleton-chips" />
            <span className="bim__skeleton-chips is-short" />
            {SKELETON_ROWS.map(index => <span key={index} className="bim__skeleton-row" />)}
          </div>
        </div>
      ) : null}

      {state.phase === 'waiting' ? (
        <div className="palette__body bim__body">
          <div className="bim__notice" role="status">
            <Icon name="spinner" size={18} className="spin" />
            <p className="bim__notice-detail">{t('host.poll_not_ready')}</p>
            <Button variant="ghost" size="xs" icon="refresh" iconSize={13} aria-disabled={busy || undefined} onClick={refresh}>
              {t('bim.retry')}
            </Button>
          </div>
        </div>
      ) : null}

      {state.phase === 'error' && state.summary === null && state.rows.length === 0 ? (
        <div className="palette__body bim__body">
          <div className="bim__notice is-error" role="alert">
            <Icon name="alert" size={18} />
            <p className="bim__notice-detail">{t('bim.read_failed', { reason: state.error?.reason ?? '' })}</p>
            <Button variant="ghost" size="xs" icon="refresh" iconSize={13} aria-disabled={busy || undefined} onClick={refresh}>
              {t('bim.retry')}
            </Button>
          </div>
        </div>
      ) : null}

      {state.phase !== 'unsupported' && state.phase !== 'waiting'
        && !firstRead
        && !(state.phase === 'error' && state.summary === null && state.rows.length === 0) ? (
        <>
          <div className="bim__filters">
            <div className="bim__totals">
              <span className="bim__total">{t('bim.summary.total', { count: totals.total })}</span>
              {totals.matched !== null ? (
                <span className="bim__matched">{t('bim.summary.matched', { count: totals.matched })}</span>
              ) : null}
              {filterActive ? (
                <Button
                  variant="ghost"
                  size="xs"
                  className="bim__clear"
                  onClick={() => store.clearFilter()}
                >
                  {t('bim.filter.clear')}
                </Button>
              ) : null}
            </div>

            {groups.length > 0 ? (
              <div className="bim__facets">
                {groups.map(group => (
                  <div className="bim__group" key={group.kind}>
                    <span className="bim__group-label">{t(group.labelKey)}</span>
                    <div className="bim__chips" role="group" aria-label={t(group.labelKey)}>
                      {group.facets.map(facet => {
                        const name = facet.name ?? t(BIM_UNSET_KEY);
                        const active = bimFacetActive(state.filter, group.kind, facet.key);
                        return (
                          <button
                            key={facet.key}
                            type="button"
                            className={['bim__chip', active ? 'is-on' : ''].filter(Boolean).join(' ')}
                            aria-pressed={active}
                            title={t(active ? 'bim.facet.remove' : 'bim.facet.filter_hint', { name })}
                            onClick={() => store.toggleFacet(group.kind, facet.key)}
                          >
                            <span className="bim__chip-name">{name}</span>
                            <span className="bim__chip-count">{facet.count}</span>
                          </button>
                        );
                      })}
                    </div>
                  </div>
                ))}
              </div>
            ) : null}

            <BimPropertyBar
              open={propertyOpen}
              triggerRef={propertyTriggerRef}
              psetRef={psetRef}
              draft={draft}
              draftError={draftError}
              kind={propertyKind}
              applied={applied}
              onToggle={toggleProperty}
              onDraftEntry={setDraftEntry}
              onApply={applyProperty}
              onClose={closeProperty}
              onRemove={removeProperty}
              onFormKeyDown={onFormKeyDown}
            />
          </div>

          <div className="bim__result">
            {busy && state.rows.length > 0 ? <div className="bim__progress" aria-hidden="true"><span /></div> : null}

            {state.page?.stale ? (
              <div className="bim__banner is-stale" role="status">
                <Icon name="alert" size={13} />
                <span className="bim__banner-text" title={t('bim.stale')}>{t('bim.stale')}</span>
                <Button variant="ghost" size="xs" icon="refresh" iconSize={12} aria-disabled={busy || undefined} onClick={refresh}>
                  {t('bim.stale_refresh')}
                </Button>
              </div>
            ) : null}

            {state.selectionError ? (
              <div className="bim__banner is-error" role="alert">
                <span className="bim__banner-text" title={state.selectionError}>
                  {t('bim.select_failed', { reason: state.selectionError })}
                </span>
                <IconButton
                  icon="close"
                  size="xs"
                  iconSize={12}
                  label={t('bim.selection.dismiss')}
                  onClick={() => store.clearSelectionError()}
                />
              </div>
            ) : null}

            {state.error ? (
              <p className="bim__error" role="alert" title={state.error.reason}>
                {state.error.kind === 'summary'
                  ? t('bim.summary_failed', { reason: state.error.reason })
                  : t('bim.read_failed', { reason: state.error.reason })}
              </p>
            ) : null}

            {emptyCopy ? (
              <div className="bim__empty" role="status">
                <Icon name="bim" size={22} />
                <p className="bim__empty-title">{t(emptyCopy.titleKey)}</p>
                <p className="bim__empty-hint">{t(emptyCopy.hintKey)}</p>
                {filterActive ? (
                  <Button variant="ghost" size="xs" onClick={() => store.clearFilter()}>
                    {t('bim.filter.clear')}
                  </Button>
                ) : null}
              </div>
            ) : null}

            {views.length > 0 ? (
              <>
                <div className="bim__columns" aria-hidden="true">
                  <span className="bim__column bim__column--component">{t('bim.column.component')}</span>
                  <span className="bim__column bim__column--context">{t('bim.column.context')}</span>
                </div>
                <ul className="bim__rows" ref={listRef} aria-busy={busy || undefined}>
                  {state.rows.map((row, index) => {
                    const view = views[index];
                    return (
                      <ComponentRow
                        key={view.key}
                        row={row}
                        view={view}
                        onSelect={() => { void store.select(row.entityIds); }}
                      />
                    );
                  })}
                </ul>
              </>
            ) : null}

            {state.page !== null && state.page.total > 0 && pageIsCurrent ? (
              <footer className="bim__footer">
                <IconButton
                  icon="chevronLeft"
                  size="xs"
                  label={t('bim.page.prev')}
                  aria-disabled={info.hasPrev ? undefined : true}
                  onClick={() => { if (info.hasPrev) wentPrevious(); }}
                />
                <span className="bim__range">
                  <span>{info.first > 0
                    ? t('bim.page.range', { first: info.first, last: info.last, total: info.total })
                    : t('bim.page.empty')}</span>
                  {info.pages > 1 ? (
                    <span className="bim__page-index">{t('bim.page.index', { page: info.page, pages: info.pages })}</span>
                  ) : null}
                </span>
                <IconButton
                  icon="chevronRight"
                  size="xs"
                  label={t('bim.page.next')}
                  aria-disabled={info.hasNext ? undefined : true}
                  onClick={goNext}
                />
              </footer>
            ) : null}
          </div>
        </>
      ) : null}
    </section>
  );
}
