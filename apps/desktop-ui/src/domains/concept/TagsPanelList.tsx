// The Concept Tags list, colour editor and delete-confirmation views, split out
// of `ConceptTagsPanel.tsx`. The panel keeps the store, the shared state, every
// write, the focus return and the row keyboard; this module only draws the
// table, the filtered rows, the colour editor and the confirmation bar from
// explicit props and forwards each callback.
import type { KeyboardEvent, RefObject } from 'react';
import { useI18n } from '../../context.ts';
import type { LayerRow } from '../../layers/layers.ts';
import { conceptTagLinetypeField } from './tags.ts';
import type {
  ConceptTagColorDraft,
  ConceptTagColorPlan,
  ConceptTagLinetypeField,
  ConceptTagRenameDraft,
  ConceptTagsEmpty,
} from './tags.ts';
import { TagsColorEditor } from './TagsColorEditor.tsx';
import { TagsPanelTableHead } from './TagsPanelHeader.tsx';
import { TagsPanelEmptyStates } from './TagsPanelNotice.tsx';
import { TagsPanelRow } from './TagsPanelRow.tsx';

interface TagsPanelListProps {
  readonly rows: readonly LayerRow[];
  readonly current: string | null;
  readonly busy: boolean;
  readonly rename: ConceptTagRenameDraft | null;
  readonly linetypeOptions: readonly string[] | undefined;
  readonly colorLayer: string | null;
  readonly colorDraft: ConceptTagColorDraft | null;
  readonly colorPicker: string;
  readonly colorPlan: ConceptTagColorPlan | null;
  readonly colorField: RefObject<HTMLInputElement | null>;
  readonly renameField: RefObject<HTMLInputElement | null>;
  readonly empty: ConceptTagsEmpty;
  readonly noMatches: boolean;
  readonly trimmedQuery: string;
  readonly removing: string | null;
  readonly onSwatchRef: (layer: string, node: HTMLButtonElement | null) => void;
  readonly onToggleVisible: (layer: LayerRow) => void;
  readonly onRenameText: (text: string) => void;
  readonly onRenameKeyDown: (event: KeyboardEvent<HTMLInputElement>) => void;
  readonly onNameDoubleClick: (layer: LayerRow) => void;
  readonly onNameKeyDown: (layer: LayerRow, event: KeyboardEvent<HTMLButtonElement>) => void;
  readonly onOpenColor: (layer: LayerRow) => void;
  readonly onLinetypeChange: (layer: LayerRow, linetype: ConceptTagLinetypeField, value: string) => void;
  readonly onMakeCurrent: (layer: LayerRow) => void;
  readonly onRename: (layer: LayerRow) => void;
  readonly onDelete: (layer: LayerRow) => void;
  readonly onPickHex: (value: string) => void;
  readonly onHexText: (value: string) => void;
  readonly onAciText: (value: string) => void;
  readonly onFieldKeyDown: (event: KeyboardEvent<HTMLInputElement>) => void;
  readonly onApply: () => void;
  readonly onCancel: () => void;
  readonly onGroupKeyDown: (event: KeyboardEvent<HTMLDivElement>) => void;
  readonly onConfirmRemove: () => void;
  readonly onCancelRemove: () => void;
}

/** The Tags table, filtered rows, colour editor and delete confirmation. */
export function TagsPanelList({
  rows,
  current,
  busy,
  rename,
  linetypeOptions,
  colorLayer,
  colorDraft,
  colorPicker,
  colorPlan,
  colorField,
  renameField,
  empty,
  noMatches,
  trimmedQuery,
  removing,
  onSwatchRef,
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
  onPickHex,
  onHexText,
  onAciText,
  onFieldKeyDown,
  onApply,
  onCancel,
  onGroupKeyDown,
  onConfirmRemove,
  onCancelRemove,
}: TagsPanelListProps) {
  const { t } = useI18n();
  return (
    <>
      <div className="concept-tags__list">
        <div className="concept-tags__table" role="table" aria-label={t('concept.tags.list')}>
          <TagsPanelTableHead />
          {rows.map(layer => {
            const renameDraft = rename !== null && rename.layer === layer.name
              ? rename
              : null;
            const linetype = conceptTagLinetypeField(linetypeOptions, layer.linetype);
            return (
              <TagsPanelRow
                key={layer.name}
                layer={layer}
                current={current}
                busy={busy}
                renameText={renameDraft === null ? null : renameDraft.text}
                linetype={linetype}
                colorEditing={colorLayer === layer.name}
                renameRef={renameField}
                swatchRef={node => { onSwatchRef(layer.name, node); }}
                onToggleVisible={() => { onToggleVisible(layer); }}
                onRenameText={onRenameText}
                onRenameKeyDown={onRenameKeyDown}
                onNameDoubleClick={() => {
                  onNameDoubleClick(layer);
                }}
                onNameKeyDown={event => onNameKeyDown(layer, event)}
                onOpenColor={() => onOpenColor(layer)}
                onLinetypeChange={value => { onLinetypeChange(layer, linetype, value); }}
                onMakeCurrent={() => onMakeCurrent(layer)}
                onRename={() => {
                  onRename(layer);
                }}
                onDelete={() => {
                  onDelete(layer);
                }}
              />
            );
          })}
        </div>
        <TagsPanelEmptyStates empty={empty} noMatches={noMatches} trimmedQuery={trimmedQuery} />
      </div>
      {colorDraft !== null ? (
        <TagsColorEditor
          draft={colorDraft}
          pickerValue={colorPicker}
          plan={colorPlan}
          busy={busy}
          fieldRef={colorField}
          onPickHex={value => { onPickHex(value); }}
          onHexText={value => { onHexText(value); }}
          onAciText={value => { onAciText(value); }}
          onFieldKeyDown={onFieldKeyDown}
          onApply={onApply}
          onCancel={onCancel}
          onGroupKeyDown={onGroupKeyDown}
        />
      ) : null}
      {removing !== null ? (
        <div
          className="concept-tags__confirm"
          role="group"
          aria-label={t('concept.tags.delete_confirm', { name: removing })}
        >
          <span className="concept-tags__confirm-text">{t('concept.tags.delete_confirm', { name: removing })}</span>
          <button
            type="button"
            className="concept-tags__confirm-yes"
            disabled={busy}
            onClick={onConfirmRemove}
          >
            {t('concept.tags.delete_yes')}
          </button>
          <button
            type="button"
            className="concept-tags__confirm-no"
            disabled={busy}
            onClick={onCancelRemove}
          >
            {t('concept.tags.delete_no')}
          </button>
        </div>
      ) : null}
    </>
  );
}
