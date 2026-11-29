// The weldment structural-member write line used by the FeatureManager and its
// tests. The host owns the geometry: only vertical selected lines are welded and
// the command refuses anything else by name.
export function structuralMemberCommand(size: string | number): string | null {
  const parsed = typeof size === 'number' ? size : Number(size);
  if (!Number.isFinite(parsed) || parsed < 1 || parsed > 200) return null;
  return `STRUCTURALMEMBER ${parsed}`;
}

/** The end-cap write line: closes the selected structural members. */
export function endCapCommand(thickness: string | number): string | null {
  const parsed = typeof thickness === 'number' ? thickness : Number(thickness);
  if (!Number.isFinite(parsed) || parsed < 0.5 || parsed > 50) return null;
  return `ENDCAP ${parsed}`;
}

/** The gusset write line: a triangular plate between two selected members. */
export function gussetCommand(
  height: string | number,
  thickness: string | number,
): string | null {
  const h = typeof height === 'number' ? height : Number(height);
  const t = typeof thickness === 'number' ? thickness : Number(thickness);
  if (!Number.isFinite(h) || h < 1 || h > 500) return null;
  if (!Number.isFinite(t) || t < 0.5 || t > 50) return null;
  return `GUSSET ${h} ${t}`;
}

/** The weld-bead write line: a fillet bead between two selected members. */
export function weldBeadCommand(
  leg: string | number,
  length: string | number,
): string | null {
  const l = typeof leg === 'number' ? leg : Number(leg);
  const n = typeof length === 'number' ? length : Number(length);
  if (!Number.isFinite(l) || l < 1 || l > 50) return null;
  if (!Number.isFinite(n) || n <= 0) return null;
  return `WELDBEAD ${l} ${n}`;
}

function profileName(name: string): string | null {
  const token = name.trim();
  return /^[A-Za-z0-9_.-]{1,32}$/.test(token) ? token : null;
}

/** `WELDPROFILE ADD <name> RECT <w> <h>` or `null`. */
export function weldProfileAddRectCommand(name: string, width: string | number, height: string | number): string | null {
  const token = profileName(name);
  const w = typeof width === 'number' ? width : Number(width);
  const h = typeof height === 'number' ? height : Number(height);
  if (token === null) return null;
  if (!Number.isFinite(w) || w < 1 || w > 500) return null;
  if (!Number.isFinite(h) || h < 1 || h > 500) return null;
  return `WELDPROFILE ADD ${token} RECT ${w} ${h}`;
}

/** `WELDPROFILE ADD <name> TUBE <size> <wall>` or `null`. */
export function weldProfileAddTubeCommand(name: string, size: string | number, wall: string | number): string | null {
  const token = profileName(name);
  const s = typeof size === 'number' ? size : Number(size);
  const t = typeof wall === 'number' ? wall : Number(wall);
  if (token === null) return null;
  if (!Number.isFinite(s) || s < 1 || s > 500) return null;
  if (!Number.isFinite(t) || t <= 0 || t * 2 >= s) return null;
  return `WELDPROFILE ADD ${token} TUBE ${s} ${t}`;
}

export function weldProfileRenameCommand(from: string, to: string): string | null {
  const oldName = profileName(from);
  const newName = profileName(to);
  if (oldName === null || newName === null) return null;
  return `WELDPROFILE RENAME ${oldName} ${newName}`;
}

export function weldProfileDeleteCommand(name: string): string | null {
  const token = profileName(name);
  return token === null ? null : `WELDPROFILE DELETE ${token}`;
}

/** `STRUCTURALMEMBER PROFILE <name>` or `null`. */
export function structuralMemberProfileCommand(name: string): string | null {
  const token = profileName(name);
  return token === null ? null : `STRUCTURALMEMBER PROFILE ${token}`;
}

/** `ENDTRIM <angle>`: fixed-angle cut on the selected square members. */
export function endTrimCommand(angle: string | number): string | null {
  const parsed = typeof angle === 'number' ? angle : Number(angle);
  if (!Number.isFinite(parsed) || parsed <= 0 || parsed > 60) return null;
  return `ENDTRIM ${parsed}`;
}

/** `WELDSYMBOL <kind> <length> <angle>` or `null`. */
export function weldSymbolCommand(
  kind: string,
  length: string | number,
  angle: string | number,
): string | null {
  const token = kind.trim().toUpperCase();
  if (!['FILLET', 'SQUARE', 'V', 'BEVEL', 'U', 'J'].includes(token)) return null;
  const l = typeof length === 'number' ? length : Number(length);
  const a = typeof angle === 'number' ? angle : Number(angle);
  if (!Number.isFinite(l) || l <= 0 || l > 1000) return null;
  if (!Number.isFinite(a) || a < 0 || a > 90) return null;
  return `WELDSYMBOL ${token} ${l} ${a}`;
}
