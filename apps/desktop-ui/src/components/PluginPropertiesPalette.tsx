// Vendor properties palette: the read-only inspector a Tianzheng/plugin
// provider hands the host for the current single selection (ADR 0030 D4).
//
// It deliberately reuses the *same* surface as `PropertiesPalette`: the same
// `.palette` / `.properties__*` skeleton and the same two-column rows, so it is
// wrapped by the same `PaletteWindow` on the desktop band and by the same compact
// sheet (`variant="floating"`, see `MobilePropertiesSheet`) on a phone, and it
// inherits the one drag/resize/placement behaviour. The plugin supplies only
// group/row keys and verbatim values; this file owns the layout, the i18n lookup
// and the fallbacks.
//
// Everything here is display-only. There is no input, no label editor and no
// hover state that could read as "editable": in this ADR's scope every vendor
// edit is refused by the command funnel, so a fake editor would be a lie. The
// one action besides close is "Default properties", which asks the host to
// reopen the built-in palette for the same selection.
import React from 'react';
import { Icon } from '../icons.tsx';
import { Button } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { pluginClassLabel, pluginGroupLabel, pluginRowLabel, pluginValueLabel } from '../properties/plugin-labels.ts';
import type { PluginPropertyPanel } from '../plugins/types.ts';
import type { PropertiesPaletteVariant } from './PropertiesPalette.tsx';

export interface PluginPropertiesPaletteProps {
  /** The provider's panel descriptor; already validated by the host. */
  readonly panel: PluginPropertyPanel;
  /** Close the properties dock. */
  readonly onClose: () => void;
  /** Reopen the built-in `PropertiesPalette` for the same selection. */
  readonly onShowDefault: () => void;
  /** The desktop window, or the compact bottom sheet (same sheet frame). */
  readonly variant?: PropertiesPaletteVariant;
}

export function PluginPropertiesPalette({ panel, onClose, onShowDefault, variant = 'window' }: PluginPropertiesPaletteProps) {
  const { t } = useI18n();
  // A group with no rows is not a section: skipping it keeps the panel honest
  // instead of printing an empty heading the plugin did not describe.
  const groups = panel.groups.filter(group => group.rows.length > 0);
  const handle = panel.handle === '' ? '\u2014' : panel.handle;
  const floating = variant === 'floating';
  return (
    <section
      className={[
        'palette', 'properties', 'plugin-properties', floating ? 'properties--floating' : '',
      ].filter(Boolean).join(' ')}
      aria-label={t('properties.vendor.subtitle', { kind: pluginClassLabel(panel.kind, t) })}
      role={floating ? 'dialog' : undefined}
      aria-modal={floating ? true : undefined}
    >
      <header className="palette__head plugin-properties__head">
        <h2 className="plugin-properties__title">
          <Icon name="properties" size={15} />
          <span className="plugin-properties__kind" title={panel.kind}>
            {pluginClassLabel(panel.kind, t)}
          </span>
          <span className="plugin-properties__badge">{t('properties.vendor.title')}</span>
        </h2>
      </header>

      <div className="palette__body plugin-properties__body">
        {/* Provenance, not identity: the handle says where the entity came from
            (ADR 0030 D1). The vendor subtitle names the decoded type for screen
            readers on the section label above; it would only repeat `kind` here. */}
        <div className="plugin-properties__source">
          <p className="plugin-properties__handle">
            {t('properties.vendor.handle', { handle })}
          </p>
        </div>

        {groups.length > 0 ? (
          <div className="properties__groups">
            {groups.map(group => (
              <section
                key={group.key}
                className="properties__group plugin-properties__group"
                aria-labelledby={`plugin-properties-group-${group.key}`}
              >
                <h3 id={`plugin-properties-group-${group.key}`} className="properties__group-title">
                  {pluginGroupLabel(group.key, t)}
                </h3>
                <dl className="properties__rows">
                  {group.rows.map((row, index) => {
                    const value = pluginValueLabel(row.key, row.value, t);
                    return (
                      <div
                        key={`${row.key}:${index}`}
                        className={[
                          'properties__row',
                          'plugin-properties__row',
                          row.key === 'text.content' ? 'is-text' : '',
                        ].filter(Boolean).join(' ')}
                      >
                        <dt title={row.key}>{pluginRowLabel(row.key, t)}</dt>
                        <dd>
                          <span
                            className="properties__readonly plugin-properties__value"
                            title={value === row.value ? undefined : row.value}
                          >
                            {value}
                          </span>
                        </dd>
                      </div>
                    );
                  })}
                </dl>
              </section>
            ))}
          </div>
        ) : null}
      </div>

      <footer className="plugin-properties__footer">
        <Button
          icon="properties"
          iconSize={14}
          onClick={onShowDefault}
          aria-label={t('properties.vendor.show_default')}
        >
          {t('properties.vendor.show_default')}
        </Button>
        <Button
          icon="close"
          iconSize={14}
          onClick={onClose}
          aria-label={t('properties.vendor.close')}
        >
          {t('properties.vendor.close')}
        </Button>
      </footer>
    </section>
  );
}