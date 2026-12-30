// Quick Access Toolbar strip: the shared NEW/OPEN/SAVE[/PLOT]/UNDO/REDO
// command row and its customise dropdown.
//
// The same component is mounted by the title/menu row (`TitleBar`) and, when
// the official Quick Access Tools option moves it, by the mechanical
// CommandManager band (`DomainRibbonBand`). Both placements dispatch through
// the one shell funnel (`shell.runCommand`), availability stays the shared
// `shell.canCommand` admission, and `QatCustomizeMenu` is the one customise
// trigger. There is no second command copy or dispatch path for the band
// placement.
import React from 'react';
import { IconButton } from './primitives.tsx';
import type { IconName } from '../icons.tsx';
import { QatCustomizeMenu } from './QatCustomizeMenu.tsx';
import { useI18n, useShell } from '../context.ts';
import { unavailableReasonKey } from '../commands/commands.ts';
import { useRenderedDomain } from '../domains/ui/use-domain.ts';

/** One Quick Access Toolbar entry: a router command with its own label key. */
interface QatItem {
  readonly id: string;
  readonly icon: IconName;
  readonly labelKey: string;
  readonly action: () => void;
  /** Which QAT group the entry belongs to; a rule separates consecutive groups. */
  readonly group: 'file' | 'history';
}

export function QuickAccessToolbar() {
  const { t } = useI18n();
  const shell = useShell();
  const domain = useRenderedDomain(shell.status);
  const mechanical = domain === 'mechanical';
  const viewer = shell.viewerMode;

  // `NEW`/`SAVE` carry real router actions now, exactly like `OPEN`: their
  // availability is the shared admission (`shell.canCommand` = host vocabulary +
  // `cad_status.canNew`/`canSave`), never a second local check here. A refusal is
  // worded with the same reason key the command line uses. `UNDO`/`REDO` ride the
  // same funnel — they are admitted router commands the command line already runs,
  // so the QAT buttons dispatch `shell.runCommand` and let admission decide; a
  // tokenless entry would be permanently disabled for no reason.
  //
  // The mechanical profile mirrors the reference menu-bar Quick Access row:
  // PLOT sits in the file group between SAVE and the history group. Other
  // profiles keep the drafting row unchanged.
  const qat: readonly QatItem[] = [
    { id: 'NEW', icon: 'new', labelKey: 'qat.new', action: () => shell.runCommand('NEW'), group: 'file' },
    { id: 'OPEN', icon: 'open', labelKey: 'file.open', action: () => shell.runCommand('OPEN'), group: 'file' },
    { id: 'SAVE', icon: 'save', labelKey: 'qat.save', action: () => shell.runCommand('SAVE'), group: 'file' },
    ...(mechanical ? [{ id: 'PLOT', icon: 'printer', labelKey: 'file.plot', action: () => shell.runCommand('PLOT'), group: 'file' } satisfies QatItem] : []),
    { id: 'UNDO', icon: 'undo', labelKey: 'toolbar.undo', action: () => shell.runCommand('UNDO'), group: 'history' },
    { id: 'REDO', icon: 'redo', labelKey: 'toolbar.redo', action: () => shell.runCommand('REDO'), group: 'history' },
  ];

  const visibleQat = viewer ? qat.filter(item => item.id === 'OPEN') : qat;

  const refusal = (item: Pick<QatItem, 'id' | 'labelKey'>) => t(
    unavailableReasonKey(item.id, { status: shell.status, pending: shell.pending, domain }),
    { command: t(item.labelKey) },
  );

  return shell.toolbarVisible ? (
    <div className="qat" role="toolbar" aria-label={t('qat.label')}>
      {visibleQat.map((item, index) => {
        const enabled = Boolean(item.action) && shell.canCommand(item.id);
        // AutoCAD groups the QAT into file actions and history actions.
        const startsGroup = index > 0 && visibleQat[index - 1]?.group !== item.group;
        return (
          <React.Fragment key={item.id}>
            {startsGroup ? <span className="qat__rule" aria-hidden="true" /> : null}
            <IconButton
              icon={item.icon}
              label={t(item.labelKey)}
              size="sm"
              disabled={!enabled}
              title={enabled ? t(item.labelKey) : `${t(item.labelKey)} — ${refusal(item)}`}
              onClick={item.action}
            />
          </React.Fragment>
        );
      })}
      {viewer ? null : (
        <>
          <span className="qat__rule" aria-hidden="true" />
          <QatCustomizeMenu />
        </>
      )}
    </div>
  ) : null;
}
