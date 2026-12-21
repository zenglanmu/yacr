// Drafting Settings > 3D Object Snap page.
//
// Official layout: 3D Object Snap On (F4) on top, an "Object Snap modes" group
// box with the six 3D modes on the left, a "Point Cloud" group box with the
// eight point-cloud modes on the right, Select All / Clear All below the right
// column and the performance note in an icon block. No 3D object snap is
// modelled, so every control is a disabled placeholder rendered from
// `OBJECT_SNAP_3D_PLACEHOLDERS` with a short neutral reason.
import { useI18n } from '../context.ts';
import { Icon } from '../icons.tsx';
import { OBJECT_SNAP_3D_PLACEHOLDERS } from './drafting-settings-fields.ts';
import { PendingField, PendingGroupBox } from './drafting-settings-placeholders.tsx';

export function ObjectSnap3DTab() {
  const { t } = useI18n();
  const left = OBJECT_SNAP_3D_PLACEHOLDERS.columns[0].groups[0];
  const right = OBJECT_SNAP_3D_PLACEHOLDERS.columns[1].groups[0];
  return (
    <div className="drafting-settings__tab-body">
      <div className="drafting-settings__top-row">
        {(OBJECT_SNAP_3D_PLACEHOLDERS.topFields ?? []).map(field => (
          <PendingField key={field.id} field={field} />
        ))}
      </div>
      <div className="drafting-settings__two-columns">
        <div className="drafting-settings__column">
          <PendingGroupBox group={left} />
        </div>
        <div className="drafting-settings__column">
          <PendingGroupBox group={right} />
          <div className="drafting-settings__placeholder-actions">
            {(OBJECT_SNAP_3D_PLACEHOLDERS.actionFields ?? []).map(field => (
              <PendingField key={field.id} field={field} />
            ))}
          </div>
        </div>
      </div>
      {OBJECT_SNAP_3D_PLACEHOLDERS.warningKey ? (
        <div className="drafting-settings__info" role="note">
          <Icon name="alert" size={16} className="drafting-settings__info-icon" />
          <p>{t(OBJECT_SNAP_3D_PLACEHOLDERS.warningKey)}</p>
        </div>
      ) : null}
    </div>
  );
}
