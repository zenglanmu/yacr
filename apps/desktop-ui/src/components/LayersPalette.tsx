// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Layers palette: the layer list (spec F03).
//
// It is wrapped by the shared `PaletteWindow`, so it floats over the drawing area
// (defaulting to the left edge) like the properties and diagnostics palettes. It
// is not modal and has no backdrop: the window takes input, while the CAD
// partition keeps receiving every pointer press outside it. Opening it never
// changes the partition rect.
//
// The rows are the host's own answer ([`layers.ts`] owns the wire contract and
// the single-flight state machine); this file is layout plus the local search
// cursor and the three inline table-write forms. It never writes the drawing: a
// visibility toggle is a session-only temporary override, `restore` drops them,
// and "set current" only says where new entities go.
//
// Five deliberate choices worth naming:
//
//  * **Not a `role="listbox"`.** Every row owns real controls (the visibility
//    toggle, "set as current", rename and delete), and an ARIA option may not
//    contain interactive descendants. So the list is a plain `<ul>`/`<li>` list of
//    native buttons: `Tab` reaches every control, `Space`/`Enter` are the
//    buttons' own activation, and `ArrowUp`/`ArrowDown`/`Home`/`End` move focus
//    between rows as a convenience (the roving cursor) — except from a field
//    inside a row, where those keys belong to the caret. Nothing is announced as
//    "selected" that is not actually a selection — the *current layer* is
//    `aria-current`, not a listbox selection.
//  * **No invented copy.** The loading state is a skeleton (no "Loading…" string
//    exists in the catalog), the not-ready state uses the host's own sentence
//    (`host.poll_not_ready`), a failed *read* uses `layers.read_failed`, and a
//    refused *mutation* is looked up by its stable code through `layerErrorKey`
//    (`layer.in_use` → `layers.error.layer.in_use`), falling back to
//    `layers.write_failed` with the host's raw words for a code this build has no
//    sentence for (the neutral wording covers visibility, create, rename and
//    delete alike). Validation this panel does itself (an empty name) reuses the
//    catalog's own `layers.error.layer.name_empty`.
//  * **Inline, never a dialog.** Create, rename and delete are one-field forms in
//    the panel's own flow: no second window, no modal role, no browser `alert`.
//    Only one form is open at a time, it is only reachable through a real
//    `<button>`, and closing it always puts focus back on the button that opened
//    it. Delete asks once by name (`layers.delete_confirm`, with
//    `layers.delete_in_use_hint` as the note) because the wire carries no
//    per-layer entity count: every non-default layer *could* still hold objects,
//    so the note is unavoidable rather than guessed.
//  * **Nothing moves when a form opens.** The window width is fixed and the row grid
//    is unchanged: rename replaces the name cell with a field of the same line
//    height, the row's actions keep their reserved space, and the create form
//    appears under the search strip. No cell is ever re-measured.
//  * **Attributes are a mark at rest and an editor on demand.** The dock is 300px
//    wide, so a row cannot carry four toggle chips *and* a name: the resting row
//    shows the dot in the drawing's own color (or the name-derived marker, and
//    says which in its accessible name), up to two chips for states that are *not*
//    the default (off/frozen/locked set, plottable clear) plus a count of any
//    further ones — each set chip a button that clears that very state — and one
//    chevron. The chevron (or the dot, or the count) opens the row's details line:
//    the color control, the four flags as engaged-state toggles, and the read-only
//    linetype/lineweight/transparency. That line reuses the existing second-line
//    slot (the note line's grid column) and exists only while it is open, so a row
//    keeps the 24px height the list gives every resting row. Which color, which chips and which
//    strings come from `layer-attributes.ts` (pure, unit-tested); what a flag
//    *does* is catalog copy (`layers.<flag>.hint`), never a claim only a comment
//    makes.
//  * **Columns are a local view.** Visibility, order, widths and the frozen
//    band come from `layer-columns.ts` and stay in this component's state: they
//    never write the layer table, never call the host and are not persisted.
import React, { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { filterLayers, nextFocusIndex } from '../layers/layers.ts';
import type { LayerRow } from '../layers/layers.ts';
import { sharedLayersStore } from '../layers/shared-store.ts';
import { colorPayload, EMPTY_MARK_SUMMARY, layerMarkSummary, layerSwatch } from '../layers/layer-attributes.ts';
import { LayerDetails } from './LayerDetails.tsx';
import { layersPaletteMessage } from '../layers/layer-palette.ts';
import type { LayerForm } from '../layers/layer-palette.ts';
import { layerWriteHandlers } from '../layers/layer-writes.ts';
import { LayersPaletteTools } from './LayersPaletteTools.tsx';
import { LayersFilterPane } from './LayersFilterPane.tsx';
import { LayerRowItem } from './LayerRowItem.tsx';
import { LayerStatesDialog } from './LayerStatesDialog.tsx';
import { LayerColumnResizer } from './LayerColumnResizer.tsx';
import { LayerColumnCustomizeDialog } from './LayerColumnCustomizeDialog.tsx';
import { layerFilterLabelKey } from '../layers/layer-filter.ts';
import { useLayerViewFilters } from '../layers/use-layer-view-filters.ts';
import { LayersPaletteStatus } from './LayersPaletteStatus.tsx';
import type { ComposingKeyEvent } from './key-events.ts';
import { ContextMenu } from './ContextMenu.tsx';
import type { ContextMenuItem } from '../commands/context-menu.ts';
import { nextSort, sortActionKey, sortLayers, sortStateKey } from '../layers/layer-sort.ts';
import type { LayerSort, LayerSortKey } from '../layers/layer-sort.ts';
import { layerContextMenu, runLayerMenuAction } from '../layers/layer-menu.ts';
import { useLayerVpActions } from '../layers/use-layer-vp-actions.ts';
import { useLayerRowSelection } from '../layers/use-layer-row-selection.ts';
import {
  DEFAULT_LAYER_COLUMN_VISIBILITY,
  DEFAULT_LAYER_COLUMN_WIDTHS,
  DEFAULT_LAYER_COLUMN_ORDER,
  LAYER_COLUMN_KEYBOARD_STEP,
  LAYER_COLUMN_MAX_WIDTH,
  LAYER_COLUMN_MIN_WIDTH,
  LAYER_COLUMNS,
  LAYER_COLUMN_MENU_IDS,
  fitLayerColumnWidths,
  frozenLayerColumnKeys,
  isLayerColumnKey,
  isLayerColumnVisible,
  layerColumnMenu,
  layerColumnDefaultWidth,
  layerColumnSpec,
  layerColumnWidth,
  layerColumnsCustomized,
  layerGridTemplate,
  normalizeLayerColumnOrder,
  resetLayerColumnWidths,
  setLayerColumnWidth,
  toggleLayerColumn,
  visibleLayerColumnKeys,
} from '../layers/layer-columns.ts';
import type { LayerColumnKey, LayerColumnOrder, LayerColumnVisibility, LayerColumnWidths } from '../layers/layer-columns.ts';
import { measureLayerColumns } from '../layers/layer-measure.ts';

export function LayersPalette() {
  const { t } = useI18n();
  const shell = useShell();
  // One chrome-wide store shared with the ribbon's current-layer gallery, so a
  // write in either surface publishes to both. The first read still happens on
  // mount/focus below: opening the palette always refreshes from the host.
  const store = sharedLayersStore();
  const state = useSyncExternalStore(store.subscribe, store.getState);
  const vpActions = useLayerVpActions(store);

  const [query, setQuery] = useState('');
  // The local view sort: `null` keeps the host's own order. Sorting never writes
  // the drawing and never sends an IPC request; it is applied after the search
  // filter and only to the rows this panel renders.
  const [sort, setSort] = useState<LayerSort | null>(null);
  // The roving keyboard cursor: an index into `rows`, or `-1` when no row has
  // focus yet. It is only a focus hint; the *current layer* is the host's own
  // `current` flag on a row.
  const [cursor, setCursor] = useState(-1);
  const searchRef = useRef<HTMLInputElement | null>(null);
  const eyeRefs = useRef<Array<HTMLButtonElement | null>>([]);

  // The one open form plus its draft. `draftError` holds a **catalog key** (never
  // copy) for a refusal this panel makes itself: a blank name, which is refused
  // here so a request whose only possible answer is `layer.name_empty` is never
  // sent — the host refuses it too, but that is not the only guard.
  const [form, setForm] = useState<LayerForm | null>(null);
  const [draft, setDraft] = useState('');
  const [draftError, setDraftError] = useState<string | null>(null);
  // A re-entrant submit guard for the window before the store reports `busy`.
  const submitting = useRef(false);

  // The row whose details line (color control, the four flags, the read-only
  // attributes) is open, by name: at most one at a time, and `null` for none. It
  // closes on its own close button, on Escape inside it, on a second press of its
  // own trigger, and when its row disappears (a delete, or a rename the host has
  // already applied) — the same "a stale address closes" rule the rename form
  // follows.
  const [detailsFor, setDetailsFor] = useState<string | null>(null);
  const [statesOpen, setStatesOpen] = useState(false);
  const [filtersOpen, setFiltersOpen] = useState(true);
  // Local column visibility (AutoCAD's column-label shortcut menu); never a
  // drawing write, and the default all-visible state leaves the CSS grid intact.
  const [columnVisibility, setColumnVisibility] = useState<LayerColumnVisibility>(DEFAULT_LAYER_COLUMN_VISIBILITY);
  // Local column widths from header-edge drags / arrow keys. Only a resized
  // column gets a fixed pixel track; everything else keeps its CSS expression.
  const [columnWidths, setColumnWidths] = useState<LayerColumnWidths>(DEFAULT_LAYER_COLUMN_WIDTHS);
  // Local column order (Customize Layer Columns), the frozen boundary and the
  // focused/right-clicked column the single-column actions address.
  const [columnOrder, setColumnOrder] = useState<LayerColumnOrder>(DEFAULT_LAYER_COLUMN_ORDER);
  const [frozenThrough, setFrozenThrough] = useState<LayerColumnKey | null>(null);
  const [currentColumn, setCurrentColumn] = useState<LayerColumnKey | null>(null);
  const [customizeOpen, setCustomizeOpen] = useState(false);
  const [columnScroll, setColumnScroll] = useState(0);
  const [resizingColumn, setResizingColumn] = useState<LayerColumnKey | null>(null);
  const [columnMenu, setColumnMenu] = useState<{ readonly x: number; readonly y: number } | null>(null);
  const columnsRef = useRef<HTMLDivElement | null>(null);
  const bodyRef = useRef<HTMLDivElement | null>(null);
  const paletteRef = useRef<HTMLElement | null>(null);
  const columnScrollRef = useRef(0);
  const statesTriggerRef = useRef<HTMLButtonElement | null>(null);
  // The open right-click menu: which row (by name) and where the press was, in
  // viewport CSS px. The menu itself is measured and placed by `ContextMenu`.
  const [layerMenu, setLayerMenu] = useState<{
    readonly layer: string;
    readonly x: number;
    readonly y: number;
  } | null>(null);
  // Where focus goes when that line closes (the row's chevron), read **after** the
  // closing commit so the trigger is mounted again — the same seam the forms use.
  const restoreDetailsFocus = useRef<string | null>(null);

  // Where focus goes when the open form closes. Set when it opens (the button that
  // opened it), re-pointed just before a write that renames its own row, and read
  // by the effect below **after** the closing commit, so the trigger is mounted.
  const restoreFocus = useRef<(() => void) | null>(null);
  const newTriggerRef = useRef<HTMLButtonElement | null>(null);
  const newFieldRef = useRef<HTMLInputElement | null>(null);
  const renameFieldRef = useRef<HTMLInputElement | null>(null);
  const renameTriggers = useRef(new Map<string, HTMLButtonElement>());
  const deleteTriggers = useRef(new Map<string, HTMLButtonElement>());
  const detailsTriggers = useRef(new Map<string, HTMLButtonElement>());

  const filteredRows = useMemo(() => filterLayers(state.layers, query), [state.layers, query]);
  // The state filter and a session user filter are one exclusive choice, and
  // Invert complements whichever one is active against the host's full list.
  const viewFilters = useLayerViewFilters(state.layers, filteredRows);
  const viewRows = viewFilters.viewRows;
  const rows = useMemo(() => sortLayers(viewRows, sort), [viewRows, sort]);
  // Multi-selection over the rows the list currently shows (Ctrl/Shift presses
  // and the official Select All family). Local view state only; pruned when the
  // host table drops a name and cleared when another drawing opens.
  const rowSelection = useLayerRowSelection(state.layers, rows, shell.documentLabel ?? null);
  const searching = query.trim().length > 0;
  const currentLayer = state.layers.find(layer => layer.current)?.name ?? null;
  const firstRead = state.phase === 'idle' || state.phase === 'loading';
  const controlsBusy = state.busy;
  // Document identity is the only honest "a different drawing is open" signal, so
  // that is what triggers a re-read. It is deliberately not tied to the 250 ms
  // status poll: a poll that changes nothing must not re-read the layer table.
  const documentLabel = shell.documentLabel ?? null;
  // A create can only be written into a layer table the host actually answered, so
  // the entry point appears exactly then — the same rule Restore follows ("appears
  // exactly while there is something to clear"). No session, a first read still in
  // flight or a failed read means there is nothing to add to, and a form whose only
  // possible answer is a refusal must not be offered.
  // An open drawing is required too: with no document the host answers an empty
  // table (`CadLayers::empty`) and refuses every write with `layer.no_document`,
  // so an empty answer must not be mistaken for "a drawing with no layers".
  const canCreate = documentLabel !== null && (state.phase === 'ready' || state.phase === 'empty');

  /**
   * Focus a row's own action button, or the search field when that row is gone
   * (a delete that succeeded, or a rename whose new row the host has not shown
   * yet). Never leaves focus on `<body>`.
   */
  const focusFallback = (node: HTMLElement | null | undefined) => {
    (node ?? searchRef.current)?.focus?.();
  };

  // First read on open.
  useEffect(() => {
    void store.load();
  }, [store]);

  const seenDocument = useRef(documentLabel);
  useEffect(() => {
    if (seenDocument.current === documentLabel) return;
    seenDocument.current = documentLabel;
    void store.load();
  }, [documentLabel, store]);

  // Opening the palette takes the keyboard (the `LAYER` selector, the ribbon
  // button and the palette toggle all land here). A repeat `LAYER` while it is
  // already open re-focuses and re-reads, which is also the manual way out of the
  // `waiting` state.
  const focusToken = shell.layersFocus ?? 0;
  const openedOnce = useRef(false);
  useEffect(() => {
    searchRef.current?.focus?.({ preventScroll: true });
    if (!openedOnce.current) {
      openedOnce.current = true;
      return;
    }
    void store.load();
  }, [focusToken, store]);

  // A filter or a refresh can shorten the list under the cursor.
  useEffect(() => {
    setCursor(current => (current >= rows.length ? (rows.length > 0 ? rows.length - 1 : -1) : current));
  }, [rows.length]);

  // Focus follows the form, and it moves **after** the commit that mounts the
  // target: a field takes focus when a form opens, and the trigger takes it back
  // when the form closes (its node only exists once the form is gone).
  useEffect(() => {
    if (form === null) {
      const restore = restoreFocus.current;
      restoreFocus.current = null;
      restore?.();
      return;
    }
    if (form.kind === 'create') {
      newFieldRef.current?.focus?.();
      return;
    }
    if (form.kind === 'rename') {
      renameFieldRef.current?.focus?.();
      renameFieldRef.current?.select?.();
    }
  }, [form]);

  // A rename or delete form addresses one row **by name**. A re-read — its own
  // read-back after a rename, another client's write, or a new document — can drop
  // that name, and a form that writes to a name the list no longer shows would
  // rewrite the wrong thing. It closes instead, restoring focus like a cancel.
  useEffect(() => {
    if (!form || form.kind === 'create') return;
    if (rows.some(layer => layer.name === form.layer)) return;
    setDraftError(null);
    setForm(null);
  }, [rows, form]);

  // The details line addresses one row by name too, so it closes on the same
  // "that name is gone" signal: a delete, or a rename the host's read-back already
  // shows under its new name. A row that vanished takes its trigger with it, so
  // this path restores nothing and leaves focus where the delete form put it.
  useEffect(() => {
    if (detailsFor === null) return;
    if (rows.some(layer => layer.name === detailsFor)) return;
    setDetailsFor(null);
  }, [rows, detailsFor]);

  // The right-click menu addresses one row by name, so it closes on the same
  // "that name is gone" signal. It also closes as soon as an inline form opens
  // or a mutation starts: the menu's own items belong to the state it was built
  // from, and a stale menu must not sit over a form or a busy panel.
  useEffect(() => {
    if (layerMenu === null) return;
    if (form !== null || controlsBusy) {
      setLayerMenu(null);
      return;
    }
    if (rows.some(layer => layer.name === layerMenu.layer)) return;
    setLayerMenu(null);
  }, [layerMenu, rows, form, controlsBusy]);

  // Focus returns to the trigger that opened the details line, **after** the
  // closing commit (the trigger only exists once the panel is gone). A close this
  // panel did on its own — the row disappeared — set no target and moves nothing.
  useEffect(() => {
    if (detailsFor !== null) return;
    const name = restoreDetailsFocus.current;
    if (name === null) return;
    restoreDetailsFocus.current = null;
    (detailsTriggers.current.get(name) ?? searchRef.current)?.focus?.();
  }, [detailsFor]);

  // Hiding or reordering can take the frozen boundary with it; a stale freeze
  // would silently freeze nothing, so drop it instead.
  useEffect(() => {
    if (frozenThrough === null) return;
    if (visibleLayerColumnKeys(columnOrder, columnVisibility).includes(frozenThrough)) return;
    setFrozenThrough(null);
    setColumnScroll(0);
  }, [columnOrder, columnVisibility, frozenThrough]);

  const clearSearch = () => {
    setQuery('');
    searchRef.current?.focus?.({ preventScroll: true });
  };

  // AutoCAD's "Layer Filters" entry: open the Filters pane when it is closed
  // and focus the active filter row. This is the same pane the left toolbar
  // filter toggle shows; there is no separate filter picker to invent.
  const focusFilterList = () => {
    setFiltersOpen(true);
    const focus = () => {
      paletteRef.current?.querySelector<HTMLButtonElement>('.layers__filter-item.is-active')?.focus?.();
    };
    if (typeof requestAnimationFrame === 'function') requestAnimationFrame(focus);
    else focus();
  };

  const restoreColumnFocus = () => {
    const focusColumn = () => {
      const root = columnsRef.current;
      const selector = currentColumn ? `[data-column="${currentColumn}"] .layers__sort` : '.layers__sort';
      const button = root?.querySelector<HTMLButtonElement>(selector) ?? root?.querySelector<HTMLButtonElement>('.layers__sort');
      button?.focus?.({ preventScroll: true });
    };
    if (typeof requestAnimationFrame === 'function') requestAnimationFrame(focusColumn);
    else focusColumn();
  };

  const openColumnMenu = (x: number, y: number) => {
    setColumnMenu({ x, y });
  };

  const dismissColumnMenu = (restoreFocus: boolean) => {
    setColumnMenu(null);
    if (restoreFocus) restoreColumnFocus();
  };

  // The right-clicked / focused header cell is the "current column" for
  // Maximize Column, Optimize column and Freeze column.
  const focusColumnAt = (target: EventTarget | null) => {
    const element = target instanceof Element ? target : null;
    const cell = element?.closest<HTMLElement>('[data-column]') ?? null;
    const key = cell?.dataset.column ?? null;
    if (isLayerColumnKey(key) && isLayerColumnVisible(columnVisibility, key)) setCurrentColumn(key);
  };

  const runColumnMenu = (item: ContextMenuItem) => {
    const current = currentColumn;
    setColumnMenu(null);
    if (item.id === LAYER_COLUMN_MENU_IDS.reset) {
      setColumnVisibility(DEFAULT_LAYER_COLUMN_VISIBILITY);
      setColumnWidths(resetLayerColumnWidths());
      setColumnOrder(DEFAULT_LAYER_COLUMN_ORDER);
      setFrozenThrough(null);
      setColumnScroll(0);
      setResizingColumn(null);
    } else if (item.id.startsWith(LAYER_COLUMN_MENU_IDS.togglePrefix)) {
      // Only a modelled column has a table track to show or hide; the pending
      // official columns use their own id prefix and are never dispatched.
      const key = item.id.slice(LAYER_COLUMN_MENU_IDS.togglePrefix.length);
      if (isLayerColumnKey(key)) {
        setColumnVisibility(current => toggleLayerColumn(current, key));
      }
    } else if (item.id === LAYER_COLUMN_MENU_IDS.customize) {
      setCustomizeOpen(true);
    } else if (
      item.id === LAYER_COLUMN_MENU_IDS.maximizeAll ||
      item.id === LAYER_COLUMN_MENU_IDS.maximize ||
      item.id === LAYER_COLUMN_MENU_IDS.optimizeAll ||
      item.id === LAYER_COLUMN_MENU_IDS.optimize
    ) {
      const mode = item.id === LAYER_COLUMN_MENU_IDS.maximizeAll || item.id === LAYER_COLUMN_MENU_IDS.maximize
        ? 'maximize'
        : 'optimize';
      const all = item.id === LAYER_COLUMN_MENU_IDS.maximizeAll || item.id === LAYER_COLUMN_MENU_IDS.optimizeAll;
      const visible = visibleLayerColumnKeys(columnOrder, columnVisibility);
      const keys = all ? visible : (current !== null && visible.includes(current) ? [current] : []);
      const body = bodyRef.current;
      if (body && keys.length > 0) {
        const measurements = measureLayerColumns(body, keys);
        setColumnWidths(widths => fitLayerColumnWidths(widths, measurements, mode, keys));
      }
    } else if (item.id === LAYER_COLUMN_MENU_IDS.freeze) {
      if (frozenThrough !== null) {
        setFrozenThrough(null);
        setColumnScroll(0);
      } else if (current !== null && isLayerColumnVisible(columnVisibility, current)) {
        setFrozenThrough(current);
        setColumnScroll(columnScrollRef.current);
      }
    }
    if (item.id !== LAYER_COLUMN_MENU_IDS.customize) restoreColumnFocus();
  };

  const focusRow = (index: number) => {
    if (index < 0) return;
    setCursor(index);
    eyeRefs.current[index]?.focus?.();
  };

  // Row navigation only. `Space`/`Enter` are the native activation of whichever
  // control in the row has focus, so they are not handled (and never swallowed).
  const onListKeyDown = (event: React.KeyboardEvent<HTMLUListElement>) => {
    // A field inside a row (the rename input) owns its own keys: the caret has to
    // keep Arrow/Home/End, so the roving cursor stands down while it has focus.
    if (event.target instanceof HTMLElement && event.target.tagName === 'INPUT') return;
    // Escape clears the row selection first; an empty selection lets the shell
    // see the key as usual.
    if (event.key === 'Escape' && !event.defaultPrevented && rowSelection.selected.size > 0) {
      event.preventDefault();
      event.stopPropagation();
      rowSelection.clearSelection();
      return;
    }
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      focusRow(nextFocusIndex(cursor, event.key === 'ArrowDown' ? 1 : -1, rows.length));
      return;
    }
    if (event.key === 'Home' || event.key === 'End') {
      event.preventDefault();
      focusRow(nextFocusIndex(-1, event.key === 'Home' ? 1 : -1, rows.length));
    }
  };

  // --- the inline forms ---------------------------------------------------

  const openCreate = () => {
    setDraft('');
    setDraftError(null);
    restoreFocus.current = () => newTriggerRef.current?.focus?.();
    setForm({ kind: 'create' });
  };

  const openRename = (layer: LayerRow) => {
    setDraft(layer.name);
    setDraftError(null);
    restoreFocus.current = () => focusFallback(renameTriggers.current.get(layer.name));
    setForm({ kind: 'rename', layer: layer.name });
  };

  const openDelete = (layer: LayerRow) => {
    setDraftError(null);
    restoreFocus.current = () => focusFallback(deleteTriggers.current.get(layer.name));
    setForm({ kind: 'delete', layer: layer.name });
  };

  // Closing keeps whatever `restoreFocus` the form was opened with; the focus
  // effect above runs it. Called by Escape, by a Cancel button, by a successful
  // write, and by the "the row is gone" guard.
  const closeForm = () => {
    setDraftError(null);
    setForm(null);
  };

  const cancelForm = () => closeForm();

  // `Escape` cancels, `Enter` submits — on a field, never on the document. Both
  // forms stop the event so the shell's global Escape neither blurs the field
  // behind our back nor closes a palette, and an IME keeps its own keys.
  const onFieldKeyDown = (event: ComposingKeyEvent<HTMLInputElement>, submit: () => void) => {
    if (event.isComposing || event.keyCode === 229) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      cancelForm();
      return;
    }
    if (event.key === 'Enter') {
      event.preventDefault();
      submit();
    }
  };

  // The three inline writes live in `layers/layer-writes.ts`; one factory call
  // per render keeps their closures reading this render's draft and flags.
  const { submitCreate, submitRename, confirmDelete } = layerWriteHandlers({
    store,
    busy: controlsBusy,
    draft,
    submitting,
    setDraftError,
    closeForm,
    focusFallback,
    restoreFocus,
    newFieldRef,
    renameFieldRef,
    eyeRefs,
    renameTriggers,
    deleteTriggers,
  });

  // A mutation is single flight in the store, so a second press while one is in
  // flight is refused here as well — locally, without an IPC call and without a
  // queued request. The controls stay focusable (see the row markup) so the
  // roving cursor survives the refresh.
  const toggleVisibility = (layer: LayerRow) => {
    if (controlsBusy) return;
    void store.setVisible(layer.name, !layer.visible);
  };

  const makeCurrent = (layer: LayerRow) => {
    if (controlsBusy) return;
    void store.setActive(layer.name);
  };

  // --- the attribute surface ----------------------------------------------

  /**
   * Write one stored attribute through the store's single-flight path.
   *
   * A press while a mutation is in flight is dropped here as well as in the store
   * (the window covers the queued write *and* its read-back), so a fast double
   * press never queues a second write. A refusal travels the palette's existing
   * error line — the store records the host's stable code and `errorText` names it.
   */
  const writeProperty = (layer: LayerRow, key: string, value: string) => {
    if (controlsBusy) return;
    void store.setProperty(layer.name, key, value);
  };

  const toggleFlag = (layer: LayerRow, key: string, value: string) => {
    writeProperty(layer, key, value);
  };

  /**
   * A color pick writes only on the control's **change**, never on every live
   * `input` frame the picker emits: one committed choice is one layer-table write.
   * A value the grammar cannot take is not sent at all (`colorPayload` answers
   * `''`), so no refusal is provoked just to report it.
   */
  const pickColor = (layer: LayerRow, value: string) => {
    const color = colorPayload(value);
    if (!color) return;
    writeProperty(layer, 'color', color);
  };

  /**
   * Open the details line of this row, or close it when it is already open.
   *
   * Closing restores focus to the trigger that opened it (the row's chevron), the
   * same rule the inline forms follow: a panel that unmounts under the focused
   * colour control must not leave the keyboard on `<body>`.
   */
  const openDetails = (layer: LayerRow) => {
    restoreDetailsFocus.current = null;
    setDetailsFor(layer.name);
  };

  const toggleDetails = (layer: LayerRow) => {
    if (detailsFor === layer.name) {
      closeDetails();
      return;
    }
    openDetails(layer);
  };

  const closeDetails = () => {
    restoreDetailsFocus.current = detailsFor;
    setDetailsFor(null);
  };

  // --- the row context menu ------------------------------------------------

  /**
   * Open the right-click menu for one row at a viewport point. The menu is
   * portalled to `document.body` because the floating palette clips and offsets
   * fixed children (the same reason the colour chooser portals).
   */
  const openLayerMenu = (layer: LayerRow, x: number, y: number) => {
    // Right-clicking outside the current selection selects only that row first,
    // the same way AutoCAD's layer list does; a row already in a multi-selection
    // keeps the whole selection.
    if (!rowSelection.selected.has(layer.name)) rowSelection.setSelection([layer.name]);
    setLayerMenu({ layer: layer.name, x, y });
  };

  /**
   * Close the menu. A keyboard dismissal (`restoreFocus: true`) puts focus back
   * on the row's first control — the eye toggle, the same target the list's
   * roving cursor starts at — or on the search field when the row is gone.
   */
  const dismissLayerMenu = (restoreFocusRequested: boolean) => {
    const open = layerMenu;
    setLayerMenu(null);
    if (!restoreFocusRequested || !open) return;
    const index = rows.findIndex(layer => layer.name === open.layer);
    focusFallback(index >= 0 ? eyeRefs.current[index] : null);
  };

  /**
   * Run one context-menu item through the row handlers the cells already use.
   * The menu closes first; a rename or delete form then takes focus through its
   * own existing effect, a local view toggle updates its state, and a selection
   * item rewrites the local row selection. Pending ids dispatch nothing.
   */
  const runLayerMenu = (item: ContextMenuItem, layer: LayerRow) => {
    setLayerMenu(null);
    runLayerMenuAction(item.id, layer, {
      setCurrent: makeCurrent,
      newLayer: openCreate,
      rename: openRename,
      delete: openDelete,
      toggleFilters: () => setFiltersOpen(open => !open),
      openFilters: focusFilterList,
      toggleInvertFilter: () => viewFilters.setInvertFilter(value => !value),
      selectAll: rowSelection.selectAllRows,
      clearAll: rowSelection.clearSelection,
      selectAllButCurrent: rowSelection.selectAllButCurrentRows,
      invertSelection: rowSelection.invertRowSelection,
      openLayerStates: () => setStatesOpen(true),
      ...vpActions.actions,
    });
  };

  const menuLayer = layerMenu === null
    ? null
    : rows.find(layer => layer.name === layerMenu.layer) ?? null;
  const menuModel = useMemo(
    () => (menuLayer
      ? layerContextMenu(menuLayer, {
        busy: controlsBusy,
        filtersOpen,
        invertFilter: viewFilters.invertFilter,
        selected: rowSelection.selected,
        rows,
        canCreate,
        vp: vpActions.context,
      })
      : null),
    [menuLayer, controlsBusy, filtersOpen, viewFilters.invertFilter, rowSelection.selected, rows, canCreate, vpActions.context],
  );
  const columnMenuModel = useMemo(
    () => layerColumnMenu(columnVisibility, { order: columnOrder, current: currentColumn, frozenThrough }),
    [columnVisibility, columnOrder, currentColumn, frozenThrough],
  );
  const customizedColumns = layerColumnsCustomized(columnVisibility, columnWidths, columnOrder);
  const visibleColumns = visibleLayerColumnKeys(columnOrder, columnVisibility);
  const frozenColumns = frozenLayerColumnKeys(columnOrder, columnVisibility, frozenThrough);
  const hiddenColumnClasses = LAYER_COLUMNS
    .filter(column => !isLayerColumnVisible(columnVisibility, column.key))
    .map(column => `is-hide-${column.key}`);
  const bodyStyle = customizedColumns || frozenThrough !== null
    ? ({
      ...(customizedColumns ? { '--layers-grid': layerGridTemplate(columnVisibility, columnWidths, columnOrder) } : {}),
      ...(frozenThrough !== null ? { '--layers-freeze-shift': `${columnScroll}px` } : {}),
    } as React.CSSProperties)
    : undefined;

  /** The catalog label of one column, in source-literal keys so i18n scans see them. */
  const columnLabel = (key: LayerColumnKey): string => {
    switch (key) {
      case 'status': return t('layers.column.status');
      case 'name': return t('layers.column.name');
      case 'visibility': return t('layers.column.visibility');
      case 'freeze': return t('layers.column.freeze');
      case 'lock': return t('layers.column.lock');
      case 'plot': return t('layers.column.plot');
      case 'color': return t('layers.column.color');
      case 'linetype': return t('layers.column.linetype');
      case 'lineweight': return t('layers.column.lineweight');
      case 'transparency': return t('layers.column.transparency');
    }
  };

  /**
   * One sortable column header button. The caret appears only on the active
   * column; the accessible name states the column, its current sort state and
   * what a press will do next. A press steps unsorted -> asc -> desc -> unsorted.
   */
  const sortButton = (key: LayerSortKey, label: string) => {
    const direction = sort?.key === key ? sort.direction : null;
    const active = direction !== null;
    const stateKey = sortStateKey(sort, key);
    const actionKey = sortActionKey(sort, key);
    return (
      <button
        type="button"
        className={['layers__sort', active ? 'is-active' : ''].filter(Boolean).join(' ')}
        data-sort={direction ?? 'none'}
        aria-label={t('layers.sort.aria', { column: label, state: t(stateKey), action: t(actionKey) })}
        title={t(actionKey)}
        onClick={() => setSort(current => nextSort(current, key))}
      >
        <span className="layers__sort-label">{label}</span>
        {direction ? (
          <span className="layers__sort-caret" aria-hidden="true">{direction === 'asc' ? '\u25b2' : '\u25bc'}</span>
        ) : null}
      </button>
    );
  };

  const sortCellClass = (modifier: string, key: LayerSortKey) => [
    'layers__column',
    `layers__column--${modifier}`,
    'layers__column--sortable',
    sort?.key === key ? 'is-active' : '',
  ].filter(Boolean).join(' ');

  /**
   * The right-edge drag handle of one header cell. Hidden columns render no
   * handle (there is no track to resize), and the actions column is fixed. The
   * width lives in this session's local state only: no IPC, no host write.
   */
  const columnResizer = (key: LayerColumnKey) => {
    const column = LAYER_COLUMNS.find(entry => entry.key === key);
    if (!column || !isLayerColumnVisible(columnVisibility, key)) return null;
    return (
      <LayerColumnResizer
        column={key}
        width={layerColumnWidth(columnWidths, key)}
        fallbackWidth={layerColumnDefaultWidth(column)}
        minWidth={LAYER_COLUMN_MIN_WIDTH}
        maxWidth={LAYER_COLUMN_MAX_WIDTH}
        step={LAYER_COLUMN_KEYBOARD_STEP}
        resizeLabel={t('layers.column.resize', { column: t(column.labelKey) })}
        hint={t('layers.columns.resize_hint')}
        onResize={next => setColumnWidths(current => setLayerColumnWidth(current, key, next))}
        onDragChange={dragging => setResizingColumn(dragging ? key : null)}
      />
    );
  };

  const message = layersPaletteMessage(t, draftError, state.error);
  const filterLabel = viewFilters.activeUserFilter?.name
    ?? t(layerFilterLabelKey(viewFilters.stateFilter));
  const statusLine = t('layers.status_line', {
    filter: filterLabel,
    shown: rows.length,
    total: state.layers.length,
  });

  return (
    <>
    <section ref={paletteRef} className={['palette', 'layers', controlsBusy ? 'is-busy' : '', resizingColumn ? 'is-resizing-column' : '', ...hiddenColumnClasses].filter(Boolean).join(' ')} aria-label={t('layers.panel')}>
      <LayersPaletteTools
        canCreate={canCreate}
        form={form}
        busy={controlsBusy}
        query={query}
        rowCount={rows.length}
        currentLayer={currentLayer}
        searchRef={searchRef}
        newTriggerRef={newTriggerRef}
        newFieldRef={newFieldRef}
        draft={draft}
        draftError={draftError}
        overridden={state.overridden}
        onQuery={setQuery}
        onClearSearch={clearSearch}
        onFocusRow={focusRow}
        onDraft={setDraft}
        onDraftError={setDraftError}
        onFieldKeyDown={onFieldKeyDown}
        onCreate={() => { void submitCreate(); }}
        onCancelForm={cancelForm}
        onRestore={() => { void store.restore(); }}
        statesOpen={statesOpen}
        statesTriggerRef={statesTriggerRef}
        onOpenStates={() => setStatesOpen(true)}
        onRefresh={() => { void store.load(); }}
        filtersOpen={filtersOpen}
        onToggleFilters={() => setFiltersOpen(open => !open)}
      />

      <div className="layers__split">
      {filtersOpen ? (
        <LayersFilterPane
          filter={viewFilters.stateFilter}
          onFilter={viewFilters.selectStateFilter}
          invert={viewFilters.invertFilter}
          onInvert={viewFilters.setInvertFilter}
          userFilterId={viewFilters.userFilterId}
          onUserFilter={viewFilters.selectUserFilter}
        />
      ) : null}
      <div
        ref={bodyRef}
        className="palette__body layers__body"
        aria-busy={firstRead ? true : undefined}
        onScroll={event => {
          const left = event.currentTarget.scrollLeft;
          columnScrollRef.current = left;
          if (frozenThrough !== null && left !== columnScroll) setColumnScroll(left);
        }}
        onClick={event => {
          const target = event.target;
          if (!(target instanceof Element)) return;
          if (target.closest('.layers__row') || target.closest('.layers__columns')) return;
          if (rowSelection.selected.size > 0) rowSelection.clearSelection();
        }}
        style={bodyStyle}
      >
        <LayersPaletteStatus
          message={message}
          draftError={draftError}
          errorReason={state.error?.reason ?? null}
          firstRead={firstRead}
          phase={state.phase}
          rowCount={rows.length}
          noDocument={documentLabel === null}
        />

        {rows.length > 0 ? (
          <>
            {/* The column band labels the AutoCAD-style Layer Properties Manager
                table. Every sortable column is a real button (Enter/Space work
                natively): a press steps unsorted -> ascending -> descending ->
                unsorted, and the caret marks only the active column. Sorting is
                a local view over the rows (see `layer-sort.ts`); it never writes
                the drawing and never calls the host. The status cell sorts by
                the current-layer flag; the trailing actions cell is not sortable
                and stays a plain span. The grid template is shared with the rows
                in `layers-palette.css`. */}
            <div
              ref={columnsRef}
              className="layers__columns"
              title={t('layers.sort.hint')}
              onFocus={event => focusColumnAt(event.target)}
              onContextMenu={event => {
                event.preventDefault();
                focusColumnAt(event.target);
                openColumnMenu(event.clientX, event.clientY);
              }}
              onKeyDown={event => {
                if (event.key !== 'ContextMenu' && !(event.shiftKey && event.key === 'F10')) return;
                event.preventDefault();
                const target = event.target instanceof HTMLElement ? event.target : event.currentTarget;
                focusColumnAt(target);
                const rect = target.getBoundingClientRect();
                openColumnMenu(rect.left + 8, rect.bottom);
              }}
            >
              {visibleColumns.map(key => {
                const column = layerColumnSpec(key);
                const frozen = frozenColumns.includes(key) ? 'true' : undefined;
                const edge = frozenColumns.length > 0 && frozenColumns[frozenColumns.length - 1] === key ? 'true' : undefined;
                return (
                  <span
                    key={key}
                    data-column={key}
                    data-frozen={frozen}
                    data-frozen-edge={edge}
                    className={sortCellClass(key, column.sortKey)}
                  >
                    {sortButton(column.sortKey, columnLabel(key))}
                    {columnResizer(key)}
                  </span>
                );
              })}
              <span className="layers__column layers__column--actions" />
            </div>
            <ul className="layers__list" aria-label={t('layers.panel')} aria-busy={controlsBusy || undefined} onKeyDown={onListKeyDown}>
              {rows.map((layer, index) => (
                <LayerRowItem
                  key={layer.name}
                  layer={layer}
                  index={index}
                  columns={visibleColumns}
                  frozenColumns={frozenColumns}
                  busy={controlsBusy}
                  form={form}
                  detailsFor={detailsFor}
                  selected={rowSelection.selected.has(layer.name)}
                  draft={draft}
                  draftError={draftError}
                  eyeRefs={eyeRefs}
                  renameFieldRef={renameFieldRef}
                  renameTriggers={renameTriggers}
                  deleteTriggers={deleteTriggers}
                  detailsTriggers={detailsTriggers}
                  onCursor={setCursor}
                  onCancelForm={cancelForm}
                  onFieldKeyDown={onFieldKeyDown}
                  onDraft={setDraft}
                  onDraftError={setDraftError}
                  onToggleVisibility={toggleVisibility}
                  onMakeCurrent={makeCurrent}
                  onToggleFlag={toggleFlag}
                  onPickColor={pickColor}
                  onToggleDetails={toggleDetails}
                  onCloseDetails={closeDetails}
                  onOpenContextMenu={openLayerMenu}
                  onSelect={rowSelection.selectRow}
                  onOpenRename={openRename}
                  onOpenDelete={openDelete}
                  onConfirmDelete={confirmDelete}
                  onSubmitRename={submitRename}
                />
              ))}
            </ul>
          </>
        ) : null}
      </div>
      </div>
      <footer className="layers__statusline" data-testid="layers-statusline" title={statusLine}>{statusLine}</footer>
    </section>
    {vpActions.dialog}
    {layerMenu && menuLayer && menuModel ? createPortal(
      <ContextMenu
        menu={menuModel}
        anchor={{ x: layerMenu.x, y: layerMenu.y }}
        onRun={item => runLayerMenu(item, menuLayer)}
        onDismiss={options => dismissLayerMenu(options.restoreFocus === true)}
      />,
      document.body,
    ) : null}
    {columnMenu ? createPortal(
      <ContextMenu
        menu={columnMenuModel}
        anchor={{ x: columnMenu.x, y: columnMenu.y }}
        onRun={runColumnMenu}
        onDismiss={options => dismissColumnMenu(options.restoreFocus === true)}
      />,
      document.body,
    ) : null}
    {statesOpen ? (
      <LayerStatesDialog
        onClose={() => {
          setStatesOpen(false);
          statesTriggerRef.current?.focus?.({ preventScroll: true });
        }}
        onChanged={() => { void store.load(); }}
      />
    ) : null}
    {customizeOpen ? (
      <LayerColumnCustomizeDialog
        order={columnOrder}
        visibility={columnVisibility}
        onApply={(nextOrder, nextVisibility) => {
          setColumnOrder(normalizeLayerColumnOrder(nextOrder));
          setColumnVisibility(nextVisibility);
          setCustomizeOpen(false);
          restoreColumnFocus();
        }}
        onClose={() => {
          setCustomizeOpen(false);
          restoreColumnFocus();
        }}
      />
    ) : null}
    </>
  );
}
