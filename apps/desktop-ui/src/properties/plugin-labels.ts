// Pure label helpers for the vendor property palette.
//
// Kept out of the TSX component so node tests can import them without JSX:
// group/class/row keys, catalog lookup and the documented fallbacks.
//
// The plugin sends stable machine keys and machine values (class names,
// `proxy-entity` / `unknown-entity`, `6 protected`, `value (long)` ...). This
// module is the only place that turns those tokens into the active locale's
// wording, so the plugin itself never carries UI copy (ADR 0030 D4).

import type { Translator } from '../i18n.ts';

const ATTRIBUTE_PREFIX = 'attributes.';
const ATTRIBUTE_DUPLICATE = /^(.*)#(\d+)$/;
const ATTRIBUTE_TYPE_SUFFIX = /^(.*?)\s+\((bool|char|short|long|text|bag|double|point2d|point3d|handle|type_-?[0-9]+)\)$/s;
const ATTRIBUTE_ITEMS = /^items:(\d+)$/;

const SOURCE_LABEL_KEYS: Readonly<Record<string, string>> = {
  'proxy-entity': 'properties.tch.source.proxy_entity',
  'unknown-entity': 'properties.tch.source.unknown_entity',
  'unknown': 'properties.tch.source.unknown',
};

function translated(
  t: Translator,
  key: string,
  fallback: string,
  params?: Readonly<Record<string, unknown>>,
): string {
  const label = t(key, params);
  return label === key ? fallback : label;
}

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
 * Split an `attributes.<name>[#<n>]` row key back into its human name.
 *
 * Attribute names are machine-encoded by the plugin (`%XX` for characters
 * outside the stable-key alphabet). The duplicate counter is the only literal
 * `#` in the key, so it is removed before decoding; a leading `attributes.`
 * repeated by an attribute whose stored name already has that prefix is
 * collapsed so the fallback never prints `属性 · attributes.foo`.
 */
function attributeRowName(raw: string): { name: string; duplicate: number } {
  let base = raw;
  let duplicate = 1;
  const marker = ATTRIBUTE_DUPLICATE.exec(base);
  if (marker !== null && Number(marker[2]) > 1) {
    base = marker[1];
    duplicate = Number(marker[2]);
  }
  while (base.startsWith(ATTRIBUTE_PREFIX)) base = base.slice(ATTRIBUTE_PREFIX.length);
  let name = base;
  try {
    name = decodeURIComponent(base);
  } catch {
    // A malformed escape is kept verbatim so the row stays diagnosable.
  }
  return { name, duplicate };
}

/**
 * Row label. Universal property-table rows (`attributes.<name>`) use the
 * generic "Attribute · name" sentence so S3/S5/Vt5 and `text.0` stay readable;
 * duplicate names add their ordinal instead of leaking the `#2` marker. An
 * unrecognized non-attribute key shows a localized placeholder (the raw key
 * stays on the `<dt title>` in the palette) rather than mixing Chinese copy
 * with an English machine key.
 */
export function pluginRowLabel(key: string, t: Translator): string {
  const catalogKey = `properties.tch.${key}`;
  const label = t(catalogKey);
  if (label !== catalogKey) return label;
  if (key.startsWith(ATTRIBUTE_PREFIX)) {
    const { name, duplicate } = attributeRowName(key.slice(ATTRIBUTE_PREFIX.length));
    if (duplicate > 1) {
      return translated(
        t,
        'properties.vendor.attribute_duplicate',
        translated(t, 'properties.vendor.attribute', name, { name }),
        { name, index: duplicate },
      );
    }
    return translated(t, 'properties.vendor.attribute', name, { name });
  }
  return translated(t, 'properties.vendor.unknown_label', key);
}

function sourceLabel(value: string, t: Translator): string {
  const key = SOURCE_LABEL_KEYS[value];
  return key === undefined ? value : translated(t, key, value);
}

function attributeTypeLabel(typeName: string, t: Translator): string {
  const dynamic = /^type_(-?[0-9]+)$/.exec(typeName);
  if (dynamic !== null) {
    return translated(t, 'properties.tch.type.unknown', typeName, { code: dynamic[1] });
  }
  return translated(t, `properties.tch.type.${typeName}`, typeName);
}

function attributeScalarLabel(base: string, typeName: string | null, t: Translator): string {
  const items = ATTRIBUTE_ITEMS.exec(base);
  if (items !== null) {
    return translated(t, 'properties.tch.value.items', base, { count: items[1] });
  }
  if (typeName === 'bool' && (base === 'true' || base === 'false')) {
    return translated(t, base === 'true' ? 'properties.tch.value.true' : 'properties.tch.value.false', base);
  }
  return base;
}

function attributeValueLabel(value: string, t: Translator): string {
  const suffix = ATTRIBUTE_TYPE_SUFFIX.exec(value);
  const rawBase = suffix === null ? value : suffix[1];
  const typeName = suffix === null ? null : suffix[2];
  const base = attributeScalarLabel(rawBase, typeName, t);
  if (typeName === null) return base;
  const typeLabel = attributeTypeLabel(typeName, t);
  return translated(
    t,
    'properties.tch.value.typed',
    `${base} (${typeLabel})`,
    { value: base, type: typeLabel },
  );
}

/**
 * Row value for the active locale.
 *
 * Machine tokens stay stable in the plugin; only their presentation changes:
 * `TCH_WALL` -> translated class, `proxy-entity` / `unknown-entity` -> source
 * wording, `6 protected` -> localized protected version, and attribute type
 * suffixes (`long`, `text`, `point3d`, `type_N`) plus `items:N` / booleans are
 * rendered in the host language. Unknown values are returned verbatim.
 */
export function pluginValueLabel(key: string, value: string, t: Translator): string {
  if (key === 'identity.class') return pluginClassLabel(value, t);
  if (key === 'identity.source') return sourceLabel(value, t);
  if (key === 'identity.layer' && value === 'unknown') {
    return translated(t, 'properties.tch.value.unknown', value);
  }
  if (key === 'identity.tch_base') {
    const protectedVersion = /^(\d+)\s+protected$/.exec(value);
    if (protectedVersion !== null) {
      return translated(
        t,
        'properties.tch.identity.tch_base.protected',
        value,
        { version: protectedVersion[1] },
      );
    }
    return value;
  }
  if (key.startsWith(ATTRIBUTE_PREFIX)) return attributeValueLabel(value, t);
  return value;
}
