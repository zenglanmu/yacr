/// Feature level inside one `Read.Write` version pair.
///
/// A document whose `manifest.format.minor` is greater than [`FORMAT_MINOR`]
/// is refused ([`markers::UNSUPPORTED_MINOR`]) instead of being opened and
/// re-saved with unknown fields dropped: the writer re-serializes whole
/// shards, so it cannot preserve fields it does not model.
///
/// `2` adds the host-owned metadata tables `tables/sources.json` and
/// `tables/compat.json` (ADR-0037 D11/D14). A build that only knows `1` must
/// not open such a file: saving it back would drop the import provenance and
/// the object-level report.
///
/// `3` adds mesh UV0 + base-colour textures (ADR-0038 D4): `cad:Mesh` gains
/// `uvs`/`texture`, and the `textures/<key>` binary entries carry the image
/// bytes. Those two payload fields are the format's documented
/// "absent means empty/None" exceptions, scoped to `decode_mesh` only, so a
/// minor-2 archive still opens; every other missing field remains an error.
///
/// `4` adds `cad:Mesh.pbr` (ADR-0039 D2): the metallic-roughness scalars and the
/// four PBR texture keys, as `null` or one nested object. It joins the same
/// absent-means-`None` exception, so a minor-3 archive still opens; the four
/// texture slots reuse the existing `textures/<key>` entries.
///
/// `5` adds bundled external resources (ADR-0040): `resources/<kind>/<key>`
/// binary entries, the `tables/resources.json` name ⇄ key mapping and the
/// `embed_resources` header flag. A writer stamps `5` **per document** — only
/// when it packs a resource or sets that flag — so an ordinary document stays a
/// minor-4 archive that an older build can still open (D12). A reader that only
/// knows `4` must refuse a `5` archive rather than drop the entries it cannot
/// model.
///
/// `6` adds the optional `bim` block on an element row and the
/// `tables/bim-definitions.json` table (ADR-0042 D2/D3/D6). The block is
/// written only when an element carries BIM data — `None` omits the key
/// entirely, never `"bim": null`, because a minor-5 reader is strict about
/// unknown element fields — and the table only when it holds rows, so an
/// ordinary document keeps the minor its resources (or its absence) imply.
///
/// `7` adds `tables/bim-relations.json` (ADR-0042 D3 tail/D12): the bounded
/// many-to-many `aggregates`/`nests`/`contains`/`group`/`connects`/other edges
/// between BIM components. The table is written only when it holds rows, but
/// the **tier** is shared with the minor-6 features: a document with BIM
/// definitions/element blocks but no relation table is also written at `7`
/// (both landed in one release, and a minor-6 reader refuses the element block
/// anyway, so splitting them would not let an older build open anything more).
/// No `IdKind` 12/13 and no header counter backs these rows.
///
/// `8` adds document parameters (ADR-0043 D11): the `tables/parameters.json`
/// row array and the optional `params` block on an element row. Both are
/// written only when the document actually holds them, so an ordinary document
/// keeps the minor its other features imply. The block is the third
/// absent-means-`None` element field (`bim`, then this), and a minor-7 reader
/// refuses it rather than dropping it.
///
/// `9` adds the P1 expression/naming features (ADR-0043 P1): `neg`/`pow`/`fn`/`if`
/// tags in a parameter expression, plus the P1 configuration table. The tier is
/// per document (`has_p1_params`), because a minor-8 reader would refuse an
/// unknown expression tag as `ymodel.invalid_document` rather than
/// `unsupported_minor`.
///
/// `10` adds `tables/features.json` (ADR-0043 P2 schema) and `11` adds
/// `tables/relations.json` (ADR-0043 P3 in-context edges). Both are written only
/// when non-empty; their evaluators are not wired, so the tables are the
/// explicit schema boundary rather than a claimed feature pipeline.
///
/// `12` adds the host-owned `tables/vendor.json` (ADR-0030 D7): the
/// version-independent vendor semantics for imported vendor objects, one row per
/// entity keyed by entity id. It is written only when the document has vendor
/// rows, so a document without them keeps the minor its other features imply.
///
/// `13` adds the `document.json` `application_domain` scalar (ADR-0053 D2): the
/// interface domain the document is edited in. It is written only when the
/// document names one, so an older archive and a document that never chose a
/// profile stay at their previous minor.
///
/// `14` adds block attributes (ADR-0055): the `cad:AttributeDefinition` class and
/// the optional `cad:Insert.attributes` array. Both are per-document tiers — a
/// definition is a block member entity and a value list rides in the insert's
/// element row, so no archive table is added. The value array is omitted when
/// empty, so an ordinary drawing and a minor-13 archive keep their minor; a
/// minor-13 reader refuses a document that really carries attributes rather than
/// dropping them.
///
/// `15` adds the `cad:Text.mirrored` boolean (the `MIRRTEXT=1` glyph-frame flag).
/// It is omitted when false, so ordinary text and every older document keep their
/// minor; a minor-14 reader refuses a document that really carries a mirrored run
/// rather than drawing it unmirrored.
///
/// `16` is reserved for the bounded 2D constraint table (ADR-0054).
///
/// `17` adds persisted entity groups (`tables/groups.json`): a named, ordered
/// member set with a table-local sequence identity, a description and the
/// DXF selectable flag.
///
/// `18` adds persisted named views (`tables/views.json`): the camera, 2D/3D
/// mode, work plane and active space of every saved view. A document without a
/// row keeps the lower tier; a reader below `18` refuses the table path instead
/// of dropping the views.
///
/// `19` adds document materials (`tables/materials.json`, SketchUp Paint
/// Bucket): named flat materials plus one assignment per painted entity, inline
/// in the row. A document nobody painted keeps the lower tier; a pre-19 reader
/// refuses the table path instead of dropping the paint.
///
/// `20` adds scenes (`tables/scenes.json`, SketchUp pages): a named camera/space
/// snapshot plus the visual-style token. A document without scenes keeps the
/// lower tier; a pre-20 reader refuses the table path instead of dropping them.
///
/// `21` adds the per-entity `render_attributes.soften` angle (SketchUp's Soften
/// Edges). The key is omitted unless set, so an unsoftened document keeps the
/// lower tier; a pre-21 reader refuses the key instead of drawing hard edges.
///
/// `22` adds the per-document display record (`tables/display.json`): the
/// Shadows sun and the Fog band. Written only when it differs from the default;
/// a pre-22 reader refuses the table path instead of dropping the settings.
///
/// `56` adds the display record's `cast` flag: a document that asks for cast
/// shadows writes `shadows.cast: true` and is stamped `56`. The renderer does
/// not draw the shadow pass yet, but a pre-56 reader refuses the flag instead of
/// silently dropping a user's request.
///
/// `57` adds a body payload's `kernel_record` sidecar (a serialized kernel
/// record). Only a revolved body carries it; it preserves the source pcurves so
/// a reopened body's mass properties do not re-derive a mirrored lateral band
/// with the wrong `(u, v)` winding. A pre-57 reader refuses the unknown field
/// instead of dropping the record.
///
/// `58` adds imported source views/sheets/viewports
/// (`tables/source-views.json`). The rows are metadata only — no camera and no
/// restore action — so a pre-58 reader refuses the unknown table instead of
/// silently showing a project browser with no source views.
///
/// `59` adds a derived 2D camera and work plane (`view`) to a source view row,
/// so a plan/section/drafting source view can be opened through `VIEWSOURCE`.
/// The camera is derived from the source view's own plane and crop, not a
/// Revit-authored camera; a pre-59 reader refuses the unknown field instead of
/// silently dropping the restorable view.
///
/// `60` adds a plan view range (`view_range`) to named views and scenes.
/// `61` adds a session-hidden entity snapshot (`hidden`) to a named view, so a
/// 3D view restores its own component visibility; a pre-61 reader refuses the
/// unknown field instead of restoring the wrong hidden set.
///
/// `62` adds the point-cloud entity (`cad:PointCloud`) and the `pointcloud`
/// bundled-resource kind. A pre-62 reader refuses the unknown element class or
/// resource token instead of dropping the cloud, so any document carrying one is
/// stamped `62`.
///
/// `63` adds the objectified layout viewport fields on a `PaperViewport` row:
/// its `AcDbViewport` frame link, source handle, display-locked flag and
/// hide-plot flag. The writer omits every field at its legacy default, so old
/// documents keep their lower tier and byte-identical rows; a pre-63 reader
/// refuses the unknown viewport field instead of silently dropping the link or
/// the plot flag.
///
/// `64` adds the optional `assoc` field on a `cad:Hatch` payload: the recorded
/// boundary association (`assoc.paths`: loop index plus the source entity ids).
/// The writer omits the key on a non-associative hatch, so old documents keep
/// their lower tier and byte-identical payloads; a pre-64 reader refuses the
/// unknown field instead of silently dropping the record. The record is
/// provenance only: this build does not rebuild the hatch when its boundary
/// entities change.
///
/// `65` adds the optional `format` (the `data_type`/`unit_type`/`format_string`
/// triple) and `state` (the content/format lock and linked-flag byte) fields on
/// a `cad:Table` cell. Both are omitted at their defaults (`General`/`Unitless`/
/// empty and `0`), so an ordinary table keeps its lower tier and byte-identical
/// payload; a pre-65 reader refuses the unknown cell fields instead of dropping
/// the format or the lock state.
///
/// `66` adds the optional `device_name` and `plot_style_sheet` read-only names
/// on a plot-settings table row (`tables/plot-settings.json`). Both are omitted
/// when absent, so a document whose page setups name no device or plot style
/// table keeps its lower tier and byte-identical row; a pre-66 reader refuses
/// the unknown row fields instead of silently dropping the stored names.
///
/// `67` adds the layout-viewport display on/off flag (`off` on a viewport row,
/// written only when the viewport is off) and the drawing-header `$MAXACTVP`
/// value (`maxactvp`, written only when it differs from the initial `64`). Both
/// omit their keys at the default, so an ordinary document keeps its lower tier
/// and byte-identical rows/header; a pre-67 reader refuses the unknown field or
/// header key instead of silently dropping the display state.
///
/// `68` adds the optional `backwards` and `upside_down` booleans to an
/// attribute's `AttributeText` (`ATTDEF` / `ATTRIB`, DXF group 71 bits `2` and
/// `4`). The writer omits each key when `false`, so ordinary attributes keep
/// their minor-14 payload and an older document stays byte-identical; a pre-68
/// reader refuses the unknown field instead of drawing the run unmirrored.
///
/// `69` adds the optional `TABLESTYLE` snapshot fields on a `cad:Table`: the
/// table `direction` (`up` when non-default; `Down` is the official default and
/// omitted), the data row's `data_row_format`, and the nested row `format`
/// triple on a title/header value set. Each is omitted at its default
/// (`General`/`Unitless`/empty), so an ordinary table keeps its lower tier and
/// byte-identical payload; a pre-69 reader refuses the unknown ordinary fields
/// instead of returning the wrong row order or dropping the row format.
///
/// `70` adds the 22 extended `MLEADERSTYLE` row fields (leader
/// colour/linetype/lineweight, arrowhead block, break size, maximum leader
/// points, first/second segment angle, enable-landing, annotative, scale
/// factor, default text, text colour, always-left, frame-text, right/top/bottom
/// attachment, and block name/connection/colour/scale). Each key is omitted at
/// its pinned default, so an ordinary style keeps its lower minor and
/// byte-identical row; a pre-70 reader refuses the unknown row keys instead of
/// silently dropping them. `extendLeader` has no 2024 DXF group code and stays
/// unmodelled (not a key of this tier).
///
/// `71` adds the 12 stored-only `DIMSTYLE` Batch A1 row fields: fixed-length
/// extension lines (`fixed_length_ext`/`fixed_length_ext_length`), radius jog
/// angle (`radius_jog_angle`), text background fill
/// (`text_fill`/`text_fill_color`), text view direction (`text_direction`),
/// fit options (`suppress_outside_arrows`/`text_move`/`place_text_manually`)
/// and angular units (`angular_unit_format`/`angular_decimals`/
/// `angular_zero_suppression`). Each key is omitted at its pinned default, so
/// an ordinary style keeps its lower minor and byte-identical row; a pre-71
/// reader refuses the unknown row keys instead of silently dropping them.
/// These fields are stored and round-tripped only: `DimStyle::resolved` does
/// not consume them yet.
///
/// `72` adds dynamic text field hosts (`tables/fields.json`): one row per
/// `TEXT`/`MTEXT` entity whose text is a `_text` template with direct,
/// non-nested child fields, carrying the template, field evaluator/code/
/// format/evaluation option and the cached display spans. The writer emits the
/// table only when a consistent row exists, so an ordinary document keeps its
/// lower minor; a pre-72 reader refuses the unknown table path (and the read
/// gate refuses a lower-minor archive that carries it) instead of treating the
/// host text as plain static text. `UPDATEFIELD` evaluates only the supported
/// AcVar Date/Document-summary subset; `FIELD` creation stays a named refusal.
///
/// `73` adds the 16 stored-only `DIMSTYLE` Batch A2 row fields (Alternate
/// Units + Tolerances): `display_alternate_units`, `alt_unit_format`,
/// `alt_decimals`, `alt_multiplier`, `alt_round`, `alt_post`,
/// `alt_zero_suppression`, `tolerance_generate`, `tolerance_limits`,
/// `tolerance_decimals`, `tolerance_upper`, `tolerance_lower`,
/// `tolerance_vertical`, `tolerance_zero_suppression`,
/// `alt_tolerance_decimals` and `alt_tolerance_zero_suppression`. Each key is
/// omitted at its pinned metric default, so an ordinary style keeps its lower
/// minor and byte-identical row; a pre-73 reader refuses the unknown row keys
/// (and the read gate refuses a lower-minor archive that carries one) instead
/// of silently dropping them. These fields are stored and round-tripped only:
/// `DimStyle::resolved` does not consume them yet.
///
/// `74` adds the `multiple_lines` flag on an attribute definition's/value's
/// `flags` object (R2018+ embedded MTEXT multi-line `ATTDEF`/`ATTRIB`). The
/// key is omitted when false, so ordinary attributes keep their lower minor
/// and byte-identical payload; a pre-74 reader refuses the unknown key (and
/// the read gate refuses a lower-minor archive that carries it) instead of
/// collapsing the multi-line content to one line. The multi-line content is
/// the existing `default_value`/`value` and its layout reuses the existing
/// `AttributeText` (`wrap_width` is the embedded MTEXT rectangle width).
///
/// `75` adds the seven stored-only `DIMSTYLE` Batch A3 row fields: annotative
/// (`annotative`), extension-line linetypes (`ext_line1_linetype` /
/// `ext_line2_linetype`) and the primary/alternate sub-unit pairs
/// (`sub_units_factor` / `sub_unit_suffix`, `alt_sub_units_factor` /
/// `alt_sub_unit_suffix`). Each key is omitted at its pinned metric default, so
/// an ordinary style keeps its lower minor and byte-identical row; a pre-75
/// reader refuses the unknown row keys (and the read gate refuses a lower-minor
/// archive that carries one) instead of silently dropping them. These fields
/// are stored and round-tripped only: `DimStyle::resolved` does not consume
/// them yet.
///
/// `76` adds the four stored-only Layer Settings keys to
/// `variables.file_settings`: `layereval`, `layernotify`, `visretain` and
/// `xrefoverride`. Each key is omitted at its documented default (`0`, `0`,
/// `true`, `false`), so an ordinary document keeps its lower minor and an old
/// archive without the keys opens with the defaults. A pre-76 reader refuses
/// the unknown file-settings key (and the read gate refuses a lower-minor
/// archive that carries one) instead of silently dropping the stored values.
/// The fields are stored and round-tripped only: this build does not run
/// new-layer evaluation, produce new-layer notifications, reload xref layers
/// from `VISRETAIN`, or evaluate `XREFOVERRIDE`.
///
/// `77` adds the mate alignment fields to `tables/mates.json`: an optional
/// `flipped` boolean on a mate row (omitted when `false`) and the
/// `lock_rotation` mate kind (which stores its signed relative angle in the
/// row's `value`). The tier is raised only when a document actually has a
/// `flipped: true` row or a `lock_rotation` row; an ordinary mates table keeps
/// the minor-37 tier. A pre-77 reader refuses the unknown `flipped` key or
/// `lock_rotation` kind (and the read gate refuses a lower-minor archive that
/// carries either) instead of silently dropping the stored alignment.
///
/// `78` adds the `concentric` mate kind (two cylindrical or conical B-rep faces
/// whose axes are aligned; axial sliding stays free and `flipped` reverses the
/// axis direction). The tier is raised only when a mates row actually has the
/// `concentric` kind; flipped/lock-rotation rows keep minor 77 and ordinary
/// rows keep minor 37. A pre-78 reader refuses the unknown kind (and the read
/// gate refuses a lower-minor archive that carries it) instead of silently
/// dropping the axis relation.
///
/// `79` adds the `tangent` mate kind (one cylindrical B-rep face and one
/// planar B-rep face whose surface is made tangent; sliding in the plane and
/// along the axis stays free, and current side is preserved). The tier is
/// raised only when a mates row actually has the `tangent` kind; concentric
/// rows keep minor 78, flipped/lock-rotation rows keep minor 77 and ordinary
/// rows keep minor 37. A pre-79 reader refuses the unknown kind (and the read
/// gate refuses a lower-minor archive that carries it) instead of silently
/// dropping the tangent relation.
///
/// `80` adds document-level drawing revision rows (`tables/drawing-revisions.json`):
/// one `{ label, description }` row per revision, with labels assigned in
/// bijective base-26 order (`A`..`Z`, `AA`, `AB`, …). The tier is raised only
/// when the document actually has a revision row; a document without revisions
/// keeps its lower minor. A pre-80 reader refuses the unknown table path (and
/// the read gate refuses a lower-minor archive that carries it) instead of
/// silently dropping the revision rows.
///
/// `81` adds the per-entity sketch construction marker
/// (`render_attributes.construction`): a construction line/curve is drawn
/// dashed and skipped by feature profile/profile-path builders. The tier is
/// raised only when an element actually carries the marker as `true`; the
/// writer omits the key otherwise, so an ordinary document keeps its lower
/// minor. A pre-81 reader refuses the unknown attribute key (and the read gate
/// refuses a lower-minor archive that carries it) instead of silently turning
/// a construction edge into a profile edge.
///
/// `82` adds the per-configuration description
/// (`description` in `tables/configurations.json`): free-form metadata saved
/// with the configuration. The tier is raised only when a row actually carries
/// a non-empty description; the writer omits the key otherwise, so an ordinary
/// document keeps its lower minor. A pre-82 reader refuses the unknown row key
/// (and the read gate refuses a lower-minor archive that carries it) instead of
/// silently dropping the description.
///
/// `83` adds the `symmetric` mate kind (`tables/mates.json`): two planar faces
/// mirrored across a third planar symmetry face, stored as three face keys and
/// their owner bodies. The tier is raised only when a row actually uses the
/// kind; every other mate row keeps its lower minor. A pre-83 reader refuses
/// the unknown kind (and the read gate refuses a lower-minor archive that
/// carries it) instead of silently dropping the mirrored-face relation.
///
/// `84` adds the optional revision `date` and `approved` tokens to a
/// `tables/drawing-revisions.json` row. The tier is raised only when a row
/// actually carries a non-empty date or approver; plain revision rows keep
/// minor 80 and a document without revisions keeps its lower minor. A pre-84
/// reader refuses the unknown row keys (and the read gate refuses a lower-minor
/// archive that carries them) instead of silently dropping the revision date
/// or approver.
///
/// `85` adds the additive `symmetric` boolean to an applied feature-history row
/// (`tables/feature-history.json`). The tier is raised only when a row carries
/// `symmetric: true` (a mid-plane EXTRUDE/EXTRUDECUT); one-sided rows keep
/// their lower minor and the writer omits the key. A pre-85 reader refuses the
/// unknown row key (and the read gate refuses a lower-minor archive that
/// carries it) instead of silently replaying the feature as one-sided.
///
/// `86` adds the additive `tangent` constraint kind to
/// `tables/constraints.json` (one LINE and one CIRCLE/ARC). The tier is raised
/// only when a constraint row carries the kind; every other constraint table
/// keeps its lower minor. A pre-86 reader refuses the unknown `kind` token (and
/// the read gate refuses a lower-minor archive that carries one) instead of
/// silently dropping the tangency relation.
///
/// `87` adds the additive `midpoint` (one POINT and one LINE) and `symmetric`
/// (two POINTs and one LINE axis) constraint kinds to
/// `tables/constraints.json`. The tier is raised only when a constraint row
/// carries either kind; every other constraint table keeps its lower minor. A
/// pre-87 reader refuses the unknown `kind` token (and the read gate refuses a
/// lower-minor archive that carries one) instead of silently dropping the
/// midpoint or symmetry relation.
///
/// `88` adds the additive `fix` constraint kind (one LINE, POINT, CIRCLE or
/// ARC locked at its current geometry) and the additive `fixed` target array to
/// `tables/constraints.json`. The tier is raised only when a constraint row
/// carries the kind; every other constraint table keeps its lower minor. A
/// pre-88 reader refuses the unknown `kind` token and the unknown `fixed` row
/// key (and the read gate refuses a lower-minor archive that carries one)
/// instead of silently dropping the locked geometry.
///
/// `89` adds the additive `pierce` constraint kind (one POINT on one
/// LINE/CIRCLE/ARC) to `tables/constraints.json`. The tier is raised only when
/// a constraint row carries the kind; every other constraint table keeps its
/// lower minor. A pre-89 reader refuses the unknown `kind` token (and the read
/// gate refuses a lower-minor archive that carries one) instead of silently
/// dropping the point-on-curve relation.
///
/// `90` stores the tangent side in the existing `value` field of a `tangent`
/// constraint row (`+1.0` or `-1.0`; `None` stays a legacy row whose side the
/// solver derives from the current geometry). The tier is raised only when a
/// `tangent` row carries a side; a legacy `tangent` row without one keeps
/// minor 86. A pre-90 reader refuses a `value` on a non-dimensional row (and
/// the read gate refuses a lower-minor archive that carries one) instead of
/// silently allowing the rejected value or dropping the side.
///
/// `91` extends the additive `pierce` constraint kind to an ELLIPSE target
/// (one POINT on one ELLIPSE, `[point, ellipse]`; a partial ellipse uses its
/// supporting XY ellipse). The tier is raised only when a `pierce` row names
/// an ELLIPSE; a `pierce` row on LINE/CIRCLE keeps minor 89 (an ARC row takes
/// minor 96). A pre-91 reader models pierce only for LINE/CIRCLE/ARC, so the
/// read gate refuses a
/// lower-minor archive carrying one instead of silently failing or dropping
/// the relation. This supporting-ellipse tier is superseded by `97` (the
/// ellipse arc segment); the constant stays in the tier chain for archives
/// written before `97`.
///
/// `92` extends the additive `symmetric` constraint kind to three LINEs (two
/// LINEs mirrored about an axis LINE, `[line1, line2, axis]`). The tier is
/// raised only when a `symmetric` row names three LINE elements; the
/// two-POINTs-and-one-LINE form keeps minor 87. A pre-92 reader maps symmetric
/// only as two POINTs and one LINE and refuses the three-LINE form when it
/// rebuilds the solve model, so the read gate refuses a lower-minor archive
/// carrying one instead of silently failing or dropping the relation.
///
/// `93` extends the additive `symmetric` constraint kind to two CIRCLE/ARC
/// entities mirrored about an axis LINE (centers reflected, radii equal,
/// `[radial1, radial2, axis]`). The tier is raised only when a `symmetric` row
/// names a CIRCLE or ARC element; the two-POINT and three-LINE forms keep
/// minors 87 and 92. A pre-93 reader has no center/radius symmetry primitive
/// and refuses the radial form when it rebuilds the solve model, so the read
/// gate refuses a lower-minor archive carrying one instead of silently failing
/// or dropping the relation.
///
/// `94` extends the additive `tangent` constraint kind to an ELLIPSE curve (one
/// LINE tangent to one ELLIPSE, `[line, ellipse]`, with the same optional
/// stored side in `value` as the LINE + CIRCLE/ARC form). The tier is raised
/// only when a `tangent` row names an ELLIPSE element; a `tangent` row on a
/// CIRCLE/ARC keeps minors 86/90 and every other constraint table keeps its
/// lower minor. A pre-94 reader maps tangent only as a LINE with a CIRCLE/ARC
/// and refuses the ELLIPSE target when it rebuilds the solve model, so the
/// read gate refuses a lower-minor archive carrying one instead of silently
/// failing or dropping the relation.
///
/// `95` extends the additive `midpoint` constraint kind to an ARC curve (one
/// POINT at the ARC's mid-sweep point, `[point, arc]`). The tier is raised
/// only when a `midpoint` row names an ARC element; a `midpoint` row on a LINE
/// keeps minor 87 and every other constraint table keeps its lower minor. A
/// pre-95 reader maps midpoint only as a POINT with a LINE and refuses the ARC
/// target when it rebuilds the solve model, so the read gate refuses a
/// lower-minor archive carrying one instead of silently failing or dropping the
/// relation.
///
/// `96` changes PIERCE on an ARC from the supporting circle to the arc
/// segment: the POINT projects radially onto the arc while its angle lies
/// inside the stored signed sweep and clamps to the nearer arc endpoint
/// outside it (CIRCLE keeps the supporting circle, ELLIPSE keeps the
/// supporting ellipse until minor 97). The tier is raised only when a `pierce`
/// row names an ARC element; a `pierce` row on a LINE/CIRCLE keeps minor 89 and
/// one on an ELLIPSE takes minor 97. A pre-96 reader solves the supporting
/// circle and can store the point off the arc segment, so the read gate refuses a
/// lower-minor archive carrying one instead of silently re-solving the old
/// semantics.
///
/// `97` changes PIERCE on an ELLIPSE from the supporting ellipse to the
/// ellipse arc segment: the stored `start`/`sweep` are clamped, so a point
/// whose nearest stationary point lies outside the sweep lands on the nearer
/// ellipse arc endpoint (a full ellipse, `|sweep| = 2π`, gives the same
/// result as the old supporting ellipse). The tier is raised whenever a
/// `pierce` row names an ELLIPSE element; a `pierce` row on a LINE/CIRCLE
/// keeps minor 89 and one on an ARC takes 96. A pre-97 reader solves the
/// supporting ellipse and can store the point outside the ellipse sweep, so
/// the read gate refuses a lower-minor archive carrying one instead of
/// silently re-solving the old semantics.
///
/// `98` adds the optional `opening` key to an applied feature-history `shell`
/// row: one canonical face label (`+X`/`-X`/`+Y`/`-Y`/`+Z`/`-Z`) naming the
/// face the shell removed. The writer emits the key only for a non-default
/// opening (the default `+Z` top opening omits it), so default-opening shell
/// rows keep minor 38. A pre-98 rebuild replays the shell with the default `+Z`
/// opening, so the read gate refuses a lower-minor archive carrying the key
/// instead of silently rebuilding the wrong geometry.
///
/// `99` adds `tables/drawing-view-rotations.json` for persisted `DRAWVIEW ...
/// ROTATE <deg>` records (layout/layer/degrees/center rows). The writer emits
/// the table only when the document has at least one rotation record, so a
/// document without rotated views keeps its lower minor. A pre-99 reader would
/// drop the table and fall back to the unrotated projection, so the read gate
/// refuses a lower-minor archive carrying the table.
///
/// `100` adds the optional `loft_closed` boolean key to an applied
/// feature-history `loft` row: `true` is `LOFT CLOSED` (last section joined
/// back to the first, no end caps), `false` is the open loft. The writer emits
/// the key for every loft row it records (both modes) and omits it for legacy
/// loft rows and every non-loft row, so an archive with no loft row keeps its
/// lower minor. A pre-100 reader cannot rebuild a loft base at all, so the read
/// gate refuses a lower-minor archive carrying the key; a legacy loft row
/// without it still opens, and its rebuild refuses with
/// `feature.loft_closed_missing` instead of guessing open or closed.
///
/// `101` adds the optional `sweep_twist` (total twist in degrees) and
/// `sweep_twist_law` (`0` linear, `1` per segment, `2` eased) keys to an
/// applied feature-history `sweep` row. The writer emits both keys for every
/// new sweep row and omits them for legacy sweep rows and every non-sweep row,
/// so an archive with no new sweep row keeps its lower minor. A pre-101 reader
/// cannot replay the sweep twist, so the read gate refuses a lower-minor
/// archive carrying either key; a legacy sweep row without them still opens,
/// and its rebuild refuses with `feature.sweep_settings_missing` instead of
/// guessing the twist settings.
///
/// `102` adds `tables/rebar-cover.json`: one singleton row
/// `{ "distance": <f64>, "name": <String> }` holding the document's default
/// concrete cover thickness and name. The writer emits the table only when a
/// row exists, so a document without cover settings keeps its lower minor. A
/// pre-102 reader does not model the table and would drop the setting, so the
/// read gate refuses a lower-minor archive carrying it.
///
/// `103` adds `tables/phases.json`: one singleton row
/// `{ "active": <String>, "phases": [<String>, ...] }` holding the active
/// project phase and its ordered phase list. The writer emits the table only
/// when a record exists, so a document without phase settings keeps its lower
/// minor. A pre-103 reader does not model the table and would drop the phase
/// setting, so the read gate refuses a lower-minor archive carrying it.
///
/// `104` adds `tables/color-schemes.json`: one scheme row
/// `{ "name": "Area", "rules": [{ "label": <String>, "min": <f64>,
/// "max": <f64>, "color": <String> }, ...] }` holding the document's area
/// color scheme rules (half-open `[min, max)` ranges, sorted by `(min, label)`).
/// The writer emits the table only when a scheme exists, so a document without
/// a color scheme keeps its lower minor. A pre-104 reader does not model the
/// table and would drop the scheme (falling back to the fixed legend palette),
/// so the read gate refuses a lower-minor archive carrying it.
///
/// `105` adds `tables/worksets.json`: one singleton row
/// `{ "active": <String>, "worksets": [<String>, ...],
/// "assignments": { "<entity id decimal>": <String>, ... },
/// "synced_revision": <u64> }` holding the document's active workset, ordered
/// workset list, entity assignments and last `SYNC` revision. The writer emits
/// the table only when a record exists, so a document without worksets keeps
/// its lower minor. A pre-105 reader does not model the table and would drop
/// the workset configuration (and the `RELOADLATEST` checkpoint), so the read
/// gate refuses a lower-minor archive carrying it.
///
/// `106` adds `tables/view-templates.json`: one row array
/// `[{ "name": <String>, "visual_style": <String>, "shadows_enabled": <bool>,
/// "shadows_cast": <bool>, "scale": <String|null>,
/// "view_range": null | { "top": <f64>, "cut": <f64>, "bottom": <f64>,
/// "depth": <f64>, "crop": null | { "min_x": <f64>, "min_y": <f64>,
/// "max_x": <f64>, "max_y": <f64> } } }, ...]` holding the document's named
/// view templates sorted by name. The writer emits the table only when it holds
/// at least one template, so a document without templates keeps its lower
/// minor. A pre-106 reader does not model the table and would drop the saved
/// view templates, so the read gate refuses a lower-minor archive carrying it.
///
/// `107` adds `tables/design-options.json`: one singleton row
/// `[{ "active": <String>, "options": [<String>, ...],
/// "assignments": { "<entity id decimal>": <String>, ... } }]` holding the
/// document's active design option, ordered option list and entity
/// assignments. The writer emits the table only when a record exists, so a
/// document without design options keeps its lower minor. A pre-107 reader
/// does not model the table and would drop the design-option configuration, so
/// the read gate refuses a lower-minor archive carrying it.
///
/// `108` adds `tables/view-filters.json`: one row array
/// `[{ "name": <String>, "category": <String> }, ...]` holding the document's
/// named BIM category filters sorted by name (`category` is a BIM category
/// token or `*` for every BIM element). The writer emits the table only when it
/// holds at least one filter, so a document without view filters keeps its
/// lower minor. A pre-108 reader does not model the table and would drop the
/// saved view filters, so the read gate refuses a lower-minor archive carrying
/// it.
///
/// `109` adds `tables/global-parameters.json`: one row array
/// `[{ "name": <String>, "formula": <String>, "value": <f64> }, ...]` holding
/// the document's named global parameters sorted by name. The writer emits the
/// table only when it holds at least one parameter, so a document without
/// global parameters keeps its lower minor. A pre-109 reader does not model the
/// table and would drop the saved global parameters, so the read gate refuses a
/// lower-minor archive carrying it.
///
/// `110` extends `tables/view-filters.json` row objects with an optional
/// parameter condition pair
/// `{ "name": <String>, "category": <String>, "parameter": <String>,
/// "value": <String> }` (both extra keys appear together or neither appears).
/// Category-only rows still write minor `108`; a document with any
/// parameter-bearing row is stamped `110`. A pre-110 reader would drop the
/// parameter condition and hide too many elements, so the read gate refuses a
/// lower-minor archive carrying such a row.
///
/// `111` adds `tables/keynote-library.json`: one row array
/// `[{ "key": <String>, "text": <String> }, ...]` holding the document's
/// annotation key/text library sorted by key. The writer emits the table only
/// when it holds at least one entry, so a document without a keynote library
/// keeps its lower minor. A pre-111 reader does not model the table and would
/// drop the saved keynote library, so the read gate refuses a lower-minor
/// archive carrying it.
///
/// `112` extends `tables/view-templates.json` row objects with an optional
/// `detail_level` token (`coarse`, `medium` or `fine`). Rows without the field
/// keep the pre-112 shape and a table of only such rows still writes minor
/// `106`; a document with any detail-bearing row is stamped `112`. A pre-112
/// reader would drop the saved detail level, so the read gate refuses a
/// lower-minor archive carrying such a row.
///
/// `113` extends `tables/view-templates.json` row objects with an optional
/// `filters` array of active view-filter names. Rows without the field keep
/// the pre-113 shape and a table of only such rows still writes its lower
/// tier; a document with any filter-bearing row is stamped `113` (the
/// `VIEWTEMPLATE SAVE` command always records the array, even when empty). A
/// pre-113 reader would drop the captured filter list, so the read gate
/// refuses a lower-minor archive carrying such a row.
///
/// `114` adds `tables/project-info.json`: one object row carrying the seven
/// optional project-information fields (`name`, `number`, `client`, `address`,
/// `status`, `issue_date`, `author`). The writer emits the table only when a
/// non-empty record exists, so a document without project information keeps
/// its lower minor. A pre-114 reader does not model the table and would drop
/// the saved project information, so the read gate refuses a lower-minor
/// archive carrying it.
///
/// `115` adds the table fidelity fields: the row value sets' text angle
/// (`rotation` on a `cad:Table` row style and `data_row_rotation` on the style
/// snapshot, both omitted at `0`) and the per-border line type name
/// (`linetype` on a border, omitted when the source carried no named line
/// type). A pre-115 reader would ignore the row angle and drop the line type,
/// so the read gate refuses a lower-minor archive carrying either key.
///
/// `116` adds the optional attribute `single_line_value` string on a
/// `cad:AttributeDefinition` (top-level) and on each `cad:Insert.attributes`
/// value: the DXF group-1 single-line value the source `ATTDEF`/`ATTRIB`
/// carried beside a multi-line value. The writer emits the key only when the
/// source had one, so an ordinary attribute keeps its minor-14 payload; a
/// pre-116 reader would refuse the unknown key, so the read gate refuses a
/// lower-minor archive carrying it.
///
/// `117` adds `tables/georeference.json`: one object row carrying the
/// document's model-space georeference (`GeoData` from an imported DWG/DXF):
/// the CRS kind/name/EPSG/unit/axes/WKT, the raw coordinate-system definition,
/// the design/reference points, north/up directions, unit codes/scales, scale
/// estimation, user scale factor, sea-level correction/elevation and the
/// coordinate-projection radius. The writer emits the table only when the
/// document actually holds a georeference, so a document without one keeps its
/// lower minor. A pre-117 reader does not model the table and would silently
/// drop the saved georeference, so the read gate refuses a lower-minor archive
/// carrying it.
///
/// `118` adds the `document.json` `variables.plot_style` block: the drawing's
/// `$PSTYLEMODE` (color-dependent vs named) and current plot style
/// (`$CEPSNTYPE`/`$CEPSNID`: ByLayer, ByBlock, dictionary default or a named
/// plot style's `ACAD_PLOTSTYLENAME` dictionary key). The writer emits the key
/// only when the document differs from the default (color-dependent, ByLayer),
/// so an ordinary document keeps its lower minor and header; a pre-118 reader
/// does not model the key and would refuse it, so the read gate refuses a
/// lower-minor archive carrying it.
/// `119` adds the optional read-only dynamic-block parameter list
/// (`dynamic_parameters` on a `tables/blocks.json` row): scalar properties
/// projected from the source's dynamic evaluation graph at import time. The
/// writer emits the key only when the block has projected parameters, so an
/// ordinary block and every earlier archive keep their lower minor; a pre-119
/// reader would refuse the unknown row key, so the read gate refuses a
/// lower-minor archive carrying it.
/// `120` adds the optional `host` object on a `tables/fields.json` row: a
/// field host located in an `ATTDEF` default value (`attdef`), one `TABLE`
/// cell (`table_cell` row/column) or one concrete `INSERT` attribute value
/// (`attribute` index) instead of a `TEXT`/`MTEXT` body. The writer emits
/// `host` only for those hosts, so `TEXT`/`MTEXT` rows and every earlier
/// archive keep their lower minor; a pre-120 reader refuses the unknown row
/// key, so the read gate refuses a lower-minor archive carrying it.
///
/// `121` adds the arc-length and
/// jogged large-radius `cad:Dimension` definition kinds (`arc_length` /
/// `large_radial`): the payload these kinds add (the subtype tag and the
/// subtype-specific fields) is understood only by a minor-121 reader, so a
/// document carrying either kind is stamped `121` and a reader with a lower
/// minor refuses it as `unsupported_minor` instead of failing to decode the
/// unknown kind as an invalid document.
///
/// `122` adds the optional per-INSERT read-only dynamic-block parameter list
/// (`dynamic_parameters` on a `cad:Element` payload): the reference's saved
/// parameter values projected from the source's dynamic evaluation cache at
/// import time. The writer emits the key only when the reference carries
/// projected parameters, so an ordinary element and every earlier archive keep
/// their lower minor; a pre-122 reader would refuse the unknown element key,
/// so the read gate refuses a lower-minor archive carrying it.
/// `123` adds the optional `style.text_format` object on a `cad:Dimension`
/// payload: the resolved tolerance/limit (`DIMTOL`/`DIMLIM`/`DIMTP`/`DIMTM`/
/// `DIMTDEC`/`DIMTZIN`/`DIMTFAC`), alternate-unit (`DIMALT`/`DIMALTF`/
/// `DIMALTD`/`DIMALTU`/`DIMALTRND`/`DIMALTZ`/`DIMAPOST`/`DIMALTTD`/`DIMALTTZ`)
/// and angular (`DIMAUNIT`/`DIMADEC`/`DIMAZIN`) style snapshot that drives the
/// measurement-text composition. The writer emits the object only when at
/// least one field differs from the pinned metric default, so an ordinary
/// dimension (and every earlier archive) keeps its lower minor; a pre-123
/// reader would refuse the unknown `style.text_format` key, so the read gate
/// refuses a lower-minor archive carrying it as `unsupported_minor`.
///
/// `124` adds the optional bounded associative-dimension record (`assoc` on a
/// `cad:Dimension` payload): the source CIRCLE/ARC entity id plus the anchor
/// semantics the subtype follows (`center_radius`, `center_radius_angles`,
/// `center_radius_chord`). The writer emits the key only on an associated
/// dimension, so a non-associative dimension and every earlier archive keep the
/// exact pre-124 payload and lower minor; a pre-124 reader would refuse the
/// unknown key, so the read gate refuses a lower-minor archive carrying it
/// instead of silently dropping the association.
/// `125` adds the optional nested child-field list (`children` on a
/// `tables/fields.json` field object): an `AcExpr` field's operand fields (and
/// their own operands) with their evaluator/code/format/evaluation option and
/// cached display. The writer emits `children` only for a field that carries
/// nested children, so every flat field row and earlier archive keep their
/// lower minor (72/120); a pre-125 reader refuses the unknown field key, so
/// the read gate refuses a lower-minor archive carrying it.
/// `126` adds the optional `tolerance_vertical` (`DIMTOLJ`) and
/// `fraction_format` (`DIMFRAC`) keys inside the sparse
/// `cad:Dimension.style.text_format` object: the tolerance-stack vertical
/// alignment and the fraction style of the architectural/fractional unit
/// formats. Each key is written only when non-default, so a text-format object
/// carrying only the pre-126 fields keeps its exact keys and the minor-123
/// tier; a pre-126 reader refuses the unknown keys, so the read gate refuses a
/// lower-minor archive carrying either key as `unsupported_minor`.
///
/// `127` adds the optional `jog` and `breaks` line-decoration records on a
/// `cad:Dimension` payload: `jog` is the `DIMJOGLINE` symbol
/// (`{"position": <point>, "height": <f64>}`, omitted when there is no jog) and
/// `breaks` is the `DIMBREAK` gap list
/// (`[{"target": "dimension_line"|"extension_line_1"|"extension_line_2",
/// "start": <point>, "end": <point>}, ...]`, omitted when empty). The writer
/// emits each key only when the dimension actually carries that decoration, so
/// an ordinary dimension (and every earlier archive) keeps its exact pre-127
/// payload and lower minor; a pre-127 reader would refuse the unknown keys, so
/// the read gate refuses a lower-minor archive carrying either as
/// `unsupported_minor`.
/// `128` adds the model-document source-view records (`tables/drawing-view-records.json`):
/// one host/session row per `VIEWBASE`/`VIEWPROJ` recorded view (layout, view
/// layer, hidden layer, direction, scale, hidden flag, source entity ids and
/// parent view layer). The writer emits the table only when at least one active
/// record exists, so a document without source views keeps its lower minor; a
/// pre-127 reader does not model the table and would silently drop the records
/// (leaving `VIEWUPDATE`/`VIEWPROJ` unable to find the views), so the read gate
/// refuses a lower-minor archive carrying it as `unsupported_minor`.
/// `129` adds the model-document detail/section view record keys on
/// `tables/drawing-view-records.json`: a `VIEWDETAIL` row carries
/// `"kind": "detail"` and `"detail": { center, radius, letter }`, a
/// `VIEWSECTION` row carries `"kind": "section"` and
/// `"section": { start, end, angle, letter }`. Base/projected rows keep the
/// exact pre-129 keys, so a document whose records table holds only
/// `VIEWBASE`/`VIEWPROJ` rows keeps the minor-128 tier; a pre-129 reader
/// refuses the unknown keys, so the read gate refuses a lower-minor archive
/// carrying a `kind`/`detail`/`section` row as `unsupported_minor`.
/// `130` adds the optional `object_refs` array on a `tables/fields.json` field
/// object (a direct child or a nested child): the field's `%<\_ObjIdx N>%`
/// referenced objects resolved to imported entities (for the supported
/// cross-table `AcExpr` form, the target `TABLE` entity ids). The writer emits
/// the key only when the field carries at least one resolved reference, so
/// every earlier field row keeps its exact payload and lower minor; a pre-130
/// reader would refuse the unknown key, so the read gate refuses a lower-minor
/// archive carrying it as `unsupported_minor`.
/// `131` adds the optional per-gap `sources` array on a `cad:Dimension`
/// `breaks` row: the crossing entity ids (and crossing geometry kinds) the
/// `DIMBREAK` gap was computed from, so the shared drawing write path
/// recomputes the gap when a crossing source moves/edits (R62). The writer
/// emits `sources` only for an associative gap, so a static gap row (and every
/// earlier archive) keeps its exact pre-131 shape and lower minor; a pre-131
/// reader would refuse the unknown key, so the read gate refuses a lower-minor
/// archive carrying it as `unsupported_minor` instead of silently dropping the
/// source link and freezing the gap.
/// `132` adds the optional `construct` record on a `cad:Element` payload: the
/// retained true semantics of an `XLINE` / `RAY` entity (`base`, unit
/// `direction`, `ray` flag). The stored element geometry stays the finite
/// `cad:Line` display segment; the record is what lets the exporter write a
/// real `XLINE` / `RAY` again. The writer emits the key only for an element
/// carrying a construct record, so every ordinary element row (and every
/// earlier archive) keeps its exact pre-132 shape and lower minor; a pre-132
/// reader refuses the unknown key, so the read gate refuses a lower-minor
/// archive carrying it as `unsupported_minor`.
pub const FORMAT_MINOR: u32 = 132;
