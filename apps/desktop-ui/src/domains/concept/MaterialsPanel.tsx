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
import React, { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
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
  MATERIAL_PALETTE_SOURCES,
  MATERIAL_THUMBNAIL_MODES,
  isMaterialGridKey,
  materialCubeFaces,
  materialGridColumnCount,
  materialGridFocus,
  materialOpacityPercent,
  materialPanelCopyCommand,
  materialPanelEntries,
  materialPanelNewCommand,
  materialSourceLabelKey,
  materialTextureKeyValid,
  materialThumbnailModeLabelKey,
  materialThumbnailModeSnapshot,
  materialThumbnailShape,
  materialTransparencyFromOpacity,
  materialUnavailableLabelKey,
  setMaterialThumbnailMode,
  subscribeMaterialThumbnailMode,
} from './materials-panel.ts';
import type {
  MaterialCubeFaces,
  MaterialPaletteSource,
  MaterialUnavailableField,
} from './materials-panel.ts';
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

function renderCube(faces: MaterialCubeFaces, modifier: string) {
  return (
    <span
      className={`concept-materialsPanel__cube ${modifier}`}
      style={{ opacity: faces.opacity }}
      aria-hidden="true"
    >
      <span
        className="concept-materialsPanel__face concept-materialsPanel__face--top"
        style={{ backgroundColor: faces.top }}
      />
      <span
        className="concept-materialsPanel__face concept-materialsPanel__face--left"
        style={{ backgroundColor: faces.left }}
      />
      <span
        className="concept-materialsPanel__face concept-materialsPanel__face--right"
        style={{ backgroundColor: faces.right }}
      />
    </span>
  );
}

interface OpacityFieldProps {
  readonly percent: number;
  readonly disabled: boolean;
  readonly label: string;
  readonly onCommit: (percent: number) => void;
}

/**
 * The real opacity slider and percent field. The local text state lets the
 * number field be cleared while typing; only a finite 0..100 value reaches the
 * draft, and the draft's own change test decides whether anything is emitted.
 */
function MaterialOpacityField({ percent, disabled, label, onCommit }: OpacityFieldProps) {
  const [text, setText] = useState(String(percent));
  useEffect(() => {
    setText(String(percent));
  }, [percent]);
  return (
    <div className="concept-materialsPanel__group">
      <span className="concept-materialsPanel__groupTitle">{label}</span>
      <div className="concept-materialsPanel__opacityRow">
        <input
          type="range"
          min={0}
          max={100}
          step={1}
          value={percent}
          disabled={disabled}
          aria-label={label}
          onChange={event => {
            const next = Number(event.currentTarget.value);
            setText(String(next));
            onCommit(next);
          }}
        />
        <input
          type="number"
          min={0}
          max={100}
          step={1}
          value={text}
          disabled={disabled}
          aria-label={label}
          onChange={event => {
            const raw = event.currentTarget.value;
            setText(raw);
            if (raw.trim() === '') return;
            const parsed = Number(raw);
            if (!Number.isFinite(parsed)) return;
            onCommit(Math.min(100, Math.max(0, Math.round(parsed))));
          }}
          onBlur={() => setText(String(percent))}
        />
      </div>
    </div>
  );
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
  const unavailable = t('concept.materials.edit_unavailable');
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
  const renderUnavailableCheck = (field: MaterialUnavailableField) => {
    const label = t(materialUnavailableLabelKey(field));
    return (
      <label
        className="concept-materialsPanel__checkRow concept-materialsPanel__checkRow--disabled"
        title={unavailable}
      >
        <input type="checkbox" checked={false} readOnly disabled />
        <span>{label}</span>
      </label>
    );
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

  const empty = documentLabel !== null && state.phase === 'ready' && entries.length === 0 ? (
    <p className="concept-materialsPanel__empty">{t('concept.materials.empty')}</p>
  ) : null;
  const documentEmpty = documentLabel !== null && state.phase === 'ready'
    && documentMaterials.length === 0 ? (
      <p className="concept-materialsPanel__empty">{t('concept.materials.empty')}</p>
    ) : null;

  const modeMenuPoint = modeMenu === null ? null : clampedMenuPosition(modeMenu);

  return (
    <div className="concept-materialsPanel">
      <div
        className="concept-materialsPanel__preview"
        role="img"
        aria-label={t('concept.materials.panel.preview_label')}
      >
        {previewEntry !== null && selectedFaces !== null && previewShape !== null
          ? (previewShape === 'cube'
              ? renderCube(selectedFaces, 'concept-materialsPanel__cube--preview')
              : (
                  <span
                    className="concept-materialsPanel__flat concept-materialsPanel__flat--preview"
                    style={{ backgroundColor: previewEntry.color, opacity: selectedFaces.opacity }}
                    aria-hidden="true"
                  />
                ))
          : null}
        {previewEntry !== null && previewEntry.texture !== null ? (
          <span
            className="concept-materialsPanel__textureBadge"
            title={t('concept.materials.panel.textured')}
          >
            <Icon name="image" size={12} />
          </span>
        ) : null}
      </div>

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
        <div
          className="concept-materialsPanel__select"
          role="tabpanel"
          aria-label={t('concept.materials.select')}
        >
          <div
            className="concept-materialsPanel__toolbar"
            role="toolbar"
            aria-label={t('concept.materials.panel.toolbar')}
          >
            <button
              type="button"
              className="concept-materialsPanel__iconButton"
              disabled={!canEditMaterial || newCommand === null}
              title={t('concept.materials.panel.new')}
              aria-label={t('concept.materials.panel.new')}
              onClick={createMaterial}
            >
              <Icon name="plus" size={14} />
            </button>
            <button
              type="button"
              className="concept-materialsPanel__iconButton"
              disabled={!canEditMaterial || copyCommand === null}
              title={t('concept.materials.panel.copy')}
              aria-label={t('concept.materials.panel.copy')}
              onClick={copySelectedMaterial}
            >
              <Icon name="copy" size={14} />
            </button>
            <button
              type="button"
              className={[
                'concept-materialsPanel__iconButton',
                modeMenu !== null ? 'is-active' : '',
              ].filter(Boolean).join(' ')}
              title={`${t('concept.materials.panel.preview_mode')}: ${
                t(materialThumbnailModeLabelKey(thumbnailMode))
              }`}
              aria-label={t('concept.materials.panel.preview_mode')}
              aria-haspopup="menu"
              aria-expanded={modeMenu !== null}
              onClick={event => {
                if (modeMenu !== null) {
                  setModeMenu(null);
                  return;
                }
                const rect = event.currentTarget.getBoundingClientRect();
                setModeMenu({ x: rect.left, y: rect.bottom + 2 });
              }}
            >
              <Icon name="settings" size={14} />
            </button>
            <button
              type="button"
              className="concept-materialsPanel__iconButton"
              title={t('concept.materials.panel.source.document')}
              aria-label={t('concept.materials.panel.source.document')}
              onClick={() => setPaletteSource('document')}
            >
              <Icon name="home" size={14} />
            </button>
            <select
              className="concept-materialsPanel__source"
              aria-label={t('concept.materials.panel.source_label')}
              value={paletteSource}
              onChange={event => setPaletteSource(event.currentTarget.value as MaterialPaletteSource)}
            >
              {MATERIAL_PALETTE_SOURCES.map(option => (
                <option key={option} value={option}>{t(materialSourceLabelKey(option))}</option>
              ))}
            </select>
            <button
              type="button"
              className="concept-materialsPanel__iconButton"
              disabled={!available || selectedEntry === null}
              title={selectedEntry === null
                ? t('concept.materials.no_document')
                : t('concept.materials.paint', { name: selectedEntry.name })}
              aria-label={selectedEntry === null
                ? t('concept.materials.no_document')
                : t('concept.materials.paint', { name: selectedEntry.name })}
              onClick={paintSelected}
            >
              <Icon name="matchprop" size={14} />
            </button>
          </div>

          {empty}

          {entries.length > 0 ? (
            <ul
              className="concept-materialsPanel__grid"
              aria-label={t('concept.materials.panel.grid_label')}
              onKeyDown={onGridKeyDown}
              onContextMenu={event => {
                event.preventDefault();
                setModeMenu({ x: event.clientX, y: event.clientY });
              }}
            >
              {entries.map((entry, index) => {
                const shape = materialThumbnailShape(thumbnailMode, entry);
                const faces = materialCubeFaces(entry);
                const isSelected = selectedEntry !== null && selectedEntry.name === entry.name;
                return (
                  <li key={`${entry.origin}:${entry.name}`}>
                    <button
                      ref={element => { tileRefs.current[index] = element; }}
                      type="button"
                      className={[
                        'concept-materialsPanel__tile',
                        isSelected ? 'is-selected' : '',
                      ].filter(Boolean).join(' ')}
                      data-origin={entry.origin}
                      data-preview={shape}
                      title={entry.name}
                      aria-label={available
                        ? t('concept.materials.paint', { name: entry.name })
                        : t('concept.materials.no_document')}
                      aria-pressed={isSelected}
                      disabled={!available}
                      onClick={() => {
                        setSelectedName(entry.name);
                        setEditor(null);
                        shell.runCommand(paintCommand(entry.name));
                      }}
                    >
                      {shape === 'cube'
                        ? renderCube(faces, 'concept-materialsPanel__cube--tile')
                        : (
                          <span
                            className="concept-materialsPanel__flat"
                            style={{ backgroundColor: entry.color, opacity: faces.opacity }}
                            aria-hidden="true"
                          />
                        )}
                    </button>
                  </li>
                );
              })}
            </ul>
          ) : null}
        </div>
      ) : (
        <div
          className="concept-materialsPanel__edit"
          role="tabpanel"
          aria-label={t('concept.materials.edit')}
        >
          {documentEmpty}
          {documentLabel !== null && documentMaterials.length > 0 && material === null ? (
            <p className="concept-materialsPanel__notice">
              {t('concept.materials.edit_choose')}
            </p>
          ) : null}
          {material !== null && editDraft !== null ? (
            <div
              className="concept-materialsPanel__form"
              role="group"
              aria-label={t('concept.materials.edit_named', { name: material.name })}
            >
              <div className="concept-materialsPanel__group">
                <label
                  className="concept-materialsPanel__checkRow"
                  title={textureValid
                    ? undefined
                    : t('concept.materials.edit_use_texture_hint')}
                >
                  <input
                    type="checkbox"
                    checked={textureValid}
                    disabled={!canEditMaterial || !textureValid}
                    onChange={event => {
                      if (editDraft === null || event.currentTarget.checked) return;
                      updateDraft({ ...editDraft, texture: null });
                    }}
                  />
                  <span>{t('concept.materials.edit_use_texture')}</span>
                </label>
                <input
                  type="text"
                  className="concept-materialsPanel__textureInput"
                  value={editDraft.texture ?? ''}
                  disabled={!canEditMaterial}
                  spellCheck={false}
                  aria-label={t('concept.materials.edit_texture')}
                  aria-invalid={editDraft.texture !== null && !textureValid}
                  title={t('concept.materials.edit_texture_hint')}
                  onChange={event => {
                    if (editDraft === null) return;
                    const value = event.currentTarget.value.trim();
                    updateDraft({
                      ...editDraft,
                      texture: value === '' ? null : value,
                    });
                  }}
                />
                <p className="concept-materialsPanel__hint">
                  {t('concept.materials.edit_texture_hint')}
                </p>
                <div
                  className="concept-materialsPanel__row concept-materialsPanel__row--disabled"
                  title={unavailable}
                >
                  <span className="concept-materialsPanel__fieldLabel">
                    {t(materialUnavailableLabelKey('image_size'))}
                  </span>
                  <input
                    type="text"
                    className="concept-materialsPanel__disabledField"
                    value=""
                    readOnly
                    disabled
                    aria-label={t(materialUnavailableLabelKey('image_size'))}
                    title={unavailable}
                  />
                  <input
                    type="text"
                    className="concept-materialsPanel__disabledField"
                    value=""
                    readOnly
                    disabled
                    aria-label={t(materialUnavailableLabelKey('image_size'))}
                    title={unavailable}
                  />
                </div>
                <div
                  className="concept-materialsPanel__row concept-materialsPanel__row--disabled"
                  title={unavailable}
                >
                  {renderUnavailableCheck('colorize')}
                  <button
                    type="button"
                    className="concept-panel__action"
                    disabled
                    title={unavailable}
                  >
                    {t(materialUnavailableLabelKey('reset_color'))}
                  </button>
                </div>
              </div>

              <div className="concept-materialsPanel__group">
                <div className="concept-materialsPanel__row">
                  <label
                    htmlFor="concept-material-color"
                    className="concept-materialsPanel__fieldLabel"
                  >
                    {t('concept.materials.edit_color')}
                  </label>
                  <input
                    id="concept-material-color"
                    type="color"
                    className="concept-materialsPanel__color"
                    value={editDraft.color}
                    disabled={!canEditMaterial}
                    aria-label={t('concept.materials.edit_color')}
                    onChange={event => {
                      if (editDraft === null) return;
                      updateDraft({ ...editDraft, color: event.currentTarget.value });
                    }}
                  />
                  <span className="concept-materialsPanel__colorValue">
                    {editDraft.color}
                  </span>
                </div>
              </div>

              <MaterialOpacityField
                key={material.name}
                percent={materialOpacityPercent(editDraft.transparency)}
                disabled={!canEditMaterial}
                label={t('concept.materials.edit_opacity')}
                onCommit={percent => {
                  if (editDraft === null) return;
                  updateDraft({
                    ...editDraft,
                    transparency: materialTransparencyFromOpacity(percent),
                  });
                }}
              />

              <div className="concept-materialsPanel__group">
                <button
                  type="button"
                  className="concept-materialsPanel__disabledAction"
                  disabled
                  title={unavailable}
                >
                  {t(materialUnavailableLabelKey('section_fill'))}
                </button>
              </div>

              <div className="concept-materialsPanel__group">
                {renderUnavailableCheck('metalness')}
                <div className="concept-materialsPanel__row">
                  {renderUnavailableCheck('roughness')}
                  {renderUnavailableCheck('invert')}
                </div>
                {renderUnavailableCheck('normal')}
                {renderUnavailableCheck('ambient_occlusion')}
              </div>

              {draftInvalid ? (
                <p className="concept-materialsPanel__invalid" role="alert">
                  {t('concept.materials.edit_invalid')}
                </p>
              ) : null}

              <div className="concept-materialsPanel__editActions">
                <button
                  type="button"
                  className="concept-panel__action"
                  disabled={!canSave}
                  onClick={commitEdit}
                >
                  {t('concept.materials.edit_save')}
                </button>
                <button
                  type="button"
                  className="concept-panel__action"
                  onClick={() => setEditor(null)}
                >
                  {t('concept.materials.edit_cancel')}
                </button>
                <button
                  type="button"
                  className="concept-panel__action"
                  disabled={!canEditMaterial || deleteCommand === null}
                  title={t('concept.materials.delete_named', { name: material.name })}
                  onClick={removeSelectedMaterial}
                >
                  {t('concept.materials.delete')}
                </button>
              </div>
            </div>
          ) : null}
        </div>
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
