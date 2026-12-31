// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Properties palette: an AutoCAD-style inspector for the current selection.
//
// One component, two placements: a floating window in `.palette-layer` on the
// desktop band (wrapped by `PaletteWindow`), and the same panel as the compact
// layout's bottom sheet (`variant="floating"`, mounted by
// `MobilePropertiesSheet`). Neither placement shrinks the drawing area: the host
// composites the native CAD surface at the unchanged `.native-input` rect. The
// rows come only from `cad_status.selection`; this file is layout plus the edit
// state machine.
// The view model (`properties-view.ts`) decides the sections, labels, editors
// and the mixed placeholder; the write contract (`properties.ts`) owns the
// grammar mirror and the one IPC name.
//
// Editing is Local until committed, like AutoCAD's palette: typing changes only
// this component's draft, `Enter`/blur/the select's own change queue exactly one
// write, and the host's next `selection.rows` is what confirms it. A refusal
// restores the host value and shows localized copy with the raw stable code in
// `title`. A mixed row writes to **every** selected object (the host resolves
// the whole selection at apply time), which the palette says above the sections
// instead of leaving as a surprise.
//
// The text-content editor is a separate mounted component (ADR 0020 addendum B):
// `selection.text` is a round-trippable string, not a display row, and it has
// its own `cad_set_selected_text` path. It stays mounted in every state so a
// parked draft survives a selection change.
//
// Presentation (styling only): the body opens with a read-only selection strip
// (the AutoCAD combo-like context line), then sections whose header is a
// full-width disclosure band — folding a section is local `useState`, never a
// host fact, and an unmounted editor keeps its draft in `edits` (keyed by row).
// Rows are a flat two-column table: the label cell carries the right hairline,
// and every value cell shares the same flat surface, whichever editor occupies
// it. Editable inputs are borderless until hovered or focused so the grid reads
// as an in-place cell editor rather than a stack of wells.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { SelectionTextEditor } from './SelectionTextEditor.tsx';
import { ColorField } from './ColorChooser.tsx';
import { sharedLayersStore } from '../layers/shared-store.ts';
import {
  currentColorCommand,
  currentColorLabel,
  currentColorValue,
  currentLayerName,
  currentLinetypeCommand,
  currentLinetypeScaleCommand,
  currentLinetypeScaleText,
  currentLineweightCommand,
  currentTransparencyCommand,
  currentUcsIconLabel,
  currentViewExtentText,
} from '../properties/current-properties.ts';
import { activeScaleOf, viewExtentOf } from '../cad/cad-status-shape.ts';
import { EMPTY_ENTRY, RowEditor } from './PropertiesRowEditor.tsx';
import type { EditEntry } from './PropertiesRowEditor.tsx';
import { useI18n, useShell } from '../context.ts';
import { openQuickSelect } from '../chrome/surfaces.ts';
import { propertiesView } from '../properties/properties-view.ts';
import {
  QUICK_PROPERTY_LIMIT,
  quickPropertiesFolded,
  quickPropertiesRowLimit,
  quickPropertiesView,
} from '../properties/quick-properties.ts';
import { statusQuickPropertiesConfig } from '../cad/quick-properties-config.ts';
import { statusQuickPropertiesCustomization } from '../cad/quick-properties-config.ts';
import { QuickPropertiesCustomizeDialog } from './QuickPropertiesCustomizeDialog.tsx';
import { pickAddAdds, pickAddStatus, pickAddToggleCommand } from '../properties/pickadd.ts';
import type { PropertiesView, PropertyRowView } from '../properties/properties-view.ts';
import type { CadSelectionRow } from '../cad/cad-status.ts';
import type { CadCurrentProperties } from '../cad/cad-status-types.ts';
import {
  PROPERTY_ERRORS,
  isPropertyErrorCode,
  propertyCommit,
  propertyEditMessage,
  propertyErrorCode,
} from '../properties/properties.ts';

/** How many status polls a queued write may wait for the host's echo. */
const PROPERTY_CONFIRM_POLLS = 8;

/** The panel's `variant`: the desktop window, or the modal compact sheet. */
export type PropertiesPaletteVariant = 'window' | 'floating' | 'quick';

export interface PropertiesPaletteProps {
  /**
   * `floating` is the compact layout's bottom sheet: the same body and the same
   * edit state machine, with the sheet's own surface, 44px head and dialog roles
   * (`mobile.css` owns the geometry; this file owns the class contract).
   */
  readonly variant?: PropertiesPaletteVariant;
  /** Close handler for the Quick Properties float; the other placements use PROPERTIESCLOSE. */
  readonly onClose?: () => void;
}

export function PropertiesPalette({ variant = 'window', onClose }: PropertiesPaletteProps) {
  const { t } = useI18n();
  const shell = useShell();
  const floating = variant === 'floating';
  const quick = variant === 'quick';
  const selection = shell.status?.selection ?? null;
  const fullView = propertiesView(selection, t);
  // The shared layer store supplies the active layer and its choices for the
  // no-selection current-properties section; the host status carries the session
  // COLOR token. Both are real host facts, never UI defaults.
  const layersStore = sharedLayersStore();
  const layersState = useSyncExternalStore(layersStore.subscribe, layersStore.getState);
  const documentLabel = shell.documentLabel ?? null;
  // The persisted Quick Properties palette preferences (`cad_status.uiConfig`).
  // An older host omits the block: `null` means no auto-collapse and the
  // default compact limit, never a guessed fold.
  const quickConfig = quick ? statusQuickPropertiesConfig(shell.status) : null;
  const quickCustomization = quick ? statusQuickPropertiesCustomization(shell.status) : null;
  const [quickHovered, setQuickHovered] = useState(false);
  const [quickCustomizeOpen, setQuickCustomizeOpen] = useState(false);
  const quickFolded = quick && quickPropertiesFolded(quickConfig, quickHovered);
  const quickRowLimit = quick
    ? quickPropertiesRowLimit(quickConfig, quickHovered)
    : QUICK_PROPERTY_LIMIT;
  const quickFullView = quick
    ? quickPropertiesView(fullView, QUICK_PROPERTY_LIMIT, quickCustomization)
    : fullView;
  const view = quick
    ? quickPropertiesView(fullView, quickRowLimit, quickCustomization)
    : fullView;
  const rowCount = (candidate: PropertiesView): number => candidate.kind === 'empty'
    ? 0
    : candidate.sections.reduce((count, section) => count + section.rows.length, 0);
  const quickFoldHint = quick && quickFolded && quickRowLimit < QUICK_PROPERTY_LIMIT
    && rowCount(quickFullView) > rowCount(view);
  // `PICKADD` is a real host session variable projected in
  // `cad_status.systemVariables[]`; the top-bar toggle reads it live and writes
  // the documented `SETVAR PICKADD <next>` line. No local mirror: the next
  // status echo is the only displayed state.
  const pickAdd = pickAddStatus(shell.status);
  const pickAddCommand = pickAddToggleCommand(pickAdd);
  const pickAddAdmitted = pickAddCommand !== null && shell.canCommand(pickAddCommand);
  const pickAddTitle = pickAdd === null
    ? t('properties.topbar.pickadd_pending')
    : t(pickAddAdds(pickAdd)
      ? 'properties.topbar.pickadd_on'
      : 'properties.topbar.pickadd_off', { value: pickAdd });
  const [edits, setEdits] = useState<Record<string, EditEntry>>({});
  // Which sections the user folded away, by backend group. Purely local: a
  // collapsed section is a view preference, not a drawing fact, and nothing in
  // the host's rows depends on it. Editors that unmount keep their drafts in
  // `edits` (keyed by row), so folding never loses what was typed.
  const [collapsed, setCollapsed] = useState<Record<string, boolean>>({});
  // The edit map is also read synchronously by event handlers and the status
  // reconciler, so the ref is the source the state mirrors (never a stale render
  // closure, never a second commit while one is queued).
  const editsRef = useRef<Record<string, EditEntry>>({});
  // The linetype scale row is a text field: its draft stays local until a valid
  // positive decimal is submitted, then it is dropped so the host value shows.
  const [scaleDraft, setScaleDraft] = useState<string | null>(null);
  const scaleDraftRef = useRef<string | null>(null);

  // Refresh the layer list when the empty-state current-properties section is
  // visible (or the document swaps), matching the layer palette's own read.
  useEffect(() => {
    if (view.kind === 'empty' && !quick) void layersStore.load();
  }, [view.kind, quick, layersStore, documentLabel]);

  // A preference change (or leaving the quick variant) clears the hover-expand
  // state so a stale expansion never outlives the auto-collapse setting.
  const quickAutoCollapse = quick && quickConfig !== null && quickConfig.autoCollapse;
  useEffect(() => {
    setQuickHovered(false);
  }, [quickAutoCollapse, shell.status?.selectionKey, selection?.count]);

  function writeEdits(next: Record<string, EditEntry>) {
    editsRef.current = next;
    setEdits(next);
  }

  function mutate(key: string, change: EditEntry) {
    writeEdits({ ...editsRef.current, [key]: change });
  }

  function clear(key: string) {
    if (!(key in editsRef.current)) return;
    const next = { ...editsRef.current };
    delete next[key];
    writeEdits(next);
  }

  // A selection or document swap drops every parked/queued draft. A row key
  // can exist on both objects with the same host value; keeping its draft would
  // commit text typed for one object to the next selection.
  const selectionScope = `${shell.status?.selectionKey ?? ''}\u0000${documentLabel ?? ''}`;
  useEffect(() => {
    if (Object.keys(editsRef.current).length === 0) return;
    writeEdits({});
  }, [selectionScope]);

  // Reconcile queued writes against the host's own rows. A write is confirmed by
  // an exact echo or by a changed canonical value (e.g. `#ff0000` reads back as
  // `aci:1`); a new `property.*`/`popup.*`/`param.*` error refuses the oldest
  // pending write; a write the host never confirms is reported as unconfirmed
  // instead of as success.
  useEffect(() => {
    const wireRows: readonly CadSelectionRow[] = shell.status?.selection?.rows ?? [];
    const rows = new Map(wireRows.map(row => [row.key, row]));
    const rawError = shell.status?.error ?? null;
    const code = rawError ? propertyErrorCode(rawError) : null;
    const propertyError = isPropertyErrorCode(code);
    let errorTaken = false;
    let changed = false;
    const next: Record<string, EditEntry> = {};
    for (const [key, entry] of Object.entries(editsRef.current)) {
      const row = rows.get(key);
      if (!row) {
        // The row (and its object) is gone: never commit a draft across a
        // selection change.
        changed = true;
        continue;
      }
      if (entry.sent === null) {
        // A local draft is dropped when the host truth moved underneath it.
        if (entry.draft !== null && row.value !== entry.base) {
          changed = true;
          continue;
        }
        next[key] = entry;
        continue;
      }
      const freshError = propertyError && code !== entry.errorAtStart && !errorTaken;
      if (row.value === entry.sent || (row.value !== entry.base && !freshError)) {
        changed = true;
        continue;
      }
      if (freshError) {
        errorTaken = true;
        changed = true;
        next[key] = { ...EMPTY_ENTRY, error: code };
        continue;
      }
      const polls = entry.polls + 1;
      if (polls > PROPERTY_CONFIRM_POLLS) {
        changed = true;
        next[key] = { ...EMPTY_ENTRY, error: PROPERTY_ERRORS.unconfirmed };
        continue;
      }
      next[key] = { ...entry, polls };
      changed = true;
    }
    if (changed) writeEdits(next);
    // `shell.status` is a fresh object every poll; the reconciler runs on each
    // poll but only writes state when something really changed.
  }, [shell.status]);

  function change(row: PropertyRowView, value: string) {
    const entry = editsRef.current[row.key];
    // An error entry (sync refusal / status refusal) carries no base; fall back
    // to the host row so the next status poll does not mistake the freshly
    // typed draft for a draft typed against a moved host value and drop it.
    const base = entry && entry.sent === null && entry.base !== null
      ? entry.base
      : row.rawValue;
    mutate(row.key, {
      draft: value,
      base,
      sent: null,
      polls: 0,
      error: null,
      errorAtStart: null,
    });
  }

  async function send(row: PropertyRowView, draft: string | null) {
    const check = propertyCommit(row, draft);
    if (check.kind === 'skip') {
      if (check.reason === 'unchanged') clear(row.key);
      return;
    }
    if (check.kind === 'invalid') {
      // Keep the base value so the status reconciler does not mistake the
      // still-current host row for "the truth moved" and drop the draft and its
      // message on the very next poll.
      mutate(row.key, { ...EMPTY_ENTRY, draft, base: row.rawValue, error: check.code });
      return;
    }
    const entry = editsRef.current[row.key];
    const errorAtStart = shell.status?.error ? propertyErrorCode(shell.status.error) : null;
    mutate(row.key, {
      draft: check.value,
      base: entry?.base ?? row.rawValue,
      sent: check.value,
      polls: 0,
      error: null,
      errorAtStart,
    });
    const result = await shell.applySelectedProperty(check.key, check.value);
    if (result.kind !== 'refused') return;
    // A synchronous refusal (modal gate, probe mode, queue bound) restores the
    // previous value immediately. A value/table refusal arrives through status.
    const latest = editsRef.current[row.key];
    if (!latest || latest.sent !== check.value) return;
    mutate(row.key, { ...EMPTY_ENTRY, error: result.code });
  }

  function commit(row: PropertyRowView) {
    const entry = editsRef.current[row.key];
    if (entry && entry.sent !== null) return;
    void send(row, entry ? entry.draft : null);
  }

  /**
   * A chooser pick: one value, one write, through the very path Enter uses.
   *
   * The chooser only produces spellings the grammar already takes (`aci:N`, or
   * `ByLayer`/`ByBlock`), so no local validation is owed; a row that already has a
   * write queued drops the press (single flight, exactly like `commit`), and a
   * host refusal restores the host value and shows its code through the palette's
   * existing error line.
   */
  function choose(row: PropertyRowView, value: string) {
    const entry = editsRef.current[row.key];
    if (entry && entry.sent !== null) return;
    void send(row, value);
  }

  function cancel(row: PropertyRowView) {
    clear(row.key);
  }

  function toggleSection(group: string) {
    setCollapsed(current => {
      const next = { ...current };
      if (next[group]) delete next[group];
      else next[group] = true;
      return next;
    });
  }

  function rowMessage(row: PropertyRowView) {
    const entry = edits[row.key];
    const code = entry?.error;
    if (!code) return null;
    return propertyEditMessage(code, t);
  }

  // The strip names the current selection without inventing a type: the view
  // already chose the host's `type` row, the multi count, or `null` for empty.
  const contextLabel = view.contextLabel ?? view.countLabel ?? t('properties.empty');
  const currentProps = (shell.status?.currentProperties ?? null) as CadCurrentProperties | null;
  const currentColorAci = currentProps?.colorAci ?? null;
  const currentLayer = currentLayerName(layersState);
  const currentLayerOptions = layersState.layers.map(layer => layer.name);
  const currentLinetype = currentProps?.linetype;
  const currentLinetypeOptions = currentProps?.linetypeOptions ?? [];
  const currentLineweight = currentProps?.lineweight;
  const currentLineweightOptions = currentProps?.lineweightOptions ?? [];
  const currentTransparency = currentProps?.transparency;
  const currentTransparencyOptions = currentProps?.transparencyOptions ?? [];
  const currentGeneralOpen = !collapsed.general;
  const currentViewOpen = !collapsed.view;
  const currentMiscOpen = !collapsed.misc;
  const activeScale = activeScaleOf(shell.status);
  const ucs = shell.status?.ucs ?? null;
  const viewExtent = viewExtentOf(shell.status);
  const viewNumberText = (value: number | undefined): string =>
    currentViewExtentText(value) || t('properties.current.unknown');
  const hostLinetypeScaleText = currentLinetypeScaleText(currentProps?.linetypeScale);
  const scaleValue = scaleDraft ?? hostLinetypeScaleText;
  const scaleInvalid = scaleDraft !== null && currentLinetypeScaleCommand(scaleDraft) === null;

  // A host value update (or a document swap) drops any parked draft: the field
  // always falls back to the real host value.
  useEffect(() => {
    scaleDraftRef.current = null;
    setScaleDraft(null);
  }, [hostLinetypeScaleText, documentLabel]);

  function writeScaleDraft(next: string | null) {
    scaleDraftRef.current = next;
    setScaleDraft(next);
  }

  // Commit the typed linetype scale through the one `SETVAR LTSCALE` path. A
  // value outside the host grammar is never sent; the draft stays visible.
  function commitLinetypeScale() {
    const draft = scaleDraftRef.current;
    if (draft === null) return;
    const command = currentLinetypeScaleCommand(draft);
    if (command === null) return;
    void shell.submitCommand(command);
    writeScaleDraft(null);
  }

  // Close the palette from whichever placement is mounted: the compact Quick
  // Properties float has its own close callback, while the other placements
  // dispatch the shared PROPERTIESCLOSE command.
  function closePalette() {
    if (quick && onClose) { onClose(); return; }
    shell.runCommand('PROPERTIESCLOSE');
  }

  return (
    <section
      className={[
        'palette',
        'properties',
        floating ? 'properties--floating' : '',
        quick ? 'properties--quick' : '',
        quickFoldHint ? 'is-folded' : '',
      ].filter(Boolean).join(' ')}
      aria-label={quick ? t('quick_properties.title') : t('properties.panel')}
      role={floating ? 'dialog' : undefined}
      aria-modal={floating ? true : undefined}
      data-folded={quickFoldHint ? 'true' : undefined}
      onPointerEnter={quick && quickConfig?.autoCollapse ? () => setQuickHovered(true) : undefined}
      onPointerLeave={quick && quickConfig?.autoCollapse ? () => setQuickHovered(false) : undefined}
    >
      <header className="palette__head">
        {quick ? (
          <>
            {/* Quick Properties header: a dotted drag grip (the header itself
                stays FloatingWindow's dragHandle), the selected object type as
                a read-only combobox display, then the Customize icon button and
                Close. No "Quick Properties" title row: the section's aria-label
                and the floating window name carry the accessible name instead.
                Open Properties is an extra entry kept out of the header so it
                cannot be mistaken for a standard Quick Properties control. */}
            <span className="properties__quick-grip" aria-hidden="true" />
            <output
              className={[
                'properties__context',
                view.kind === 'empty' ? 'is-empty' : '',
                view.kind === 'multi' ? 'is-multi' : '',
              ].filter(Boolean).join(' ')}
              role="combobox"
              aria-readonly="true"
              aria-label={t('properties.topbar.object_type')}
              aria-live="polite"
              title={t('properties.topbar.object_type')}
            >
              <Icon name="select" size={12} className="properties__context-icon" />
              <span className="properties__context-label" title={contextLabel}>{contextLabel}</span>
            </output>
            <span className="properties__head-actions">
              <Button
                className="properties__cui"
                variant="ghost"
                size="xs"
                icon="launcher"
                iconSize={12}
                aria-label={t('quick_properties.customize')}
                title={t('quick_properties.customize')}
                onClick={() => setQuickCustomizeOpen(true)}
              />
              <IconButton
                icon="close"
                size="xs"
                label={t('properties.close')}
                onClick={closePalette}
              />
            </span>
          </>
        ) : (
          <>
            <h2><Icon name="properties" size={15} />{t('properties.panel')}</h2>
            <span className="properties__head-actions">
              <IconButton
                icon="close"
                size="xs"
                label={t('properties.close')}
                onClick={closePalette}
              />
            </span>
          </>
        )}
      </header>
      {quick && quickCustomizeOpen ? (
        <QuickPropertiesCustomizeDialog onClose={() => setQuickCustomizeOpen(false)} />
      ) : null}
      {/* The compact Quick Properties header already shows Object Type at the
          official position, so the full topbar belongs to the full Properties
          palette only. Official 2024 order, left to right: Object Type
          (read-only combobox display), Toggle Value of PICKADD Sysvar, Select
          Objects, Quick Select. The Object Type field shows the host's own
          context label and opens no dropdown — no options, no chevron. PICKADD
          is a real toggle over the host's `PICKADD` system variable (reads the
          live `systemVariables` row, writes `SETVAR PICKADD <next>` and shows
          the echoed value); Select Objects stays disabled because this build
          models no palette selection mode (selection happens in the drawing).
          Quick Select is the other real trigger. */}
      {!quick ? (
        <div className="properties__topbar">
          <output
            className={[
              'properties__context',
              view.kind === 'empty' ? 'is-empty' : '',
              view.kind === 'multi' ? 'is-multi' : '',
            ].filter(Boolean).join(' ')}
            role="combobox"
            aria-readonly="true"
            aria-label={t('properties.topbar.object_type')}
            aria-live="polite"
            title={t('properties.topbar.object_type')}
          >
            <Icon name="select" size={12} className="properties__context-icon" />
            <span className="properties__context-label" title={contextLabel}>{contextLabel}</span>
          </output>
          <span className="properties__topbar-actions">
            <IconButton
              icon="copy"
              size="xs"
              label={t('properties.topbar.pickadd')}
              title={pickAddTitle}
              pressed={pickAdd === null ? undefined : pickAddAdds(pickAdd)}
              disabled={!pickAddAdmitted}
              aria-describedby={pickAdd === null ? 'properties-topbar-pending' : undefined}
              onClick={pickAddCommand === null
                ? undefined
                : () => { if (pickAddCommand !== null) void shell.submitCommand(pickAddCommand); }}
            />
            <IconButton
              icon="selectAll"
              size="xs"
              label={t('properties.topbar.select_objects')}
              title={t('properties.topbar.select_objects_pending')}
              disabled
              aria-describedby="properties-topbar-pending"
            />
            <IconButton
              icon="filter"
              size="xs"
              label={t('draw.kind.qselect')}
              title={t('properties.topbar.quick_select_tip')}
              onClick={openQuickSelect}
            />
          </span>
          <p id="properties-topbar-pending" className="sr-only">
            {t('properties.topbar.pending_note')}
          </p>
        </div>
      ) : null}
      <div className="palette__body properties__body">
        {view.kind === 'empty' && !quick && currentProps ? (
          <>
            <section className="properties__group properties__current" aria-labelledby="properties-group-general">
              <h3 id="properties-group-general" className="properties__group-title">
                <button
                  type="button"
                  className="properties__group-toggle"
                  aria-expanded={currentGeneralOpen}
                  onClick={() => toggleSection('general')}
                >
                  <span
                    className="properties__group-label"
                    title={t('properties.group.general')}
                  >
                    {t('properties.group.general')}
                  </span>
                  <Icon
                    name={currentGeneralOpen ? 'chevronDown' : 'chevronRight'}
                    size={11}
                    className="properties__group-chevron"
                  />
                </button>
              </h3>
              {currentGeneralOpen ? (
                <>
                  <dl className="properties__rows">
                    {/* AutoCAD 2024 General order: Color, Layer, Linetype,
                        Linetype scale, Lineweight, Transparency. */}
                    {currentColorAci !== null ? (
                      <div className="properties__row is-editable">
                        <dt><span>{t('properties.row.color')}</span></dt>
                        <dd>
                          <ColorField
                            value={currentColorValue(currentColorAci)}
                            label={t('properties.row.color')}
                            symbols={['ByLayer', 'ByBlock']}
                            onPick={picked => {
                              const command = currentColorCommand(picked);
                              if (command !== null) void shell.submitCommand(command);
                            }}
                          >
                            <span className="properties__readonly">{currentColorLabel(t, currentColorAci)}</span>
                          </ColorField>
                        </dd>
                      </div>
                    ) : null}
                    <div className="properties__row is-editable">
                      <dt><label htmlFor="properties-current-layer">{t('properties.row.layer')}</label></dt>
                      <dd>
                        <select
                          id="properties-current-layer"
                          className="properties__select"
                          value={currentLayer}
                          title={currentLayer || undefined}
                          disabled={currentLayerOptions.length === 0 || layersState.busy}
                          onChange={event => {
                            const name = event.target.value;
                            if (name && name !== currentLayer) void layersStore.setActive(name);
                          }}
                        >
                          {currentLayerOptions.map(name => (
                            <option key={name} value={name}>{name}</option>
                          ))}
                        </select>
                      </dd>
                    </div>
                    {typeof currentLinetype === 'string' && currentLinetypeOptions.length > 0 ? (
                      <div className="properties__row is-editable">
                        <dt><label htmlFor="properties-current-linetype">{t('properties.row.linetype')}</label></dt>
                        <dd>
                          <select
                            id="properties-current-linetype"
                            className="properties__select"
                            value={currentLinetype}
                            title={currentLinetype}
                            onChange={event => {
                              const command = currentLinetypeCommand(event.target.value);
                              if (command !== null) void shell.submitCommand(command);
                            }}
                          >
                            {currentLinetypeOptions.map(option => (
                              <option key={option} value={option}>{option}</option>
                            ))}
                          </select>
                        </dd>
                      </div>
                    ) : null}
                    {hostLinetypeScaleText !== '' ? (
                      <div className="properties__row is-editable">
                        <dt><label htmlFor="properties-current-linetype-scale">{t('properties.row.linetype_scale')}</label></dt>
                        <dd>
                          <input
                            id="properties-current-linetype-scale"
                            className="properties__input"
                            type="text"
                            inputMode="decimal"
                            value={scaleValue}
                            title={scaleValue}
                            aria-invalid={scaleInvalid}
                            onChange={event => writeScaleDraft(event.target.value)}
                            onKeyDown={event => {
                              if (event.nativeEvent.isComposing || event.keyCode === 229) return;
                              if (event.key === 'Enter') {
                                event.preventDefault();
                                commitLinetypeScale();
                              } else if (event.key === 'Escape') {
                                event.preventDefault();
                                event.stopPropagation();
                                writeScaleDraft(null);
                              }
                            }}
                            onBlur={() => commitLinetypeScale()}
                          />
                          {scaleInvalid ? (
                            <p className="properties__row-error" role="alert">
                              {t('properties.current.linetype_scale_invalid')}
                            </p>
                          ) : null}
                        </dd>
                      </div>
                    ) : null}
                    {typeof currentLineweight === 'string' && currentLineweightOptions.length > 0 ? (
                      <div className="properties__row is-editable">
                        <dt><label htmlFor="properties-current-lineweight">{t('properties.row.lineweight')}</label></dt>
                        <dd>
                          <select
                            id="properties-current-lineweight"
                            className="properties__select"
                            value={currentLineweight}
                            title={currentLineweight}
                            onChange={event => {
                              const command = currentLineweightCommand(event.target.value);
                              if (command !== null) void shell.submitCommand(command);
                            }}
                          >
                            {currentLineweightOptions.map(option => (
                              <option key={option} value={option}>{option}</option>
                            ))}
                          </select>
                        </dd>
                      </div>
                    ) : null}
                    {typeof currentTransparency === 'string' && currentTransparencyOptions.length > 0 ? (
                      <div className="properties__row is-editable">
                        <dt><label htmlFor="properties-current-transparency">{t('properties.row.transparency')}</label></dt>
                        <dd>
                          <select
                            id="properties-current-transparency"
                            className="properties__select"
                            value={currentTransparency}
                            title={currentTransparency}
                            onChange={event => {
                              const command = currentTransparencyCommand(event.target.value);
                              if (command !== null) void shell.submitCommand(command);
                            }}
                          >
                            {currentTransparencyOptions.map(option => (
                              <option key={option} value={option}>{option}</option>
                            ))}
                          </select>
                        </dd>
                      </div>
                    ) : null}
                  </dl>
                  <p className="properties__hint properties__current-hint">{t('properties.current.hint')}</p>
                  {layersState.error?.kind === 'mutation' ? (
                    <p className="properties__row-error" role="alert" title={layersState.error.reason}>
                      {t('layers.write_failed')}
                    </p>
                  ) : null}
                </>
              ) : null}
            </section>
            <section
              className="properties__group properties__current properties__current-view"
              aria-labelledby="properties-group-view"
            >
              <h3 id="properties-group-view" className="properties__group-title">
                <button
                  type="button"
                  className="properties__group-toggle"
                  aria-expanded={currentViewOpen}
                  onClick={() => toggleSection('view')}
                >
                  <span
                    className="properties__group-label"
                    title={t('properties.group.view')}
                  >
                    {t('properties.group.view')}
                  </span>
                  <Icon
                    name={currentViewOpen ? 'chevronDown' : 'chevronRight'}
                    size={11}
                    className="properties__group-chevron"
                  />
                </button>
              </h3>
              {currentViewOpen ? (
                <>
                  <dl className="properties__rows">
                    {/* AutoCAD 2024 View order: Center X, Center Y, Center Z,
                        Height, Width — real host camera/viewport projections. */}
                    <div className="properties__row">
                      <dt><span>{t('properties.row.view_center_x')}</span></dt>
                      <dd>
                        <span className="properties__readonly">
                          {viewNumberText(viewExtent?.centerX)}
                        </span>
                      </dd>
                    </div>
                    <div className="properties__row">
                      <dt><span>{t('properties.row.view_center_y')}</span></dt>
                      <dd>
                        <span className="properties__readonly">
                          {viewNumberText(viewExtent?.centerY)}
                        </span>
                      </dd>
                    </div>
                    <div className="properties__row">
                      <dt><span>{t('properties.row.view_center_z')}</span></dt>
                      <dd>
                        <span className="properties__readonly">
                          {viewNumberText(viewExtent?.centerZ)}
                        </span>
                      </dd>
                    </div>
                    <div className="properties__row">
                      <dt><span>{t('properties.row.view_height')}</span></dt>
                      <dd>
                        <span className="properties__readonly">
                          {viewNumberText(viewExtent?.height)}
                        </span>
                      </dd>
                    </div>
                    <div className="properties__row">
                      <dt><span>{t('properties.row.view_width')}</span></dt>
                      <dd>
                        <span className="properties__readonly">
                          {viewNumberText(viewExtent?.width)}
                        </span>
                      </dd>
                    </div>
                  </dl>
                  <p className="properties__hint properties__current-hint">
                    {t('properties.current.view_hint')}
                  </p>
                </>
              ) : null}
            </section>
            <section
              className="properties__group properties__current properties__current-misc"
              aria-labelledby="properties-group-misc"
            >
              <h3 id="properties-group-misc" className="properties__group-title">
                <button
                  type="button"
                  className="properties__group-toggle"
                  aria-expanded={currentMiscOpen}
                  onClick={() => toggleSection('misc')}
                >
                  <span
                    className="properties__group-label"
                    title={t('properties.group.misc')}
                  >
                    {t('properties.group.misc')}
                  </span>
                  <Icon
                    name={currentMiscOpen ? 'chevronDown' : 'chevronRight'}
                    size={11}
                    className="properties__group-chevron"
                  />
                </button>
              </h3>
              {currentMiscOpen ? (
                <>
                  <dl className="properties__rows">
                    <div className="properties__row">
                      <dt><span>{t('properties.row.annotation_scale')}</span></dt>
                      <dd>
                        <span className="properties__readonly">
                          {activeScale?.name ?? t('properties.current.unknown')}
                        </span>
                      </dd>
                    </div>
                    <div className="properties__row">
                      <dt><span>{t('properties.row.ucs_icon')}</span></dt>
                      <dd>
                        <span className="properties__readonly">{currentUcsIconLabel(t, ucs)}</span>
                      </dd>
                    </div>
                    <div className="properties__row">
                      <dt><span>{t('properties.row.ucs_name')}</span></dt>
                      <dd>
                        <span className="properties__readonly">
                          {ucs?.name ?? t('properties.current.unknown')}
                        </span>
                      </dd>
                    </div>
                  </dl>
                  <p className="properties__hint properties__current-hint">{t('properties.current.misc_hint')}</p>
                </>
              ) : null}
            </section>
          </>
        ) : null}
        {view.kind !== 'empty' ? (
          <>
            {view.kind === 'multi' ? (
              <div className="properties__multi">
                {/* The context strip already names the count (AutoCAD's combo);
                    this band carries only the write-scope note below it. */}
                {view.mixedHelp ? <p className="properties__hint">{view.mixedHelp}</p> : null}
              </div>
            ) : null}

            <div className="properties__groups">
              {view.sections.map(section => {
                const open = !collapsed[section.group];
                return (
                  <section
                    key={section.group}
                    className="properties__group"
                    aria-labelledby={`properties-group-${section.group}`}
                  >
                    <h3 id={`properties-group-${section.group}`} className="properties__group-title">
                      {/* The whole strip is the disclosure: the reference
                          inspector draws a section as a labelled band, so the
                          band itself is the button (and the chevron is its
                          affordance). `aria-expanded` is the state. */}
                      <button
                        type="button"
                        className="properties__group-toggle"
                        aria-expanded={open}
                        onClick={() => toggleSection(section.group)}
                      >
                        <span className="properties__group-label" title={section.label}>{section.label}</span>
                        <Icon
                          name={open ? 'chevronDown' : 'chevronRight'}
                          size={11}
                          className="properties__group-chevron"
                        />
                      </button>
                    </h3>
                    {open ? (
                      <dl className="properties__rows">
                        {section.rows.map(row => {
                          const entry = edits[row.key] ?? EMPTY_ENTRY;
                          const message = rowMessage(row);
                          const editable = row.editor !== 'value';
                          return (
                            <div
                              key={row.key}
                              className={['properties__row', editable ? 'is-editable' : ''].filter(Boolean).join(' ')}
                            >
                              <dt title={row.label}>
                                {editable
                                  ? <label htmlFor={`properties-value-${row.key}`}>{row.label}</label>
                                  : <span>{row.label}</span>}
                              </dt>
                              <dd>
                                <RowEditor
                                  row={row}
                                  entry={entry}
                                  t={t}
                                  onChange={change}
                                  onCommit={commit}
                                  onCancel={cancel}
                                  onPick={choose}
                                />
                                {message ? (
                                  <p className="properties__row-error" role="alert" title={message.code}>
                                    {message.text}
                                  </p>
                                ) : null}
                              </dd>
                            </div>
                          );
                        })}
                      </dl>
                    ) : null}
                  </section>
                );
              })}
            </div>
            {quickFoldHint ? (
              <p className="properties__hint properties__quick-fold-hint">
                {t('quick_properties.collapsed_hint', { rows: quickRowLimit })}
              </p>
            ) : null}
            {/* The selected-object palette states the official properties this
                build does not model as one visible note under the sections,
                instead of drawing fabricated placeholder rows. */}
            {view.unmodelledNote ? (
              <p className="properties__hint properties__unmodelled-note">{view.unmodelledNote}</p>
            ) : null}
          </>
        ) : null}

        {/* Mounted in every state so a draft survives a selection change; it
            renders nothing unless the host reports editable text or a parked
            draft exists. */}
        <SelectionTextEditor />
      </div>
      {quick ? (
        <div className="properties__quick-extra">
          <Button
            variant="ghost"
            size="xs"
            title={t('quick_properties.open_full')}
            onClick={() => { onClose?.(); shell.runCommand('PROPERTIES'); }}
          >
            {t('quick_properties.open_full')}
          </Button>
        </div>
      ) : null}
    </section>
  );
}
