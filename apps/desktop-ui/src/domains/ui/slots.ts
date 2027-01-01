// Domain UI slots: the one presentation contract every domain profile and plugin
// contributes to.
//
// The React tree has one shape, but the chrome above the drawing is assembled
// from **named slots** rather than hard-wired regions:
//
//   * `ribbon`    the top ribbon band (`bim`'s Revit-style tabs and panels);
//   * `menu`      the top menu bar (the drafting profile's ribbon collapses to
//                 the same renderer; `concept` uses it as a real menubar);
//   * `toolbar`   the left tool column (`concept`'s Large Tool Set);
//   * `tray`      the right default tray (`concept`'s Entity Info / Tags / ...).
//
// A contribution is **data**, never JSX: the same `RibbonTab`/`RibbonPanel`/
// `RibbonItem` vocabulary the drafting ribbon already uses, plus a small tray
// panel descriptor. That is what lets a plugin extend the interface without
// shipping React, and what keeps dispatch on the one funnel (`runItem` →
// `cad_command` / a shell action) instead of opening a second path.
//
// This module is React-free and side-effect free; `registry.ts` owns the mutable
// tables and `use-ui-layout.ts` is the React binding.
import type { RibbonPanel, RibbonTab } from '../../ribbon/ribbon-model.ts';
import type { DomainId } from '../domains.ts';

/** The slots a domain (or plugin) can fill today. */
export type DomainSlot = 'ribbon' | 'menu' | 'toolbar' | 'tray' | 'statusBar' | 'optionsBar';

/**
 * A live status-bar readout the host knows how to bind.
 *
 * Readouts are the **host's** state, not a plugin mirror: a domain names which
 * ones its bar shows, and the renderer reads `cad_status` for each. A plugin
 * cannot invent new readout sources (that would be a second data path); it can
 * only contribute its own items.
 */
export type StatusBarReadout =
  | 'toolStep'
  | 'selection'
  | 'viewMode'
  | 'space'
  | 'workset'
  | 'designOption';

/** One status-bar action: a router command or a chrome action. */
export interface StatusBarItem {
  readonly id: string;
  /** Catalog key; a plugin supplies literal text instead (never both shown). */
  readonly labelKey: string;
  /** Literal label from a plugin contribution; wins over `labelKey`. */
  readonly label?: string;
  readonly icon?: string;
  /** Exactly one of `command`, `action` or `pendingKey`. */
  readonly command?: string;
  readonly action?: string;
  /** A capability this build cannot service; rendered disabled with its sentence. */
  readonly pendingKey?: string;
  readonly pendingText?: string;
  /** Extra hover sentence (a catalog key). */
  readonly hintKey?: string;
  /** Placement; the default is the trailing (right) group. */
  readonly align?: 'start' | 'end';
}

/**
 * A domain status bar.
 *
 * Replacing the drafting bar is a **profile** choice: a domain registers a spec
 * here, and `StatusBarRegion` renders it instead of the default bar. Plugins
 * travel the same registry path and may replace it (the later registration
 * wins), which is what "the status bar supports a plugin rewrite" means.
 */
export interface StatusBarSpec {
  readonly id: string;
  readonly ariaLabelKey: string;
  /** Literal accessibility label from a plugin; wins over `ariaLabelKey`. */
  readonly ariaLabel?: string;
  readonly readouts?: readonly StatusBarReadout[];
  readonly items?: readonly StatusBarItem[];
}

/**
 * The built-in body an options-bar contribution renders.
 *
 * `bimContext` is the BIM contextual strip: it reads the real selection/tool
 * state from `cad_status` (it carries no static option rows of its own) and
 * offers the matching real actions. The set is closed: a plugin cannot inject
 * JSX through this slot.
 */
export type OptionsBarKind = 'bimContext';

/**
 * A domain's options bar, rendered below its ribbon and above the drawing (or
 * above the status bar after the session's "Dock at Bottom" toggle).
 *
 * Replacing the strip is a **profile** choice, like `statusBar`: the domain
 * registers a spec here, and the mounted region renders it. A later registry
 * registration (or plugin patch) replaces the spec wholesale.
 */
export interface OptionsBarSpec {
  readonly id: string;
  readonly ariaLabelKey: string;
  readonly kind: OptionsBarKind;
}


/**
 * A default-tray panel.
 *
 * `kind` names the **built-in** body the tray renders. A plugin cannot inject
 * arbitrary React; it can add a declarative panel (`pending` with its own
 * sentence) or one of the registered bodies. Adding a new body is a code change
 * in `DomainTray.tsx`, which keeps the tray's write paths reviewable.
 */
export type TrayPanelKind =
  | 'entityInfo'
  | 'components'
  | 'styles'
  | 'tags'
  | 'conceptTags'
  | 'scenes'
  | 'instructor'
  | 'bimQuery'
  | 'bimProperties'
  | 'bimBrowser'
  | 'bimSchedule'
  | 'bimSystemBrowser'
  | 'bimAddins'
  | 'bimCover'
  | 'bimPhasing'
  | 'bimProjectInfo'
  | 'bimColorScheme'
  | 'bimLoadFamily'
  | 'bimLink'
  | 'bimWorksets'
  | 'bimLevels'
  | 'bimFamilies'
  | 'bimViewRange'
  | 'bimViewTemplates'
  | 'bimDesignOptions'
  | 'bimViewFilters'
  | 'bimGlobalParameters'
  | 'bimAnnotationTools'
  | 'bimKeynoteLibrary'
  | 'bimDatumTools'
  | 'bimOpeningTools'
  | 'bimMullion'
  | 'bimCurtainGrid'
  | 'bimCurtainByFace'
  | 'bimPlacementTables'
  | 'bimAssembly'
  | 'mechanicalTree'
  | 'mechanicalProperty'
  | 'mechanicalDisplay'
  | 'assemblyMates'
  | 'assemblyReplace'
  | 'componentPattern'
  | 'mirrorComponent'
  | 'assemblyInsert'
  | 'weldmentPanel'
  | 'configurations'
  | 'sketchSlot'
  | 'sketchFillet'
  | 'sketchChamfer'
  | 'hole'
  | 'extrudeCut'
  | 'transform3d'
  | 'featureOps'
  | 'drawingSheets'
  | 'drawingFields'
  | 'drawingSection'
  | 'drawingDetail'
  | 'drawingNote'
  | 'drawingSymbols'
  | 'drawingBom'
  | 'drawingViewPalette'
  | 'drawingModelViews'
  | 'drawingTables'
  | 'make2d'
  | 'materials'
  | 'soften'
  | 'shadows'
  | 'fog'
  | 'outliner'
  | 'matchPhoto'
  | 'overlays'
  | 'pending';

/** One tray panel, in vertical order. */
export interface TrayPanel {
  readonly id: string;
  readonly titleKey: string;
  /** Literal title from a plugin contribution; wins over `titleKey`. */
  readonly title?: string;
  readonly kind: TrayPanelKind;
  /** For `kind: 'pending'`: the stable catalog sentence naming what is missing. */
  readonly pendingKey?: string;
  /** A plugin-supplied literal version of that sentence. */
  readonly pendingText?: string;
}

/** One domain's UI contribution. Every slot is optional. */
export interface DomainUiLayout {
  /**
   * Top ribbon tabs (`RibbonTab` = one tab + its panels). Rendered as a real
   * band by `DomainRibbonBand`; this is the Revit-style surface, distinct from
   * `menu` (a dropdown menubar).
   */
  readonly ribbon?: readonly RibbonTab[];
  /** Top-level menus (`RibbonTab` = one trigger + its sections). */
  readonly menu?: readonly RibbonTab[];
  /** Left tool groups (`RibbonPanel` = one titled group of items). */
  readonly toolbar?: readonly RibbonPanel[];
  /** Right default-tray panels. */
  readonly tray?: readonly TrayPanel[];
  /**
   * The profile's own bottom status bar. Absent means the drafting bar renders;
   * present replaces it for that domain. A plugin patch with a spec replaces the
   * domain's value wholesale (the later registration wins).
   */
  readonly statusBar?: StatusBarSpec;
  /**
   * The profile's own options bar (context strip below the ribbon). Absent
   * means nothing renders and the row takes no space.
   */
  readonly optionsBar?: OptionsBarSpec;
}

/**
 * A runtime patch from a plugin.
 *
 * `domain: '*'` applies to every profile. Patches merge **additively**: a menu
 * or toolbar group with an existing id keeps its order and gains the patch's
 * panels/items; a new id is appended. A tray panel with the same id replaces
 * the domain's panel (the later registration wins), so a plugin can restyle a
 * panel without duplicating it.
 */
export interface DomainUiPatch extends DomainUiLayout {
  readonly id: string;
  readonly domain: DomainId | '*';
}
