# Mechanical active-tool PropertyManager (round 6)

## Change

- `MechanicalToolPropertyManager.tsx` renders the real active tool
  (`cad_status.tool`) in the mechanical left manager: the shared tool-label
  catalog name, the shared step-prompt resolver result (omitted when there is
  none), the real point count or the open-ended sentence, and every projected
  typed parameter through the shared `ParameterFlag` / `ParameterChoices` /
  `ParameterGridChoices` / `ParameterSwatch` / `ParameterStepper` controls and
  the existing `shell.toggleToolParameter` / `shell.stepToolParameter` channel.
  A tool with no projected parameters keeps its name, step and prompts and
  renders no invented inputs. The component has no local state, command, IPC
  or storage.
- `MechanicalPropertyManager.tsx` priority is now feature edit > active tool >
  `EntityInfoBody`. A live feature edit keeps the existing panel unchanged.
- `tool-manager-transition.ts` is the pure edge-transition module: tool start
  remembers the current manager and selects `mechanical.properties`; tool end
  restores the remembered manager only when the manager is still
  `mechanical.properties`, the user has not chosen another manager during the
  capture, and no live feature edit owns the panel. Other domains and the
  right-hand tray never select the mechanical manager.
- `DomainTray.tsx` applies the pure transition in the mechanical left tray only
  and writes the one id the helper returns, so a status poll does not repeat a
  selection. The manager store remains the single writer.
- `mechanical-tool-property.css` styles the panel with rules scoped to
  `:root[data-domain="mechanical"]`, reusing the shared parameter-control
  classes. No new i18n key was added.

## Files

- `apps/desktop-ui/src/domains/mechanical/MechanicalToolPropertyManager.tsx`
- `apps/desktop-ui/src/domains/mechanical/mechanical-tool-property.css`
- `apps/desktop-ui/src/domains/mechanical/tool-manager-transition.ts`
- `apps/desktop-ui/src/domains/mechanical/MechanicalPropertyManager.tsx`
- `apps/desktop-ui/src/domains/ui/DomainTray.tsx`
- `apps/desktop-ui/test/mechanical-tool-property-manager.test.ts`
- `apps/desktop-ui/test/mechanical-property-manager.test.ts`

## Validation

Per round instructions, no test, type-check or build command was executed in
this worktree. **NOT RUN**:

```bash
cd apps/desktop-ui
node --test test/mechanical-tool-property-manager.test.ts \
  test/mechanical-property-manager.test.ts \
  test/mechanical-manager-chrome.test.ts
npm test
npm run build
```

The new test file imports and exercises the pure transition module and pins the
component, PropertyManager priority, DomainTray wiring, catalog reuse and
stylesheet scope from the shipped source. Runtime/visual behavior in the Linux
desktop host, and all other carriers, remain **NOT VERIFIED**. The new test
file imports the pure transition module only; it does not render React.
