// One decoder row of the Plugins tab, split out of `OptionsPlugins.tsx` so that
// file stays under the code-file ceiling. The row is markup plus its own DOM ids;
// every action (enable/disable, focus move, uninstall confirmation) is the tab's
// own handler passed down, so the tab keeps the one host-request path.
import type { CSSProperties, KeyboardEvent } from 'react';
import { Button } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { canDisable, canUninstall, pluginRowDomId, pluginState, pluginStateKey } from '../options/plugins-view.ts';
import type { PluginState } from '../options/plugins-view.ts';
import type { PluginRow } from '../plugins/types.ts';
import {
  OPTIONS_BADGE,
  OPTIONS_CONFIRM,
  OPTIONS_CONFIRM_TEXT,
  OPTIONS_PILL,
  OPTIONS_PILL_ACTIVE,
  OPTIONS_PILL_INVALID,
  OPTIONS_PILL_PENDING,
  OPTIONS_PLUGIN_ACTIONS,
  OPTIONS_PLUGIN_BUTTONS,
  OPTIONS_PLUGIN_META,
  OPTIONS_PLUGIN_META_VALUE,
  OPTIONS_PLUGIN_NAME,
  OPTIONS_PLUGIN_NAME_TEXT,
  OPTIONS_PLUGIN_ROW,
  OPTIONS_PLUGIN_ROW_RULE,
} from '../popup/popup-layout.ts';
import type { RefObject } from 'react';
import { DECODER_GROUP, RADIO, USER_BADGE } from './options-plugins-styles.ts';

/** The four ids one row needs (a plugin id may contain dots, so it is stemmed). */
export function rowIds(id: string) {
  const stem = pluginRowDomId(id);
  return {
    radio: `options-plugin-radio-${stem}`,
    meta: `options-plugin-meta-${stem}`,
    state: `options-plugin-state-${stem}`,
    confirm: `options-plugin-uninstall-${stem}`,
  };
}

/** The tint of one state pill; `disabled` keeps the shared neutral surface. */
function pillStyle(state: PluginState): CSSProperties {
  switch (state) {
    case 'active':
      return OPTIONS_PILL_ACTIVE;
    case 'pendingRestart':
      return OPTIONS_PILL_PENDING;
    case 'invalid':
      return OPTIONS_PILL_INVALID;
    default:
      return {};
  }
}

/** One bundled UI-plugin row: informational, no decoder radio or actions. */
export function UiPluginRowItem({ row, index }: { readonly row: PluginRow; readonly index: number }) {
  const { t } = useI18n();
  const state = pluginState(row);
  const ids = rowIds(row.id);
  return (
    <li
      data-plugin-kind="ui"
      style={{
        ...OPTIONS_PLUGIN_ROW,
        gridTemplateColumns: 'minmax(0, 1fr) auto',
        ...(index === 0 ? {} : OPTIONS_PLUGIN_ROW_RULE),
      }}
    >
      <div style={{ minWidth: 0 }}>
        <div style={OPTIONS_PLUGIN_NAME}>
          <span style={OPTIONS_PLUGIN_NAME_TEXT} title={row.name}>{row.name}</span>
          <span
            style={OPTIONS_BADGE}
            title={`${t('plugins.source')}: ${t('plugins.builtinBadge')}`}
          >
            {t('plugins.builtinBadge')}
          </span>
        </div>
        <div id={ids.meta} style={OPTIONS_PLUGIN_META}>
          <span>
            {t('plugins.id')}{' '}
            <span style={OPTIONS_PLUGIN_META_VALUE}>{row.id}</span>
          </span>
          <span>
            {t('plugins.version')}{' '}
            <span style={OPTIONS_PLUGIN_META_VALUE}>{row.version}</span>
          </span>
          <span>
            ABI <span style={OPTIONS_PLUGIN_META_VALUE}>{row.abi}</span>
          </span>
        </div>
      </div>
      <div style={OPTIONS_PLUGIN_ACTIONS}>
        <span
          id={ids.state}
          style={{ ...OPTIONS_PILL, ...pillStyle(state) }}
          title={t('plugins.uiPluginHint')}
        >
          {t(pluginStateKey(state))}
        </span>
      </div>
    </li>
  );
}

export interface PluginRowItemProps {
  readonly row: PluginRow;
  /** Position in the list: the first row drops the top rule. */
  readonly index: number;
  readonly busy: boolean;
  /** Whether this row's inline uninstall confirmation is open. */
  readonly confirming: boolean;
  readonly uninstallConfirmRef: RefObject<HTMLButtonElement | null>;
  readonly onSetEnabled: (row: PluginRow, enabled: boolean) => void;
  readonly onMoveFocus: (event: KeyboardEvent<HTMLInputElement>, id: string) => void;
  readonly onAskUninstall: (row: PluginRow) => void;
  readonly onCancelUninstall: (row: PluginRow) => void;
  readonly onUninstall: (row: PluginRow) => void;
}

export function PluginRowItem({
  row,
  index,
  busy,
  confirming,
  uninstallConfirmRef,
  onSetEnabled,
  onMoveFocus,
  onAskUninstall,
  onCancelUninstall,
  onUninstall,
}: PluginRowItemProps) {
  const { t } = useI18n();
  const state = pluginState(row);
  const ids = rowIds(row.id);
  const userPlugin = canUninstall(row);
  return (
    <li
      style={index === 0 ? OPTIONS_PLUGIN_ROW : { ...OPTIONS_PLUGIN_ROW, ...OPTIONS_PLUGIN_ROW_RULE }}
    >
      <input
        id={ids.radio}
        type="radio"
        name={DECODER_GROUP}
        style={RADIO}
        checked={row.enabled === true}
        disabled={busy}
        aria-describedby={`${ids.meta} ${ids.state}`}
        onChange={() => onSetEnabled(row, true)}
        onKeyDown={event => onMoveFocus(event, row.id)}
      />
      <div style={{ minWidth: 0 }}>
        <div style={OPTIONS_PLUGIN_NAME}>
          <label
            htmlFor={ids.radio}
            style={OPTIONS_PLUGIN_NAME_TEXT}
            title={row.name}
          >
            {row.name}
          </label>
          <span
            style={userPlugin ? USER_BADGE : OPTIONS_BADGE}
            title={`${t('plugins.source')}: ${t(userPlugin ? 'plugins.userBadge' : 'plugins.builtinBadge')}`}
          >
            {t(userPlugin ? 'plugins.userBadge' : 'plugins.builtinBadge')}
          </span>
        </div>
        <div id={ids.meta} style={OPTIONS_PLUGIN_META}>
          <span>
            {t('plugins.id')}{' '}
            <span style={OPTIONS_PLUGIN_META_VALUE}>{row.id}</span>
          </span>
          <span>
            {t('plugins.version')}{' '}
            <span style={OPTIONS_PLUGIN_META_VALUE}>{row.version}</span>
          </span>
          <span>
            ABI <span style={OPTIONS_PLUGIN_META_VALUE}>{row.abi}</span>
          </span>
        </div>
      </div>
      <div style={OPTIONS_PLUGIN_ACTIONS}>
        {/* The host's exact manifest finding (`manifest_missing`,
            `manifest_invalid`, ...) stays in the tooltip; the pill
            itself carries the user-facing state. */}
        <span
          id={ids.state}
          style={{ ...OPTIONS_PILL, ...pillStyle(state) }}
          title={state === 'invalid' ? row.status : undefined}
        >
          {t(pluginStateKey(state))}
        </span>
        <div style={OPTIONS_PLUGIN_BUTTONS}>
          {canDisable(row) ? (
            <Button size="xs" disabled={busy} onClick={() => onSetEnabled(row, false)}>
              {t('plugins.disable')}
            </Button>
          ) : (
            <Button size="xs" disabled={busy} onClick={() => onSetEnabled(row, true)}>
              {t('plugins.enable')}
            </Button>
          )}
          {/* While the inline confirmation is open it owns the one
              Uninstall action; a second identical trigger in the
              same row would make the choice ambiguous. */}
          {userPlugin && !confirming ? (
            <Button
              size="xs"
              icon="trash"
              iconSize={12}
              disabled={busy}
              title={t('plugins.uninstallConfirm')}
              onClick={() => onAskUninstall(row)}
            >
              {t('plugins.uninstall')}
            </Button>
          ) : null}
        </div>
      </div>
      {confirming ? (
        <div
          role="group"
          aria-label={`${t('plugins.uninstall')} ${row.name}`}
          style={{ ...OPTIONS_CONFIRM, gridColumn: '1 / -1' }}
        >
          <p id={ids.confirm} style={OPTIONS_CONFIRM_TEXT}>{t('plugins.uninstallConfirm')}</p>
          <Button
            size="xs"
            aria-describedby={ids.confirm}
            onClick={() => onCancelUninstall(row)}
          >
            {t('plugins.cancel')}
          </Button>
          <Button
            ref={uninstallConfirmRef}
            size="xs"
            variant="chip"
            disabled={busy}
            aria-describedby={ids.confirm}
            onClick={() => onUninstall(row)}
          >
            {t('plugins.uninstall')}
          </Button>
        </div>
      ) : null}
    </li>
  );
}
