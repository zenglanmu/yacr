// The BIM link-model panel's pure model: validation and command construction.
//
// The host owns the user-named file read, the format probe, every document
// semantic refusal and the linked-reference write. These helpers only answer
// whether the typed path has a usable shape for one target format and build
// the typed line. No DOM, no React, no I/O and no local file access.

/** The two link targets this panel can emit. */
export type LinkFormat = 'ifc' | 'rvt';

/** The i18n key shown when the typed model path is unusable. */
export const LINK_INVALID_KEY = 'bim.link.invalid';

const CONTROL_CHARS = /[\u0000-\u001f\u007f-\u009f]/;

/** Whether a value names one of the panel's link formats. */
export function isLinkFormat(value: unknown): value is LinkFormat {
  return value === 'ifc' || value === 'rvt';
}

function isLinkPath(path: string, format: LinkFormat): boolean {
  if (path === '' || CONTROL_CHARS.test(path)) return false;
  const lower = path.toLowerCase();
  if (format === 'ifc') return lower.endsWith('.ifc');
  return lower.endsWith('.rvt') || lower.endsWith('.rte');
}

/** Trim and validate a path for one format; null when unusable. */
export function normalizedLinkPath(path: string, format: LinkFormat | string): string | null {
  if (!isLinkFormat(format)) return null;
  const trimmed = path.trim();
  return isLinkPath(trimmed, format) ? trimmed : null;
}

/**
 * `LINKIFC <path>` or `LINKREVIT <path>`, or null for an unusable path.
 * The whole trimmed path is one argument (it may contain spaces); quotes are
 * kept verbatim and never stripped. The host still owns the file read, the
 * parse and the refusal sentence.
 */
export function linkCommand(path: string, format: LinkFormat | string): string | null {
  const normalized = normalizedLinkPath(path, format);
  if (normalized === null || !isLinkFormat(format)) return null;
  return format === 'ifc' ? `LINKIFC ${normalized}` : `LINKREVIT ${normalized}`;
}

/** `LINKIFC <path>`, or null for a path that is not a `.ifc` file. */
export function linkIfcCommand(path: string): string | null {
  return linkCommand(path, 'ifc');
}

/** `LINKREVIT <path>`, or null for a path that is not a `.rvt`/`.rte` file. */
export function linkRevitCommand(path: string): string | null {
  return linkCommand(path, 'rvt');
}

/**
 * The i18n key for an unusable path under one format, or null when the path is
 * usable, empty (the hint stays quiet before typing) or no format is named
 * (an empty or unknown format is not applicable).
 */
export function linkPathError(path: string, format: string | null): string | null {
  if (!isLinkFormat(format)) return null;
  if (path.trim() === '') return null;
  return normalizedLinkPath(path, format) === null ? LINK_INVALID_KEY : null;
}
