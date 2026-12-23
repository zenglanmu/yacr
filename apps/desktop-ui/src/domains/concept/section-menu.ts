// Shared Section Plane item for View > Display and the Large Tool Set column.
//
// Both surfaces render the same `RibbonItem`: the parent keeps the bare
// `SECTIONPLANE` toggle for the command catalog, shortcuts and Help Center; the
// five typed rows below are the option forms the command line already admits.
// `SET` needs an origin and a normal, so its row opens the numeric dialog (a
// real shell action) instead of carrying fabricated coordinates.
import type { RibbonItem } from '../../ribbon/ribbon-model.ts';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';

export const SECTION_PLANE_VARIANTS: readonly RibbonItem[] = Object.freeze([
  {
    id: 'SECTIONPLANE ON',
    labelKey: 'concept.tool.section_plane_on',
    icon: 'eye',
    command: 'SECTIONPLANE ON',
  },
  {
    id: 'SECTIONPLANE OFF',
    labelKey: 'concept.tool.section_plane_off',
    icon: 'eyeOff',
    command: 'SECTIONPLANE OFF',
  },
  {
    id: 'SECTIONPLANE TOGGLE',
    labelKey: 'concept.tool.section_plane_toggle',
    icon: 'view',
    command: 'SECTIONPLANE TOGGLE',
  },
  {
    id: 'SECTIONPLANE LIST',
    labelKey: 'concept.tool.section_plane_list',
    icon: 'list',
    command: 'SECTIONPLANE LIST',
  },
  {
    id: 'SECTIONPLANE CLEAR',
    labelKey: 'concept.tool.section_plane_clear',
    icon: 'trash',
    command: 'SECTIONPLANE CLEAR',
  },
  {
    id: 'SECTIONPLANE SET',
    labelKey: 'concept.tool.section_plane_set',
    icon: 'settings',
    action: SHELL_ACTIONS.conceptSectionPlane,
  },
]);

export const SECTION_PLANE_ITEM: RibbonItem = Object.freeze({
  id: 'SECTIONPLANES',
  labelKey: 'concept.tool.section_plane',
  icon: 'view',
  command: 'SECTIONPLANE',
  variants: SECTION_PLANE_VARIANTS,
});
