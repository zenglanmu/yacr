// AutoCAD 2024 Drafting Settings > Polar Tracking page.
//
// The host models none of these settings (no polar tracking state is reported in
// cad_status), so every official 2024 field is a disabled placeholder:
// Polar Tracking On (F10), Polar Angle Settings (Increment angle, Additional
// angles with its list and New/Delete), Object Snap Tracking Settings and
// Polar Angle measurement. Nothing on this page writes a sysvar.
import { POLAR_TRACKING_PLACEHOLDERS } from './drafting-settings-fields.ts';
import {
  DraftingSettingsBoundary,
  PendingLayout,
} from './drafting-settings-placeholders.tsx';

export function PolarTrackingTab() {
  return (
    <>
      <PendingLayout layout={POLAR_TRACKING_PLACEHOLDERS} />
      <DraftingSettingsBoundary messageKey="drafting_settings.unmodelled.polar_tracking" />
      <DraftingSettingsBoundary messageKey="drafting_settings.unmodelled.object_snap_tracking_settings" />
    </>
  );
}
