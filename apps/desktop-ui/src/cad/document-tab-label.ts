// Drawing-tab label derivation.
//
// The host's `cad_status.documentLabel` is the authoritative document identity
// and may be an absolute path (`--open /home/…/drawing.dwg`) or a bare name from
// a browser upload (`drawing.dwg`). AutoCAD's file tabs show the drawing name,
// not the directory it lives in, so the tab renders the final path segment and
// keeps the host's full label in the tab's `title` for the exact identity.

/**
 * The drawing name a tab shows for a host document label.
 *
 * `null`/empty stays `null` (no document); a trailing slash is ignored; a bare
 * name is returned unchanged. Only the last path segment is shown, and an
 * anomalous label (only separators) falls back to the raw host string rather
 * than inventing a name.
 */
export function documentTabLabel(raw: string | null | undefined): string | null {
  if (typeof raw !== 'string' || raw.length === 0) return null;
  const trimmed = raw.replace(/[\\/]+$/, '');
  if (trimmed.length === 0) return raw;
  const parts = trimmed.split(/[\\/]/);
  const name = parts[parts.length - 1];
  return name.length > 0 ? name : raw;
}
