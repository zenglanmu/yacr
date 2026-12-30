// The Plugins tab's three non-ready states (loading, read failure, carrier
// without plugin support), split out of `OptionsPlugins.tsx` so that file stays
// under the code-file ceiling. Each one is a whole tab body, never an empty list:
// a carrier that cannot install a decoder says so and names itself.
import React from 'react';
import type { ReactNode } from 'react';
import { Icon } from '../icons.tsx';
import { Button } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { OPTIONS_DIAGNOSTICS_LIST, OPTIONS_STATE } from '../popup/popup-layout.ts';
import type { PluginStatusFrame } from '../plugins/types.ts';
import { ROOT } from './options-plugins-styles.ts';

/** The tab's load states, seen from the outside (the ready frame is not needed). */
export type PluginsPhaseView =
  | { readonly kind: 'loading' }
  | { readonly kind: 'ready' }
  | { readonly kind: 'failed'; readonly error: string };

export interface PluginsStatusViewProps {
  readonly phase: PluginsPhaseView;
  /** The frame, when there is one: the unsupported branch names its carrier. */
  readonly frame: PluginStatusFrame | null;
  readonly scan: readonly string[];
  /** The persistent restart banner, rendered by the tab and repeated here. */
  readonly banner: ReactNode;
  readonly onRetry: () => void;
}

export function PluginsStatusView({ phase, frame, scan, banner, onRetry }: PluginsStatusViewProps) {
  const { t } = useI18n();
  if (phase.kind === 'loading') {
    return (
      <section aria-label={t('plugins.title')} aria-busy="true" style={ROOT}>
        {banner}
        <div style={OPTIONS_STATE} role="status" aria-live="polite">
          <Icon name="spinner" size={20} className="spin" />
          <p style={{ margin: 0, fontSize: 12, color: 'var(--text-dim)' }}>{t('plugins.loading')}</p>
        </div>
      </section>
    );
  }

  if (phase.kind === 'failed') {
    return (
      <section aria-label={t('plugins.title')} style={ROOT}>
        {banner}
        <div style={OPTIONS_STATE}>
          <Icon name="alert" size={22} style={{ color: 'var(--danger)' }} />
          <p
            role="alert"
            style={{ margin: 0, fontSize: 12, lineHeight: 1.5, color: 'var(--text-dim)' }}
            title={phase.error}
          >
            {t('plugins.errorLoad')}
          </p>
          <Button icon="undo" onClick={() => { void onRetry(); }}>{t('plugins.refresh')}</Button>
        </div>
      </section>
    );
  }

  // `supported: false` is a carrier answer, not an error: name the carrier and
  // offer no install/uninstall path that could only fail.
  if (!frame || frame.supported !== true) {
    return (
      <section aria-label={t('plugins.title')} style={ROOT}>
        {banner}
        <div style={OPTIONS_STATE}>
          <Icon name="alert" size={22} style={{ color: 'var(--text-muted)' }} />
          <p style={{ margin: 0, fontSize: 12, lineHeight: 1.5, color: 'var(--text-dim)' }}>
            {t('plugins.unsupported')}
          </p>
          {typeof frame?.carrier === 'string' && frame.carrier.trim().length > 0 ? (
            <code style={{ fontFamily: 'var(--font-mono)', fontSize: 11, color: 'var(--text-muted)' }}>
              {frame.carrier}
            </code>
          ) : null}
          {/* The registry's own refusal is the reason this carrier is unsupported;
              naming the carrier alone would hide why. */}
          {scan.length > 0 ? (
            <ul style={{ ...OPTIONS_DIAGNOSTICS_LIST, textAlign: 'left', margin: 0 }}>
              {scan.map((line, index) => (
                <li key={`unsupported-${index}`} style={{ fontFamily: 'var(--font-mono)', fontSize: 10.5 }}>
                  {line}
                </li>
              ))}
            </ul>
          ) : null}
          <Button icon="undo" onClick={() => { void onRetry(); }}>{t('plugins.refresh')}</Button>
        </div>
      </section>
    );
  }
  // The ready, supported case renders the tab body itself, never this view.
  return null;
}
