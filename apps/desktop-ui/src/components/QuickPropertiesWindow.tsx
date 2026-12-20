// AutoCAD Quick Properties floating palette.
//
// Desktop-only compact surface: one viewport floating window (`FloatingWindow`)
// holding the same `PropertiesPalette` state machine with `variant="quick"`,
// which filters rows to the common Quick Properties subset. It paints above the
// drawing without changing the native CAD partition rect; the full Properties
// palette remains one header button away.
//
// Placement follows the host's QPLOCATION: 0 (cursor-dependent) anchors an
// untouched window in the configured quadrant at the configured pixel distance
// from the last pointer position, clamped to the viewport; 1 (static) or a host
// that does not report it keeps the fixed default placement.
// The pointer tracker lives in `quick-properties-position.ts` and starts at
// module load, so a pointer move that happens before the first automatic
// display (window not mounted yet) is already recorded. A user-dragged window
// keeps its dragged geometry (FloatingWindow `touched`).
import React from 'react';
import { useI18n, useShell } from '../context.ts';
import { FloatingWindow } from './FloatingWindow.tsx';
import { PropertiesPalette } from './PropertiesPalette.tsx';
import { closeQuickPropertiesPanel } from '../properties/quick-properties-panel.ts';
import {
  QUICK_PROPERTIES_MAX_WIDTH,
  QUICK_PROPERTIES_MIN_WIDTH,
} from '../properties/quick-properties.ts';
import { statusQpLocation } from '../cad/cad-status-shape.ts';
import { statusQuickPropertiesConfig } from '../cad/quick-properties-config.ts';
import {
  lastQuickPropertiesPointer,
  quickPropertiesGeometryForLocation,
} from '../properties/quick-properties-position.ts';
import './quick-properties.css';

export function QuickPropertiesWindow() {
  const { t } = useI18n();
  const shell = useShell();
  const qpLocation = statusQpLocation(shell.status);
  const qpConfig = statusQuickPropertiesConfig(shell.status);
  // Remounting on a QPLOCATION or quadrant/distance change lets FloatingWindow
  // re-apply the default placement while the window is untouched (a
  // user-dragged window keeps its geometry). Pointer moves never remount.
  const placementKey = [
    qpLocation === null ? 'unknown' : String(qpLocation),
    qpConfig === null ? 'default' : `${qpConfig.quadrant}:${qpConfig.distancePx}`,
  ].join(':');
  return (
    <FloatingWindow
      key={`quick-properties-placement-${placementKey}`}
      windowKey="quick-properties"
      frameClassName="quick-properties-window"
      container="viewport"
      dragHandle=".palette__head"
      axes="width"
      minWidth={QUICK_PROPERTIES_MIN_WIDTH}
      maxWidth={QUICK_PROPERTIES_MAX_WIDTH}
      initialZ={45}
      stackGroup="quick-properties"
      raiseOnPress={false}
      defaultGeometry={layer => quickPropertiesGeometryForLocation(
        qpLocation,
        lastQuickPropertiesPointer(),
        { width: layer.width, height: layer.height },
        qpConfig,
      )}
      resizeLabel={t('palette.resize_width')}
      role="complementary"
      ariaLabel={t('quick_properties.title')}
      testId="quick-properties"
    >
      <PropertiesPalette variant="quick" onClose={closeQuickPropertiesPanel} />
    </FloatingWindow>
  );
}
