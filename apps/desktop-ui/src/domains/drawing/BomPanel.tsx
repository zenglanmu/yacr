// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// The editable drawing BOM panel.
//
// Rows come from `cad_status.drawingBom` (the active sheet's table). Apply sends
// `BOMSET <item> QTY <n>` plus one `BOMSET <item> <KEY> <value>` per extra
// column (a blank input sends the two-token `BOMSET <item> <KEY>` clear);
// Delete sends `BOMDELETE <item>`. Document-wide extra columns are
// managed with `BOMCOLUMN ADD/DELETE`; every command is real and re-renders the
// paper table. Export (`BOMEXPORT <path.csv>`), cross-sheet roll-up
// (`BOMROLLUP`) and derived columns (`BOMDERIVED ADD/DELETE`) are UI entry
// points for the existing typed commands; derived cells are read-only values
// reported by the host, never recomputed here.
import React, { useEffect, useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { activeSpaceOf } from '../../cad/cad-status.ts';
import {
  bomClearCommand,
  bomColumnAddCommand,
  bomColumnDeleteCommand,
  bomCopyCommand,
  bomDeleteCommand,
  bomDerivedAddCommand,
  bomDerivedDeleteCommand,
  bomExportCommand,
  bomInsertCommand,
  bomMoveDownCommand,
  bomMoveUpCommand,
  bomRenumberCommand,
  bomRollupCommand,
  bomSetQuantityCommand,
  bomSetValueCommand,
  bomSortCommand,
  bomTemplateApplyCommand,
  bomTemplateDeleteCommand,
  bomTemplateHeaderCommand,
  bomTemplateHeightCommand,
  bomTemplateResetCommand,
  bomTemplateSaveCommand,
  bomTemplateWidthCommand,
} from './bom.ts';
import type { BomColumn } from './bom.ts';
import type { CadBomRow, CadDrawingBom } from '../../cad/cad-status.ts';

const COLUMNS: readonly BomColumn[] = ['ITEM', 'PART', 'QTY'];

interface TemplateDraft {
  headers: [string, string, string];
  widths: [string, string, string];
  height: string;
}

function draftFrom(bom: CadDrawingBom): TemplateDraft {
  return {
    headers: [bom.headers[0], bom.headers[1], bom.headers[2]],
    widths: [String(bom.widths[0]), String(bom.widths[1]), String(bom.widths[2])],
    height: String(bom.textHeight),
  };
}

export function DrawingBomBody() {
  const { t } = useI18n();
  const shell = useShell();
  const bom: CadDrawingBom | null = shell.status?.drawingBom ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
  const [draft, setDraft] = useState<Record<number, string>>({});
  const [extra, setExtra] = useState<Record<string, string>>({});
  const [template, setTemplate] = useState<TemplateDraft | null>(null);
  const [newKey, setNewKey] = useState('');
  const [newHeader, setNewHeader] = useState('');
  const [newPart, setNewPart] = useState('');
  const [newQty, setNewQty] = useState('1');
  const [templateName, setTemplateName] = useState('');
  const [exportPath, setExportPath] = useState('');
  const [derivedKey, setDerivedKey] = useState('');
  const [derivedHeader, setDerivedHeader] = useState('');
  const [derivedSource, setDerivedSource] = useState('');
  const [confirmClear, setConfirmClear] = useState(false);
  const [error, setError] = useState('');
  const [nonce, setNonce] = useState(0);

  useEffect(() => {
    if (!bom) {
      setTemplate(null);
      setConfirmClear(false);
      return;
    }
    setDraft(current => {
      const next: Record<number, string> = { ...current };
      for (const row of bom.rows) next[row.item] = String(row.quantity);
      return next;
    });
    setExtra(current => {
      const next: Record<string, string> = { ...current };
      for (const row of bom.rows) {
        for (const column of bom.extraColumns) {
          next[`${row.item}:${column.key}`] = row.values?.[column.key] ?? '';
        }
      }
      return next;
    });
    setTemplate(draftFrom(bom));
  }, [bom, commandCount, nonce]);

  const run = async (command: string | null): Promise<boolean> => {
    setError('');
    if (command === null) {
      setError(t('drawing.bom_panel.invalid'));
      return false;
    }
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(command);
      }
      setNonce(value => value + 1);
      return true;
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
      return false;
    }
  };

  const runExport = async () => {
    const command = bomExportCommand(exportPath);
    if (command === null) {
      setError(t('drawing.bom_panel.export_invalid'));
      return;
    }
    if (await run(command)) setExportPath('');
  };

  const applyRow = async (row: CadBomRow) => {
    if (!(await run(bomSetQuantityCommand(row.item, draft[row.item] ?? '')))) return;
    for (const column of bom?.extraColumns ?? []) {
      const value = extra[`${row.item}:${column.key}`] ?? '';
      // Empty input builds the two-token `BOMSET <item> <KEY>` clear line.
      if (!(await run(bomSetValueCommand(row.item, column.key, value)))) return;
    }
  };

  const applyColumn = async (slot: BomColumn, index: number) => {
    if (template === null) return;
    const header = bomTemplateHeaderCommand(slot, template.headers[index]);
    const width = bomTemplateWidthCommand(slot, template.widths[index]);
    if (header === null || width === null) {
      setError(t('drawing.bom_panel.invalid'));
      return;
    }
    await run(header);
    await run(width);
  };

  const setColumnField = (slot: BomColumn, field: 'headers' | 'widths', value: string) => {
    const index = COLUMNS.indexOf(slot);
    setTemplate(current => {
      if (current === null) return current;
      const next: TemplateDraft = {
        headers: [...current.headers] as [string, string, string],
        widths: [...current.widths] as [string, string, string],
        height: current.height,
      };
      next[field][index] = value;
      return next;
    });
  };

  const paperActive = activeSpaceOf(shell.status).kind === 'paper';
  const canRollup = bom === null && paperActive;
  const rollupTitle = !canRollup
    ? t(
        bom !== null
          ? 'drawing.bom_panel.rollup_needs_empty'
          : 'drawing.bom_panel.rollup_needs_sheet',
      )
    : undefined;

  return (
    <div className="drawing-bom-panel">
      {bom === null ? (
        <>
          <p className="concept-panel__hint">{t('drawing.bom_panel.empty')}</p>
          <button
            type="button"
            className="assembly-mates__apply-button"
            onClick={() => void run('DRAWBOM')}
          >
            {t('drawing.bom_panel.insert')}
          </button>
        </>
      ) : null}
      <div className="drawing-bom-panel__row">
        <button
          type="button"
          className="assembly-mates__apply-button"
          disabled={!canRollup}
          title={rollupTitle}
          onClick={() => void run(bomRollupCommand())}
        >
          {t('drawing.bom_panel.rollup')}
        </button>
      </div>
      <div className="drawing-bom-panel__template">
        <div className="drawing-bom-panel__row">
          <input
            type="text"
            className="drawing-bom-panel__path"
            value={exportPath}
            disabled={bom === null}
            aria-label={t('drawing.bom_panel.export_path')}
            placeholder={t('drawing.bom_panel.export_placeholder')}
            onChange={event => setExportPath(event.currentTarget.value)}
            onKeyDown={event => {
              if (event.key !== 'Enter' || bom === null) return;
              event.preventDefault();
              void runExport();
            }}
          />
          <button
            type="button"
            className="assembly-mates__apply-button"
            disabled={bom === null}
            onClick={() => void runExport()}
          >
            {t('drawing.bom_panel.export')}
          </button>
        </div>
      </div>
      {bom?.rollup ? (
        <p className="concept-panel__hint">
          {t('drawing.bom_panel.rollup_hint', { sources: String(bom.sources) })}
        </p>
      ) : null}
      {bom !== null && !bom.rollup ? (
        <div className="drawing-bom-panel__row">
          <button
            type="button"
            className="assembly-mates__apply-button"
            onClick={() => void run(bomRenumberCommand())}
          >
            {t('drawing.bom_panel.renumber')}
          </button>
          <button
            type="button"
            className="assembly-mates__apply-button"
            onClick={() => void run(bomSortCommand('PART'))}
          >
            {t('drawing.bom_panel.sort_part')}
          </button>
          <button
            type="button"
            className="assembly-mates__apply-button"
            onClick={() => void run(bomSortCommand('QTY'))}
          >
            {t('drawing.bom_panel.sort_qty')}
          </button>
          {confirmClear ? (
            <>
              <span className="concept-panel__hint">{t('drawing.bom_panel.clear_confirm')}</span>
              <button
                type="button"
                className="assembly-mates__delete"
                aria-label={t('drawing.bom_panel.clear')}
                onClick={async () => {
                  if (await run(bomClearCommand())) setConfirmClear(false);
                }}
              >
                ✓
              </button>
              <button
                type="button"
                className="assembly-mates__apply-button"
                aria-label={t('drawing.bom_panel.clear_confirm')}
                onClick={() => setConfirmClear(false)}
              >
                ×
              </button>
            </>
          ) : (
            <button
              type="button"
              className="assembly-mates__delete"
              onClick={() => setConfirmClear(true)}
            >
              {t('drawing.bom_panel.clear')}
            </button>
          )}
        </div>
      ) : null}
      {bom !== null && !bom.rollup ? (
        <div className="drawing-bom-panel__row">
          <input
            type="text"
            className="drawing-bom-panel__part"
            value={newPart}
            aria-label={t('drawing.bom_panel.add_part')}
            placeholder={t('drawing.bom_panel.add_part')}
            onChange={event => setNewPart(event.currentTarget.value)}
          />
          <input
            type="number"
            min={0}
            step={1}
            value={newQty}
            aria-label={t('drawing.bom_panel.add_qty')}
            onChange={event => setNewQty(event.currentTarget.value)}
          />
          <button
            type="button"
            className="assembly-mates__apply-button"
            onClick={async () => {
              const command = bomInsertCommand(
                newPart,
                newQty.trim() === '' ? undefined : newQty,
              );
              if (command === null) {
                setError(t('drawing.bom_panel.invalid_part'));
                return;
              }
              if (await run(command)) {
                setNewPart('');
                setNewQty('1');
              }
            }}
          >
            {t('drawing.bom_panel.add')}
          </button>
        </div>
      ) : null}
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
      <ul className="sw-tree">
        {(bom?.rows ?? []).map(row => (
          <li key={`bom:${row.item}`} className="drawing-bom-panel__item">
            <div className="drawing-bom-panel__row">
              <span className="sw-tree__meta">#{row.item}</span>
              <span className="drawing-bom-panel__part">{row.part}</span>
              <input
                type="number"
                min={0}
                step={1}
                disabled={bom?.rollup === true}
                value={draft[row.item] ?? String(row.quantity)}
                aria-label={t('drawing.bom_panel.quantity')}
                onChange={event => setDraft(current => ({ ...current, [row.item]: event.currentTarget.value }))}
              />
              <button
                type="button"
                className="assembly-mates__apply-button"
                disabled={bom?.rollup === true}
                onClick={() => void applyRow(row)}
              >
                {t('drawing.bom_panel.apply')}
              </button>
              <button
                type="button"
                className="assembly-mates__delete"
                disabled={bom?.rollup === true}
                aria-label={t('drawing.bom_panel.delete')}
                onClick={() => void run(bomDeleteCommand(row.item))}
              >
                ×
              </button>
              <button
                type="button"
                className="assembly-mates__apply-button"
                disabled={bom?.rollup === true}
                aria-label={t('drawing.bom_panel.copy')}
                title={t('drawing.bom_panel.copy')}
                onClick={() => void run(bomCopyCommand(row.item))}
              >
                ⧉
              </button>
              <button
                type="button"
                className="assembly-mates__apply-button"
                disabled={bom?.rollup === true}
                aria-label={t('drawing.bom_panel.up')}
                title={t('drawing.bom_panel.up')}
                onClick={() => void run(bomMoveUpCommand(row.item))}
              >
                ↑
              </button>
              <button
                type="button"
                className="assembly-mates__apply-button"
                disabled={bom?.rollup === true}
                aria-label={t('drawing.bom_panel.down')}
                title={t('drawing.bom_panel.down')}
                onClick={() => void run(bomMoveDownCommand(row.item))}
              >
                ↓
              </button>
            </div>
            {(bom?.derivedColumns ?? []).length > 0 ? (
              <div className="drawing-bom-panel__values">
                {(bom?.derivedColumns ?? []).map(column => (
                  <span
                    key={`bom-derived:${row.item}:${column.key}`}
                    className="drawing-bom-panel__derived"
                    title={`${column.header} (${column.key})`}
                  >
                    {column.key} {row.derived?.[column.key] ?? ''}
                  </span>
                ))}
              </div>
            ) : null}
            {!bom?.rollup && (bom?.extraColumns ?? []).length > 0 ? (
              <div className="drawing-bom-panel__values">
                {(bom?.extraColumns ?? []).map(column => (
                  <input
                    key={`bom:${row.item}:${column.key}`}
                    type="text"
                    className="drawing-bom-panel__value"
                    value={extra[`${row.item}:${column.key}`] ?? ''}
                    aria-label={`${column.header} ${row.item}`}
                    onChange={event =>
                      setExtra(current => ({
                        ...current,
                        [`${row.item}:${column.key}`]: event.currentTarget.value,
                      }))
                    }
                  />
                ))}
              </div>
            ) : null}
          </li>
        ))}
      </ul>
      {bom !== null && !bom.rollup && bom.templates.length > 0 ? (
        <div className="drawing-bom-panel__template">
          <h3 className="sw-tree__group">{t('drawing.bom_panel.templates')}</h3>
          {bom.templates.map(name => (
            <div key={`bom-template-preset:${name}`} className="drawing-bom-panel__row">
              <span className="drawing-bom-panel__part">{name}</span>
              <button
                type="button"
                className="assembly-mates__apply-button"
                onClick={() => void run(bomTemplateApplyCommand(name))}
              >
                {t('drawing.bom_panel.apply')}
              </button>
              <button
                type="button"
                className="assembly-mates__delete"
                aria-label={t('drawing.bom_panel.delete')}
                onClick={() => void run(bomTemplateDeleteCommand(name))}
              >
                ×
              </button>
            </div>
          ))}
          <div className="drawing-bom-panel__row">
            <input
              type="text"
              className="drawing-bom-panel__key"
              value={templateName}
              aria-label={t('drawing.bom_panel.template_name')}
              placeholder={t('drawing.bom_panel.template_name')}
              onChange={event => setTemplateName(event.currentTarget.value)}
            />
            <button
              type="button"
              className="assembly-mates__apply-button"
              onClick={async () => {
                if (await run(bomTemplateSaveCommand(templateName))) setTemplateName('');
              }}
            >
              {t('drawing.bom_panel.save_template')}
            </button>
          </div>
        </div>
      ) : null}
      {bom !== null && !bom.rollup ? (
        <div className="drawing-bom-panel__template">
          <h3 className="sw-tree__group">{t('drawing.bom_panel.definitions')}</h3>
          {bom.extraColumns.map(column => (
            <div key={`bom-column:${column.key}`} className="drawing-bom-panel__row">
              <span className="sw-tree__meta">{column.key}</span>
              <span className="drawing-bom-panel__part">{column.header}</span>
              <button
                type="button"
                className="assembly-mates__delete"
                aria-label={t('drawing.bom_panel.delete_column')}
                onClick={() => void run(bomColumnDeleteCommand(column.key))}
              >
                ×
              </button>
            </div>
          ))}
          <div className="drawing-bom-panel__row">
            <input
              type="text"
              className="drawing-bom-panel__key"
              value={newKey}
              aria-label={t('drawing.bom_panel.key')}
              placeholder="DESCRIPTION"
              onChange={event => setNewKey(event.currentTarget.value)}
            />
            <input
              type="text"
              className="drawing-bom-panel__header"
              value={newHeader}
              aria-label={t('drawing.bom_panel.header')}
              placeholder={t('drawing.bom_panel.header')}
              onChange={event => setNewHeader(event.currentTarget.value)}
            />
            <button
              type="button"
              className="assembly-mates__apply-button"
              onClick={async () => {
                if (await run(bomColumnAddCommand(newKey, newHeader))) {
                  setNewKey('');
                  setNewHeader('');
                }
              }}
            >
              {t('drawing.bom_panel.add_column')}
            </button>
          </div>
        </div>
      ) : null}
      {bom !== null ? (
        <div className="drawing-bom-panel__template">
          <h3 className="sw-tree__group">{t('drawing.bom_panel.derived_title')}</h3>
          {bom.derivedColumns.length === 0 ? (
            <p className="concept-panel__hint">{t('drawing.bom_panel.derived_empty')}</p>
          ) : null}
          {bom.derivedColumns.map(column => (
            <div key={`bom-derived-column:${column.key}`} className="drawing-bom-panel__row">
              <span className="sw-tree__meta">{column.key}</span>
              <span className="drawing-bom-panel__part">{column.header}</span>
              <span className="sw-tree__meta">{column.source}</span>
              <button
                type="button"
                className="assembly-mates__delete"
                disabled={bom?.rollup === true}
                aria-label={t('drawing.bom_panel.derived_delete')}
                onClick={() => void run(bomDerivedDeleteCommand(column.key))}
              >
                ×
              </button>
            </div>
          ))}
          <div className="drawing-bom-panel__row">
            <input
              type="text"
              className="drawing-bom-panel__key"
              value={derivedKey}
              disabled={bom?.rollup === true}
              aria-label={t('drawing.bom_panel.derived_key')}
              placeholder={t('drawing.bom_panel.derived_key')}
              onChange={event => setDerivedKey(event.currentTarget.value)}
            />
            <input
              type="text"
              className="drawing-bom-panel__header"
              value={derivedHeader}
              disabled={bom?.rollup === true}
              aria-label={t('drawing.bom_panel.derived_header')}
              placeholder={t('drawing.bom_panel.derived_header')}
              onChange={event => setDerivedHeader(event.currentTarget.value)}
            />
            <input
              type="text"
              className="drawing-bom-panel__key"
              value={derivedSource}
              disabled={bom?.rollup === true}
              aria-label={t('drawing.bom_panel.derived_source')}
              placeholder={t('drawing.bom_panel.derived_source')}
              onChange={event => setDerivedSource(event.currentTarget.value)}
            />
            <button
              type="button"
              className="assembly-mates__apply-button"
              disabled={bom?.rollup === true}
              onClick={async () => {
                const command = bomDerivedAddCommand(derivedKey, derivedHeader, derivedSource);
                if (command === null) {
                  setError(t('drawing.bom_panel.derived_invalid'));
                  return;
                }
                if (await run(command)) {
                  setDerivedKey('');
                  setDerivedHeader('');
                  setDerivedSource('');
                }
              }}
            >
              {t('drawing.bom_panel.derived_add')}
            </button>
          </div>
        </div>
      ) : null}
      {bom !== null && !bom.rollup && template !== null ? (
        <div className="drawing-bom-panel__template">
          <h3 className="sw-tree__group">{t('drawing.bom_panel.format')}</h3>
          {COLUMNS.map((slot, index) => (
            <div key={`bom-template:${slot}`} className="drawing-bom-panel__row">
              <span className="sw-tree__meta">{slot}</span>
              <input
                type="text"
                className="drawing-bom-panel__header"
                value={template.headers[index]}
                aria-label={`${t('drawing.bom_panel.header')} ${slot}`}
                onChange={event => setColumnField(slot, 'headers', event.currentTarget.value)}
              />
              <input
                type="number"
                className="drawing-bom-panel__width"
                min={8}
                max={200}
                step={1}
                value={template.widths[index]}
                aria-label={`${t('drawing.bom_panel.width')} ${slot}`}
                onChange={event => setColumnField(slot, 'widths', event.currentTarget.value)}
              />
              <button
                type="button"
                className="assembly-mates__apply-button"
                onClick={() => void applyColumn(slot, index)}
              >
                {t('drawing.bom_panel.apply')}
              </button>
            </div>
          ))}
          <div className="drawing-bom-panel__row">
            <span className="sw-tree__meta">{t('drawing.bom_panel.height')}</span>
            <input
              type="number"
              min={1.5}
              max={12}
              step={0.5}
              value={template.height}
              aria-label={t('drawing.bom_panel.height')}
              onChange={event =>
                setTemplate(current =>
                  current === null ? current : { ...current, height: event.currentTarget.value },
                )
              }
            />
            <button
              type="button"
              className="assembly-mates__apply-button"
              onClick={() => void run(bomTemplateHeightCommand(template.height))}
            >
              {t('drawing.bom_panel.apply')}
            </button>
            <button
              type="button"
              className="assembly-mates__delete"
              onClick={() => void run(bomTemplateResetCommand())}
            >
              {t('drawing.bom_panel.reset')}
            </button>
          </div>
        </div>
      ) : null}
    </div>
  );
}
