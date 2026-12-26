// The mechanical DisplayManager's Decals page.
//
// There is no decal data model in the document or the renderer, so this page
// is an explicit "not available yet" state: one neutral sentence, no rows, no
// thumbnails and no controls. It reads no document state, adds no command or
// IPC call and owns no storage; the DisplayManager's existing page store keeps
// the selected tab.
import React from 'react';
import { useI18n } from '../../context.ts';

export function DisplayDecalsBody() {
  const { t } = useI18n();
  return (
    <div className="display-decals">
      <p className="display-decals__empty" role="status">
        {t('mechanical.manager.decals.empty')}
      </p>
    </div>
  );
}
