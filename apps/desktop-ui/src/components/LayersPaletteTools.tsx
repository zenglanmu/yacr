// The layers palette's head and tools strip, split out of `LayersPalette.tsx` so
// that file stays under the code-file ceiling: the close button, the
// AutoCAD-style toolbar (New Layer + Restore), the search field and the two
// inline strips (create, restore). The palette keeps the state; this module is
// the chrome for it.
import React from 'react';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import type { ComposingKeyEvent } from './key-events.ts';
import { nextFocusIndex } from '../layers/layers.ts';
import { NEW_LAYER_HINT_ID } from '../layers/layer-palette.ts';
import type { LayerForm } from '../layers/layer-palette.ts';
import { LayerSettingsDialog } from './LayerSettingsDialog.tsx';

export interface LayersPaletteToolsProps {
  /** Whether the host has answered a layer table a create could be written into. */
  readonly canCreate: boolean;
  readonly form: LayerForm | null;
  readonly busy: boolean;
  readonly query: string;
  readonly rowCount: number;
  /** The host's current layer name, or `null` before the first read. */
  readonly currentLayer: string | null;
  readonly searchRef: React.RefObject<HTMLInputElement | null>;
  readonly newTriggerRef: React.RefObject<HTMLButtonElement | null>;
  readonly newFieldRef: React.RefObject<HTMLInputElement | null>;
  readonly draft: string;
  readonly draftError: string | null;
  /** The host's temporary-override count (Restore appears only above zero). */
  readonly overridden: number;
  /** Whether the Layer States Manager dialog is open (the trigger's expanded state). */
  readonly statesOpen: boolean;
  readonly statesTriggerRef: React.RefObject<HTMLButtonElement | null>;
  readonly onOpenStates: () => void;
  /** Re-read the host layer table and status (AutoCAD's Refresh button). */
  readonly onRefresh: () => void;
  /** Whether the left-hand Filters pane is open (AutoCAD's collapsible filter list). */
  readonly filtersOpen: boolean;
  readonly onToggleFilters: () => void;
  readonly onQuery: (value: string) => void;
  readonly onClearSearch: () => void;
  readonly onFocusRow: (index: number) => void;
  readonly onDraft: (value: string) => void;
  readonly onDraftError: (code: string | null) => void;
  readonly onFieldKeyDown: (event: ComposingKeyEvent<HTMLInputElement>, submit: () => void) => void;
  readonly onCreate: () => void;
  readonly onCancelForm: () => void;
  readonly onRestore: () => void;
}

export function LayersPaletteTools({
  canCreate,
  form,
  busy,
  query,
  rowCount,
  currentLayer,
  searchRef,
  newTriggerRef,
  newFieldRef,
  draft,
  draftError,
  overridden,
  statesOpen,
  statesTriggerRef,
  onOpenStates,
  onRefresh,
  filtersOpen,
  onToggleFilters,
  onQuery,
  onClearSearch,
  onFocusRow,
  onDraft,
  onDraftError,
  onFieldKeyDown,
  onCreate,
  onCancelForm,
  onRestore,
}: LayersPaletteToolsProps) {
  const { t } = useI18n();
  const shell = useShell();
  const [settingsOpen, setSettingsOpen] = React.useState(false);
  const settingsTriggerRef = React.useRef<HTMLButtonElement | null>(null);
  return (
    <>
      <header className="palette__head">
        <h2><Icon name="layers" size={15} />{t('layers.manager_title')}</h2>
        <span className="layers__head-actions">
          <IconButton
            icon="close"
            size="xs"
            label={t('layers.close')}
            onClick={() => shell.runCommand('LAYERCLOSE')}
          />
        </span>
      </header>

      <div className="layers__tools">
        <div className="layers__current-line">
          <span className="layers__current-label">{t('layers.current_layer')}</span>
          <span className="layers__current-name" data-testid="layers-current-layer" title={currentLayer ?? undefined}>
            {currentLayer ?? '\u2014'}
          </span>
        </div>
        {/* AutoCAD-style toolbar strip: the real actions (New Layer, Layer
            States, and Restore only while a temporary override exists) on the
            left, the local state filter + Invert filter checkbox and search on
            the right. No filter-tree pane is drawn because this build has no
            named filter tree behind it. */}
        <div className="layers__toolbar">
          <div className="layers__toolbar-left">
            <IconButton
              icon="filter"
              size="xs"
              iconSize={14}
              label={t('layers.filters.toggle')}
              title={t('layers.filters.toggle')}
              className="layers__filters-toggle"
              pressed={filtersOpen}
              onClick={onToggleFilters}
            />

            {canCreate || form?.kind === 'create' ? (
              <button
                type="button"
                ref={newTriggerRef}
                className={['layers__tool', form?.kind === 'create' ? 'is-on' : ''].filter(Boolean).join(' ')}
                aria-label={t('layers.new')}
                title={t('layers.new')}
                aria-expanded={form?.kind === 'create' || undefined}
                onClick={() => { if (form?.kind === 'create') onCancelForm(); else onCreate(); }}
              >
                <Icon name="plus" size={14} />
                <span className="layers__tool-label">{t('layers.new')}</span>
              </button>
            ) : null}

            {canCreate || statesOpen ? (
              <button
                type="button"
                ref={statesTriggerRef}
                className={['layers__tool', 'layers__states-trigger', statesOpen ? 'is-on' : ''].filter(Boolean).join(' ')}
                aria-label={t('layers.states.manager')}
                title={t('layers.states.manager')}
                aria-haspopup="dialog"
                aria-expanded={statesOpen}
                onClick={onOpenStates}
              >
                <Icon name="layers" size={14} />
                <span className="layers__tool-label">{t('layers.states.manager')}</span>
              </button>
            ) : null}

            <IconButton
              icon="refresh"
              size="xs"
              iconSize={14}
              label={t('layers.refresh')}
              title={t('layers.refresh_hint')}
              className="layers__refresh"
              disabled={busy}
              onClick={onRefresh}
            />

            {/* AutoCAD 2024's Settings gear: opens the Layer Settings dialog.
                That dialog's controls are all disabled placeholders (the host
                has no settings model), so the trigger only opens a read-only
                reference dialog and never writes anything. */}
            <IconButton
              ref={settingsTriggerRef}
              icon="settings"
              size="xs"
              iconSize={14}
              label={t('layers.settings.button')}
              title={t('layers.settings.button_hint')}
              className="layers__settings-trigger"
              aria-haspopup="dialog"
              aria-expanded={settingsOpen}
              onClick={() => setSettingsOpen(true)}
            />

            {/* Restore exists only to clear temporary overrides, so it appears
                exactly while there is one to clear — together with the host's
                own count. */}
            {overridden > 0 ? (
              <div className="layers__override">
                <Button
                  variant="ghost"
                  size="xs"
                  icon="undo"
                  iconSize={13}
                  disabled={busy}
                  title={t('layers.restore')}
                  onClick={onRestore}
                >
                  {t('layers.restore')}
                </Button>
                <span className="layers__override-count">
                  {t('layers.override_count', { count: overridden })}
                </span>
              </div>
            ) : null}
          </div>

          <div className="layers__search">
            <Icon name="search" size={13} />
            <input
              ref={searchRef}
              type="text"
              className="layers__search-input"
              value={query}
              placeholder={t('layers.search_placeholder')}
              aria-label={t('layers.search_placeholder')}
              title={t('layers.search_hint')}
              autoComplete="off"
              spellCheck={false}
              onChange={event => onQuery(event.target.value)}
              // Handing the keyboard to the list from the field: one ArrowDown
              // lands on the first row, so search → flip a layer needs no Tab.
              onKeyDown={event => {
                if (event.key !== 'ArrowDown' || rowCount === 0) return;
                event.preventDefault();
                onFocusRow(nextFocusIndex(-1, 1, rowCount));
              }}
            />
            {query ? (
              <IconButton icon="close" size="xs" label={t('layers.clear_search')} onClick={onClearSearch} />
            ) : null}
          </div>
        </div>

        {/* Create: one field, its rules, then submit/cancel. Nothing here widens
            the window — the field takes the strip's own width. */}
        {form?.kind === 'create' ? (
          <div className="layers__new">
            <label className="layers__field">
              <span className="layers__field-label">{t('layers.name_label')}</span>
              <input
                ref={newFieldRef}
                type="text"
                className="layers__field-input"
                value={draft}
                aria-describedby={NEW_LAYER_HINT_ID}
                aria-invalid={draftError ? true : undefined}
                autoComplete="off"
                spellCheck={false}
                onChange={event => { onDraft(event.target.value); onDraftError(null); }}
                onKeyDown={event => onFieldKeyDown(event, () => { void onCreate(); })}
              />
            </label>
            <p className="layers__hint" id={NEW_LAYER_HINT_ID}>{t('layers.new_hint')}</p>
            <div className="layers__form-actions">
              <Button variant="ghost" size="xs" onClick={onCancelForm}>{t('tool.cancel')}</Button>
              <Button
                variant="ghost"
                size="xs"
                icon="plus"
                iconSize={13}
                aria-disabled={busy || undefined}
                onClick={onCreate}
              >
                {t('layers.new')}
              </Button>
            </div>
          </div>
        ) : null}
      </div>

      {settingsOpen ? (
        <LayerSettingsDialog
          onClose={() => {
            setSettingsOpen(false);
            settingsTriggerRef.current?.focus?.({ preventScroll: true });
          }}
        />
      ) : null}
    </>
  );
}
