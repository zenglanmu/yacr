// Export PDF dialog model (pure data, no React/DOM).
//
// Bare `EXPORTPDF` opens this path prompt in the chrome; the typed
// `EXPORTPDF <path.pdf>` line is the host command that renders every non-empty
// paper-space layout into one multi-page PDF and writes it through the host's
// named-file channel. The dialog only collects one destination path and submits
// that same typed line — it never touches the filesystem itself, so a browser
// carrier refuses with the host's `unsupported-runtime: exportpdf` marker.

/**
 * Whether typed text is the bare Export PDF dialog selector.
 *
 * Only exactly one token (whitespace-trimmed, case-insensitive) matches. Any
 * argument form (`EXPORTPDF /path/sheets.pdf`) stays a router line.
 */
export function isExportPdfDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'EXPORTPDF';
}

/** Whether `path` is one destination path ending in `.pdf` (case-insensitive). */
export function exportPdfPathValid(path: string): boolean {
  const trimmed = path.trim();
  if (trimmed === '') return false;
  if (/[\u0000-\u001f\u007f-\u009f]/.test(trimmed)) return false;
  return trimmed.toLowerCase().endsWith('.pdf');
}

/**
 * The typed `EXPORTPDF <path.pdf>` line, or `null` outside the grammar.
 *
 * The whole trimmed remainder is the path (it may contain spaces); the host
 * command keeps the tail's typed case.
 */
export function exportPdfCommand(path: string): string | null {
  const trimmed = path.trim();
  return exportPdfPathValid(trimmed) ? `EXPORTPDF ${trimmed}` : null;
}
