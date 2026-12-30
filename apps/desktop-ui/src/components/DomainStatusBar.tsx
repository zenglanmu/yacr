// A domain-owned bottom status bar.
//
// The drafting profile keeps the full AutoCAD bar (`StatusBar`). A profile that
// registers a `statusBar` slot gets this renderer instead: a quiet Revit-style
// strip whose **readouts** are live `cad_status` projections and whose **items**
// are ordinary shell actions or router commands. A plugin can replace the whole
// spec through the domain registry, so this is a real rewrite surface rather
// than a hard-coded BIM branch.
//
// Nothing here is a second data path: readouts ask the same helpers the drafting
// bar uses (`toolStepPromptKey`, `viewModeReadout`, `activeSpaceOf`), items go
// through `shell.canCommand` / `shell.runCommand` / `shell.runAction`, and a
// pending item is disabled with its own sentence.
import React from 'react';
import { Icon } from '../icons.tsx';
import type { IconName } from '../icons.tsx';
import { useI18n, useShell } from '../context.ts';
import { activeSpaceOf } from '../cad/cad-status.ts';
import { toolStepPromptKey } from '../cad/cad.ts';
import { viewModeReadout } from '../cad/view-mode.ts';
import { worksetSelectOptions, worksetSwitchCommand } from '../cad/workset-select.ts';
import { designOptionSelectOptions, designOptionSwitchCommand } from '../cad/design-option-select.ts';
import { statusBannerText } from '../host/notice.ts';
import { bannerTone } from '../host/notice.ts';
import { make2dProgressView } from '../cad/make2d-progress.ts';
import { pointCloudAttachProgressView } from '../cad/pointcloud-progress.ts';
import { recoveryProgressView } from '../cad/recovery-progress.ts';
import { reportError } from '../errors/error-report.ts';
import type { StatusBarItem, StatusBarReadout, StatusBarSpec } from '../domains/ui/slots.ts';
import './domain-statusbar.css';
import './workset-select.css';
import './design-option-select.css';

function Readout({ kind }: { readonly kind: StatusBarReadout }) {
  const { t } = useI18n();
  const shell = useShell();
  switch (kind) {
    case 'toolStep': {
      const key = toolStepPromptKey(shell.status?.tool);
      return (
        <span className="domain-statusbar__hint">
          {key === null ? t('status.hint.select') : t(key)}
        </span>
      );
    }
    case 'selection': {
      const count = shell.status?.selection?.count ?? 0;
      if (count <= 0) return null;
      return (
        <span className="domain-statusbar__readout">
          {t('status.selection', { count })}
        </span>
      );
    }
    case 'viewMode': {
      const view = viewModeReadout(shell.status?.view ?? null);
      if (view === null) return null;
      return (
        <span className="domain-statusbar__readout" title={t(view.titleKey)}>
          {t(view.labelKey)}
        </span>
      );
    }
    case 'space': {
      const space = activeSpaceOf(shell.status);
      return (
        <span className="domain-statusbar__readout">
          {t(space.kind === 'paper' ? 'status.space.sheet' : 'status.space.model')}
        </span>
      );
    }
    case 'workset': {
      const name = shell.status?.activeWorkset;
      if (typeof name !== 'string' || name.length === 0) return null;
      // The dropdown is offered only over the host's stored workset list. With
      // no list (or an empty one) the active name stays the static readout.
      const choices = worksetSelectOptions({
        activeWorkset: name,
        worksets: shell.status?.worksets,
      });
      if (choices.length === 0) {
        return (
          <span className="domain-statusbar__readout">
            {`${t('bim.item.worksets')}: ${name}`}
          </span>
        );
      }
      const admitted = shell.canCommand('WORKSETS');
      const selectable = admitted && choices.some(choice => !choice.disabled);
      return (
        <select
          className="domain-statusbar__workset-select"
          aria-label={t('bim.item.worksets')}
          title={`${t('bim.item.worksets')}: ${name}`}
          value={name}
          disabled={!selectable}
          onChange={event => {
            // Selecting sends the ordinary `WORKSETS <name>` command and waits
            // for the host status; there is no local mirror of the active name.
            const command = worksetSwitchCommand(event.currentTarget.value);
            if (command !== null && admitted) shell.runCommand(command);
          }}
        >
          {choices.map(choice => (
            <option
              key={choice.name}
              value={choice.name}
              disabled={choice.disabled}
              title={choice.titleKey === null ? undefined : t(choice.titleKey)}
            >
              {choice.name}
            </option>
          ))}
        </select>
      );
    }
    case 'designOption': {
      const name = shell.status?.activeDesignOption;
      if (typeof name !== 'string' || name.length === 0) return null;
      // The dropdown is offered only over the host's stored design-option
      // list. With no list (or an empty one) the active name stays the static
      // readout.
      const choices = designOptionSelectOptions({
        activeDesignOption: name,
        designOptions: shell.status?.designOptions,
      });
      if (choices.length === 0) {
        return (
          <span className="domain-statusbar__readout">
            {`${t('bim.designoptions.title')}: ${name}`}
          </span>
        );
      }
      const admitted = shell.canCommand('DESIGNOPTIONS');
      const selectable = admitted && choices.some(choice => !choice.disabled);
      return (
        <select
          className="domain-statusbar__designoption-select"
          aria-label={t('bim.designoptions.title')}
          title={`${t('bim.designoptions.title')}: ${name}`}
          value={name}
          disabled={!selectable}
          onChange={event => {
            // Selecting sends the ordinary `DESIGNOPTIONS <name>` command and
            // waits for the host status; there is no local mirror of the
            // active option.
            const command = designOptionSwitchCommand(event.currentTarget.value);
            if (command !== null && admitted) shell.runCommand(command);
          }}
        >
          {choices.map(choice => (
            <option
              key={choice.name}
              value={choice.name}
              disabled={choice.disabled}
              title={choice.titleKey === null ? undefined : t(choice.titleKey)}
            >
              {choice.name}
            </option>
          ))}
        </select>
      );
    }
    default:
      return null;
  }
}

function Item({ item }: { readonly item: StatusBarItem }) {
  const { t } = useI18n();
  const shell = useShell();
  const label = item.label ?? t(item.labelKey);
  const pendingKey = item.pendingKey;
  const enabled = pendingKey !== undefined ? false
    : item.command !== undefined ? shell.canCommand(item.command)
      : item.action !== undefined;
  const title = pendingKey !== undefined
    ? (item.pendingText ?? t(pendingKey))
    : item.hintKey !== undefined ? t(item.hintKey) : label;
  return (
    <button
      type="button"
      className="domain-statusbar__item"
      disabled={!enabled}
      title={title}
      onClick={() => {
        if (item.command !== undefined) shell.runCommand(item.command);
        else if (item.action !== undefined) shell.runAction(item.action);
      }}
    >
      {item.icon === undefined ? null : <Icon name={item.icon as IconName} size={13} />}
      <span>{label}</span>
    </button>
  );
}

export function DomainStatusBar({ spec }: { readonly spec: StatusBarSpec }) {
  const { t } = useI18n();
  const shell = useShell();
  const items = spec.items ?? [];
  const startItems = items.filter(item => item.align === 'start');
  const endItems = items.filter(item => item.align !== 'start');
  const bannerText = shell.errorText ? statusBannerText(shell.errorText, t) : '';
  const make2d = make2dProgressView(shell.status?.make2dProgress, t);
  const pointCloudAttach = pointCloudAttachProgressView(shell.status?.pointCloudAttachProgress, t);
  const recovery = recoveryProgressView(shell.status?.recoveryProgress, t);
  return (
    <div
      className="region region--status domain-statusbar app-region"
      role="contentinfo"
      aria-label={spec.ariaLabel ?? t(spec.ariaLabelKey)}
      data-spec={spec.id}
    >
      <div className="domain-statusbar__group">
        {(spec.readouts ?? []).map(kind => <Readout key={kind} kind={kind} />)}
        {startItems.map(item => <Item key={item.id} item={item} />)}
        {make2d === null ? null : (
          <span className="domain-statusbar__progress" title={make2d.label}>
            {make2d.label}
          </span>
        )}
        {pointCloudAttach === null ? null : (
          <span className="domain-statusbar__progress" title={pointCloudAttach.label}>
            {pointCloudAttach.label}
          </span>
        )}
        {recovery === null ? null : (
          <span className="domain-statusbar__progress" title={recovery.label}>
            {recovery.label}
          </span>
        )}
      </div>

      <span className="domain-statusbar__spacer" />

      {bannerText === '' ? null : bannerTone(shell.errorText ?? '') === 'error' ? (
        <button
          type="button"
          className="domain-statusbar__error"
          role="alert"
          title={shell.errorText ?? undefined}
          aria-label={t('error.status.open')}
          onClick={() => reportError({
            kind: 'host',
            message: shell.errorText ?? '',
            detail: shell.errorText ?? '',
          })}
        >
          <Icon name="alert" size={13} />
          <span>{bannerText}</span>
        </button>
      ) : (
        <span
          className={`domain-statusbar__notice domain-statusbar__notice--${bannerTone(shell.errorText ?? '')}`}
          role="status"
          title={shell.errorText ?? undefined}
        >
          <Icon name={bannerTone(shell.errorText ?? '') === 'success' ? 'check' : 'alert'} size={13} />
          <span>{bannerText}</span>
        </span>
      )}

      <div className="domain-statusbar__group domain-statusbar__group--end">
        {endItems.map(item => <Item key={item.id} item={item} />)}
      </div>
    </div>
  );
}
