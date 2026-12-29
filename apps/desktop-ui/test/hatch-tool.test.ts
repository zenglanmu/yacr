// HATCH user-facing surface contract (ADR 0018 decision D, P6b; gradient fill
// channel 2026-10-27).
//
// HATCH is a **pre-selection** tool: the user selects the closed boundary
// objects first (circle, full ellipse or closed polyline) and then runs the
// command. Its point arity is the zero-point exact complement, so the chip has
// no point step: it asks for the boundary while the host reports the tool as not
// ready, and says the boundary is ready once the host's own `ready` flag turns
// true. Ten parameters are numeric/flag codes on the wire; three closed sets
// (pattern type, style, gradient kind) carry `choices` so a control can only reach
// implemented codes, and two of them are read **by name**: the predefined pattern
// (three transcribed entries, still the host's 1-based index on the wire) and the
// gradient kind (Linear / Spherical). The two gradient stops are integer ACI
// indices shown as colour swatches — the wire stays a number.
//
// Nothing here may imply the unimplemented forms — internal-point boundary
// selection, custom pattern names/`.pat` files, associativity. LINE/ARC boundary
// edges **are** stitched into closed loops (as exact bulge arcs) and the copy says
// so. The **three** predefined patterns the host transcribed (ANSI31, ANSI32,
// ANSI37) and the two-colour gradient `LINEAR`/`SPHERICAL` *are* implemented and
// are named by the catalogs; the allow-list checks at the bottom keep every other
// pattern name out and keep the domain's `CYLINDER` spelling out. Every
// user-visible string comes from the shared catalogs.
import test from 'node:test';
import assert from 'node:assert/strict';
import { PRESELECT_PROMPTS, TOOL_READY_PROMPTS, TOOL_STEP_PROMPTS, toolStepPromptKey } from '../src/cad/cad.ts';
import { setToolParameterFlag, setToolParameterNumber, toolParameterViews } from '../src/tools/tool-parameters.ts';
import { TOOL_PARAMETER_SPECS, TOOL_PARAMETERS } from '../src/tools/tool-parameter-specs.ts';
import {
  admitCommandText,
  filterCommandSuggestions,
  isSupportedCommand,
  setCommandCatalog,
  toolLabelKey,
} from '../src/commands/commands.ts';
import {
  CAPABILITY_GATES,
  GESTURE_ONLY_COMMANDS,
} from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { RIBBON_TABS, ribbonCommandIds } from '../src/ribbon/ribbon-model.ts';
import {
  HATCH_OPTION_TOOL_KEYS,
  hatchOptionsActive,
  TOOL_OPTIONS_PANEL_MIN_ROWS,
  toolOptionsActive,
} from '../src/tools/tool-options.ts';
import { readCatalog, readModule } from './helpers.ts';
import { HATCH, HATCH_PARAMS, HOST_NAMES, drawPanel, en, hatchStatus, loaded, parameterStatus, viewOf, views, zh } from "./closes-draw.ts";
