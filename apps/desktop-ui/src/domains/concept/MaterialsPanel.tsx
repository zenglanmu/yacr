// The concept profile's Materials tray body.
//
// The Select tab draws the selected material's real colour, transparency and
// CSS-rendered cube preview, a 5-column thumbnail grid and a real source filter
// (document rows, the frozen built-in palette, or the de-duplicated merge). A
// tile click still dispatches the ordinary `PAINT <name>` command for the
// current selection; the Edit tab groups the real name/colour/opacity/texture
// fields and their `MATERIAL ...` commands, with the official fields that have
// no document value rendered as disabled rows. No values are fabricated and the
// thumbnail preview mode is chrome-local and remembered per browser profile
// (never document state), shared by the Select grid and the Edit preview.
// The Select grid moves focus with the arrow keys, Home and End in its real
// column count; Enter and Space stay the tile button's native activation.
// The preview box lives in `MaterialsPreview.tsx`, the Select toolbar/grid in
// `MaterialsGallery.tsx` and the Edit form in `MaterialsPanelEdit.tsx`; this
// module keeps every shared state owner, handler, tile ref, the mode menu and
// the command dispatch.
import React, { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { openMaterialsBrowser } from '../../chrome/surfaces.ts';
import {
  BUILTIN_MATERIALS,
  materialDeleteCommand,
  materialEditCommands,
  paintCommand,
  readMaterials,
} from './materials.ts';
import type { DocumentMaterial, MaterialDraft, MaterialsAnswer } from './materials.ts';
import {
  MATERIAL_THUMBNAIL_MODES,
  isMaterialGridKey,
  materialCubeFaces,
  materialGridColumnCount,
  materialGridFocus,
  materialOpacityPercent,
  materialPanelCopyCommand,
  materialPanelEntries,
  materialPanelNewCommand,
  materialTextureKeyValid,
  materialThumbnailModeLabelKey,
  materialThumbnailModeSnapshot,
  materialThumbnailShape,
  materialTransparencyFromOpacity,
  setMaterialThumbnailMode,
  subscribeMaterialThumbnailMode,
} from './materials-panel.ts';
import type {
  MaterialPaletteSource,
  MaterialPanelEntry,
} from './materials-panel.ts';
import { MaterialsGallery } from './MaterialsGallery.tsx';
import { MaterialsPanelEdit } from './MaterialsPanelEdit.tsx';
import { MaterialsPreview } from './MaterialsPreview.tsx';
import './concept-materials.css';

/** One materials read's state; the last good answer survives a failed refresh. */
type MaterialsState =
  | { readonly phase: 'ready'; readonly answer: MaterialsAnswer | null; readonly reason: '' }
  | { readonly phase: 'loading'; readonly answer: MaterialsAnswer | null; readonly reason: '' }
  | { readonly phase: 'error'; readonly answer: MaterialsAnswer | null; readonly reason: string };

interface MenuAnchor {
  readonly x: number;
  readonly y: number;
}

const NO_DOCUMENT_MATERIALS: readonly DocumentMaterial[] = Object.freeze([]);

function clampedMenuPosition(anchor: MenuAnchor): { readonly left: number; readonly top: number } {
  const width = typeof window === 'undefined' ? 320 : window.innerWidth;
  const height = typeof window === 'undefined' ? 480 : window.innerHeight;
  return {
    left: Math.max(4, Math.min(anchor.x, width - 140)),
    top: Math.max(4, Math.min(anchor.y, height - 116)),
  };
}

/**
 * The Materials panel.
 *
 * A tile click dispatches `PAINT <name>` through the ordinary command path, so
 * painting applies to the **current selection** (the command owns every
 * refusal). Document materials come from `cad_materials`; the built-in entries
 * are the frozen palette, and the merged source de-duplicates same-name rows in
 * favour of the document row.
 */
export function MaterialsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const entityCount = shell.status?.entityCount ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
  const [state, setState] = useState<MaterialsState>({ phase: 'ready', answer: null, reason: '' });
  const [tab, setTab] = useState<'select' | 'edit'>('select');
  const [paletteSource, setPaletteSource] = useState<MaterialPaletteSource>('document');
  const [selectedName, setSelectedName] = useState<string | null>(null);
  const [editor, setEditor] = useState<
    { readonly material: string; readonly draft: MaterialDraft } | null
  >(null);
  const [modeMenu, setModeMenu] = useState<MenuAnchor | null>(null);
  const tileRefs = useRef<Array<HTMLButtonElement | null>>([]);
  const thumbnailMode = useSyncExternalStore(
    subscribeMaterialThumbnailMode,
    materialThumbnailModeSnapshot,
    materialThumbnailModeSnapshot,
  );
  const available = shell.canCommand('PAINT');
  const canEditMaterial = shell.canCommand('MATERIAL');
  const canReadReport = shell.canCommand('MATERIALS');

  const documentMaterials = state.answer?.materials ?? NO_DOCUMENT_MATERIALS;
  const entries = useMemo(
    () => materialPanelEntries(documentMaterials, paletteSource),
    [documentMaterials, paletteSource],
  );
  const knownNames = useMemo(
    () => [
      ...documentMaterials.map(material => material.name),
      ...BUILTIN_MATERIALS.map(material => material.name),
    ],
    [documentMaterials],
  );
  const selectedEntry = entries.find(entry => entry.name === selectedName) ?? entries[0] ?? null;
  const material: DocumentMaterial | null = selectedEntry !== null
    && selectedEntry.origin === 'document'
    ? (documentMaterials.find(row => row.name === selectedEntry.name) ?? null)
    : null;
  const editDraft: MaterialDraft | null = material === null
    ? null
    : editor !== null && editor.material === material.name
      ? editor.draft
      : {
          name: material.name,
          color: material.color,
          transparency: material.transparency,
          texture: material.texture,
        };
  const previewEntry = tab === 'edit' && material !== null && editDraft !== null
    ? {
        ...material,
        name: editDraft.name,
        color: editDraft.color,
        transparency: editDraft.transparency,
        texture: editDraft.texture !== null && materialTextureKeyValid(editDraft.texture)
          ? editDraft.texture
          : null,
      }
    : selectedEntry;
  const selectedFaces = previewEntry === null ? null : materialCubeFaces(previewEntry);
  const previewShape = previewEntry === null
    ? null
    : materialThumbnailShape(thumbnailMode, previewEntry);
  const textureValid = editDraft !== null && materialTextureKeyValid(editDraft.texture);
  const saveCommands = material === null || editDraft === null
    ? null
    : materialEditCommands(material, editDraft);
  const draftInvalid = material !== null && editDraft !== null && saveCommands === null;
  const canSave = canEditMaterial && saveCommands !== null && saveCommands.length > 0;
  const deleteCommand = material === null ? null : materialDeleteCommand(material.name);
  const canDelete = canEditMaterial && deleteCommand !== null;
  const opacityPercent = editDraft === null ? 0 : materialOpacityPercent(editDraft.transparency);
  const nameDraft = tab === 'edit' && material !== null && editDraft !== null
    ? editDraft
    : null;

  const updateDraft = (next: MaterialDraft) => {
    if (material === null) return;
    setEditor({ material: material.name, draft: next });
  };
  const commitEdit = () => {
    if (material === null || editDraft === null || saveCommands === null
      || saveCommands.length === 0) return;
    for (const command of saveCommands) shell.runCommand(command);
    setSelectedName(editDraft.name.trim());
    setEditor(null);
  };
  const removeSelectedMaterial = () => {
    if (deleteCommand === null) return;
    shell.runCommand(deleteCommand);
    setEditor(null);
  };
  const updateTexture = (texture: string | null) => {
    if (editDraft === null) return;
    updateDraft({ ...editDraft, texture });
  };
  const updateColor = (color: string) => {
    if (editDraft === null) return;
    updateDraft({ ...editDraft, color });
  };
  const updateOpacityPercent = (percent: number) => {
    if (editDraft === null) return;
    updateDraft({
      ...editDraft,
      transparency: materialTransparencyFromOpacity(percent),
    });
  };
  const cancelEdit = () => setEditor(null);

  useEffect(() => {
    if (documentLabel === null) {
      setState({ phase: 'ready', answer: null, reason: '' });
      return undefined;
    }
    let live = true;
    setState(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));
    readMaterials(invoke)
      .then(answer => {
        if (live) setState({ phase: 'ready', answer, reason: '' });
      })
      .catch((error: unknown) => {
        if (!live) return;
        const reason = error instanceof Error ? error.message : String(error);
        setState(previous => ({ phase: 'error', answer: previous.answer, reason }));
      });
    return () => { live = false; };
  }, [documentLabel, entityCount, commandCount]);

  useEffect(() => {
    if (modeMenu === null) return undefined;
    const dismissOutside = (event: Event) => {
      const target = event.target;
      if (target instanceof Element && target.closest('.concept-materialsPanel__modeMenu') !== null) {
        return;
      }
      setModeMenu(null);
    };
    const dismissKey = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return;
      event.preventDefault();
      setModeMenu(null);
    };
    const dismissWindow = () => setModeMenu(null);
    document.addEventListener('pointerdown', dismissOutside, true);
    window.addEventListener('keydown', dismissKey, true);
    window.addEventListener('resize', dismissWindow);
    window.addEventListener('blur', dismissWindow);
    return () => {
      document.removeEventListener('pointerdown', dismissOutside, true);
      window.removeEventListener('keydown', dismissKey, true);
      window.removeEventListener('resize', dismissWindow);
      window.removeEventListener('blur', dismissWindow);
    };
  }, [modeMenu]);

  const newCommand = materialPanelNewCommand(knownNames);
  const copyCommand = selectedEntry === null
    ? null
    : materialPanelCopyCommand(selectedEntry.name, knownNames);

  const switchTab = (next: 'select' | 'edit') => {
    if (next !== tab) setEditor(null);
    setTab(next);
  };

  const createMaterial = () => {
    if (newCommand === null) return;
    shell.runCommand(newCommand);
    if (paletteSource === 'builtin') setPaletteSource('document');
  };
  const copySelectedMaterial = () => {
    if (copyCommand === null) return;
    shell.runCommand(copyCommand);
    if (paletteSource === 'builtin') setPaletteSource('document');
  };
  const paintSelected = () => {
    if (selectedEntry === null || !available) return;
    setSelectedName(selectedEntry.name);
    setEditor(null);
    shell.runCommand(paintCommand(selectedEntry.name));
  };
  const paintEntry = (entry: MaterialPanelEntry) => {
    setSelectedName(entry.name);
    setEditor(null);
    shell.runCommand(paintCommand(entry.name));
  };
  const toggleModeMenu = (event: React.MouseEvent<HTMLButtonElement>) => {
    if (modeMenu !== null) {
      setModeMenu(null);
      return;
    }
    const rect = event.currentTarget.getBoundingClientRect();
    setModeMenu({ x: rect.left, y: rect.bottom + 2 });
  };
  const onGridContextMenu = (event: React.MouseEvent<HTMLUListElement>) => {
    event.preventDefault();
    setModeMenu({ x: event.clientX, y: event.clientY });
  };
  const onGridKeyDown = (event: React.KeyboardEvent<HTMLUListElement>) => {
    const key = event.key;
    if (!isMaterialGridKey(key)) return;
    const target = event.target;
    if (!(target instanceof HTMLButtonElement)
      || !target.classList.contains('concept-materialsPanel__tile')
      || target.disabled) return;
    const index = tileRefs.current.indexOf(target);
    if (index < 0) return;
    const template = typeof window === 'undefined'
      ? ''
      : window.getComputedStyle(event.currentTarget).gridTemplateColumns;
    const next = materialGridFocus(
      index,
      key,
      entries.length,
      materialGridColumnCount(template),
    );
    event.preventDefault();
    event.stopPropagation();
    if (next === index) return;
    const candidate = tileRefs.current[next];
    if (candidate === undefined || candidate === null || candidate.disabled) return;
    candidate.focus();
  };

  const notice = state.phase === 'error' ? (
    <p className="concept-materialsPanel__notice" role="alert">
      {t('concept.materials.error')}: {state.reason}
    </p>
  ) : documentLabel === null ? (
    <p className="concept-materialsPanel__notice">{t('concept.materials.no_document')}</p>
  ) : state.phase === 'loading' && state.answer === null ? (
    <p className="concept-materialsPanel__notice">{t('concept.materials.loading')}</p>
  ) : null;

  const showEmpty = documentLabel !== null && state.phase === 'ready' && entries.length === 0;
  const documentEmpty = documentLabel !== null && state.phase === 'ready'
    && documentMaterials.length === 0 ? (
      <p className="concept-materialsPanel__empty">{t('concept.materials.empty')}</p>
    ) : null;

  const modeMenuPoint = modeMenu === null ? null : clampedMenuPosition(modeMenu);

  return (
    <div className="concept-materialsPanel">
      <MaterialsPreview entry={previewEntry} faces={selectedFaces} shape={previewShape} />

      <label className="concept-materialsPanel__nameRow">
        <span className="concept-materialsPanel__nameLabel">{t('concept.materials.edit_name')}</span>
        <input
          type="text"
          className="concept-materialsPanel__nameInput"
          value={nameDraft !== null ? nameDraft.name : (selectedEntry?.name ?? '')}
          readOnly={nameDraft === null || !canEditMaterial}
          aria-readonly={nameDraft === null || !canEditMaterial}
          aria-label={t('concept.materials.edit_name')}
          onChange={event => {
            if (nameDraft === null || !canEditMaterial) return;
            updateDraft({ ...nameDraft, name: event.currentTarget.value });
          }}
        />
      </label>

      <div className="concept-materialsPanel__tabs" role="tablist" aria-label={t('concept.panel.materials')}>
        <button
          type="button"
          role="tab"
          aria-selected={tab === 'select'}
          className="concept-materialsPanel__tab"
          onClick={() => switchTab('select')}
        >
          {t('concept.materials.select')}
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={tab === 'edit'}
          className="concept-materialsPanel__tab"
          onClick={() => switchTab('edit')}
        >
          {t('concept.materials.edit')}
        </button>
      </div>

      {notice}

      {tab === 'select' ? (
        <MaterialsGallery
          entries={entries}
          selectedEntry={selectedEntry}
          paletteSource={paletteSource}
          available={available}
          canEditMaterial={canEditMaterial}
          canCreate={newCommand !== null}
          canCopy={copyCommand !== null}
          thumbnailMode={thumbnailMode}
          modeMenuOpen={modeMenu !== null}
          showEmpty={showEmpty}
          tileRefs={tileRefs}
          onGridKeyDown={onGridKeyDown}
          onGridContextMenu={onGridContextMenu}
          onCreate={createMaterial}
          onCopy={copySelectedMaterial}
          onToggleModeMenu={toggleModeMenu}
          onPaletteSource={setPaletteSource}
          onPaintSelected={paintSelected}
          onPaintEntry={paintEntry}
        />
      ) : (
        <MaterialsPanelEdit
          material={material}
          draft={editDraft}
          opacityPercent={opacityPercent}
          textureValid={textureValid}
          canEditMaterial={canEditMaterial}
          canSave={canSave}
          canDelete={canDelete}
          draftInvalid={draftInvalid}
          showChoose={documentLabel !== null && documentMaterials.length > 0 && material === null}
          documentEmpty={documentEmpty}
          onTextureChange={updateTexture}
          onColorChange={updateColor}
          onOpacityCommit={updateOpacityPercent}
          onSave={commitEdit}
          onCancel={cancelEdit}
          onDelete={removeSelectedMaterial}
        />
      )}

      <div className="concept-materialsPanel__actions">
        <button
          type="button"
          className="concept-panel__action"
          onClick={() => openMaterialsBrowser()}
        >
          {t('concept.materials.browser')}
        </button>
        <button
          type="button"
          className="concept-panel__action"
          disabled={!canReadReport}
          onClick={() => shell.runCommand('MATERIALS')}
        >
          {t('concept.materials.report')}
        </button>
      </div>

      {modeMenu !== null && modeMenuPoint !== null ? (
        <div
          className="concept-materialsPanel__modeMenu"
          role="menu"
          aria-label={t('concept.materials.panel.mode_menu')}
          style={{ left: `${modeMenuPoint.left}px`, top: `${modeMenuPoint.top}px` }}
          onContextMenu={event => event.preventDefault()}
        >
          {MATERIAL_THUMBNAIL_MODES.map(option => (
            <button
              key={option}
              type="button"
              role="menuitemradio"
              aria-checked={thumbnailMode === option}
              className={[
                'concept-materialsPanel__modeOption',
                thumbnailMode === option ? 'is-checked' : '',
              ].filter(Boolean).join(' ')}
              onClick={() => {
                setMaterialThumbnailMode(option);
                setModeMenu(null);
              }}
            >
              <span className="concept-materialsPanel__modeCheck" aria-hidden="true">
                {thumbnailMode === option ? '✓' : ''}
              </span>
              <span>{t(materialThumbnailModeLabelKey(option))}</span>
            </button>
          ))}
        </div>
      ) : null}
    </div>
  );
}
