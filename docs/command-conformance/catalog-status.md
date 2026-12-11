# Command catalog smoke status

> **Generated file.** Regenerate with `node scripts/command-conformance.cjs --catalog --update-status`.
> This is the **full official-command smoke** profile: every name in the 981-command index
> is checked either through the shared router (`shell_command`) or, for a chrome-local
> selector, through the real command line. It proves the name is routed/refused by the
> declared path, **not** that the command is behaviourally complete. The deep checks for
> LINE/CIRCLE and later specs live in `status.md`.
>
> Native Wayland/Windows/macOS/Android, a real GPU and a real vendor file are **NOT RUN**.

- Generated: `2026-12-11T11:46:55.187Z`
- Commit: `ec33275b35b88b75f6311cff336342a3cc40d5db`
- Carrier: web:dom-canvas (apps/app-web/dist-ui, Chromium + WebGL2)
- Renderer: software (ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver))
- Screenshot contract: Playwright page.screenshot clipped to #cad-canvas (the same contract as web-ui-smoke/canvas-pixels); no system screenshot tool

## Summary

Official index: **981** · smoke rows: **796** · deep specs excluded: 3DALIGN, 3DARRAY, 3DFACE, 3DPOLY, ACISIN, ACISOUT, ALIGN, ARC, ARRAY, ARRAYPATH, ARRAYPOLAR, ARRAYRECT, ATTACH, ATTDEF, ATTEDIT, ATTEXT, BLOCK, BOUNDARY, BOX, BREAK, BREAKATPOINT, CENTERLINE, CENTERMARK, CHAMFER, CHPROP, CHSPACE, CIRCLE, CONE, CONVERTPSTYLES, COPY, CYLINDER, DGNATTACH, DIMALIGNED, DIMANGULAR, DIMARC, DIMBASELINE, DIMCENTER, DIMCONSTRAINT, DIMCONTINUE, DIMDIAMETER, DIMEDIT, DIMEX, DIMIM, DIMINSPECT, DIMJOGGED, DIMLINEAR, DIMORDINATE, DIMOVERRIDE, DIMRADIUS, DIMREASSOC, DIMROTATED, DIMSPACE, DIMSTYLE, DIMTEDIT, DIVIDE, DONUT, DWFATTACH, ELLIPSE, ERASE, EXPLODE, EXTEND, FIELD, FILLET, FILTER, FLATTEN, GEOMCONSTRAINT, GETSEL, GRADIENT, GRID, GROUP, GROUPEDIT, HATCH, HATCHEDIT, HYPERLINK, INSERT, JOIN, JUSTIFYTEXT, LAYCUR, LAYDEL, LAYERP, LAYERSTATE, LAYFRZ, LAYISO, LAYLCK, LAYMCH, LAYMCUR, LAYMRG, LAYOFF, LAYON, LAYOUT, LAYOUTMERGE, LAYOUTWIZARD, LAYTHW, LAYTRANS, LAYULK, LAYWALK, LEADER, LENGTHEN, LINE, MATCHCELL, MATCHPROP, MESH, MINSERT, MIRROR, MLEADER, MLEADERCOLLECT, MLEADEREDIT, MLINE, MOVE, MSPACE, MTEXT, MVIEW, MVSETUP, NEWVIEW, OFFSET, ORTHO, OVERKILL, PAN, PDFATTACH, PDFIMPORT, PEDIT, PLINE, PLOTSTYLE, PLOTTERMANAGER, POINT, POLYGON, PREVIEW, PSPACE, PUBLISH, PURGE, QDIM, QLEADER, QSELECT, RAY, RECTANG, REGION, RENAME, ROTATE, SCALE, SCALETEXT, SELECTSIMILAR, SETBYLAYER, SETVAR, SNAP, SOLID, SPHERE, SPLINE, SPLINEDIT, SSX, STRETCH, STYLESMANAGER, TABLE, TABLEDIT, TABLESTYLE, TCASE, TCIRCLE, TCOUNT, TEXT, TEXTALIGN, TEXTEDIT, TEXTFIT, TEXTMASK, TEXTUNMASK, TJUST, TOLERANCE, TORIENT, TORUS, TRIM, TSCALE, TXT2MTXT, TXTEXP, UCS, UCSMAN, UNGROUP, UNITS, VIEW, VPORTS, VSCURRENT, WBLOCK, WEDGE, WIPEOUT, XATTACH, XBIND, XLINE

Smoke: PASS **796** · FAIL **0** · BLOCKED **0**

| Declared status | Commands | PASS | FAIL | BLOCKED |
| --- | ---: | ---: | ---: | ---: |
| 部分实现 | 620 | 620 | 0 | 0 |
| 完整实现 | 113 | 113 | 0 | 0 |
| 已实现 | 61 | 61 | 0 | 0 |
| 未实现（同名不同义） | 2 | 2 | 0 | 0 |

## Failures and blocked measurements

None in this run.

## Scope

- `router-smoke` calls the session's own `shell_command` after a `CANCEL` + `NEW`; an
  accepted answer or a session-side named refusal both prove the name is routed. A
  `unsupported-runtime: cad_command` refusal means the name is not in the vocabulary.
- `chrome-smoke` types the word through `#cad-command` and requires its exact completion
  row; it records the active tool, entity delta and visible alerts.
- File dialogs, native platform panels, dialogs that need a human and real vendor files are
  outside this profile. A pass is a route check, never a visual/behavioural acceptance.

The full row set (all 981 commands, not only the non-pass rows) is in `catalog-status.json`.

