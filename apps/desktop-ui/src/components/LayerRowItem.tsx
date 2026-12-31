// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// One layer row of the layers palette, split out of `LayersPalette.tsx` so that
// file stays under the code-file ceiling. The row is the table line: every
// AutoCAD-style column is a real cell (Status, Name, On, Freeze, Lock, Plot,
// Color, Linetype, Lineweight, Transparency) plus a trailing actions cell. The
// cells render in the palette's current column order (`columns`), each carrying
// its `data-column` (for width measurement) and `data-frozen` (for the frozen
// column band). Every control calls the palette's own handler, the row's
// name-derived marks come from `layer-attributes.ts`, and the details line is
// `LayerDetails`.
import React, { useEffect, useRef, useState } from 'react';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { ColorField } from './ColorChooser.tsx';
import { useI18n, useShell } from '../context.ts';
import type { ComposingKeyEvent } from './key-events.ts';
import { colorPayload, flagPayload, layerSwatch } from '../layers/layer-attributes.ts';
import type { LayerAttributeEditorKey } from '../layers/layer-attributes.ts';
import { rowClass } from '../layers/layer-palette.ts';
import type { LayerForm } from '../layers/layer-palette.ts';
import type { LayerRow } from '../layers/layers.ts';
import { deletableLayer } from '../layers/layer-labels.ts';
import { LAYER_COLOR_SYMBOLS } from '../color/color-value.ts';
import { LayerDetails } from './LayerDetails.tsx';
import type { LayerColumnKey } from '../layers/layer-columns.ts';
import { showLayerUsageEnabled } from '../layers/layer-settings.ts';
import { SelectLinetypeDialog } from './SelectLinetypeDialog.tsx';
import { LineweightDialog } from './LineweightDialog.tsx';
import { LayerTransparencyDialog } from './LayerTransparencyDialog.tsx';
import './layer-attribute-dialogs.css';

export interface LayerRowItemProps {
  readonly layer: LayerRow;
  readonly index: number;
  /** Visible modelled columns in the palette's current order. */
  readonly columns: readonly LayerColumnKey[];
  /** The frozen columns (the frozen column and every visible column to its left). */
  readonly frozenColumns: readonly LayerColumnKey[];
  /** The store's single-flight flag. */
  readonly busy: boolean;
  /** The one inline form (at most one), so this row knows if it owns it. */
  readonly form: LayerForm | null;
  /** The row whose details line is open, by name. */
  readonly detailsFor: string | null;
  /** Whether this row is part of the local multi-selection. */
  readonly selected: boolean;
  /** The open form's text (the rename field's value). */
  readonly draft: string;
  /** The panel's own refusal (a blank name), as a catalog key. */
  readonly draftError: string | null;
  readonly eyeRefs: React.RefObject<Array<HTMLButtonElement | null>>;
  readonly renameFieldRef: React.RefObject<HTMLInputElement | null>;
  readonly renameTriggers: React.RefObject<Map<string, HTMLButtonElement>>;
  readonly deleteTriggers: React.RefObject<Map<string, HTMLButtonElement>>;
  readonly detailsTriggers: React.RefObject<Map<string, HTMLButtonElement>>;
  readonly onCursor: (index: number) => void;
  readonly onCancelForm: () => void;
  readonly onFieldKeyDown: (event: ComposingKeyEvent<HTMLInputElement>, submit: () => void) => void;
  readonly onDraft: (value: string) => void;
  readonly onDraftError: (code: string | null) => void;
  readonly onToggleVisibility: (layer: LayerRow) => void;
  readonly onMakeCurrent: (layer: LayerRow) => void;
  readonly onToggleFlag: (layer: LayerRow, key: string, value: string) => void;
  readonly onPickColor: (layer: LayerRow, value: string) => void;
  readonly onToggleDetails: (layer: LayerRow) => void;
  readonly onCloseDetails: () => void;
  /** Open the row's right-click menu at a viewport point (CSS px). */
  readonly onOpenContextMenu: (layer: LayerRow, x: number, y: number) => void;
  /** A press on the row body (not one of its controls) updates the selection. */
  readonly onSelect: (layer: LayerRow, click: { readonly toggle?: boolean; readonly range?: boolean }) => void;
  readonly onOpenRename: (layer: LayerRow) => void;
  readonly onOpenDelete: (layer: LayerRow) => void;
  readonly onConfirmDelete: (layer: LayerRow, index: number) => void;
  readonly onSubmitRename: (layer: LayerRow) => void;
}

export function LayerRowItem({
  layer,
  index,
  columns,
  frozenColumns,
  busy,
  form,
  detailsFor,
  selected,
  draft,
  draftError,
  eyeRefs,
  renameFieldRef,
  renameTriggers,
  deleteTriggers,
  detailsTriggers,
  onCursor,
  onCancelForm,
  onFieldKeyDown,
  onDraft,
  onDraftError,
  onToggleVisibility,
  onMakeCurrent,
  onToggleFlag,
  onPickColor,
  onToggleDetails,
  onCloseDetails,
  onOpenContextMenu,
  onSelect,
  onOpenRename,
  onOpenDelete,
  onConfirmDelete,
  onSubmitRename,
}: LayerRowItemProps) {
  const { t } = useI18n();
  const shell = useShell();
  const showUsage = showLayerUsageEnabled(shell.status);
  const nameId = `layers-name-${index}`;
  // The row exists below the drawing's own flag: a hidden layer the
  // user forced on. Saying so is the difference between "I turned this
  // on" and "this layer is on in the drawing".
  const forcedOn = layer.visible && !layer.databaseVisible;
  const renaming = form?.kind === 'rename' && form.layer === layer.name;
  const confirming = form?.kind === 'delete' && form.layer === layer.name;
  const editing = renaming || confirming;
  const confirmHintId = `layers-delete-hint-${index}`;
  const colorHintId = `layers-color-hint-${index}`;
  // The drawing's own color when the host sent a usable one; the muted
  // name-derived marker otherwise (`layerSwatch` decides, and says which).
  const swatch = layerSwatch(layer);
  const detailsOpen = detailsFor === layer.name;
  const colorValue = layer.color.aci !== null ? `aci:${layer.color.aci}` : layer.color.rgb;
  const colorText = layer.color.aci !== null ? `aci:${layer.color.aci}` : layer.color.rgb;
  const frozen = new Set(frozenColumns);
  const frozenAttr = (key: LayerColumnKey) => (frozen.has(key) ? 'true' : undefined);
  const frozenEdgeAttr = (key: LayerColumnKey) => (
    frozenColumns.length > 0 && frozenColumns[frozenColumns.length - 1] === key ? 'true' : undefined
  );
  // The one attribute editor dialog this row has open (`null` when none). The
  // dialog writes through `onToggleFlag` (the palette's guarded
  // `writeProperty` → `store.setProperty` path); nothing is mirrored locally.
  const [attributeDialog, setAttributeDialog] = useState<LayerAttributeEditorKey | null>(null);
  const attrTriggers = useRef<Partial<Record<LayerAttributeEditorKey, HTMLButtonElement | null>>>({});
  const restoreAttrFocus = useRef<LayerAttributeEditorKey | null>(null);

  // Focus returns to the cell button that opened the dialog after the closing
  // commit (the trigger is still mounted; busy leaves it focusable).
  useEffect(() => {
    if (attributeDialog !== null) return;
    const kind = restoreAttrFocus.current;
    if (kind === null) return;
    restoreAttrFocus.current = null;
    attrTriggers.current[kind]?.focus?.();
  }, [attributeDialog]);

  const openAttributeDialog = (kind: LayerAttributeEditorKey) => {
    if (busy) return;
    restoreAttrFocus.current = kind;
    setAttributeDialog(kind);
  };

  const closeAttributeDialog = () => {
    restoreAttrFocus.current = attributeDialog;
    setAttributeDialog(null);
  };

  const commitAttribute = (key: LayerAttributeEditorKey, value: string) => {
    if (busy) return;
    restoreAttrFocus.current = key;
    setAttributeDialog(null);
    onToggleFlag(layer, key, value);
  };

  // One cell per modelled column; the palette decides their order and which
  // columns are shown, so the fixed JSX order is gone while every cell keeps
  // its existing class names and controls.
  const renderCell = (key: LayerColumnKey): React.ReactNode => {
    switch (key) {
      case 'status':
        return (
          /* Status: the current layer carries the green check; every other row keeps
             the same check as a real button so a press makes it the current layer. */
          <span
            className="layers__cell layers__cell--status"
            data-column="status"
            data-frozen={frozenAttr('status')}
            data-frozen-edge={frozenEdgeAttr('status')}
          >
            {layer.current ? (
              <span
                className="layers__status-icon"
                role="img"
                aria-label={t('layers.current')}
                title={t('layers.current')}
              >
                <Icon name="check" size={13} />
              </span>
            ) : (
              <button
                type="button"
                className="layers__status-button"
                aria-label={t('layers.set_current')}
                aria-describedby={nameId}
                aria-disabled={busy || undefined}
                title={t('layers.set_current')}
                onClick={() => onMakeCurrent(layer)}
              >
                <Icon name="check" size={13} />
              </button>
            )}
          </span>
        );

      case 'name':
        return (
          /* The name cell keeps the row's `nameId` whether it shows the name or the
             rename field, so every `aria-describedby` that points at it stays
             resolvable while the field is open. */
          renaming ? (
            <input
              id={nameId}
              ref={renameFieldRef}
              type="text"
              className="layers__rename"
              data-column="name"
              data-frozen={frozenAttr('name')}
              data-frozen-edge={frozenEdgeAttr('name')}
              value={draft}
              aria-label={t('layers.name_label')}
              aria-invalid={draftError ? true : undefined}
              autoComplete="off"
              spellCheck={false}
              onChange={event => { onDraft(event.target.value); onDraftError(null); }}
              onKeyDown={event => onFieldKeyDown(event, () => { void onSubmitRename(layer); })}
            />
          ) : (
            <span
              className="layers__name-cell"
              data-column="name"
              data-frozen={frozenAttr('name')}
              data-frozen-edge={frozenEdgeAttr('name')}
              onDoubleClick={() => onOpenRename(layer)}
            >
              <span className="layers__name" id={nameId} title={layer.name}>{layer.name}</span>
              {showUsage && !layer.used ? (
                <span
                  className="layers__chip is-empty"
                  role="img"
                  aria-label={t('layers.empty_layer')}
                  title={t('layers.empty_layer')}
                >
                  <Icon name="layers" size={11} />
                </span>
              ) : null}
              {layer.overridden ? (
                <span
                  className="layers__chip is-temp"
                  title={t('layers.override_count', { count: 1 })}
                >
                  {t('layers.overridden_marker')}
                </span>
              ) : null}
            </span>
          )
        );

      case 'visibility':
        return (
          /* On: temporarily unavailable, never `disabled`: a disabled button
             drops the keyboard focus it just had, which would break the
             roving cursor right after every toggle. */
          <button
            type="button"
            data-column="visibility"
            data-frozen={frozenAttr('visibility')}
            data-frozen-edge={frozenEdgeAttr('visibility')}
            ref={node => { eyeRefs.current[index] = node; }}
            className={['layers__eye', layer.visible ? '' : 'is-off'].filter(Boolean).join(' ')}
            aria-label={layer.visible ? t('layers.visibility_off') : t('layers.visibility_on')}
            aria-describedby={nameId}
            aria-disabled={busy || undefined}
            title={layer.visible ? t('layers.visibility_off') : t('layers.visibility_on')}
            onClick={() => onToggleVisibility(layer)}
          >
            <Icon name={layer.visible ? 'lightbulb' : 'lightbulbOff'} size={14} />
          </button>
        );

      case 'freeze':
        return (
          /* Freeze: toggles the stored `frozen` flag through the one write path;
             the hint says that today it hides through the same visibility path. */
          <button
            type="button"
            data-column="freeze"
            data-frozen={frozenAttr('freeze')}
            data-frozen-edge={frozenEdgeAttr('freeze')}
            className={['layers__flag', 'layers__flag--freeze', layer.frozen ? 'is-on' : 'is-off'].filter(Boolean).join(' ')}
            aria-label={layer.frozen ? t('layers.thaw') : t('layers.freeze')}
            aria-describedby={nameId}
            aria-disabled={busy || undefined}
            title={t('layers.frozen.hint')}
            onClick={() => onToggleFlag(layer, 'frozen', flagPayload(!layer.frozen))}
          >
            <Icon name={layer.frozen ? 'snowflake' : 'sun'} size={13} />
          </button>
        );

      case 'lock':
        return (
          /* Lock: stored only; the hint states exactly what the flag refuses. */
          <button
            type="button"
            data-column="lock"
            data-frozen={frozenAttr('lock')}
            data-frozen-edge={frozenEdgeAttr('lock')}
            className={['layers__flag', 'layers__flag--lock', layer.locked ? 'is-on' : 'is-off'].filter(Boolean).join(' ')}
            aria-label={layer.locked ? t('layers.unlock') : t('layers.lock')}
            aria-describedby={nameId}
            aria-disabled={busy || undefined}
            title={t('layers.locked.hint')}
            onClick={() => onToggleFlag(layer, 'locked', flagPayload(!layer.locked))}
          >
            <Icon name={layer.locked ? 'lock' : 'unlock'} size={13} />
          </button>
        );

      case 'plot':
        return (
          /* Plot: stored only; `aria-pressed` is the row's own state and the hint
             says plotting does not read the flag yet. */
          <button
            type="button"
            data-column="plot"
            data-frozen={frozenAttr('plot')}
            data-frozen-edge={frozenEdgeAttr('plot')}
            className={['layers__flag', 'layers__flag--plot', layer.plottable ? 'is-on' : 'is-off'].filter(Boolean).join(' ')}
            aria-label={layer.plottable ? t('layers.plottable') : t('layers.no_plot')}
            aria-pressed={layer.plottable}
            aria-describedby={nameId}
            aria-disabled={busy || undefined}
            title={layer.plottable ? t('layers.plottable.hint') : t('layers.no_plot.hint')}
            onClick={() => onToggleFlag(layer, 'plottable', flagPayload(!layer.plottable))}
          >
            <Icon name="printer" size={13} />
          </button>
        );

      case 'color':
        return (
          /* Color: the shared in-DOM chooser (`ColorChooser.tsx`) writes one layer
             property per pick and keeps the ACI identity (`aci:N`). The compact
             text beside the swatch is the host's own spelling, never a name guess. */
          <span
            data-column="color"
            data-frozen={frozenAttr('color')}
            data-frozen-edge={frozenEdgeAttr('color')}
            className={['layers__color', swatch.fromColor ? '' : 'is-tone'].filter(Boolean).join(' ')}
            title={swatch.fromColor
              ? t('layers.color.reported', { color: swatch.color })
              : t('layers.color.marker')}
          >
            <ColorField
              value={colorValue}
              label={t('layers.color')}
              symbols={LAYER_COLOR_SYMBOLS}
              custom={colorPayload}
              busy={busy}
              paint={swatch.color}
              onPick={value => onPickColor(layer, value)}
            >
              <span className="layers__color-text" title={t('layers.color')}>{colorText}</span>
            </ColorField>
          </span>
        );

      case 'linetype':
        return (
          /* The three stored attributes are real buttons that open their
             AutoCAD-style dialog; the cell text stays the host's verbatim
             projection, and the existing class/data attributes are kept. */
          <button
            type="button"
            className="layers__attr-cell layers__attr-cell--linetype layers__attr-button"
            data-column="linetype"
            data-frozen={frozenAttr('linetype')}
            data-frozen-edge={frozenEdgeAttr('linetype')}
            ref={node => { attrTriggers.current.linetype = node; }}
            title={layer.linetype || undefined}
            aria-label={t('layers.attribute_dialog.edit_linetype')}
            aria-describedby={nameId}
            aria-haspopup="dialog"
            aria-expanded={attributeDialog === 'linetype'}
            aria-disabled={busy || undefined}
            onClick={() => openAttributeDialog('linetype')}
          >
            {layer.linetype || '\u2014'}
          </button>
        );

      case 'lineweight':
        return (
          <button
            type="button"
            className="layers__attr-cell layers__attr-cell--lineweight layers__attr-button"
            data-column="lineweight"
            data-frozen={frozenAttr('lineweight')}
            data-frozen-edge={frozenEdgeAttr('lineweight')}
            ref={node => { attrTriggers.current.lineweight = node; }}
            title={layer.lineweight || undefined}
            aria-label={t('layers.attribute_dialog.edit_lineweight')}
            aria-describedby={nameId}
            aria-haspopup="dialog"
            aria-expanded={attributeDialog === 'lineweight'}
            aria-disabled={busy || undefined}
            onClick={() => openAttributeDialog('lineweight')}
          >
            {layer.lineweight || '\u2014'}
          </button>
        );

      case 'transparency':
        return (
          <button
            type="button"
            className="layers__attr-cell layers__attr-cell--transparency layers__attr-button"
            data-column="transparency"
            data-frozen={frozenAttr('transparency')}
            data-frozen-edge={frozenEdgeAttr('transparency')}
            ref={node => { attrTriggers.current.transparency = node; }}
            title={layer.transparency || undefined}
            aria-label={t('layers.attribute_dialog.edit_transparency')}
            aria-describedby={nameId}
            aria-haspopup="dialog"
            aria-expanded={attributeDialog === 'transparency'}
            aria-disabled={busy || undefined}
            onClick={() => openAttributeDialog('transparency')}
          >
            {layer.transparency || '\u2014'}
          </button>
        );

      default:
        return null;
    }
  };

  return (
    <li
      key={layer.name}
      className={[rowClass(layer, editing), selected ? 'is-selected' : ''].filter(Boolean).join(' ')}
      data-selected={selected ? 'true' : undefined}
      aria-current={layer.current ? 'true' : undefined}
      onFocus={() => onCursor(index)}
      // A press on the row body (name cell, blank cells) updates the local
      // multi-selection; presses on its own controls keep their job. Ctrl/Meta
      // toggles one row and Shift extends from the anchor. Double-clicking the
      // name still opens the rename field through the name cell's own handler.
      onClick={event => {
        if (!(event.target instanceof HTMLElement)) return;
        if (event.target.closest('button, input, select, textarea, a, label, .layers__details, .layers__confirm')) return;
        onSelect(layer, { toggle: event.ctrlKey || event.metaKey, range: event.shiftKey });
      }}
      // Right-click opens the row's shortcut menu at the pointer. An open rename
      // field keeps its native text menu, so the row does not steal that press.
      onContextMenu={event => {
        if (event.target instanceof HTMLElement && event.target.tagName === 'INPUT') return;
        event.preventDefault();
        onOpenContextMenu(layer, event.clientX, event.clientY);
      }}
      // Escape closes whatever this row has open. The rename field
      // stops its own Escape first, so a field never closes twice.
      // The keyboard context-menu key (or Shift+F10) opens the same menu near
      // the row's own box.
      onKeyDown={event => {
        // An IME composition owns its keys: the rename field's own handler
        // ignores a composing Enter/Escape, so the row must not treat the same
        // Escape as a form cancel (a composition cancel would close the field).
        if (event.nativeEvent.isComposing || event.keyCode === 229) return;
        if (event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10')) {
          if (event.target instanceof HTMLElement && event.target.tagName === 'INPUT') return;
          event.preventDefault();
          const rect = event.currentTarget.getBoundingClientRect();
          onOpenContextMenu(layer, rect.left + 12, rect.bottom);
          return;
        }
        if (event.key !== 'Escape' || event.defaultPrevented) return;
        if (editing) {
          event.preventDefault();
          event.stopPropagation();
          onCancelForm();
          return;
        }
        // The details line has its own Escape while focus is inside it; with
        // focus on the row's own controls the same press closes it here.
        if (detailsOpen) {
          event.preventDefault();
          event.stopPropagation();
          onCloseDetails();
        }
      }}
      // Blur cancels — a rename is never committed by looking away.
      // Focus moving *inside the row* (its own action buttons) is not
      // leaving the edit, so the pencil's toggle keeps working.
      onBlur={editing
        ? event => {
          if (event.currentTarget.contains(event.relatedTarget as Node | null)) return;
          onCancelForm();
        }
        : undefined}
    >
      {columns.map(key => <React.Fragment key={key}>{renderCell(key)}</React.Fragment>)}

      {/* Row actions. The space is reserved at all times, so the table columns
          never move; the buttons themselves are revealed on hover or on
          `:focus-within`, which is also how a keyboard reaches them. While the
          row is renaming the same two slots become the commit/cancel pair, so a
          pointer has a way to finish an edit without the keyboard (Enter
          commits, Escape cancels — both still work). The default layer offers
          no delete at all: the host would refuse it. */}
      <span className="layers__actions">
        <IconButton
          icon={detailsOpen ? 'chevronUp' : 'chevronDown'}
          size="xs"
          label={t('layers.attributes')}
          ref={node => {
            if (node) detailsTriggers.current.set(layer.name, node);
            else detailsTriggers.current.delete(layer.name);
          }}
          aria-describedby={nameId}
          aria-expanded={detailsOpen}
          aria-disabled={busy || undefined}
          onClick={() => onToggleDetails(layer)}
        />
        {renaming ? (
          <>
            <IconButton
              icon="check"
              size="xs"
              label={t('layers.rename')}
              aria-disabled={busy || undefined}
              onClick={() => { void onSubmitRename(layer); }}
            />
            <IconButton
              icon="close"
              size="xs"
              label={t('tool.cancel')}
              onClick={onCancelForm}
            />
          </>
        ) : (
          <>
            <IconButton
              icon="pencil"
              size="xs"
              label={t('layers.rename')}
              ref={node => {
                if (node) renameTriggers.current.set(layer.name, node);
                else renameTriggers.current.delete(layer.name);
              }}
              aria-describedby={nameId}
              aria-disabled={busy || undefined}
              onClick={() => onOpenRename(layer)}
            />
            {deletableLayer(layer.name) ? (
              <IconButton
                icon="trash"
                size="xs"
                label={t('layers.delete')}
                ref={node => {
                  if (node) deleteTriggers.current.set(layer.name, node);
                  else deleteTriggers.current.delete(layer.name);
                }}
                aria-describedby={nameId}
                aria-pressed={confirming}
                aria-disabled={busy || undefined}
                onClick={() => { if (confirming) onCancelForm(); else onOpenDelete(layer); }}
              />
            ) : null}
          </>
        )}
      </span>

      {forcedOn ? (
        <span className="layers__note">{t('layers.database_hidden')}</span>
      ) : null}

      {/* The row's second line, opened from the details chevron and rendered
          only while it is open. The panel itself is `LayerDetails` (color
          control, the four flags, the read-only attributes); it spans the row
          grid, so a row that is not open keeps its 24px height. */}
      {detailsOpen ? (
        <LayerDetails
          layer={layer}
          color={swatch.color}
          fromColor={swatch.fromColor}
          hintId={colorHintId}
          busy={busy}
          onPickColor={value => onPickColor(layer, value)}
          onToggleFlag={(key, value) => onToggleFlag(layer, key, value)}
          onClose={onCloseDetails}
        />
      ) : null}

      {/* The confirm step: one note plus Cancel/Delete. It spans the
          row's own grid, so the row keeps its identity and nothing above
          it moves. */}
      {confirming ? (
        <div className="layers__confirm">
          <p className="layers__confirm-text">{t('layers.delete_confirm', { name: layer.name })}</p>
          <p className="layers__note" id={confirmHintId}>{t('layers.delete_in_use_hint')}</p>
          <div className="layers__form-actions">
            <Button variant="ghost" size="xs" onClick={onCancelForm}>{t('tool.cancel')}</Button>
            <Button
              variant="ghost"
              size="xs"
              icon="trash"
              iconSize={13}
              className="layers__danger"
              aria-describedby={confirmHintId}
              aria-disabled={busy || undefined}
              onClick={() => { void onConfirmDelete(layer, index); }}
            >
              {t('layers.delete')}
            </Button>
          </div>
        </div>
      ) : null}

      {/* The three attribute editor dialogs, portalled to `document.body` by
          their own components. Only the one opened from this row's cell is
          mounted; its callback writes the key through the palette's guarded
          property path and the store read-back stays the authority. */}
      {attributeDialog === 'linetype' ? (
        <SelectLinetypeDialog
          layerName={layer.name}
          current={layer.linetype}
          busy={busy}
          onCommit={value => commitAttribute('linetype', value)}
          onClose={closeAttributeDialog}
        />
      ) : null}
      {attributeDialog === 'lineweight' ? (
        <LineweightDialog
          layerName={layer.name}
          current={layer.lineweight}
          busy={busy}
          onCommit={value => commitAttribute('lineweight', value)}
          onClose={closeAttributeDialog}
        />
      ) : null}
      {attributeDialog === 'transparency' ? (
        <LayerTransparencyDialog
          layerName={layer.name}
          current={layer.transparency}
          busy={busy}
          onCommit={value => commitAttribute('transparency', value)}
          onClose={closeAttributeDialog}
        />
      ) : null}
    </li>
  );
}
