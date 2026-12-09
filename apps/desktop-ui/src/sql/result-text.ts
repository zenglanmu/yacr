// Plain-text and CSV serialization for the SQL result grid.
//
// Copy uses TSV (what a spreadsheet pastes cell-for-cell); export uses RFC 4180
// CSV. A cell's embedded tab/newline is flattened to one space in the TSV path
// so a pasted block keeps its rectangular shape. CSV keeps the real newline
// inside a quoted field, and a leading UTF-8 BOM is added only to the downloaded
// text (Excel detects the encoding from it); the copy path stays BOM-free.
//
// `downloadTextFile` is deliberately the browser primitive (Blob + `<a
// download>`), the same carrier-independent path the chrome already uses for a
// user-initiated download. It returns `false` when the document/URL surface is
// missing instead of pretending a file was written.

import type { SqlScalar } from './client.ts';

/** One cell as CSV text: `NULL` becomes an empty field. */
function csvCell(value: SqlScalar): string {
  const text = value === null ? '' : String(value);
  return /[",\r\n]/.test(text) ? `"${text.replaceAll('"', '""')}"` : text;
}

/** One cell as TSV text: `NULL` is empty; tabs/newlines become spaces. */
function tsvCell(value: SqlScalar): string {
  if (value === null) return '';
  return String(value).replaceAll(/[\t\r\n]+/g, ' ');
}

/** A result table as RFC 4180 CSV (CRLF line endings, header included). */
export function csvText(
  columns: readonly string[],
  rows: readonly (readonly SqlScalar[])[],
): string {
  const lines = [columns, ...rows].map(row => row.map(csvCell).join(','));
  return lines.join('\r\n');
}

/** A result table as spreadsheet-friendly TSV (header included). */
export function tsvText(
  columns: readonly string[],
  rows: readonly (readonly SqlScalar[])[],
): string {
  const lines = [columns, ...rows].map(row => row.map(tsvCell).join('\t'));
  return lines.join('\n');
}

/** The CSV payload offered as a file download (with the UTF-8 BOM). */
export function csvDownloadText(
  columns: readonly string[],
  rows: readonly (readonly SqlScalar[])[],
): string {
  return `\uFEFF${csvText(columns, rows)}`;
}

/** A stable, filesystem-safe name for one exported query. */
export function exportFileName(table: string | null, now: Date = new Date()): string {
  const stamp = now.toISOString().replaceAll(/[:.]/g, '-');
  const source = (table ?? 'result').replaceAll(/[^A-Za-z0-9._-]+/g, '_') || 'result';
  return `yacr-sql-${source}-${stamp}.csv`;
}

/** The document/URL/Blob surface the download needs (injectable for tests). */
export interface DownloadEnvironment {
  readonly document?: Document | null;
  readonly url?: Pick<typeof URL, 'createObjectURL' | 'revokeObjectURL'> | null;
  readonly blob?: (parts: readonly BlobPart[], options: BlobPropertyBag) => Blob;
}

function readDocument(env: DownloadEnvironment): Document | null {
  if (env.document !== undefined) return env.document;
  return typeof document === 'undefined' ? null : document;
}

function readUrl(env: DownloadEnvironment): DownloadEnvironment['url'] {
  if (env.url !== undefined) return env.url;
  return typeof URL === 'undefined' ? null : URL;
}

/**
 * Trigger a browser download of `text`.
 *
 * `true` only when the anchor was created and clicked; the browser may still
 * cancel the save, which this layer cannot observe. `false` means the host has
 * no document/URL surface, so no download could be started.
 */
export function downloadTextFile(
  filename: string,
  text: string,
  mimeType: string,
  env: DownloadEnvironment = {},
): boolean {
  const doc = readDocument(env);
  const url = readUrl(env);
  if (!doc || !url || typeof url.createObjectURL !== 'function') return false;
  let href = '';
  try {
    const blob =
      env.blob?.( [text], { type: mimeType }) ??
      new Blob([text], { type: mimeType });
    href = url.createObjectURL(blob);
    const anchor = doc.createElement('a');
    anchor.href = href;
    anchor.download = filename;
    anchor.setAttribute('download', filename);
    anchor.style.display = 'none';
    doc.body.appendChild(anchor);
    anchor.click();
    anchor.remove();
    return true;
  } catch {
    return false;
  } finally {
    if (href.length > 0) {
      // Let the navigation start before dropping the URL; revoking in the same
      // task can cancel the save in some WebKit builds.
      setTimeout(() => {
        try {
          url.revokeObjectURL(href);
        } catch {
          // The click already started; a refused revoke is not a failed export.
        }
      }, 0);
    }
  }
}
