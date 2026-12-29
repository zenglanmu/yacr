// Split out of `TableStyleDialog.tsx` (piece 2) to keep both files within the 500-line gate.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  TABLE_ROW_KEYS,
  tableRowLinked,
  tableStyleCopyName,
  tableStyleCreatePlan,
  tableStyleDraft,
  tableStyleNewDraftPlan,
  tableStylePlan,
  tableStyleState,
} from '../cad/table-style.ts';
import type { TableRowDraft, TableRowKey, TableStyleDraft } from '../cad/table-style.ts';
import {
  TABLE_STYLE_LIST_FILTERS,
  TABLE_STYLE_MANAGER_ACTIONS,
} from '../cad/table-style-layout.ts';
import type { TableStyleTabId } from '../cad/table-style-layout.ts';
import type { CadTableStyleStatus } from '../cad/cad-status.ts';
import { textStyleRows } from '../properties/text-style.ts';
import { TableStyleModifyDialog } from './TableStyleModifyDialog.tsx';
import './table-style.css';


export interface TableStyleDialogProps {
  readonly onClose: () => void;
}

type DialogMode = 'manager' | 'create' | 'new' | 'modify';

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

/** Standard ACI palette entries used only to colour the preview sample. */
const PREVIEW_ACI_COLORS: Readonly<Record<string, string>> = Object.freeze({
  '1': '#ff0000',
  '2': '#ffff00',
  '3': '#00ff00',
  '4': '#00ffff',
  '5': '#0000ff',
  '6': '#ff00ff',
  '8': '#808080',
  '9': '#c0c0c0',
});

function previewColor(token: string): string | undefined {
  const value = token.trim();
  if (/^#[0-9a-fA-F]{6}$/.test(value)) return value;
  const match = /^aci:(\d+)$/.exec(value);
  return match === null ? undefined : PREVIEW_ACI_COLORS[match[1]];
}

function TableStylePreview({
  style,
  draft,
  heading = true,
}: {
  readonly style: CadTableStyleStatus;
  readonly draft: TableStyleDraft;
  readonly heading?: boolean;
}) {
  const { t } = useI18n();
  // The preview draws the table from the real draft values: visible row sets
  // in table direction order, the three sample columns and each row's
  // alignment, colours and four edge visibilities. Nothing here is invented
  // drawing data — it mirrors the selected style snapshot.
  const order: TableRowKey[] = draft.direction === 'up'
    ? ['data', 'header', 'title']
    : ['title', 'header', 'data'];
  const visibleRows = order.filter(kind => kind === 'data'
    || (kind === 'title' ? draft.titleShown : draft.headerShown));
  const previewLabel = `${t('table_style.preview_of')} ${style.name}`;
  return (
    <div className="table-style__preview-wrap">
      {heading ? (
        <h3 className="table-style__section table-style__preview-head">
          {t('table_style.preview_of')} <span title={style.name}>{style.name}</span>
        </h3>
      ) : null}
      <div
        className="table-style__preview"
        role="img"
        aria-label={previewLabel}
        data-preview-table="true"
        data-direction={draft.direction}
      >
        {visibleRows.map(kind => {
          const row = draft.rows[kind];
          const fill = previewColor(row.fillColor);
          const ink = previewColor(row.textColor);
          const border = previewColor(row.borderColor) ?? 'currentColor';
          const edge = (side: 'top' | 'right' | 'bottom' | 'left') => (
            row.borders[side].visible ? `1px solid ${border}` : '1px solid transparent'
          );
          const cellStyle: React.CSSProperties = {
            borderTop: edge('top'),
            borderRight: edge('right'),
            borderBottom: edge('bottom'),
            borderLeft: edge('left'),
            justifyContent: row.alignment.endsWith('L')
              ? 'flex-start'
              : row.alignment.endsWith('R') ? 'flex-end' : 'center',
            alignItems: row.alignment.startsWith('T')
              ? 'flex-start'
              : row.alignment.startsWith('B') ? 'flex-end' : 'center',
            ...(fill === undefined ? {} : { background: fill }),
            ...(ink === undefined ? {} : { color: ink }),
          };
          const cellLabel = t(`table_style.row.${kind}`);
          if (kind === 'title') {
            return (
              <div key={kind} className="table-style__preview-row" data-row={kind}>
                <span
                  className="table-style__preview-cell table-style__preview-cell--title"
                  style={cellStyle}
                >
                  {cellLabel}
                </span>
              </div>
            );
          }
          return (
            <div key={kind} className="table-style__preview-row" data-row={kind}>
              {[0, 1, 2].map(column => (
                <span key={column} className="table-style__preview-cell" style={cellStyle}>
                  {cellLabel}
                </span>
              ))}
            </div>
          );
        })}
      </div>
    </div>
  );
}
export { PREVIEW_ACI_COLORS, TableStylePreview, previewColor, reasonText };
export type { DialogMode };
