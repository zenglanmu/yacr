#![allow(unused_imports, unused_macros)]
use super::*;

/// Build the BIM-aware plan (storeys, types, properties, materials).
pub(crate) fn plan(
    database: &DrawingDatabase,
    meshes: &[CollectedMesh],
    policy: BimExportPolicy,
) -> CadResult<PlannedExport> {
    let (gids, skeleton_bytes) = skeleton_roots()?;
    let building = gids[2];
    let mut used: BTreeSet<u128> = gids.iter().map(|gid| gid.0).collect();
    let mut counts = Counts::default();
    let mut dispositions: Vec<(ObjectRef, Disposition)> = Vec::new();

    // ---- storeys -----------------------------------------------------------
    let mut levels: Vec<LevelRow> = database
        .bim_definitions()
        .iter()
        .filter_map(|row| match row {
            BimDefinition::Level {
                id,
                name,
                elevation,
                source,
                ..
            } => Some(LevelRow {
                id: id.clone(),
                name: name.clone(),
                elevation: *elevation,
                source_id: source.id.clone(),
                key: source_key(source),
            }),
            _ => None,
        })
        .collect();
    levels.sort_by(level_order);
    let mut storeys: Storeys = BTreeMap::new();
    // The same storeys keyed the way a relation endpoint names them.
    let mut storey_keys: BTreeMap<BimKey, GlobalId> = BTreeMap::new();
    for level in &levels {
        let global_id = definition_id(
            "yacr/bim/storey",
            &level.id,
            level.source_id.as_deref(),
            &mut used,
            &mut counts,
        )?;
        let mut object = NewObject::new(
            global_id,
            IfcClass::BuildingStorey,
            NewPlacement::new(IDENTITY),
        )
        .with_container(ObjectRef::Guid(building.encode()))
        .with_name(level.name.clone());
        if let Some(elevation) = level.elevation {
            object = object.with_elevation(elevation);
        }
        dispositions.push((
            ObjectRef::Guid(global_id.encode()),
            Disposition::Add(Box::new(object)),
        ));
        storeys.insert(level.id.clone(), global_id);
        if let Some(key) = level.key.clone() {
            storey_keys.entry(key).or_insert(global_id);
        }
    }

    // ---- types -------------------------------------------------------------
    let type_rows: BTreeMap<String, TypeRow> = database
        .bim_definitions()
        .iter()
        .filter_map(|row| match row {
            BimDefinition::Type {
                id,
                name,
                class,
                category,
                psets,
                source,
                evidence,
            } => Some((
                id.clone(),
                TypeRow {
                    name: name.clone(),
                    class: class.clone(),
                    category: category.clone(),
                    psets: psets.clone(),
                    evidence: *evidence,
                    source_id: source.id.clone(),
                },
            )),
            _ => None,
        })
        .collect();

    // The type each mesh uses, in mesh order, so the first occurrence can
    // create the type and the rest can name it.
    let mut type_users: Vec<(String, usize)> = Vec::new();
    for (index, mesh) in meshes.iter().enumerate() {
        if let Some(element) = database.bim_element(mesh.entity) {
            if let Some(type_id) = &element.element_type {
                type_users.push((type_id.clone(), index));
            }
        }
    }
    let mut type_plans: BTreeMap<String, TypePlan> = BTreeMap::new();
    for type_id in distinct(&type_users) {
        let Some(row) = type_rows.get(&type_id) else {
            counts.types += 1;
            continue;
        };
        let users: Vec<usize> = type_users
            .iter()
            .filter(|(id, _)| id == &type_id)
            .map(|(_, index)| *index)
            .collect();
        let Some(category) = type_category(database, row, &users, meshes) else {
            counts.types += 1;
            continue;
        };
        let Some(class) = writable_type_class(category, row.class.as_deref()) else {
            counts.types += 1;
            continue;
        };
        let global_id = definition_id(
            "yacr/bim/type",
            &type_id,
            row.source_id.as_deref(),
            &mut used,
            &mut counts,
        )?;
        let psets = convert_psets(&row.psets, row.evidence, policy, &mut counts);
        type_plans.insert(
            type_id,
            TypePlan {
                global_id,
                class: IfcClass::Named(class.to_string()),
                name: row.name.clone(),
                psets,
                users,
            },
        );
    }

    // ---- element identities and relation endpoints -------------------------
    //
    // Ids are allocated in mesh order before any object is built: the relation
    // pass below may name a host owned by a later mesh. The allocation sequence
    // (storeys, types, meshes) is the one this writer always used, so a
    // document with no relations keeps its exact bytes.
    let mut element_ids = Vec::with_capacity(meshes.len());
    let mut categories = Vec::with_capacity(meshes.len());
    let mut element_by_key: BTreeMap<BimKey, usize> = BTreeMap::new();
    let mut spatial: BTreeSet<usize> = BTreeSet::new();
    for (index, mesh) in meshes.iter().enumerate() {
        let element = database.bim_element(mesh.entity);
        let global_id = element_id(
            element.and_then(|bim| bim.source.id.as_deref()),
            mesh.object,
            &mut used,
            &mut counts,
        )?;
        let category = element
            .and_then(|bim| bim.category.as_deref())
            .and_then(|raw| match category_token(raw) {
                Some(category) => Some(category),
                None => {
                    counts.categories += 1;
                    None
                }
            });
        if category == Some("IfcSpace") {
            spatial.insert(index);
        }
        // A relation endpoint names a component by source key (`BimKey::Source`)
        // or by the row itself (`BimKey::Entity`); both spellings resolve, and
        // the first mesh in source order wins a duplicated source key.
        element_by_key
            .entry(BimKey::Entity(mesh.entity))
            .or_insert(index);
        if let Some(element) = element {
            element_by_key
                .entry(element.key(mesh.entity))
                .or_insert(index);
        }
        element_ids.push(global_id);
        categories.push(category);
    }

    let relations = plan_relations(
        database,
        &RelationInputs {
            elements: &element_by_key,
            element_ids: &element_ids,
            storeys: &storey_keys,
            building,
            spatial: &spatial,
            mesh_count: meshes.len(),
        },
        &mut counts,
    );

    // The disposition slot of each mesh, and the first mesh each type is
    // written by. A nesting order may differ from mesh order, so the type is
    // created by whichever user is written first; an `Existing` reference to a
    // type that is not written yet would be refused. Without reordering these
    // are the mesh-order values the writer always used.
    let mut position = vec![0usize; meshes.len()];
    for (slot, index) in relations.order.iter().enumerate() {
        position[*index] = slot;
    }
    let type_creators: BTreeMap<&str, usize> = type_plans
        .iter()
        .map(|(id, plan)| {
            let first = plan
                .users
                .iter()
                .copied()
                .min_by_key(|index| position[*index])
                .expect("a type plan has at least one user");
            (id.as_str(), first)
        })
        .collect();

    // ---- elements ----------------------------------------------------------
    let mut objects: Vec<Option<NewObject>> = Vec::with_capacity(meshes.len());
    for (index, mesh) in meshes.iter().enumerate() {
        let element = database.bim_element(mesh.entity);
        let global_id = element_ids[index];
        let category = categories[index];
        let class = category.map_or(IfcClass::BuildingElementProxy, |category| {
            IfcClass::Named(category.to_string())
        });

        // A level reference that does not resolve leaves the element in the
        // building: it is never silently dropped and never placed in a storey
        // that was not written. (A validated database cannot hold a dangling
        // reference; the branch is defensive and unit-tested directly.)
        //
        // A `contains` relation the document declares overrides that default:
        // the source's own spatial containment is the authority, and the plan
        // API takes exactly one container per object.
        let level = element.and_then(|bim| bim.level.as_deref());
        let container = relations
            .contains
            .get(&index)
            .cloned()
            .unwrap_or_else(|| storey_container(level, &storeys, &building, &mut counts));

        let mut object = NewObject::new(global_id, class, NewPlacement::new(IDENTITY))
            .with_container(container)
            .with_representation(Representation::Mesh(TriangleMesh::new(
                mesh.positions.clone(),
                mesh.triangles.clone(),
            )));

        // A `nests` relation is the object's one nesting host; `order` was
        // arranged so the host is added before its children.
        if let Some(&host) = relations.nests.get(&index) {
            object = object.with_nest_in(ObjectRef::Guid(element_ids[host].encode()));
        }

        if let Some(type_id) = element.and_then(|bim| bim.element_type.as_deref()) {
            if let Some(type_plan) = type_plans.get(type_id) {
                let link = if type_creators.get(type_id) == Some(&index) {
                    TypeLink::New(
                        NewType::new(type_plan.class.clone())
                            .with_global_id(type_plan.global_id)
                            .with_name(type_plan.name.clone())
                            .with_psets(type_plan.psets.clone()),
                    )
                } else {
                    TypeLink::Existing(ObjectRef::Guid(type_plan.global_id.encode()))
                };
                object = object.with_type(link);
            }
        }

        if let Some(element) = element {
            match element.material.as_deref().map(|material_id| {
                match database.bim_definition(material_id) {
                    Some(BimDefinition::Material { name, .. }) => Some(name.as_str()),
                    _ => None,
                }
            }) {
                Some(Some(name)) if category != Some("IfcSpace") => {
                    object = object.with_material(MaterialLink::New(NewMaterial::new(name)));
                }
                Some(_) => counts.materials += 1,
                None => {}
            }
            let psets = convert_psets(&element.psets, element.evidence, policy, &mut counts);
            if !psets.is_empty() {
                object = object.with_psets(psets);
            }
            if let Some(name) = element
                .name
                .as_deref()
                .filter(|name| !name.trim().is_empty())
            {
                object = object.with_name(name);
            } else if !mesh.type_key.trim().is_empty() {
                object = object.with_name(mesh.type_key.clone());
            } else {
                object = object.with_tag(format!("object:{}", mesh.object.0));
            }
            if let Some(native_id) = element
                .source
                .native_id
                .as_deref()
                .filter(|native_id| !native_id.trim().is_empty())
            {
                object = object.with_tag(native_id);
            }
        } else if !mesh.type_key.trim().is_empty() {
            object = object.with_name(mesh.type_key.clone());
        } else {
            object = object.with_tag(format!("object:{}", mesh.object.0));
        }

        objects.push(Some(object));
    }

    // Adds are validated in this order: a `nests` child must follow its host,
    // and `order` is the source order unless a nesting edge forces another
    // (deterministic in both cases). Ids stay in mesh order above.
    for index in relations.order.iter().copied() {
        let object = objects[index].take().ok_or_else(|| {
            CadError::Invariant(format!(
                "IFC export relation order visits mesh #{index} more than once"
            ))
        })?;
        dispositions.push((
            ObjectRef::Guid(element_ids[index].encode()),
            Disposition::Add(Box::new(object)),
        ));
    }

    let plan =
        ExportPlan::new(dispositions).with_context(PlanContext::new().with_file_name("export.ifc"));
    Ok(PlannedExport {
        skeleton_bytes,
        plan,
        element_ids,
        bim_entries: counts.entries(),
        bim: true,
    })
}
/// The container an element belongs to: its storey when the reference
/// resolves, else the building.
///
/// A reference the definition table does not hold is counted
/// ([`STOREY_NOT_WRITTEN`]) and never fabricates a storey: the element stays
/// in the building, exactly where a writer without BIM would have put it.
pub(crate) fn storey_container(
    level: Option<&str>,
    storeys: &Storeys,
    building: &GlobalId,
    counts: &mut Counts,
) -> ObjectRef {
    match level.and_then(|level| storeys.get(level)) {
        Some(storey) => ObjectRef::Guid(storey.encode()),
        None => {
            if level.is_some() {
                counts.storeys += 1;
            }
            ObjectRef::Guid(building.encode())
        }
    }
}
/// The source `(connector, document_id, id)` key of a definition, when the
/// source declared both halves (the shape a relation endpoint uses).
pub(crate) fn source_key(source: &BimSource) -> Option<BimKey> {
    match (&source.document_id, &source.id) {
        (Some(document_id), Some(id))
            if !document_id.trim().is_empty() && !id.trim().is_empty() =>
        {
            Some(BimKey::Source {
                connector: source.connector.clone(),
                document_id: document_id.clone(),
                id: id.clone(),
            })
        }
        _ => None,
    }
}
/// Level order: `(elevation, name, id)`, with a level that declared no
/// elevation before the ones that did (there is no invented value).
pub(crate) fn level_order(left: &LevelRow, right: &LevelRow) -> Ordering {
    match (left.elevation, right.elevation) {
        (Some(a), Some(b)) => a.total_cmp(&b),
        (None, Some(_)) => Ordering::Less,
        (Some(_), None) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
    .then_with(|| left.name.cmp(&right.name))
    .then_with(|| left.id.cmp(&right.id))
}
/// The distinct type ids, in first-use order.
pub(crate) fn distinct(users: &[(String, usize)]) -> Vec<String> {
    let mut seen = BTreeSet::new();
    users
        .iter()
        .filter(|(id, _)| seen.insert(id.clone()))
        .map(|(id, _)| id.clone())
        .collect()
}
