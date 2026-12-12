# ADR 0119 — Named views carry a session-hidden snapshot

- Status: Accepted (2026-12-12)
- Extends: ADR-0063 (scenes), ADR-0102 (scene hidden snapshot), ADR-0118 (view range)
- Tables: `tables/views.json` (minor 61)

## Context

BIM 3D views are not only cameras. In the reference workflow each view also has
its own component visibility: a structural view hides the MEP bodies, a
presentation view hides the host walls around a detail. This build already
implements the hide side — `HIDEOBJECTS` / `ISOLATEOBJECTS` / `SHOWOBJECTS` /
`UNISOLATEOBJECTS` write `SessionState.hidden_entities`, the View Control Bar
exposes them in every domain, and the renderer discards the hidden refs — but
the set is **session-global**.

`SCENE SAVE/RESTORE` captures that set (ADR-0102), yet the BIM Project Browser
restores **named views** (`tables/views.json`, `VIEW RESTORE <name>`), and a
named-view row only stored camera/mode/work plane/space (plus `view_range`).
Switching 3D views therefore changed the camera and nothing else.

## Decision

1. `NamedView` gains `hidden: Option<Vec<EntityId>>`:
   - `Some([...])` is the session-hidden **top-level model-space** set of the
     view's document at save time; `Some([])` is a real "nothing hidden"
     capture and clears the set on restore;
   - `None` is a row written before this tier; restoring it leaves the current
     hidden set untouched. A reader never guesses visibility.
2. `VIEW SAVE` (and the define-only `NEWVIEW WINDOW` / `ELEVATION`) capture the
   same set the scene snapshot captures: this document, empty `instance`, no
   `sub_element`, sorted and de-duplicated, cap
   [`VIEW_HIDDEN_CAP`] = 1024. An empty set is still written as `hidden: []`.
3. `VIEW RESTORE` replaces this document's top-level hidden refs with the saved
   ids that still exist; nested instance paths and sub-element hides (which a
   row cannot express) are preserved, exactly like `SCENE RESTORE`. Restoring
   visibility is session state: no document write, no revision, no undo entry,
   Viewer-legal.
4. `ISOLATEOBJECTS` needs no separate row: it is expressed as a hidden set, so
   the isolated view round-trips through the same key.
5. A scene's nested named-view half never writes `hidden`; a scene keeps its
   own top-level snapshot (ADR-0102). `Scene::named` and `Scene::to_json` clear
   the nested field so such a row cannot fail to decode back.
6. A row with `hidden` (including `[]`) makes the writer stamp `.ymodel`
   **minor 61**. Rows without the key stay at their lower tier.
7. The DXF/DWG `VIEW` export cannot represent visibility. A view with a
   non-empty snapshot adds `export.view_hidden_not_written` to the report and
   remains in the source document; the export never fabricates a visibility
   channel.

## Honest boundaries

- Only whole top-level entities are restored. Hides attached to an `INSERT`
  instance path or to a sub-element have no row representation and are not
  captured; a restore keeps the current ones.
- The snapshot stores ids, not a predicate: a view restored after its hidden
  entity was deleted simply drops that id.
- There is no per-view "Reveal Hidden Elements" ghost display and no
  per-view V/G (category/type/filter overrides). The View Control Bar's hide
  commands are the only visibility editor.
- The Project Browser row does not yet show a hidden-count badge; the state is
  applied on restore, not previewed in the tree.
- Runtime evidence is the `cad-app` contract test and the `.ymodel`/domain
  tests. No GUI click-through or screenshot was produced for this slice.

## Consequences

- Two 3D views can now differ by both camera and component visibility, and the
  difference survives save/open.
- `FORMAT_MINOR` moves to 61; a pre-61 reader refuses the unknown `hidden`
  field instead of restoring the wrong hidden set.
- The next slices can add the badge and per-view V/G without changing this
  key's meaning.
