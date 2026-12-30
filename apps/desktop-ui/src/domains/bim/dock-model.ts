// Pure model for the BIM left dock's two palettes.
//
// Everything here is plain data derived from the host's `cad_status`: the
// selection rows, the layout tabs, block definitions, document groups and
// external references. No React, no DOM and no writes live in this module, which
// is what lets the Node contract test exercise the tree/filter/grouping helpers
// without a renderer.
//
// Nothing is invented. A section with no host rows keeps an explicit empty
// sentence key, and a tree row carries `entityIds` only when the host itself
// reported exact entity ids (a group member's `entityId`). Rows without a real
// target stay informational; the dock never fabricates a "selected" row.
import type {
  CadBimFamilyStatus,
  CadBlockStatus,
  CadGroupStatus,
  CadReferenceStatus,
  CadSelectionRow,
  CadViewStatus,
} from '../../cad/cad-status.ts';
import type { CadLayoutTab, CadSourceSurfaceStatus } from '../../cad/cad-status.ts';
import { layoutSpaceCommand } from '../../layout/layout-tabs.ts';

/** The host fields the dock reads (the shell status is a superset). */
export interface BrowserHostStatus {
  readonly documentLabel?: string | null;
  readonly layouts?: readonly CadLayoutTab[];
  readonly blocks?: readonly CadBlockStatus[];
  readonly groups?: readonly CadGroupStatus[];
  readonly references?: readonly CadReferenceStatus[];
  readonly views?: readonly CadViewStatus[];
  readonly sourceSurfaces?: readonly CadSourceSurfaceStatus[];
  readonly bimFamilies?: readonly CadBimFamilyStatus[];
}

/** The kind of a project-browser row; it only chooses the row's glyph. */
export type BrowserNodeKind =
  | 'model'
  | 'view'
  | 'layout'
  | 'family'
  | 'group'
  | 'member'
  | 'link'
  | 'schedule'
  | 'source';

/** The non-selection actions a tree row can carry today. */
export type BrowserNodeAction = 'bimBrowse' | 'bimSchedule' | 'bimFamilyType';

/** One project-browser row, already shaped for rendering. */
export interface BrowserNode {
  /** Stable key for React and for the local expand/collapse set. */
  readonly key: string;
  /** Literal host name (a layout, block, group or reference name). */
  readonly label?: string | null;
  /** Catalog key; wins over `label` when both exist. */
  readonly labelKey?: string;
  /** Placeholder values for `labelKey` (`{id}`, …). */
  readonly labelParams?: Readonly<Record<string, string | number>>;
  readonly kind: BrowserNodeKind;
  /** Catalog key for the trailing meta cell (a count or a reference state). */
  readonly metaKey?: string;
  /** When set, the meta key resolves with `{count}`. */
  readonly metaCount?: number;
  /** Exact host entity ids one click may select; absent means informational. */
  readonly entityIds?: readonly number[];
  /** A non-selection action (the schedule leaf opens the BIM browse panel). */
  readonly action?: BrowserNodeAction;
  /** The imported family type id a `bimFamilyType` row selects. */
  readonly bimTypeId?: string;
  /** An exact command line this row dispatches (`VIEW RESTORE <name>`). */
  readonly command?: string;
  readonly children?: readonly BrowserNode[];
}

/** One top-level category of the project browser. */
export interface BrowserSection {
  readonly key: string;
  /** Catalog key of the category title. */
  readonly titleKey: string;
  /** Catalog key of the sentence shown when the category has no rows. */
  readonly emptyKey: string;
  readonly nodes: readonly BrowserNode[];
}

/** The catalog lookup the filter uses (the bound `t` fits). */
export type BrowserTranslate = (
  key: string,
  params?: Readonly<Record<string, unknown>> | null,
) => string;

/**
 * Canonical top-level group order of the single project-browser tree.
 *
 * The groups map one-to-one onto the host status blocks below; `legends` has
 * no host field and therefore always stays present as an honestly empty
 * group. Unknown future groups keep their input order after these.
 */
export const BROWSER_SECTION_ORDER = Object.freeze([
  'views',
  'legends',
  'schedules',
  'sheets',
  'families',
  'groups',
  'links',
] as const);

/**
 * Reorder top-level groups into the canonical order.
 *
 * Known keys come first in `BROWSER_SECTION_ORDER`; any section whose key is
 * not in the list follows in its original input order. The input is never
 * mutated, so callers can keep the host-derived tree untouched.
 */
export function sortBrowserSections(
  sections: readonly BrowserSection[],
): readonly BrowserSection[] {
  const byKey = new Map<string, BrowserSection>();
  for (const section of sections) byKey.set(section.key, section);
  const ordered: BrowserSection[] = [];
  for (const key of BROWSER_SECTION_ORDER) {
    const section = byKey.get(key);
    if (section !== undefined) ordered.push(section);
  }
  const known = new Set<string>(BROWSER_SECTION_ORDER);
  for (const section of sections) {
    if (!known.has(section.key)) ordered.push(section);
  }
  return ordered;
}

/**
 * The count shown beside a root group: the number of direct host rows.
 *
 * Nested children (group members, family types, sheet viewports) belong to
 * their parent row, so the group count matches the rows one level below it.
 */
export function browserSectionCount(section: BrowserSection): number {
  return section.nodes.length;
}

/**
 * The single-tree view for one query.
 *
 * Groups are always rendered in the canonical order; a non-empty query then
 * filters every group by node label, keeping parent chains and dropping
 * groups without a hit. An empty query returns the full ordered tree.
 */
export function browserTreeForQuery(
  sections: readonly BrowserSection[],
  query: string,
  t: BrowserTranslate = key => key,
): readonly BrowserSection[] {
  return filterBrowserTree(sortBrowserSections(sections), query, t);
}

/** One selection group (the host's `row.group`, in first-seen order). */
export interface SelectionGroup {
  readonly group: string;
  readonly rows: readonly CadSelectionRow[];
}

/** The visible stand-in for a null or mixed selection value. */
export const EMPTY_VALUE = '\u2014';

function textOf(node: BrowserNode, t: BrowserTranslate): string {
  return node.labelKey ? t(node.labelKey, node.labelParams) : (node.label ?? '');
}

/**
 * Group the host's selection rows by their stable `row.group`.
 *
 * The host already orders the rows; this only buckets them, keeping the first
 * group's appearance order and the row order inside each bucket. It never
 * merges two machine groups into one heading.
 */
export function groupSelectionRows(
  rows: readonly CadSelectionRow[],
): readonly SelectionGroup[] {
  const order: string[] = [];
  const buckets = new Map<string, CadSelectionRow[]>();
  for (const row of rows) {
    let bucket = buckets.get(row.group);
    if (!bucket) {
      bucket = [];
      buckets.set(row.group, bucket);
      order.push(row.group);
    }
    bucket.push(row);
  }
  return order.map(group => ({ group, rows: buckets.get(group) ?? [] }));
}

/** The cell text for one selection row: the value, or an em dash. */
export function selectionValue(row: CadSelectionRow): string {
  return row.mixed || row.value === null ? EMPTY_VALUE : row.value;
}

/** A group member's entity id, parsed only when the wire string is safe. */
function memberId(raw: string): number | null {
  const id = Number(raw);
  return Number.isSafeInteger(id) && id >= 0 ? id : null;
}

function layoutNode(layout: CadLayoutTab, kind: 'layout' | 'view'): BrowserNode {
  return {
    key: `${kind}:layout:${layout.id}`,
    label: layout.name,
    kind: 'layout',
    metaKey: 'bim.dock.tree.viewports',
    metaCount: layout.viewportCount,
    // The host already accepts `SPACE #<id>` for a drawing layout; clicking
    // the layout row switches to it through that same command. An unsupported
    // representation layer keeps the row informational (no dead command).
    ...(layout.supported ? { command: layoutSpaceCommand(layout.id) } : {}),
  };
}

/**
 * Build the project-browser tree from the host's own status blocks.
 *
 * The category order follows the Project Browser's fixed 2026 group order (views,
 * legends, schedules, sheets, families, groups, links). Views show model space
 * plus the real layout tabs; Sheets repeats the layout tabs because this build
 * has no separate sheet model; Families are block definitions (their member
 * counts are the real block member counts); Groups expose each captured member
 * with its exact entity id; Links are the external references; the schedule
 * leaf opens the live component schedule panel and says so in its label.
 * Legends keep an honestly empty category: the host reports no legend rows, so
 * the category only carries its empty sentence and never fabricates a row.
 */
export function buildBrowserTree(
  status: BrowserHostStatus | null | undefined,
  documentOpen?: boolean,
): readonly BrowserSection[] {
  const layouts = status?.layouts ?? [];
  const blocks = status?.blocks ?? [];
  const groups = status?.groups ?? [];
  const references = status?.references ?? [];
  const hasDocument = documentOpen
    ?? (typeof status?.documentLabel === 'string' && status.documentLabel.length > 0);

  // Named views are document rows (`tables/views.json`). A row restores its
  // stored camera through the ordinary `VIEW RESTORE` command; no local camera
  // mirror is kept here.
  const namedViews: BrowserNode[] = (status?.views ?? []).map((view, index) => ({
    key: `view:named:${index}:${view.name}`,
    label: view.name,
    kind: 'view',
    command: `VIEW RESTORE ${view.name}`,
    metaKey: view.is3d ? 'bim.dock.tree.view_3d' : 'bim.dock.tree.view_2d',
  }));
  // Imported source views/sheets/viewports are **metadata-only** rows: they
  // never carry a command or a camera. A source sheet owns its placed
  // viewports as children; the rows are informational by construction.
  const sourceRows = status?.sourceSurfaces ?? [];
  const sourceViews: BrowserNode[] = hasDocument
    ? sourceRows
      .filter(row => row.kind === 'view')
      .map(row => ({
        key: `view:source:${row.id}`,
        label: row.name,
        kind: 'source' as const,
        metaKey: row.hasCamera
          ? 'bim.dock.tree.source_camera'
          : row.hasView
            ? 'bim.dock.tree.source_view_openable'
            : row.is3d
              ? 'bim.dock.tree.source_3d'
              : 'bim.dock.tree.source_view',
        // A camera-bearing source view with a real target was imported as a
        // named view, so this row restores it through the ordinary command. A
        // plan/section/drafting row with a derived camera opens through
        // `VIEWSOURCE <id>`. A row with neither stays informational.
        ...(row.restore === null
          ? row.hasView
            ? { command: `VIEWSOURCE ${row.id}` }
            : {}
          : { command: `VIEW RESTORE ${row.restore}` }),
      }))
    : [];
  const viewportsBySheet = new Map<number, BrowserNode[]>();
  for (const row of sourceRows) {
    if (row.kind !== 'viewport' || row.parent === null) continue;
    const list = viewportsBySheet.get(row.parent) ?? [];
    list.push({
      key: `sheet:viewport:${row.id}`,
      label: row.name,
      kind: 'source',
      metaKey: 'bim.dock.tree.source_viewport',
    });
    viewportsBySheet.set(row.parent, list);
  }
  const sourceSheets: BrowserNode[] = hasDocument
    ? sourceRows
      .filter(row => row.kind === 'sheet')
      .map(row => ({
        key: `sheet:source:${row.id}`,
        label: row.number === null ? row.name : `${row.number} · ${row.name}`,
        kind: 'source' as const,
        metaKey: 'bim.dock.tree.source_sheet',
        children: viewportsBySheet.get(row.id) ?? [],
      }))
    : [];
  const views: BrowserNode[] = [
    ...(hasDocument ? [{
      key: 'view:model',
      labelKey: 'bim.dock.tree.model_space',
      kind: 'model' as const,
    }] : []),
    ...namedViews,
    ...sourceViews,
    ...layouts.map(layout => layoutNode(layout, 'view')),
  ];

  const sheets: BrowserNode[] = [
    ...sourceSheets,
    ...layouts.map(layout => layoutNode(layout, 'layout')),
  ];

  const blockFamilies: BrowserNode[] = blocks.map((block, index) => ({
    key: `family:${index}:${block.name ?? 'unnamed'}`,
    ...(block.name === null
      ? { labelKey: 'bim.dock.tree.unnamed_block' }
      : { label: block.name }),
    kind: 'family',
    metaKey: 'bim.dock.tree.members',
    metaCount: block.memberCount,
  }));
  // Imported family definitions append after block definitions. Each family's
  // type children carry the host type id; pressing one asks the host to select
  // that type's drawing instances (there is no local selection mirror).
  const importedFamilies: BrowserNode[] = (status?.bimFamilies ?? []).map(family => ({
    key: `family:bim:${family.source}:${family.name}`,
    label: family.name,
    kind: 'family',
    metaKey: 'bim.dock.tree.types',
    metaCount: family.types.length,
    children: family.types.map(type => ({
      key: `family:bim-type:${type.id}`,
      label: type.name,
      kind: 'family',
      metaKey: 'bim.dock.tree.instances',
      metaCount: type.instanceCount,
      action: 'bimFamilyType',
      bimTypeId: type.id,
    })),
  }));
  const families: BrowserNode[] = [...blockFamilies, ...importedFamilies];

  const groupNodes: BrowserNode[] = groups.map((group, index) => {
    const members: BrowserNode[] = [];
    group.members.forEach((member, memberIndex) => {
      const id = memberId(member.entityId);
      if (id === null) return;
      members.push({
        key: `group:${index}:member:${memberIndex}`,
        labelKey: 'bim.dock.tree.member',
        labelParams: { id },
        kind: 'member',
        // A member inside a block instance has no top-level selectable entity
        // id: keep the row readable but informational instead of sending the
        // block-local id to `cad_select_entities`.
        ...(member.instancePath.length === 0 ? { entityIds: [id] } : {}),
      });
    });
    return {
      key: `group:${index}:${group.name}`,
      label: group.name,
      kind: 'group',
      metaKey: 'bim.dock.tree.members',
      metaCount: group.memberCount,
      children: members,
    };
  });

  const links: BrowserNode[] = references.map((reference, index) => ({
    key: `link:${index}:${reference.name}`,
    label: reference.name,
    kind: 'link',
    metaKey: referenceStateKey(reference.status),
  }));

  const schedules: BrowserNode[] = hasDocument
    ? [{
      key: 'schedule:browse',
      labelKey: 'bim.dock.tree.schedule_open',
      kind: 'schedule',
      action: 'bimSchedule',
    }]
    : [];

  return sortBrowserSections([
    {
      key: 'views',
      titleKey: 'bim.dock.tree.views',
      emptyKey: 'bim.dock.tree.views.empty',
      nodes: views,
    },
    {
      key: 'legends',
      titleKey: 'bim.dock.tree.legends',
      emptyKey: 'bim.dock.tree.legends.empty',
      // No host field reports legend views yet; keep the category empty and
      // honest instead of mirroring views into it.
      nodes: [],
    },
    {
      key: 'schedules',
      titleKey: 'bim.dock.tree.schedules',
      emptyKey: 'bim.dock.tree.schedules.empty',
      nodes: schedules,
    },
    {
      key: 'sheets',
      titleKey: 'bim.dock.tree.sheets',
      emptyKey: 'bim.dock.tree.sheets.empty',
      nodes: sheets,
    },
    {
      key: 'families',
      titleKey: 'bim.dock.tree.families',
      emptyKey: 'bim.dock.tree.families.empty',
      nodes: families,
    },
    {
      key: 'groups',
      titleKey: 'bim.dock.tree.groups',
      emptyKey: 'bim.dock.tree.groups.empty',
      nodes: groupNodes,
    },
    {
      key: 'links',
      titleKey: 'bim.dock.tree.links',
      emptyKey: 'bim.dock.tree.links.empty',
      nodes: links,
    },
  ]);
}

/** The catalog key of one reference state (the host's closed status set). */
export function referenceStateKey(status: string): string {
  switch (status) {
    case 'browser-unavailable': return 'bim.dock.ref.browser_unavailable';
    case 'refused-path': return 'bim.dock.ref.refused_path';
    case 'depth-exceeded': return 'bim.dock.ref.depth_exceeded';
    case 'skipped-overlay': return 'bim.dock.ref.skipped_overlay';
    default: return `bim.dock.ref.${status.replaceAll('-', '_')}`;
  }
}

/** Whether a category has no rows (so the dock shows its empty sentence). */
export function browserSectionIsEmpty(section: BrowserSection): boolean {
  return section.nodes.length === 0;
}

function filterNode(node: BrowserNode, needle: string, t: BrowserTranslate): BrowserNode | null {
  if (textOf(node, t).toLowerCase().includes(needle)) return node;
  const children = (node.children ?? [])
    .map(child => filterNode(child, needle, t))
    .filter((child): child is BrowserNode => child !== null);
  if (children.length === 0) return null;
  return { ...node, children };
}

/**
 * Filter the tree by a case-insensitive row label.
 *
 * A matching parent keeps all of its children (searching a group name should
 * show its members); a matching child keeps the parent chain so the hit is
 * reachable. Categories with no hit are dropped, which is what lets the dock
 * show one "no matches" sentence instead of six empty categories. An empty
 * query returns the input unchanged.
 */
export function filterBrowserTree(
  sections: readonly BrowserSection[],
  query: string,
  t: BrowserTranslate = key => key,
): readonly BrowserSection[] {
  const needle = query.trim().toLowerCase();
  if (needle === '') return sections;
  return sections
    .map(section => ({
      ...section,
      nodes: section.nodes
        .map(node => filterNode(node, needle, t))
        .filter((node): node is BrowserNode => node !== null),
    }))
    .filter(section => section.nodes.length > 0);
}

/** The catalog key of a browser row's label (also used by the filter). */
export function browserNodeLabel(node: BrowserNode, t: BrowserTranslate): string {
  return textOf(node, t);
}
