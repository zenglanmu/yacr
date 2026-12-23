// The custom-toolbar editor modal, split out of
// `ConceptToolbarsDialog.tsx`: the New/Rename/Edit Tools/Delete dialog with
// the name field, the tool picker, the ordered tool list and the error and
// action rows. The window keeps the editor state, refs, keyboard handler,
// validation, store writes and focus return; this view only renders the
// values and callbacks it is handed.
import type { KeyboardEvent, PointerEvent, RefObject } from 'react';
import { useI18n } from '../../context.ts';
import { itemLabel } from '../../ribbon/ribbon-model.ts';
import {
  CONCEPT_CUSTOM_TOOLBAR_TOOLS,
  customToolbarToolItem,
} from './custom-toolbars.ts';
import type { CustomToolbarToolMove } from './custom-toolbars.ts';

export type ToolbarsDialogEditorState =
  | { readonly mode: 'new'; readonly name: string; readonly tools: readonly string[] }
  | {
    readonly mode: 'tools';
    readonly id: string;
    readonly name: string;
    readonly tools: readonly string[];
  }
  | { readonly mode: 'rename'; readonly id: string; readonly name: string }
  | { readonly mode: 'delete'; readonly id: string; readonly name: string };

interface ToolbarsDialogEditorProps {
  readonly editor: ToolbarsDialogEditorState;
  readonly orderedTools: readonly string[];
  readonly errorText: string | null;
  readonly editorRef: RefObject<HTMLElement | null>;
  readonly inputRef: RefObject<HTMLInputElement | null>;
  readonly onCancel: () => void;
  readonly onSubmit: () => void;
  readonly onNameChange: (name: string) => void;
  readonly onNameKeyDown: (event: KeyboardEvent<HTMLInputElement>) => void;
  readonly onToggleTool: (id: string) => void;
  readonly onMoveTool: (id: string, direction: CustomToolbarToolMove) => void;
  readonly onLayerPointerDown: (event: PointerEvent<HTMLDivElement>) => void;
}

/** The custom-toolbar editor dialog opened from the Toolbars window */
export function ToolbarsDialogEditor({
  editor,
  orderedTools,
  errorText,
  editorRef,
  inputRef,
  onCancel,
  onSubmit,
  onNameChange,
  onNameKeyDown,
  onToggleTool,
  onMoveTool,
  onLayerPointerDown,
}: ToolbarsDialogEditorProps) {
  const { t } = useI18n();
  return (
    <div
      className="concept-toolbars__modal-layer"
      onPointerDown={onLayerPointerDown}
    >
      <section
        ref={editorRef}
        tabIndex={-1}
        className="concept-toolbars__modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="concept-toolbars-editor-title"
      >
        <h3 id="concept-toolbars-editor-title" className="concept-toolbars__modal-title">
          {editor.mode === 'new'
            ? t('concept.toolbars.new_title')
            : editor.mode === 'tools'
              ? t('concept.toolbars.edit_tools_title')
              : editor.mode === 'rename'
                ? t('concept.toolbars.rename_title')
                : t('concept.toolbars.delete_title')}
        </h3>

        {editor.mode === 'delete' ? (
          <p className="concept-toolbars__modal-text">
            {t('concept.toolbars.delete_message', { name: editor.name })}
          </p>
        ) : (
          <>
            {editor.mode === 'tools' ? null : (
              <label className="concept-toolbars__field">
                <span className="concept-toolbars__field-label">
                  {t('concept.toolbars.name_label')}
                </span>
                <input
                  ref={inputRef}
                  type="text"
                  className="concept-toolbars__input"
                  value={editor.name}
                  maxLength={64}
                  placeholder={t('concept.toolbars.name_placeholder')}
                  onChange={event => onNameChange(event.target.value)}
                  onKeyDown={onNameKeyDown}
                />
              </label>
            )}

            {editor.mode === 'new' || editor.mode === 'tools' ? (
              <>
                <fieldset className="concept-toolbars__tool-fieldset">
                  <legend>{t('concept.toolbars.tools_label')}</legend>
                  <p className="concept-toolbars__hint">{t('concept.toolbars.tools_hint')}</p>
                  <ul
                    className="concept-toolbars__tool-list"
                    aria-label={t('concept.toolbars.tools_label')}
                  >
                    {CONCEPT_CUSTOM_TOOLBAR_TOOLS.map(tool => (
                      <li key={tool.id}>
                        <label className="concept-toolbars__tool-option">
                          <input
                            type="checkbox"
                            checked={editor.tools.includes(tool.id)}
                            onChange={() => onToggleTool(tool.id)}
                          />
                          {itemLabel(t, tool.item)}
                        </label>
                      </li>
                    ))}
                  </ul>
                </fieldset>
                <fieldset className="concept-toolbars__tool-fieldset">
                  <legend>{t('concept.toolbars.order_label')}</legend>
                  <p className="concept-toolbars__hint">{t('concept.toolbars.order_hint')}</p>
                  {orderedTools.length === 0 ? (
                    <p className="concept-toolbars__hint">{t('concept.toolbars.order_empty')}</p>
                  ) : (
                    <ol
                      className="concept-toolbars__order-list"
                      aria-label={t('concept.toolbars.order_label')}
                    >
                      {orderedTools.map((id, index, list) => {
                        const item = customToolbarToolItem(id);
                        if (item === null) return null;
                        const label = itemLabel(t, item);
                        return (
                          <li key={id} className="concept-toolbars__order-row">
                            <span
                              className="concept-toolbars__order-name"
                              title={label}
                            >
                              {label}
                            </span>
                            <button
                              type="button"
                              className="concept-toolbars__order-button"
                              aria-label={`${t('concept.toolbars.move_up')} ${label}`}
                              title={t('concept.toolbars.move_up')}
                              disabled={index === 0}
                              onClick={() => onMoveTool(id, 'up')}
                            >
                              {t('concept.toolbars.move_up')}
                            </button>
                            <button
                              type="button"
                              className="concept-toolbars__order-button"
                              aria-label={`${t('concept.toolbars.move_down')} ${label}`}
                              title={t('concept.toolbars.move_down')}
                              disabled={index === list.length - 1}
                              onClick={() => onMoveTool(id, 'down')}
                            >
                              {t('concept.toolbars.move_down')}
                            </button>
                          </li>
                        );
                      })}
                    </ol>
                  )}
                </fieldset>
              </>
            ) : null}
          </>
        )}

        {errorText !== null ? (
          <p className="concept-toolbars__error" role="alert">
            {errorText}
          </p>
        ) : null}

        <div className="concept-toolbars__modal-actions">
          <button
            type="button"
            className="concept-toolbars__button"
            onClick={onCancel}
          >
            {t('concept.toolbars.cancel')}
          </button>
          <button
            type="button"
            className="concept-toolbars__button"
            onClick={onSubmit}
          >
            {editor.mode === 'new'
              ? t('concept.toolbars.create')
              : editor.mode === 'tools'
                ? t('concept.toolbars.save')
                : editor.mode === 'rename'
                  ? t('concept.toolbars.save')
                  : t('concept.toolbars.delete_confirm')}
          </button>
        </div>
      </section>
    </div>
  );
}
