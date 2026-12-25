// The mechanical selection context toolbar's Quick Configurations model.
//
// Pure data so the contract test can walk the same rows without a DOM: every
// item is one configuration the host's existing `cad_param_list` answer
// reported, its active flag is the host's own top-level `active` name, and its
// command is the existing `-PARAMETERS CONFIG <name>` line from
// `configActivationCommand`. There is no second command vocabulary, no local
// active mirror and no IPC in this module.
//
// Nothing is fabricated: the list is exactly the host's rows in the host's
// order, an empty list stays empty (the control disables itself rather than
// inventing a base row), and a name the typed grammar cannot carry is left to
// the host admission of its built line instead of being guessed at here.
import { configActivationCommand } from '../../params/params.ts';
import type { ParamConfigRow } from '../../params/params.ts';

/** The one catalog key naming the control (title and aria-label). */
export const QUICK_CONFIGURATIONS_LABEL_KEY = 'mechanical.context_toolbar.quick_configurations';

/** One menu row: a real configuration name, its active state and its command. */
export interface QuickConfigurationItem {
  readonly id: string;
  readonly name: string;
  readonly active: boolean;
  readonly command: string;
}

/** The stable menu-row id for one configuration name. */
export function quickConfigurationItemId(name: string): string {
  return `quick-configuration:${name}`;
}

/**
 * The menu rows for the host's configuration list.
 *
 * `active` is the host's top-level active configuration (the same field the
 * ConfigurationManager panel checks); `null` means the base table is in force
 * and no row is checked. Names and order are the host's own.
 */
export function quickConfigurationItems(
  configurations: readonly ParamConfigRow[],
  active: string | null,
): readonly QuickConfigurationItem[] {
  return configurations.map(configuration => ({
    id: quickConfigurationItemId(configuration.name),
    name: configuration.name,
    active: active !== null && configuration.name === active,
    command: configActivationCommand(configuration.name),
  }));
}

/** The real activation line for one menu-row id, or `null` when it is gone. */
export function quickConfigurationCommandFor(
  id: string,
  configurations: readonly ParamConfigRow[],
  active: string | null,
): string | null {
  if (id === '') return null;
  const item = quickConfigurationItems(configurations, active).find(entry => entry.id === id);
  return item === undefined ? null : item.command;
}

/**
 * Whether the control itself may open right now.
 *
 * It needs an open document, a successful read and at least one real
 * configuration. A failed read clears the rows and keeps the host's reason, so
 * the control stays disabled instead of offering a menu of guesses.
 */
export function quickConfigurationsAvailable(
  configurations: readonly ParamConfigRow[],
  documentLabel: string | null,
  error: string,
): boolean {
  return documentLabel !== null && error === '' && configurations.length > 0;
}
