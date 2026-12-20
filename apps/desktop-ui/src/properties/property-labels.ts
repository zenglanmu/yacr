// Catalog labels for the properties palette. The machine keys come from
// `cad-app::selection` (`PropertyRow::new` and `PropertyGroup::for_key`); the
// sets are frozen here so every key has an explicit, reviewed translation. Any
// key the catalog does not know is rendered **as itself** — never a guessed
// label and never dropped.

/** The catalog lookup the palette renders through (`t(key)`). */
export type CatalogTranslate = (key: string) => string;

/**
 * The catalog label for a stable machine property key.
 */
export function propertyRowLabel(t: CatalogTranslate, key: string): string {
  switch (key) {
    case 'id': return t('properties.row.id');
    case 'handle': return t('properties.row.handle');
    case 'type': return t('properties.row.type');
    case 'layer': return t('properties.row.layer');
    case 'space': return t('properties.row.space');
    case 'draw_order': return t('properties.row.draw_order');
    case 'viewport_layout': return t('properties.row.viewport_layout');
    case 'viewport_locked': return t('properties.row.viewport_locked');
    case 'viewport_hide_plot': return t('properties.row.viewport_hide_plot');
    case 'viewport_off': return t('properties.row.viewport_off');
    case 'viewport_source_handle': return t('properties.row.viewport_source_handle');
    case 'instance': return t('properties.row.instance');
    case 'vendor_derived': return t('properties.row.vendor_derived');
    case 'vendor_primitives': return t('properties.row.vendor_primitives');
    case 'vendor_revision': return t('properties.row.vendor_revision');
    case 'sub_element': return t('properties.row.sub_element');
    case 'status': return t('properties.row.status');
    case 'start': return t('properties.row.start');
    case 'end': return t('properties.row.end');
    case 'length': return t('properties.row.length');
    case 'vertices': return t('properties.row.vertices');
    case 'faces': return t('properties.row.faces');
    case 'closed': return t('properties.row.closed');
    case 'bulges': return t('properties.row.bulges');
    case 'center': return t('properties.row.center');
    case 'normal': return t('properties.row.normal');
    case 'radius': return t('properties.row.radius');
    case 'start_angle': return t('properties.row.start_angle');
    case 'sweep': return t('properties.row.sweep');
    case 'ratio': return t('properties.row.ratio');
    case 'degree': return t('properties.row.degree');
    case 'control_points': return t('properties.row.control_points');
    case 'position': return t('properties.row.position');
    case 'triangles': return t('properties.row.triangles');
    case 'block': return t('properties.row.block');
    case 'text': return t('properties.row.text');
    case 'height': return t('properties.row.height');
    case 'font': return t('properties.row.font');
    case 'rotation': return t('properties.row.rotation');
    case 'attachment': return t('properties.row.attachment');
    case 'width_factor': return t('properties.row.width_factor');
    case 'line_spacing': return t('properties.row.line_spacing');
    case 'wrap_width': return t('properties.row.wrap_width');
    case 'shape': return t('properties.row.shape');
    case 'size': return t('properties.row.size');
    case 'opaque_type': return t('properties.row.opaque_type');
    case 'opaque_version': return t('properties.row.opaque_version');
    case 'payload_bytes': return t('properties.row.payload_bytes');
    case 'pixels': return t('properties.row.pixels');
    case 'file': return t('properties.row.file');
    case 'visible': return t('properties.row.visible');
    case 'boundary': return t('properties.row.boundary');
    case 'inverted': return t('properties.row.inverted');
    case 'children': return t('properties.row.children');
    case 'subtype': return t('properties.row.subtype');
    case 'measurement': return t('properties.row.measurement');
    case 'display': return t('properties.row.display');
    case 'loops': return t('properties.row.loops');
    case 'style': return t('properties.row.style');
    case 'content': return t('properties.row.content');
    case 'style_name': return t('properties.row.style_name');
    case 'name': return t('properties.row.name');
    case 'rows': return t('properties.row.rows');
    case 'columns': return t('properties.row.columns');
    case 'cells': return t('properties.row.cells');
    case 'fill': return t('properties.row.fill');
    case 'bim_category': return t('properties.row.bim_category');
    case 'bim_name': return t('properties.row.bim_name');
    case 'bim_level': return t('properties.row.bim_level');
    case 'bim_type': return t('properties.row.bim_type');
    case 'bim_material': return t('properties.row.bim_material');
    case 'bim_source': return t('properties.row.bim_source');
    case 'bim_properties': return t('properties.row.bim_properties');
    case 'bim_evidence': return t('properties.row.bim_evidence');
    case 'roots': return t('properties.row.roots');
    case 'lines': return t('properties.row.lines');
    case 'color': return t('properties.row.color');
    case 'linetype': return t('properties.row.linetype');
    case 'linetype_scale': return t('properties.row.linetype_scale');
    case 'lineweight': return t('properties.row.lineweight');
    case 'transparency': return t('properties.row.transparency');
    // An unknown machine key is shown by its raw key, never fabricated.
    default: return key;
  }
}

/**
 * The catalog label for a stable property-group key (`entity`, `geometry`, …).
 *
 * Groups become section headings in the next palette lane; an unknown group is
 * shown by its raw key here exactly like an unknown row key.
 */
export function propertyGroupLabel(t: CatalogTranslate, group: string): string {
  switch (group) {
    // AutoCAD 2024 names the selected-object identity/display section
    // `General`. The host wire group key stays `entity`; the catalog's
    // `properties.group.general` is the single General label (also used by the
    // empty/current-properties section).
    case 'entity': return t('properties.group.general');
    case 'geometry': return t('properties.group.geometry');
    case 'text': return t('properties.group.text');
    case 'display': return t('properties.group.display');
    case 'bim': return t('properties.group.bim');
    case 'param': return t('properties.group.param');
    default: return group;
  }
}
