// Materials Editor dialog (document-material subset, chrome-local).
//
// Official 2024 shape: Appearance and Information tabs. The real fields are the
// document row's name, sRGB color, transparency and document texture key (the
// texture list comes from `cad_textures`; a failed read disables the control
// with a pending reason instead of inventing keys). The official Generic PBR
// fields, preview thumbnail and Information metadata are listed as pending and
// never filled with fake values. Saving emits typed `MATERIAL` commands and
// verifies the result by re-reading `cad_materials`; each command is one undo
// step.
import { useEffect, useMemo, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import {
  materialEditCommands,
  readMaterials,
} from '../domains/concept/materials.ts';
import type { DocumentMaterial, MaterialDraft } from '../domains/concept/materials.ts';
import {
  builtinMaterialRows,
  duplicateMaterialName,
  materialCopyCommand,
  materialMatchesDraft,
  materialNameErrorKey,
  materialNewCommand,
  parseHexColor,
  readTextures,
  validTransparency,
} from '../cad/materials-browser.ts';
import type { TexturesAnswer } from '../cad/materials-browser.ts';
import { openMaterialsBrowser } from '../chrome/surfaces.ts';
import type { MaterialsEditorRequest } from '../chrome/surfaces.ts';
import './materials-browser.css';

export interface MaterialsEditorDialogProps {
  readonly request: MaterialsEditorRequest;
  readonly onClose: () => void;
}

type EditorMode = 'create' | 'copy' | 'edit';
type EditorTab = 'appearance' | 'information';
type LoadPhase = 'loading' | 'ready' | 'error';

const DEFAULT_COLOR = '#ecf0f1';

const PENDING_APPEARANCE = [
  'image', 'image_fade', 'glossiness', 'highlights', 'reflectivity',
  'cutouts', 'self_illumination', 'bump', 'tint',
] as const;

const PENDING_INFORMATION = ['description', 'keywords', 'about', 'texture_paths'] as const;

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

function formatTransparency(value: number): string {
  return Number.isFinite(value) ? String(Number(value.toPrecision(4))) : '—';
}

export function MaterialsEditorDialog({ request, onClose }: MaterialsEditorDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const hasDocument = documentLabel !== null && !shell.status?.loading;
  const builtins = useMemo(() => builtinMaterialRows(), []);
  const [phase, setPhase] = useState<LoadPhase>('loading');
  const [initError, setInitError] = useState('');
  const [knownMaterials, setKnownMaterials] = useState<readonly DocumentMaterial[]>([]);
  const [mode, setMode] = useState<EditorMode | null>(null);
  const [initialDraft, setInitialDraft] = useState<MaterialDraft | null>(null);
  const [sourceLabel, setSourceLabel] = useState<string | null>(null);
  const [sourceDocumentRow, setSourceDocumentRow] = useState<DocumentMaterial | null>(null);
  const [draft, setDraft] = useState<MaterialDraft>({
    name: '',
    color: DEFAULT_COLOR,
    transparency: 0,
    texture: null,
  });
  const [textures, setTextures] = useState<TexturesAnswer | null>(null);
  const [textureError, setTextureError] = useState('');
  const [tab, setTab] = useState<EditorTab>('appearance');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let live = true;
    setPhase('loading');
    setInitError('');
    setError(null);
    if (documentLabel === null) {
      setPhase('error');
      setInitError(t('materials.no_document'));
      return undefined;
    }
    readMaterials(invoke)
      .then(answer => {
        if (!live) return;
        const rows = answer.materials;
        setKnownMaterials(rows);
        const existingNames = rows.map(row => row.name);
        const openCreate = () => {
          setMode('create');
          setInitialDraft(null);
          setSourceLabel(null);
          setSourceDocumentRow(null);
          setDraft({ name: '', color: DEFAULT_COLOR, transparency: 0, texture: null });
          setPhase('ready');
        };
        const openEdit = (row: DocumentMaterial) => {
          const baseline: MaterialDraft = {
            name: row.name,
            color: row.color,
            transparency: row.transparency,
            texture: row.texture,
          };
          setMode('edit');
          setInitialDraft(baseline);
          setSourceLabel(null);
          setSourceDocumentRow(row);
          setDraft(baseline);
          setPhase('ready');
        };
        if (request.mode === 'create') {
          openCreate();
          return;
        }
        if (request.mode === 'auto') {
          const first = rows[0];
          if (first) openEdit(first);
          else openCreate();
          return;
        }
        if (request.mode === 'edit') {
          const row = request.material !== null
            ? rows.find(material => material.name === request.material) ?? null
            : null;
          if (row === null) {
            setPhase('error');
            setInitError(t('materials.editor.missing', { name: request.material ?? '' }));
            return;
          }
          openEdit(row);
          return;
        }
        // copy
        if (request.material === null) {
          setPhase('error');
          setInitError(t('materials.editor.missing', { name: '' }));
          return;
        }
        const documentRow = rows.find(material => material.name === request.material) ?? null;
        const builtinRow = builtins.find(material => material.name === request.material) ?? null;
        if (documentRow === null && builtinRow === null) {
          setPhase('error');
          setInitError(t('materials.editor.missing', { name: request.material }));
          return;
        }
        const sourceName = documentRow?.name ?? builtinRow?.name ?? request.material;
        const targetName = duplicateMaterialName(sourceName, existingNames);
        const baseline: MaterialDraft = {
          name: targetName,
          color: documentRow?.color ?? builtinRow?.color ?? DEFAULT_COLOR,
          transparency: documentRow?.transparency ?? builtinRow?.transparency ?? 0,
          texture: documentRow?.texture ?? null,
        };
        setMode('copy');
        setInitialDraft(baseline);
        setSourceLabel(sourceName);
        setSourceDocumentRow(documentRow);
        setDraft(baseline);
        setPhase('ready');
      })
      .catch((reason: unknown) => {
        if (!live) return;
        setPhase('error');
        setInitError(reasonText(reason));
      });
    readTextures(invoke)
      .then(answer => {
        if (!live) return;
        setTextures(answer);
        setTextureError('');
      })
      .catch((reason: unknown) => {
        if (!live) return;
        setTextures(null);
        setTextureError(reasonText(reason));
      });
    return () => { live = false; };
  }, [documentLabel, request.mode, request.material, builtins, t]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      if (!busy) onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose, busy]);

  const existingNames = useMemo(
    () => knownMaterials.map(material => material.name),
    [knownMaterials],
  );
  const nameErrorKey = materialNameErrorKey(
    draft.name,
    existingNames,
    mode === 'edit' ? initialDraft?.name ?? null : null,
  );
  const colorErrorKey = parseHexColor(draft.color) === null ? 'materials.error.color_invalid' : null;
  const transparencyErrorKey = validTransparency(draft.transparency)
    ? null
    : 'materials.error.transparency_invalid';
  const textureKeys = textures?.textures ?? [];
  const textureErrorKey = draft.texture !== null
    && textures !== null
    && !textureKeys.some(item => item.key === draft.texture)
    && !(initialDraft?.texture === draft.texture)
    ? 'materials.error.texture_unknown'
    : null;
  const validationErrorKey = nameErrorKey ?? colorErrorKey ?? transparencyErrorKey ?? textureErrorKey;
  const canSave = hasDocument && shell.canCommand('MATERIAL') && phase === 'ready'
    && initError === '' && mode !== null && validationErrorKey === null && !busy;
  const titleKey = mode === 'create'
    ? 'materials.editor.title.create'
    : mode === 'copy'
      ? 'materials.editor.title.copy'
      : mode === 'edit'
        ? 'materials.editor.title.edit'
        : 'materials.editor.title';

  function updateDraft(patch: Partial<MaterialDraft>): void {
    setDraft(previous => ({ ...previous, ...patch }));
    setError(null);
  }

  async function submit(): Promise<void> {
    if (!canSave || mode === null) return;
    const color = parseHexColor(draft.color);
    if (color === null) return;
    const normalized: MaterialDraft = {
      name: draft.name.trim(),
      color: color.hex,
      transparency: draft.transparency,
      texture: draft.texture === '' ? null : draft.texture,
    };
    const commands: string[] = [];
    if (mode === 'create') {
      const create = materialNewCommand(normalized);
      if (create === null) {
        setError(t('materials.editor.invalid_draft'));
        return;
      }
      commands.push(create);
      if (normalized.texture !== null) {
        commands.push(`MATERIAL "${normalized.name}" TEXTURE ${normalized.texture}`);
      }
    } else if (mode === 'copy') {
      if (sourceLabel === null || initialDraft === null) {
        setError(t('materials.editor.invalid_draft'));
        return;
      }
      const copy = materialCopyCommand(sourceLabel, normalized.name);
      if (copy === null) {
        setError(t('materials.editor.invalid_draft'));
        return;
      }
      commands.push(copy);
      const baseline: MaterialDraft = {
        name: normalized.name,
        color: initialDraft.color.toLowerCase(),
        transparency: initialDraft.transparency,
        texture: initialDraft.texture,
      };
      const edits = materialEditCommands(baseline, normalized);
      if (edits === null) {
        setError(t('materials.editor.invalid_draft'));
        return;
      }
      commands.push(...edits);
    } else {
      if (initialDraft === null) {
        setError(t('materials.editor.invalid_draft'));
        return;
      }
      const current: MaterialDraft = {
        name: initialDraft.name,
        color: initialDraft.color.toLowerCase(),
        transparency: initialDraft.transparency,
        texture: initialDraft.texture,
      };
      const edits = materialEditCommands(current, normalized);
      if (edits === null) {
        setError(t('materials.editor.invalid_draft'));
        return;
      }
      if (edits.length === 0) {
        onClose();
        return;
      }
      commands.push(...edits);
    }
    if (commands.length === 0) {
      onClose();
      return;
    }
    setBusy(true);
    setError(null);
    try {
      for (const command of commands) await shell.submitCommand(command);
      // The host is the authority: verify the row by re-reading `cad_materials`
      // rather than trusting the dispatch. A mismatch keeps the editor open and
      // reports the failure.
      const fresh = await readMaterials(invoke);
      const applied = fresh.materials.find(material => material.name === normalized.name);
      if (!applied || !materialMatchesDraft(applied, normalized)) {
        setError(t('materials.editor.apply_failed', { name: normalized.name }));
        return;
      }
      onClose();
    } catch (reason) {
      setError(t('materials.editor.action_failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  const infoRows: Array<{ readonly key: string; readonly value: string }> = [
    { key: 'materials.editor.field.name', value: draft.name.trim() === '' ? '—' : draft.name.trim() },
    { key: 'materials.editor.field.color', value: draft.color },
    { key: 'materials.editor.field.transparency', value: formatTransparency(draft.transparency) },
    { key: 'materials.editor.field.texture', value: draft.texture ?? t('materials.browser.flat') },
  ];
  if (mode === 'copy' && sourceLabel !== null) {
    infoRows.push({ key: 'materials.editor.field.source', value: sourceLabel });
  }
  if (mode === 'edit' && sourceDocumentRow !== null) {
    infoRows.push({
      key: 'materials.editor.field.painted',
      value: t('materials.browser.counts', {
        entities: sourceDocumentRow.entities.length,
        faces: sourceDocumentRow.faces.length,
      }),
    });
  }

  const ready = phase === 'ready' && initError === '' && mode !== null;

  return createPortal(
    <div
      className="mateditor__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget && !busy) onClose(); }}
    >
      <section
        className="mateditor"
        role="dialog"
        aria-modal="true"
        aria-labelledby="materials-editor-heading"
        data-testid="materials-editor"
      >
        <header className="mateditor__head">
          <h2 id="materials-editor-heading"><Icon name="palette" size={15} />{t(titleKey)}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="mateditor__body">
          {phase === 'loading' ? (
            <p className="mateditor__notice" role="status">{t('materials.loading')}</p>
          ) : !ready ? (
            <p className="mateditor__error" role="alert">{initError !== '' ? initError : t('materials.loading')}</p>
          ) : (
            <>
              <div className="mateditor__tabs" role="tablist" aria-label={t('materials.editor.tabs')}>
                <button
                  type="button"
                  role="tab"
                  id="mateditor-tab-appearance"
                  aria-selected={tab === 'appearance'}
                  aria-controls="mateditor-panel-appearance"
                  className={['mateditor__tab', tab === 'appearance' ? 'is-active' : ''].filter(Boolean).join(' ')}
                  onClick={() => setTab('appearance')}
                >
                  {t('materials.editor.tab.appearance')}
                </button>
                <button
                  type="button"
                  role="tab"
                  id="mateditor-tab-information"
                  aria-selected={tab === 'information'}
                  aria-controls="mateditor-panel-information"
                  className={['mateditor__tab', tab === 'information' ? 'is-active' : ''].filter(Boolean).join(' ')}
                  onClick={() => setTab('information')}
                >
                  {t('materials.editor.tab.information')}
                </button>
              </div>
              {error !== null ? <p className="mateditor__error" role="alert">{error}</p> : null}
              {validationErrorKey !== null ? (
                <p className="mateditor__warning" role="status">{t(validationErrorKey)}</p>
              ) : null}
              {tab === 'appearance' ? (
                <div
                  className="mateditor__panel"
                  role="tabpanel"
                  id="mateditor-panel-appearance"
                  aria-labelledby="mateditor-tab-appearance"
                >
                  <div className="mateditor__preview" data-pending="true">
                    {t('materials.editor.preview_pending')}
                  </div>
                  <div className="mateditor__field">
                    <label htmlFor="mateditor-name">{t('materials.editor.field.name')}</label>
                    <input
                      id="mateditor-name"
                      type="text"
                      value={draft.name}
                      disabled={busy}
                      aria-label={t('materials.editor.field.name')}
                      onChange={event => updateDraft({ name: event.currentTarget.value })}
                    />
                  </div>
                  <div className="mateditor__field">
                    <label htmlFor="mateditor-color">{t('materials.editor.field.color')}</label>
                    <input
                      id="mateditor-color"
                      type="color"
                      value={/^#[0-9a-fA-F]{6}$/.test(draft.color) ? draft.color : DEFAULT_COLOR}
                      disabled={busy}
                      aria-label={t('materials.editor.field.color')}
                      onChange={event => updateDraft({ color: event.currentTarget.value })}
                    />
                    <span className="mateditor__value">{draft.color}</span>
                  </div>
                  <div className="mateditor__field">
                    <label htmlFor="mateditor-transparency">{t('materials.editor.field.transparency')}</label>
                    <input
                      id="mateditor-transparency"
                      type="number"
                      min={0}
                      max={1}
                      step={0.05}
                      value={Number.isFinite(draft.transparency) ? draft.transparency : ''}
                      disabled={busy}
                      aria-label={t('materials.editor.field.transparency')}
                      onChange={event => updateDraft({ transparency: Number(event.currentTarget.value) })}
                    />
                  </div>
                  <div className="mateditor__field">
                    <label htmlFor="mateditor-texture">{t('materials.editor.field.texture')}</label>
                    <select
                      id="mateditor-texture"
                      value={draft.texture ?? ''}
                      disabled={busy || textures === null}
                      aria-label={t('materials.editor.field.texture')}
                      onChange={event => updateDraft({
                        texture: event.currentTarget.value === '' ? null : event.currentTarget.value,
                      })}
                    >
                      <option value="">{t('materials.editor.texture_none')}</option>
                      {draft.texture !== null && !textureKeys.some(item => item.key === draft.texture) ? (
                        <option value={draft.texture}>{draft.texture}</option>
                      ) : null}
                      {textureKeys.map(item => (
                        <option key={item.key} value={item.key}>{`${item.key} (${item.bytes} B)`}</option>
                      ))}
                    </select>
                  </div>
                  {textures === null ? (
                    <p className="mateditor__pending" data-pending="true" role="status">
                      {textureError !== ''
                        ? t('materials.editor.texture_pending_reason', { reason: textureError })
                        : t('materials.editor.texture_loading')}
                    </p>
                  ) : textures.textures.length === 0 ? (
                    <p className="mateditor__note">{t('materials.editor.texture_empty')}</p>
                  ) : null}
                  {textures !== null && textures.truncated ? (
                    <p className="mateditor__note">{t('materials.editor.texture_truncated')}</p>
                  ) : null}
                  <button
                    type="button"
                    className="mateditor__button"
                    disabled={busy}
                    onClick={() => openMaterialsBrowser()}
                  >
                    {t('materials.editor.show_browser')}
                  </button>
                  <h3 className="mateditor__section">{t('materials.editor.generic_pending')}</h3>
                  <p className="mateditor__note">{t('materials.editor.pbr_pending')}</p>
                  <ul className="mateditor__pending-list">
                    {PENDING_APPEARANCE.map(field => (
                      <li key={field} data-pending="true">
                        <span>{t(`materials.editor.pending.${field}`)}</span>
                        <span className="mateditor__pending-badge">{t('materials.pending')}</span>
                      </li>
                    ))}
                  </ul>
                </div>
              ) : (
                <div
                  className="mateditor__panel"
                  role="tabpanel"
                  id="mateditor-panel-information"
                  aria-labelledby="mateditor-tab-information"
                >
                  <dl className="mateditor__info">
                    {infoRows.map(row => (
                      <div key={row.key} className="mateditor__info-row">
                        <dt>{t(row.key)}</dt>
                        <dd>{row.value}</dd>
                      </div>
                    ))}
                  </dl>
                  <h3 className="mateditor__section">{t('materials.editor.info_pending')}</h3>
                  <ul className="mateditor__pending-list">
                    {PENDING_INFORMATION.map(field => (
                      <li key={field} data-pending="true">
                        <span>{t(`materials.editor.pending.${field}`)}</span>
                        <span className="mateditor__pending-badge">{t('materials.pending')}</span>
                      </li>
                    ))}
                  </ul>
                </div>
              )}
            </>
          )}
        </div>
        <footer className="mateditor__foot">
          <span className="mateditor__foot-note">{t('materials.editor.scope_note')}</span>
          <button type="button" className="mateditor__button" disabled={busy} onClick={onClose}>
            {t('dialog.options.cancel')}
          </button>
          <button
            type="button"
            className="mateditor__button is-primary"
            disabled={!canSave}
            onClick={() => { void submit(); }}
          >
            {t('dialog.options.ok')}
          </button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
