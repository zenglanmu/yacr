// Pure label helpers for the vendor property palette.
//
// Kept out of the TSX component so node tests can import them without JSX:
// group/class/row keys, catalog lookup and the documented fallbacks.

import type { Translator } from '../i18n.ts';

/** Group title; an unknown group key is shown as itself. */
export function pluginGroupLabel(key: string, t: Translator): string {
  const catalogKey = `properties.tch.group.${key}`;
  const label = t(catalogKey);
  return label === catalogKey ? key : label;
}

/** Translated class name; unknown classes fall back to the raw kind. */
export function pluginClassLabel(kind: string, t: Translator): string {
  const catalogKey = `properties.tch.class.${kind}`;
  const label = t(catalogKey);
  return label === catalogKey ? kind : label;
}

/**
 * Row label. Universal property-table rows (`attributes.<name>`) use the
 * generic "Attribute · name" sentence so S3/S5/Vt5 and `text.0` stay readable;
 * any other unknown key keeps the explicit "unknown property" fallback.
 */
export function pluginRowLabel(key: string, t: Translator): string {
  const catalogKey = `properties.tch.${key}`;
  const label = t(catalogKey);
  if (label !== catalogKey) return label;
  if (key.startsWith('attributes.')) {
    return t('properties.vendor.attribute', { name: key.slice('attributes.'.length) });
  }
  return t('properties.vendor.unknown_key', { key });
}
