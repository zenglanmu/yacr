// The BIM options bar: the contextual strip below the ribbon.
//
// The strip paints only host facts. A selection names its context from the real
// `cad_status.selection` rows (`Modify | <category/type>`) and offers the real
// Properties palette action; an active tool (`cad_status.tool.key`) shows its
// real catalog name and offers the real `CANCEL` command. When neither exists
// the strip stays at its fixed height, empty — no invented option rows.
//
// The strip's tool parameters are not mirrored here: this round shows only the
// real tool identity plus Cancel, and invents no parameter control.
//
// Right-click opens the shared ContextMenu with one checkable row ("Dock at
// Bottom"). Its checked state reads the same session placement the painted
// position reads, so the check mark can never disagree with where the bar is.
// Escape and presses outside the menu are the shared overlay's own dismissal
// handling; this component only clears its local menu anchor on either event.
import React, { useSyncExternalStore, useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { ContextMenu } from '../../components/ContextMenu.tsx';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';
import {
  OPTIONS_BAR_PIN_MENU_ID,
  nextOptionsBarPlacement,
  optionsBarContent,
  optionsBarContextMenu,
} from './options-bar-model.ts';
import {
  optionsBarPlacement,
  setOptionsBarPlacement,
  subscribeOptionsBarPlacement,
} from './options-bar-placement.ts';
import type { OptionsBarPlacement } from './options-bar-model.ts';
import type { OptionsBarSpec } from '../ui/slots.ts';
import './options-bar.css';

export interface BimOptionsBarProps {
  readonly spec: OptionsBarSpec;
  /** Which mount this is; only the one matching the session placement paints. */
  readonly mount: OptionsBarPlacement;
}

export function BimOptionsBar({ spec, mount }: BimOptionsBarProps) {
  const { t } = useI18n();
  const shell = useShell();
  const placement = useSyncExternalStore(
    subscribeOptionsBarPlacement,
    optionsBarPlacement,
    optionsBarPlacement,
  );
  const [menu, setMenu] = useState<{ readonly x: number; readonly y: number } | null>(null);
  if (spec.kind !== 'bimContext') return null;
  if (placement !== mount) return null;

  const content = optionsBarContent({
    selection: shell.status?.selection ?? null,
    tool: shell.status?.tool ?? null,
  });
  const title = content.title;
  const titleText = title === null
    ? ''
    : [
      t(title.prefixKey),
      title.labelKey !== null ? t(title.labelKey) : title.labelText,
    ].filter(part => part !== null && part !== '').join(' | ');
  const toolLabel = content.tool === null ? null : t(content.tool.nameKey);
  const cancelEnabled = content.cancel && shell.canCommand('CANCEL');

  return (
    <div
      className={['region', 'bim-optionsbar', 'app-region', `bim-optionsbar--${mount}`].join(' ')}
      role="region"
      aria-label={t(spec.ariaLabelKey)}
      data-optionsbar-mount={mount}
      onContextMenu={event => {
        event.preventDefault();
        setMenu({ x: event.clientX, y: event.clientY });
      }}
    >
      <div className="bim-optionsbar__row">
        {titleText !== '' ? (
          <span className="bim-optionsbar__title" title={titleText}>{titleText}</span>
        ) : null}
        {titleText !== '' && toolLabel !== null ? (
          <span className="bim-optionsbar__sep" aria-hidden="true" />
        ) : null}
        {toolLabel !== null ? (
          <span className="bim-optionsbar__tool">
            <Icon name="snap" size={14} />
            {toolLabel}
          </span>
        ) : null}
        <span className="bim-optionsbar__spacer" />
        {content.properties ? (
          <button
            type="button"
            className="bim-optionsbar__button"
            onClick={() => shell.runAction(SHELL_ACTIONS.properties)}
          >
            <Icon name="properties" size={14} />
            {t('properties.panel')}
          </button>
        ) : null}
        {content.cancel ? (
          <button
            type="button"
            className="bim-optionsbar__button"
            disabled={!cancelEnabled}
            onClick={() => shell.runCommand('CANCEL')}
          >
            <Icon name="clearSelection" size={14} />
            {t('tool.cancel')}
          </button>
        ) : null}
      </div>
      {menu !== null ? (
        <ContextMenu
          menu={optionsBarContextMenu(placement)}
          anchor={menu}
          onRun={item => {
            setMenu(null);
            if (item.id === OPTIONS_BAR_PIN_MENU_ID) {
              setOptionsBarPlacement(nextOptionsBarPlacement(placement));
            }
          }}
          onDismiss={() => setMenu(null)}
        />
      ) : null}
    </div>
  );
}
