// The mechanical heads-up view toolbar's data.
//
// Pure data so the contract test can walk the same list without a DOM. The
// component only binds these rows to the shell (`canCommand`, `runCommand`,
// `runStandardView`); there is no second dispatch table.
import type { IconName } from '../../icons.tsx';

export interface ViewButton {
  readonly id: string;
  readonly labelKey: string;
  readonly icon: IconName;
  readonly command?: string;
  readonly standardView?: 'isometric';
}

/** The toolbar rows, in the reference's left-to-right order. */
export const MECHANICAL_HEADSUP_ITEMS: readonly ViewButton[] = Object.freeze([
  { id: 'mechanical.headsup.isometric', labelKey: 'view.standard.isometric', icon: 'viewIsometric', standardView: 'isometric' },
  { id: 'mechanical.headsup.style', labelKey: 'draw.kind.vscurrent', icon: 'view', command: 'VSCURRENT' },
  { id: 'mechanical.headsup.section', labelKey: 'concept.tool.section_plane', icon: 'viewTop', command: 'SECTIONPLANE' },
  { id: 'mechanical.headsup.fit', labelKey: 'toolbar.zoom_extents', icon: 'fit', command: 'FIT' },
  { id: 'mechanical.headsup.previous', labelKey: 'toolbar.zoom_previous', icon: 'zoomPrevious', command: 'VIEWBACK' },
  { id: 'mechanical.headsup.orbit', labelKey: 'view.orbit_label', icon: 'orbit', command: 'ORBIT' },
  { id: 'mechanical.headsup.pan', labelKey: 'toolbar.pan', icon: 'pan', command: 'PAN' },
  { id: 'mechanical.headsup.zoomin', labelKey: 'toolbar.zoom_in', icon: 'zoomIn', command: 'ZOOMIN' },
  { id: 'mechanical.headsup.zoomout', labelKey: 'toolbar.zoom_out', icon: 'zoomOut', command: 'ZOOMOUT' },
]);
