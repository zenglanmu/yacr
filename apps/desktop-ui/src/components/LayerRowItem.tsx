// One layer row of the layers palette, split out of `LayersPalette.tsx` so that
// file stays under the code-file ceiling. The row is markup: every control calls
// the palette's own handler, the row's name-derived marks come from
// `layer-attributes.ts`, and the details line is `LayerDetails`.
import React from 'react';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import type { ComposingKeyEvent } from './key-events.ts';
import { EMPTY_MARK_SUMMARY, layerMarkSummary, layerSwatch } from '../layers/layer-attributes.ts';
import { rowClass } from '../layers/layer-palette.ts';
import type { LayerForm } from '../layers/layer-palette.ts';
import type { LayerRow } from '../layers/layers.ts';
import { deletableLayer } from '../layers/layer-labels.ts';
import { LayerDetails } from './LayerDetails.tsx';

export interface LayerRowItemProps {
  readonly layer: LayerRow;
  readonly index: number;
  /** The store's single-flight flag. */
  readonly busy: boolean;
  /** The one inline form (at most one), so this row knows if it owns it. */
  readonly form: LayerForm | null;
  /** The row whose details line is open, by name. */
  readonly detailsFor: string | null;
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
  readonly onOpenDetails: (layer: LayerRow) => void;
  readonly onCloseDetails: () => void;
  readonly onOpenRename: (layer: LayerRow) => void;
  readonly onOpenDelete: (layer: LayerRow) => void;
  readonly onConfirmDelete: (layer: LayerRow, index: number) => void;
  readonly onSubmitRename: (layer: LayerRow) => void;
}

export function LayerRowItem({
  layer,
  index,
  busy,
  form,
  detailsFor,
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
  onOpenDetails,
  onCloseDetails,
  onOpenRename,
  onOpenDelete,
  onConfirmDelete,
  onSubmitRename,
}: LayerRowItemProps) {
  const { t } = useI18n();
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
  // While the details line is open it already shows all four flags as
  // engaged-state toggles, so the resting marks would only repeat them.
  const summary = detailsOpen ? EMPTY_MARK_SUMMARY : layerMarkSummary(layer);
  return (
    <li
      key={layer.name}
      className={rowClass(layer, editing)}
      aria-current={layer.current ? 'true' : undefined}
      onFocus={() => onCursor(index)}
      // Escape closes whatever this row has open. The rename field
      // stops its own Escape first, so a field never closes twice.
      onKeyDown={event => {
        if (!editing || event.key !== 'Escape' || event.defaultPrevented) return;
        event.preventDefault();
        event.stopPropagation();
        onCancelForm();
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
      {/* Temporarily unavailable, never `disabled`: a disabled button
          drops the keyboard focus it just had, which would break the
          roving cursor right after every toggle. */}
      <button
        type="button"
        ref={node => { eyeRefs.current[index] = node; }}
        className={['layers__eye', layer.visible ? '' : 'is-off'].filter(Boolean).join(' ')}
        aria-label={layer.visible ? t('layers.visibility_off') : t('layers.visibility_on')}
        aria-describedby={nameId}
        aria-disabled={busy || undefined}
        title={layer.visible ? t('layers.visibility_off') : t('layers.visibility_on')}
        onClick={() => onToggleVisibility(layer)}
      >
        <Icon name={layer.visible ? 'eye' : 'eyeOff'} size={14} />
      </button>
      {/* The dot is a control now: it opens the row's details line,
          whose first control is the color picker. Its name is the
          honest state — the drawing's own color when the host sent
          one, "not reported, this is a name marker" otherwise — so a
          hash-colored fallback is never announced as the layer color. */}
      <button
        type="button"
        className={['layers__swatch', swatch.fromColor ? '' : 'is-tone'].filter(Boolean).join(' ')}
        style={{ backgroundColor: swatch.color }}
        aria-label={swatch.fromColor
          ? t('layers.color.reported', { color: swatch.color })
          : t('layers.color.marker')}
        aria-describedby={nameId}
        aria-expanded={detailsOpen}
        aria-disabled={busy || undefined}
        title={t('layers.color')}
        onClick={() => onToggleDetails(layer)}
      />
      {/* The name cell keeps the row's `nameId` whether it shows the
          name or the rename field, so every `aria-describedby` that
          points at it stays resolvable while the field is open. */}
      {renaming ? (
        <input
          id={nameId}
          ref={renameFieldRef}
          type="text"
          className="layers__rename"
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
          className="layers__name"
          id={nameId}
          title={layer.name}
          // The pointer shortcut for the explicit pencil next to it.
          onDoubleClick={() => onOpenRename(layer)}
        >
          {layer.name}
        </span>
      )}
      <span className="layers__marks">
        {layer.current ? (
          <span className="layers__chip is-current">{t('layers.current')}</span>
        ) : (
          <IconButton
            icon="check"
            size="xs"
            label={t('layers.set_current')}
            aria-describedby={nameId}
            aria-disabled={busy || undefined}
            onClick={() => onMakeCurrent(layer)}
          />
        )}
        {layer.overridden ? (
          <span className="layers__chip is-temp">{t('layers.overridden_marker')}</span>
        ) : null}
        {/* The states that are not the default: the chip is the row's own
            flag (never a guess) and a press clears exactly that state —
            the one direction the mark already promises. The other
            direction is a press in the details line below. A row that
            holds more states than fit spells out two and counts the rest
            (`layerMarkSummary`), so the row stays one line and no state
            is dropped silently. */}
        {summary.marks.map(mark => (
          <button
            key={mark.key}
            type="button"
            className="layers__chip layers__chip--action"
            aria-pressed={true}
            aria-describedby={nameId}
            aria-disabled={busy || undefined}
            title={t(mark.hintKey)}
            onClick={() => onToggleFlag(layer, mark.key, mark.next)}
          >
            {t(mark.labelKey)}
          </button>
        ))}
        {summary.hidden > 0 ? (
          <button
            type="button"
            className="layers__chip layers__chip--action"
            aria-describedby={nameId}
            aria-disabled={busy || undefined}
            title={t('layers.marks_more.hint')}
            onClick={() => onOpenDetails(layer)}
          >
            {t('layers.marks_more', { count: summary.hidden })}
          </button>
        ) : null}
        {/* The details line's own trigger. It is always visible (unlike
            the row actions, which are hover/focus-revealed) because the
            flags, the color and the read-only attributes are the reason
            this palette carries attributes at all. */}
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
        {/* Row actions. The space is reserved at all times, so the row
            grid never moves; the buttons themselves are revealed on
            hover or on `:focus-within`, which is also how a keyboard
            reaches them. While the row is renaming the same two slots
            become the commit/cancel pair, so a pointer has a way to
            finish an edit without the keyboard (Enter commits, Escape
            cancels — both still work). The default layer offers no
            delete at all: the host would refuse it. */}
        <span className="layers__actions">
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
      </span>
      {forcedOn ? (
        <span className="layers__note">{t('layers.database_hidden')}</span>
      ) : null}
      {/* The row's second line, opened from the dot, the chevron or the
          "more states" count and rendered only while it is open. The
          panel itself is `LayerDetails` (color control, the four flags,
          the read-only attributes); it reuses the row's existing
          second-line slot, so a row that is not open keeps its 24px
          height. */}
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
          row's own grid, so the row keeps its identity (chips
          included) and nothing above it moves. */}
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
    </li>
  );
}
