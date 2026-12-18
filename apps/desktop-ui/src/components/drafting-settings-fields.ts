// Pure descriptors for the AutoCAD 2024 Drafting Settings pages.
//
// The host models only the controls wired in DraftingSettingsDialog. Every other
// official field from the 2024 pages is listed here as a disabled placeholder so
// the pages keep the official field order without inventing a sysvar or write
// path. The JSX renderer in `drafting-settings-placeholders.tsx` turns each
// descriptor into a `disabled` + `data-pending="true"` control; tests pin the
// descriptors without needing a DOM or a .tsx import.
import { OSNAP_MODE_BITS } from '../cad/cad-status-shape.ts';

/** One object snap mode row on the AutoCAD 2024 Object Snap page. */
export interface ObjectSnapModeItem {
  readonly id: string;
  readonly labelKey: string;
  /** The AutoCAD 2024 `OSMODE` bit for this mode. */
  readonly bit: number;
  /**
   * Whether the host snap engine produces candidates for this mode. The eight
   * unmodelled rows stay disabled: their stored `OSMODE` bit is shown, but the
   * engine never honours it.
   */
  readonly modelled: boolean;
}

/**
 * The official AutoCAD 2024 Object Snap page order, two columns of seven.
 *
 * Left: Endpoint, Midpoint, Center, Geometric Center, Node, Quadrant,
 * Intersection. Right: Extension, Insertion, Perpendicular, Tangent, Nearest,
 * Apparent intersection, Parallel.
 */
export const OBJECT_SNAP_MODE_COLUMNS: readonly (readonly ObjectSnapModeItem[])[] = Object.freeze([
  Object.freeze([
    { id: 'endpoint', labelKey: 'drafting_settings.osnap.endpoint', bit: OSNAP_MODE_BITS.endpoint, modelled: true },
    { id: 'midpoint', labelKey: 'drafting_settings.osnap.midpoint', bit: OSNAP_MODE_BITS.midpoint, modelled: true },
    { id: 'center', labelKey: 'drafting_settings.osnap.center', bit: OSNAP_MODE_BITS.center, modelled: true },
    { id: 'geometric_center', labelKey: 'drafting_settings.osnap.geometric_center', bit: 1024, modelled: false },
    { id: 'node', labelKey: 'drafting_settings.osnap.node', bit: 8, modelled: false },
    { id: 'quadrant', labelKey: 'drafting_settings.osnap.quadrant', bit: OSNAP_MODE_BITS.quadrant, modelled: true },
    { id: 'intersection', labelKey: 'drafting_settings.osnap.intersection', bit: OSNAP_MODE_BITS.intersection, modelled: true },
  ]),
  Object.freeze([
    { id: 'extension', labelKey: 'drafting_settings.osnap.extension', bit: 4096, modelled: false },
    { id: 'insertion', labelKey: 'drafting_settings.osnap.insertion', bit: 64, modelled: false },
    { id: 'perpendicular', labelKey: 'drafting_settings.osnap.perpendicular', bit: OSNAP_MODE_BITS.perpendicular, modelled: true },
    { id: 'tangent', labelKey: 'drafting_settings.osnap.tangent', bit: 256, modelled: false },
    { id: 'nearest', labelKey: 'drafting_settings.osnap.nearest', bit: 512, modelled: false },
    { id: 'apparent_intersection', labelKey: 'drafting_settings.osnap.apparent_intersection', bit: 2048, modelled: false },
    { id: 'parallel', labelKey: 'drafting_settings.osnap.parallel', bit: 8192, modelled: false },
  ]),
]);

/** F11 Object Snap Tracking: an explicit disabled placeholder (no AUTOSNAP write). */
export const OBJECT_SNAP_TRACKING_PLACEHOLDER: PendingFieldSpec = Object.freeze({
  kind: 'checkbox',
  id: 'drafting-settings-f11-object-snap-tracking',
  labelKey: 'drafting_settings.osnap.tracking_on',
  checked: false,
});

/** The input shape a disabled placeholder can render as. */
export type PendingFieldKind = 'checkbox' | 'radio' | 'text' | 'select' | 'listbox' | 'button';

/** One disabled placeholder control on a Drafting Settings page. */
export interface PendingFieldSpec {
  readonly kind: PendingFieldKind;
  readonly id: string;
  readonly labelKey: string;
  readonly name?: string;
  readonly checked?: boolean;
  readonly value?: string;
  readonly options?: readonly string[];
  /** Indented sub-option (e.g. Rectangular/Isometric under Grid snap). */
  readonly nested?: boolean;
}

/** One titled group of disabled placeholders. */
export interface PendingGroupSpec {
  readonly id: string;
  readonly titleKey: string;
  /** Optional lead-in label rendered before the group fields. */
  readonly prefaceKey?: string;
  readonly fields: readonly PendingFieldSpec[];
}

/** One column of groups (the 2024 pages are laid out in two columns). */
export interface PendingColumnSpec {
  readonly id: string;
  readonly groups: readonly PendingGroupSpec[];
}

/** A page's placeholder layout: optional top switches, columns, actions, note. */
export interface PendingTabLayout {
  readonly topFields?: readonly PendingFieldSpec[];
  readonly columns: readonly PendingColumnSpec[];
  readonly actionFields?: readonly PendingFieldSpec[];
  readonly warningKey?: string;
}

/** Snap and Grid placeholders (official 2024 page fields not modelled by this host). */
export const SNAP_GRID_PLACEHOLDERS: PendingTabLayout = Object.freeze({
  columns: Object.freeze([
    Object.freeze({
      id: 'snap-grid-left',
      groups: Object.freeze([
        Object.freeze({
          id: 'snap-spacing-group',
          titleKey: 'drafting_settings.snap_grid.snap_spacing_group',
          fields: Object.freeze([
            Object.freeze({
              kind: 'text', id: 'drafting-settings-snap-x-spacing',
              labelKey: 'drafting_settings.snap_grid.snap_x_spacing', value: '0.5000',
            }),
            Object.freeze({
              kind: 'text', id: 'drafting-settings-snap-y-spacing',
              labelKey: 'drafting_settings.snap_grid.snap_y_spacing', value: '0.5000',
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-equal-xy-spacing',
              labelKey: 'drafting_settings.snap_grid.equal_xy_spacing', checked: true,
            }),
          ]),
        }),
        Object.freeze({
          id: 'polar-spacing-group',
          titleKey: 'drafting_settings.snap_grid.polar_spacing',
          fields: Object.freeze([
            Object.freeze({
              kind: 'text', id: 'drafting-settings-polar-distance',
              labelKey: 'drafting_settings.snap_grid.polar_distance', value: '0.0000',
            }),
          ]),
        }),
        Object.freeze({
          id: 'snap-type-group',
          titleKey: 'drafting_settings.snap_grid.snap_type',
          fields: Object.freeze([
            Object.freeze({
              kind: 'radio', id: 'drafting-settings-snap-type-grid',
              name: 'drafting-settings-snap-type',
              labelKey: 'drafting_settings.snap_grid.grid_snap', checked: true,
            }),
            Object.freeze({
              kind: 'radio', id: 'drafting-settings-snap-type-rectangular',
              name: 'drafting-settings-snap-type-sub',
              labelKey: 'drafting_settings.snap_grid.rectangular_snap',
              checked: true, nested: true,
            }),
            Object.freeze({
              kind: 'radio', id: 'drafting-settings-snap-type-isometric',
              name: 'drafting-settings-snap-type-sub',
              labelKey: 'drafting_settings.snap_grid.isometric_snap', nested: true,
            }),
            Object.freeze({
              kind: 'radio', id: 'drafting-settings-snap-type-polar',
              name: 'drafting-settings-snap-type',
              labelKey: 'drafting_settings.snap_grid.polar_snap',
            }),
          ]),
        }),
      ]),
    }),
    Object.freeze({
      id: 'snap-grid-right',
      groups: Object.freeze([
        Object.freeze({
          id: 'grid-style-group',
          titleKey: 'drafting_settings.snap_grid.grid_style',
          prefaceKey: 'drafting_settings.snap_grid.display_dotted_grid',
          fields: Object.freeze([
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-grid-style-2d',
              labelKey: 'drafting_settings.snap_grid.two_d_model_space',
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-grid-style-block',
              labelKey: 'drafting_settings.snap_grid.block_editor',
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-grid-style-sheet',
              labelKey: 'drafting_settings.snap_grid.sheet_layout',
            }),
          ]),
        }),
        Object.freeze({
          id: 'grid-spacing-group',
          titleKey: 'drafting_settings.snap_grid.grid_spacing',
          fields: Object.freeze([
            Object.freeze({
              kind: 'text', id: 'drafting-settings-grid-x-spacing',
              labelKey: 'drafting_settings.snap_grid.grid_x_spacing', value: '0.5000',
            }),
            Object.freeze({
              kind: 'text', id: 'drafting-settings-grid-y-spacing',
              labelKey: 'drafting_settings.snap_grid.grid_y_spacing', value: '0.5000',
            }),
            Object.freeze({
              kind: 'text', id: 'drafting-settings-major-line-every',
              labelKey: 'drafting_settings.snap_grid.major_line_every', value: '5',
            }),
          ]),
        }),
        Object.freeze({
          id: 'grid-behavior-group',
          titleKey: 'drafting_settings.snap_grid.grid_behavior',
          fields: Object.freeze([
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-adaptive-grid',
              labelKey: 'drafting_settings.snap_grid.adaptive_grid', checked: true,
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-grid-subdivision',
              labelKey: 'drafting_settings.snap_grid.allow_subdivision', nested: true,
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-grid-beyond-limits',
              labelKey: 'drafting_settings.snap_grid.display_beyond_limits', checked: true,
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-grid-dynamic-ucs',
              labelKey: 'drafting_settings.snap_grid.follow_dynamic_ucs',
            }),
          ]),
        }),
      ]),
    }),
  ]),
});

/** Polar Tracking placeholders: every official control on this page is unmodelled. */
export const POLAR_TRACKING_PLACEHOLDERS: PendingTabLayout = Object.freeze({
  topFields: Object.freeze([
    Object.freeze({
      kind: 'checkbox', id: 'drafting-settings-polar-on',
      labelKey: 'drafting_settings.polar.tracking_on', checked: true,
    }),
  ]),
  columns: Object.freeze([
    Object.freeze({
      id: 'polar-left',
      groups: Object.freeze([
        Object.freeze({
          id: 'polar-angle-settings-group',
          titleKey: 'drafting_settings.polar.angle_settings',
          fields: Object.freeze([
            Object.freeze({
              kind: 'select', id: 'drafting-settings-polar-increment',
              labelKey: 'drafting_settings.polar.increment_angle', value: '90',
              options: Object.freeze(['5', '10', '15', '18', '22.5', '30', '45', '90']),
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-polar-additional',
              labelKey: 'drafting_settings.polar.additional_angles',
            }),
            Object.freeze({
              kind: 'listbox', id: 'drafting-settings-polar-angle-list',
              labelKey: 'drafting_settings.polar.additional_angles_list',
            }),
            Object.freeze({
              kind: 'button', id: 'drafting-settings-polar-new',
              labelKey: 'drafting_settings.polar.new',
            }),
            Object.freeze({
              kind: 'button', id: 'drafting-settings-polar-delete',
              labelKey: 'drafting_settings.polar.delete',
            }),
          ]),
        }),
      ]),
    }),
    Object.freeze({
      id: 'polar-right',
      groups: Object.freeze([
        Object.freeze({
          id: 'polar-tracking-settings-group',
          titleKey: 'drafting_settings.polar.tracking_settings',
          fields: Object.freeze([
            Object.freeze({
              kind: 'radio', id: 'drafting-settings-polar-track-orthogonally',
              name: 'drafting-settings-polar-track',
              labelKey: 'drafting_settings.polar.track_orthogonally_only', checked: true,
            }),
            Object.freeze({
              kind: 'radio', id: 'drafting-settings-polar-track-all-angles',
              name: 'drafting-settings-polar-track',
              labelKey: 'drafting_settings.polar.track_all_polar_angles',
            }),
          ]),
        }),
        Object.freeze({
          id: 'polar-angle-measurement-group',
          titleKey: 'drafting_settings.polar.angle_measurement',
          fields: Object.freeze([
            Object.freeze({
              kind: 'radio', id: 'drafting-settings-polar-absolute',
              name: 'drafting-settings-polar-measure',
              labelKey: 'drafting_settings.polar.absolute', checked: true,
            }),
            Object.freeze({
              kind: 'radio', id: 'drafting-settings-polar-relative',
              name: 'drafting-settings-polar-measure',
              labelKey: 'drafting_settings.polar.relative_last_segment',
            }),
          ]),
        }),
      ]),
    }),
  ]),
});

/** 3D Object Snap placeholders (official 2024 page fields, all unmodelled). */
export const OBJECT_SNAP_3D_PLACEHOLDERS: PendingTabLayout = Object.freeze({
  topFields: Object.freeze([
    Object.freeze({
      kind: 'checkbox', id: 'drafting-settings-3d-snap-on',
      labelKey: 'drafting_settings.osnap3d.on', checked: false,
    }),
  ]),
  columns: Object.freeze([
    Object.freeze({
      id: 'osnap-3d-left',
      groups: Object.freeze([
        Object.freeze({
          id: 'osnap-3d-modes-group',
          titleKey: 'drafting_settings.osnap.modes_title',
          fields: Object.freeze([
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-3d-vertex',
              labelKey: 'drafting_settings.osnap3d.modes.vertex', checked: true,
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-3d-midpoint-on-edge',
              labelKey: 'drafting_settings.osnap3d.modes.midpoint_on_edge',
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-3d-center-of-face',
              labelKey: 'drafting_settings.osnap3d.modes.center_of_face',
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-3d-node',
              labelKey: 'drafting_settings.osnap3d.modes.node', checked: true,
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-3d-knot',
              labelKey: 'drafting_settings.osnap3d.modes.knot', checked: true,
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-3d-perpendicular',
              labelKey: 'drafting_settings.osnap3d.modes.perpendicular',
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-3d-nearest-to-face',
              labelKey: 'drafting_settings.osnap3d.modes.nearest_to_face',
            }),
          ]),
        }),
      ]),
    }),
    Object.freeze({
      id: 'osnap-3d-right',
      groups: Object.freeze([
        Object.freeze({
          id: 'osnap-3d-point-cloud-group',
          titleKey: 'drafting_settings.osnap3d.point_cloud',
          fields: Object.freeze([
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-3d-cloud-node',
              labelKey: 'drafting_settings.osnap3d.cloud.node', checked: true,
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-3d-cloud-intersection',
              labelKey: 'drafting_settings.osnap3d.cloud.intersection', checked: true,
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-3d-cloud-edge',
              labelKey: 'drafting_settings.osnap3d.cloud.edge',
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-3d-cloud-corner',
              labelKey: 'drafting_settings.osnap3d.cloud.corner', checked: true,
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-3d-cloud-nearest-to-plane',
              labelKey: 'drafting_settings.osnap3d.cloud.nearest_to_plane', checked: true,
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-3d-cloud-perpendicular-to-plane',
              labelKey: 'drafting_settings.osnap3d.cloud.perpendicular_to_plane',
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-3d-cloud-perpendicular-to-edge',
              labelKey: 'drafting_settings.osnap3d.cloud.perpendicular_to_edge',
            }),
            Object.freeze({
              kind: 'checkbox', id: 'drafting-settings-3d-cloud-centerline',
              labelKey: 'drafting_settings.osnap3d.cloud.centerline',
            }),
          ]),
        }),
      ]),
    }),
  ]),
  actionFields: Object.freeze([
    Object.freeze({
      kind: 'button', id: 'drafting-settings-3d-select-all',
      labelKey: 'drafting_settings.osnap.select_all',
    }),
    Object.freeze({
      kind: 'button', id: 'drafting-settings-3d-clear-all',
      labelKey: 'drafting_settings.osnap.clear_all',
    }),
  ]),
  warningKey: 'drafting_settings.osnap3d.warning',
});
