// AutoCAD 2024 Drafting Settings > 3D Object Snap page.
//
// 3D object snap (the F4 switch, the 7 Object Snap modes and the 8 Point Cloud
// modes) is not modelled by this host, so every control is a disabled
// placeholder rendered from `OBJECT_SNAP_3D_PLACEHOLDERS`.
import { OBJECT_SNAP_3D_PLACEHOLDERS } from './drafting-settings-fields.ts';
import {
  DraftingSettingsBoundary,
  PendingLayout,
} from './drafting-settings-placeholders.tsx';

export function ObjectSnap3DTab() {
  return (
    <>
      <PendingLayout layout={OBJECT_SNAP_3D_PLACEHOLDERS} />
      <DraftingSettingsBoundary messageKey="drafting_settings.unmodelled.object_snap_3d" />
    </>
  );
}
