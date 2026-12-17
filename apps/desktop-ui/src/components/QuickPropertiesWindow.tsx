// AutoCAD Quick Properties floating palette.
//
// Desktop-only compact surface: one viewport floating window (`FloatingWindow`)
// holding the same `PropertiesPalette` state machine with `variant="quick"`,
// which filters rows to the common Quick Properties subset. It paints above the
// drawing without changing the native CAD partition rect; the full Properties
// palette remains one header button away.
import React from 'react';
import { useI18n } from '../context.ts';
import { FloatingWindow } from './FloatingWindow.tsx';
import { PropertiesPalette } from './PropertiesPalette.tsx';
import { closeQuickPropertiesPanel } from '../properties/quick-properties-panel.ts';
import {
  QUICK_PROPERTIES_MAX_WIDTH,
  QUICK_PROPERTIES_MIN_WIDTH,
  quickPropertiesGeometry,
} from '../properties/quick-properties.ts';
import './quick-properties.css';

export function QuickPropertiesWindow() {
  const { t } = useI18n();
  return (
    <FloatingWindow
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
      defaultGeometry={layer => quickPropertiesGeometry(layer.width)}
      resizeLabel={t('palette.resize_width')}
      role="complementary"
      ariaLabel={t('quick_properties.title')}
      testId="quick-properties"
    >
      <PropertiesPalette variant="quick" onClose={closeQuickPropertiesPanel} />
    </FloatingWindow>
  );
}
