// Strict validation of the PICKADD row in `cad_status.systemVariables[]`.
//
// The generic row parser in `cad-status-parse.ts` enforces the row shape; this
// module pins the PICKADD domain the Properties top-bar toggle relies on: a
// live PICKADD row must be an `integer` whose value is a strict `0`..`3`
// integer. An absent row is allowed (older host or no document). An absent
// value must carry its reason with no kind, exactly like any absent row.

export function parsePickAddStatus(raw: unknown): void {
  if (raw === undefined) return;
  if (!Array.isArray(raw)) throw Error('CAD_STATUS_INVALID');
  const row = raw.find((item) => {
    if (!item || typeof item !== 'object' || Array.isArray(item)) return false;
    return (item as Record<string, unknown>).name === 'PICKADD';
  });
  if (row === undefined) return;
  const record = row as Record<string, unknown>;
  if (record.value === null) {
    if (record.kind !== null
      || typeof record.absent !== 'string'
      || record.absent.trim().length === 0) {
      throw Error('CAD_STATUS_INVALID');
    }
    return;
  }
  if (record.kind !== 'integer' || typeof record.value !== 'string'
    || !/^[0-3]$/.test(record.value.trim())) {
    throw Error('CAD_STATUS_INVALID');
  }
}
