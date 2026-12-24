// The mechanical profile's heads-up view toolbar.
//
// SolidWorks floats a view toolbar over the top of the graphics area, separate
// from the CommandManager: view orientation, display style, hide/show, zoom and
// section tools. This build has real commands for a subset of those rows, so the
// toolbar carries exactly that subset — every button is a `cad_command` or a
// typed standard view, disabled through the same admission as the ribbon when
// the carrier cannot service it. A reference-only row (hide/show bodies,
// appearances) is simply absent rather than a fake pressed button.
import React from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { standardViewAvailable } from '../../cad/view3d.ts';
import { renderedDomain } from '../store.ts';
import { headsupEntries, MECHANICAL_HEADSUP_ITEMS } from './headsup.ts';
import { MechanicalConfirmationCorner } from './MechanicalConfirmationCorner.tsx';

export function MechanicalHeadsUpToolbar() {
  const { t } = useI18n();
  const shell = useShell();
  // Presentation only: the toolbar belongs to the rendered mechanical shell, and
  // a start page has no drawing to navigate.
  if (renderedDomain(shell.status) !== 'mechanical' || !shell.documentVisible) return null;
  // The Confirmation Corner sits beside the view toolbar for the same rendered
  // mechanical shell; it keeps its own domain/document/edit gate.
  return (
    <>
      <div className="sw-headsup" role="toolbar" aria-label={t('mechanical.headsup.label')}>
        {headsupEntries(MECHANICAL_HEADSUP_ITEMS).map(entry => {
          if (entry.kind === 'separator') {
            return (
              <span
                key={entry.key}
                className="sw-headsup__separator"
                role="separator"
                aria-hidden="true"
              />
            );
          }
          const button = entry.item;
          const enabled = button.standardView
            ? standardViewAvailable(shell, button.standardView)
            : button.command !== undefined && shell.canCommand(button.command);
          return (
            <button
              key={button.id}
              type="button"
              className="sw-headsup__button"
              title={t(button.labelKey)}
              aria-label={t(button.labelKey)}
              disabled={!enabled}
              onClick={() => {
                if (button.standardView) shell.runStandardView(button.standardView);
                else if (button.command) shell.runCommand(button.command);
              }}
            >
              <Icon name={button.icon} size={17} />
            </button>
          );
        })}
      </div>
      <MechanicalConfirmationCorner />
    </>
  );
}
