// Validators for the additive `cad_status.assemblies` block.

type CadAssemblyStatusShape = { readonly name: string; readonly memberCount: number };

/** Whether `value` is one well-formed document assembly row. */
export function isAssemblyStatus(value: unknown): value is CadAssemblyStatusShape {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const row = value as Record<string, unknown>;
  if (typeof row.name !== 'string' || row.name.length === 0) return false;
  return typeof row.memberCount === 'number'
    && Number.isSafeInteger(row.memberCount)
    && row.memberCount >= 0;
}

/** Whether `value` is the whole `assemblies[]` block: an array of rows. */
export function isAssemblies(value: unknown): value is readonly CadAssemblyStatusShape[] {
  return Array.isArray(value) && value.every(isAssemblyStatus);
}
