// Resources content body for the mechanical Task Pane drawer.
//
// It lists four chrome-local shell actions that already exist in this build:
// Help Center, Search commands, Options and About. Every row reads a constant
// from the shared `SHELL_ACTIONS` table and forwards it through the real
// `shell.runAction` entry, the same path the mechanical Help menu uses. Labels
// reuse existing catalog keys (no new i18n). This body adds no command, IPC,
// storage access or action token, and it fabricates no help, tutorial or forum
// content; the rows only open the shipped dialogs/actions.
import { Icon } from '../../icons.tsx';
import type { IconName } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';
import './mechanical-taskpane-resources.css';

interface ResourceActionRow {
  readonly id: string;
  readonly action: string;
  readonly labelKey: string;
  readonly icon: IconName;
}

const RESOURCE_ACTION_ROWS: readonly ResourceActionRow[] = Object.freeze([
  {
    id: 'help_center',
    action: SHELL_ACTIONS.helpCenter,
    labelKey: 'mechanical.menu.help_center',
    icon: 'info',
  },
  {
    id: 'search_commands',
    action: SHELL_ACTIONS.conceptSearch,
    labelKey: 'infocenter.search_label',
    icon: 'search',
  },
  {
    id: 'options',
    action: SHELL_ACTIONS.options,
    labelKey: 'file.options',
    icon: 'settings',
  },
  {
    id: 'about',
    action: SHELL_ACTIONS.about,
    labelKey: 'file.about',
    icon: 'app',
  },
]);

export function ResourcesBody() {
  const { t } = useI18n();
  const shell = useShell();
  return (
    <section className="sw-taskpane__resources" aria-label={t('mechanical.taskpane.resources')}>
      <ul className="sw-taskpane__resources-list">
        {RESOURCE_ACTION_ROWS.map(row => (
          <li key={row.id} className="sw-taskpane__resources-item">
            <button
              type="button"
              className="sw-taskpane__resources-row"
              title={t(row.labelKey)}
              onClick={() => shell.runAction(row.action)}
            >
              <span className="sw-taskpane__resources-icon" aria-hidden="true">
                <Icon name={row.icon} size={16} />
              </span>
              <span className="sw-taskpane__resources-label">{t(row.labelKey)}</span>
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}
