// Validators for the additive `cad_status.weldProfiles` block.
import type { CadWeldProfileStatus } from './cad-status-types.ts';

/** Whether `raw` is a finite positive number. */
function positiveFinite(raw: unknown): raw is number {
  return typeof raw === 'number' && Number.isFinite(raw) && raw > 0;
}

/** Whether `value` is one well-formed document weldment profile row. */
export function isWeldProfile(value: unknown): value is CadWeldProfileStatus {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const row = value as Record<string, unknown>;
  if (typeof row.name !== 'string' || row.name.length === 0) return false;
  if (row.kind !== 'rect' && row.kind !== 'tube') return false;
  if (!positiveFinite(row.width) || !positiveFinite(row.height)) return false;
  if (row.wall !== undefined && row.wall !== null && !positiveFinite(row.wall)) return false;
  if (row.kind === 'tube' && (!positiveFinite(row.wall) || row.width !== row.height)) return false;
  return true;
}

/** Whether `value` is the whole `weldProfiles[]` block. */
export function isWeldProfiles(value: unknown): value is readonly CadWeldProfileStatus[] {
  return Array.isArray(value) && value.every(isWeldProfile);
}
