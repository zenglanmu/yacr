// The Concept Tags row, split out of `ConceptTagsPanel.tsx` so the panel keeps
// the shared state, the store read/write paths, the row keyboard and every
// form/colour handler while this module only draws one layer row from explicit
// props. It never touches the store, the shell or the command line.
import type { KeyboardEvent, RefObject } from 'react';
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import type { LayerRow } from '../../layers/layers.ts';
import type { ConceptTagLinetypeField } from './tags.ts';

interface TagsPanelRowProps {
  readonly layer: LayerRow;
  readonly current: string | null;
  readonly busy: boolean;
  readonly renameText: string | null;
  readonly linetype: ConceptTagLinetypeField;
  readonly colorEditing: boolean;
  readonly renameRef: RefObject<HTMLInputElement | null>;
  readonly swatchRef: (node: HTMLButtonElement | null) => void;
  readonly onToggleVisible: () => void;
  readonly onRenameText: (text: string) => void;
  readonly onRenameKeyDown: (event: KeyboardEvent<HTMLInputElement>) => void;
  readonly onNameDoubleClick: () => void;
  readonly onNameKeyDown: (event: KeyboardEvent<HTMLButtonElement>) => void;
  readonly onOpenColor: () => void;
  readonly onLinetypeChange: (value: string) => void;
  readonly onMakeCurrent: () => void;
  readonly onRename: () => void;
  readonly onDelete: () => void;
}

/** One tag row: eye, current marker, inline rename, swatch, Dashes and actions. */
export function TagsPanelRow({
  layer,
  current,
  busy,
  renameText,
  linetype,
  colorEditing,
  renameRef,
  swatchRef,
  onToggleVisible,
  onRenameText,
  onRenameKeyDown,
  onNameDoubleClick,
  onNameKeyDown,
  onOpenColor,
  onLinetypeChange,
  onMakeCurrent,
  onRename,
  onDelete,
}: TagsPanelRowProps) {
  const { t } = useI18n();
  return (
    <div
      className="concept-tags__row"
      role="row"
      aria-current={layer.name === current ? 'true' : undefined}
      data-editing={renameText !== null ? 'true' : undefined}
    >
      <div role="cell" className="concept-tags__cell concept-tags__cell--eye">
        <button
          type="button"
          className="concept-tags__eye"
          aria-pressed={layer.visible}
          aria-label={t('concept.tags.toggle', { name: layer.name })}
          title={layer.visible ? t('concept.tags.visible') : t('concept.tags.hidden')}
          disabled={busy}
          onClick={onToggleVisible}
        >
          <Icon name={layer.visible ? 'eye' : 'eyeOff'} size={14} />
        </button>
      </div>
      <div role="cell" className="concept-tags__cell concept-tags__cell--name">
        {layer.name === current ? (
          <span
            className="concept-tags__current"
            title={t('concept.tags.current_mark')}
            aria-label={t('concept.tags.current_mark')}
          >
            <Icon name="check" size={11} />
          </span>
        ) : null}
        {renameText !== null ? (
          <input
            ref={renameRef}
            className="concept-tags__rename"
            type="text"
            value={renameText}
            aria-label={t('concept.tags.rename', { name: layer.name })}
            readOnly={busy}
            onChange={event => { onRenameText(event.currentTarget.value); }}
            onKeyDown={onRenameKeyDown}
          />
        ) : (
          <button
            type="button"
            className="concept-tags__name"
            data-tag-name={layer.name}
            title={`${t('concept.tags.rename_hint', { name: layer.name })} · ${t('concept.tags.row_keys_hint')} · ${t('concept.tags.name_nav_hint')}`}
            aria-keyshortcuts="F2 Delete"
            disabled={busy}
            onDoubleClick={onNameDoubleClick}
            onKeyDown={onNameKeyDown}
          >
            {layer.name}
          </button>
        )}
        <button
          type="button"
          ref={swatchRef}
          className="concept-tags__swatch"
          data-empty={layer.color.rgb === '' ? 'true' : undefined}
          style={layer.color.rgb !== '' ? { background: layer.color.rgb } : undefined}
          aria-label={t('concept.tags.color_edit', { name: layer.name })}
          title={t('concept.tags.color_edit', { name: layer.name })}
          aria-expanded={colorEditing}
          aria-controls={colorEditing ? 'concept-tags-color-editor' : undefined}
          disabled={busy}
          onClick={onOpenColor}
        />
      </div>
      <div role="cell" className="concept-tags__cell concept-tags__cell--dashes">
        <select
          className="concept-tags__linetype"
          aria-label={t('concept.tags.linetype_label', { name: layer.name })}
          title={linetype.editable
            ? t('concept.tags.linetype_edit', { name: layer.name })
            : t('concept.tags.linetype_unavailable')}
          data-unavailable={linetype.editable ? undefined : 'true'}
          value={linetype.selected}
          disabled={busy || !linetype.editable}
          onChange={event => { onLinetypeChange(event.currentTarget.value); }}
        >
          {linetype.selected === '' ? (
            <option value="" disabled>
              {t('concept.tags.linetype_none')}
            </option>
          ) : null}
          {linetype.displayOnly ? (
            <option value={linetype.current} disabled>{linetype.current}</option>
          ) : null}
          {linetype.options.map(option => (
            <option key={option} value={option}>{option}</option>
          ))}
        </select>
      </div>
      <div role="cell" className="concept-tags__cell concept-tags__cell--actions">
        <button
          type="button"
          className="concept-tags__action"
          aria-label={t('concept.tags.make_current', { name: layer.name })}
          title={layer.name === current
            ? t('concept.tags.already_current', { name: layer.name })
            : t('concept.tags.make_current', { name: layer.name })}
          disabled={busy || layer.name === current}
          onClick={onMakeCurrent}
        >
          <Icon name="dot" size={12} />
        </button>
        <button
          type="button"
          className="concept-tags__action"
          aria-label={t('concept.tags.rename', { name: layer.name })}
          title={t('concept.tags.rename', { name: layer.name })}
          disabled={busy}
          onClick={onRename}
        >
          <Icon name="pencil" size={12} />
        </button>
        <button
          type="button"
          className="concept-tags__action"
          aria-label={t('concept.tags.delete', { name: layer.name })}
          title={t('concept.tags.delete', { name: layer.name })}
          disabled={busy}
          onClick={onDelete}
        >
          <Icon name="trash" size={12} />
        </button>
      </div>
    </div>
  );
}
