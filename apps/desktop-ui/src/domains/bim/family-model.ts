// The BIM Families tray panel's pure model.
//
// The list is the host's own `cad_status.bimFamilies` projection. Sorting is
// presentation-only (family name then source, type name then id) and parameter
// rows keep the host's order; the panel never invents a family or writes the
// projection locally (parameter edits go through the host `FAMILYTYPEEDIT`
// command and arrive back on the next status push).
import type {
  CadBimFamilyParameterStatus,
  CadBimFamilyStatus,
  CadBimFamilyTypeStatus,
} from '../../cad/cad-status-drawing.ts';
import type { Translator } from '../../i18n.ts';
import { FAMILY_NO_INSTANCES } from '../../bim/family-select.ts';

/** How many parameter rows one type shows before the "more" sentence. */
export const FAMILY_PARAMETER_LIMIT = 40;

/** One family type prepared for rendering. */
export interface FamilyTypeView {
  readonly id: string;
  readonly name: string;
  readonly category: string | null;
  readonly typeClass: string | null;
  readonly source: string;
  readonly instanceCount: number;
  readonly parameterCount: number;
  readonly parameters: readonly CadBimFamilyParameterStatus[];
  readonly shownParameters: readonly CadBimFamilyParameterStatus[];
  readonly moreParameters: number;
}

/** One family group prepared for rendering. */
export interface FamilyView {
  readonly name: string;
  readonly category: string | null;
  readonly source: string;
  readonly types: readonly FamilyTypeView[];
}

function typeView(type: CadBimFamilyTypeStatus): FamilyTypeView {
  const parameters = Array.isArray(type.parameters) ? type.parameters : [];
  const shownParameters = parameters.slice(0, FAMILY_PARAMETER_LIMIT);
  const reported = Math.max(parameters.length, type.parameterCount);
  return {
    id: type.id,
    name: type.name,
    category: type.category,
    typeClass: type.class,
    source: type.source,
    instanceCount: type.instanceCount,
    parameterCount: type.parameterCount,
    parameters,
    shownParameters,
    moreParameters: Math.max(0, reported - shownParameters.length),
  };
}

/** Sort the host projection into the panel's stable presentation order. */
export function familyViews(
  families: readonly CadBimFamilyStatus[] | null | undefined,
): readonly FamilyView[] {
  const list = Array.isArray(families) ? families : [];
  return [...list]
    .sort((a, b) => a.name.localeCompare(b.name) || a.source.localeCompare(b.source))
    .map(family => ({
      name: family.name,
      category: family.category,
      source: family.source,
      types: [...family.types]
        .sort((a, b) => a.name.localeCompare(b.name) || a.id.localeCompare(b.id))
        .map(typeView),
    }));
}

/**
 * The sentence for one selection failure.
 *
 * A host refusal is shown verbatim inside the shared failure sentence; the local
 * empty-type reason uses its own catalog sentence.
 */
export function familySelectErrorText(t: Translator, reason: string): string {
  return reason === FAMILY_NO_INSTANCES
    ? t('bim.families.no_instances')
    : t('bim.families.select_failed', { reason });
}
