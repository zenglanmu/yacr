// Localized unique default names for user-created trays.
//
// The tray store is plain module state and cannot read the UI locale, so every
// UI entry point passes a suggested name built from the catalog template here.
// The first free `{n}` wins, which keeps New Tray and Make Tray unique without
// asking the user twice.
import type { Translator } from '../../i18n.ts';
import { listConceptTrays } from './tray-layout.ts';

export function suggestConceptTrayName(t: Translator): string {
  const used = new Set(listConceptTrays().map(tray => tray.name.trim().toLowerCase()));
  for (let n = 1; n < 10000; n += 1) {
    const candidate = t('concept.trays.default_name', { n }).trim();
    if (candidate !== '' && !used.has(candidate.toLowerCase())) return candidate;
  }
  return t('concept.trays.default_name', { n: used.size + 1 });
}
