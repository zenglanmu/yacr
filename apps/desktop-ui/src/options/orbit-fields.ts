// The 3D orbit pole-behaviour row of the Options control table.
//
// Split out of `options.ts` so both files stay inside the file-size gate. The
// row is an ordinary `select`: the host reports the effective mode
// (`orbitPoleMode`, persisted as `interaction.orbitPoleMode`) and accepts
// exactly the same three tokens on `cad_set_setting`. Which mode the camera can
// really honour is the host's answer — this row always offers (and writes) all
// three tokens and carries no carrier gate of its own.
import type { OptionField } from './unit-fields.ts';

/**
 * The orbit pole modes the host accepts (`"clamp" | "free" | "roll"`).
 *
 * A closed token set in the fixed display order; the host's default is `clamp`
 * and it reports that itself — the list order is not the default. The choices
 * are numbered 1/2/3 in the catalog copy, but the wire values stay these
 * semantic tokens.
 */
export const ORBIT_POLE_MODES: readonly string[] = Object.freeze(['clamp', 'free', 'roll']);

/**
 * The orbit pole row on the Drafting page, spliced in right after
 * `orbitSensitivity`. The official 3D Modeling page is an unmodelled shell in
 * this build, so the orbit rows stay on Drafting.
 */
export const ORBIT_POLE_FIELDS: readonly OptionField[] = Object.freeze<OptionField[]>([
  {
    id: 'orbitPoleMode',
    tab: 'drafting',
    kind: 'select',
    wire: 'orbitPoleMode',
    key: 'orbitPoleMode',
    choices: ORBIT_POLE_MODES,
    choiceKeyPrefix: 'options.orbitPoleMode',
    labelKey: 'options.field.orbitPoleMode',
    helpKey: 'options.help.orbitPoleMode',
  },
]);
