#![allow(unused_imports, unused_macros)]
use super::*;

impl BimIndex {
    /// Index every element that carries BIM data.
    ///
    /// Categories are keyed by their ASCII-folded token; `level`/`type`/
    /// `material` are keyed by definition id; properties are keyed by
    /// `(pset, property)` and then by [`BimScalar`]. `Null` values are not
    /// indexed. Every geometry row contributes to the property/evidence sets,
    /// so a component whose segments repeat its metadata indexes once per scalar.
    pub fn build(database: &DrawingDatabase) -> BimIndex {
        let mut index = BimIndex {
            built_at: (database.id(), database.revision()),
            groups: BTreeMap::new(),
            by_category: BTreeMap::new(),
            levels: Facet::default(),
            types: Facet::default(),
            materials: Facet::default(),
            by_property: BTreeMap::new(),
            by_evidence: BTreeMap::new(),
        };

        for (entity, element) in database.bim_elements() {
            index.record(*entity, element);
        }
        for definition in database.bim_definitions() {
            match definition {
                BimDefinition::Level { id, name, .. } => index.levels.insert_definition(id, name),
                BimDefinition::Type { id, name, .. } => index.types.insert_definition(id, name),
                BimDefinition::Material { id, name, .. } => {
                    index.materials.insert_definition(id, name)
                }
            }
        }
        index
    }

    fn record(&mut self, entity: EntityId, element: &BimElement) {
        let key = element.key(entity);
        match self.groups.get_mut(&key) {
            Some(group) => {
                // The lowest entity id is the representative, so row metadata
                // never depends on insertion order.
                let replace = group.entities.first().is_none_or(|first| entity < *first);
                if replace {
                    group.category = element.category.clone();
                    group.name = element.name.clone();
                    group.source = element.source.clone();
                    group.level = element.level.clone();
                    group.element_type = element.element_type.clone();
                    group.material = element.material.clone();
                    group.evidence = element.evidence;
                    group.psets = element.psets.clone();
                }
                group.entities.insert(entity);
            }
            None => {
                self.groups.insert(
                    key.clone(),
                    BimGroup {
                        category: element.category.clone(),
                        name: element.name.clone(),
                        source: element.source.clone(),
                        level: element.level.clone(),
                        element_type: element.element_type.clone(),
                        material: element.material.clone(),
                        evidence: element.evidence,
                        psets: element.psets.clone(),
                        entities: BTreeSet::from([entity]),
                    },
                );
            }
        }

        if let Some(category) = &element.category {
            self.by_category
                .entry(fold(category))
                .or_default()
                .insert(key.clone());
        }
        if let Some(level) = &element.level {
            self.levels
                .keys_by_id
                .entry(level.clone())
                .or_default()
                .insert(key.clone());
        }
        if let Some(element_type) = &element.element_type {
            self.types
                .keys_by_id
                .entry(element_type.clone())
                .or_default()
                .insert(key.clone());
        }
        if let Some(material) = &element.material {
            self.materials
                .keys_by_id
                .entry(material.clone())
                .or_default()
                .insert(key.clone());
        }
        self.by_evidence
            .entry(element.evidence)
            .or_default()
            .insert(key.clone());

        for set in &element.psets {
            for property in &set.properties {
                let Some(scalar) = BimScalar::from_value(&property.value) else {
                    continue;
                };
                self.by_property
                    .entry((set.name.clone(), property.name.clone()))
                    .or_default()
                    .entry(scalar)
                    .or_default()
                    .insert(key.clone());
            }
        }
    }

    /// The `(DatabaseId, Revision)` the index was built from.
    pub fn built_at(&self) -> (DatabaseId, Revision) {
        self.built_at
    }

    /// Components per folded category token.
    pub fn by_category(&self) -> &BTreeMap<String, BTreeSet<BimKey>> {
        &self.by_category
    }

    /// Components per level definition id.
    pub fn by_level(&self) -> &BTreeMap<String, BTreeSet<BimKey>> {
        &self.levels.keys_by_id
    }

    /// Components per type definition id.
    pub fn by_type(&self) -> &BTreeMap<String, BTreeSet<BimKey>> {
        &self.types.keys_by_id
    }

    /// Components per material definition id.
    pub fn by_material(&self) -> &BTreeMap<String, BTreeSet<BimKey>> {
        &self.materials.keys_by_id
    }

    /// Components per `(pset, property)` and value.
    pub fn by_property(
        &self,
    ) -> &BTreeMap<(String, String), BTreeMap<BimScalar, BTreeSet<BimKey>>> {
        &self.by_property
    }

    /// Every geometry row of a component; empty for an unknown key.
    pub fn entities_of(&self, key: &BimKey) -> &BTreeSet<EntityId> {
        self.groups
            .get(key)
            .map(|group| &group.entities)
            .unwrap_or(&EMPTY_ENTITIES)
    }

    /// Every indexed component.
    pub fn keys(&self) -> impl Iterator<Item = &BimKey> {
        self.groups.keys()
    }

    /// How many components the index holds.
    pub fn len(&self) -> usize {
        self.groups.len()
    }

    /// Whether the index holds no component (no BIM data in the document).
    pub fn is_empty(&self) -> bool {
        self.groups.is_empty()
    }

    /// The components selected by `filter`, de-duplicated by [`BimKey`].
    ///
    /// Over-budget filters are refused before any work is done.
    pub fn filter(&self, filter: &BimFilter) -> CadResult<BTreeSet<BimKey>> {
        filter.validate()?;
        let mut matched: Option<BTreeSet<BimKey>> = None;

        if !filter.categories.is_empty() {
            let mut selected = BTreeSet::new();
            for category in &filter.categories {
                if let Some(keys) = self.by_category.get(&fold(category)) {
                    selected.extend(keys.iter().cloned());
                }
            }
            intersect(&mut matched, selected);
        }
        apply_facet(&mut matched, &filter.levels, &self.levels);
        apply_facet(&mut matched, &filter.types, &self.types);
        apply_facet(&mut matched, &filter.materials, &self.materials);

        if let Some(property) = &filter.property {
            let mut selected = BTreeSet::new();
            let bucket = (property.pset.clone(), property.property.clone());
            if let Some(values) = self.by_property.get(&bucket) {
                for (scalar, keys) in values {
                    if property.op.matches(scalar, &property.value) {
                        selected.extend(keys.iter().cloned());
                    }
                }
            }
            intersect(&mut matched, selected);
        }

        if let Some(evidence) = filter.evidence {
            let selected = self.by_evidence.get(&evidence).cloned().unwrap_or_default();
            intersect(&mut matched, selected);
        }

        Ok(matched.unwrap_or_else(|| self.groups.keys().cloned().collect()))
    }

    /// Filtered rows, in deterministic order.
    ///
    /// Order is `(folded category, name, source id, lowest EntityId, BimKey)`;
    /// the final [`BimKey`] tiebreak makes the order total. An entity-keyed
    /// component's "source id" is its own id, so components without a source
    /// identifier still sort deterministically.
    pub fn rows(&self, filter: &BimFilter) -> CadResult<Vec<BimRow>> {
        let keys = self.filter(filter)?;
        let mut rows: Vec<BimRow> = keys.iter().filter_map(|key| self.row(key)).collect();
        rows.sort_by_key(row_sort_key);
        Ok(rows)
    }

    /// Counts over the filtered components.
    pub fn summary(&self, filter: &BimFilter) -> CadResult<BimSummary> {
        let keys = self.filter(filter)?;
        let mut by_category: BTreeMap<String, (String, usize)> = BTreeMap::new();
        let mut by_level: BTreeMap<String, usize> = BTreeMap::new();
        let mut by_type: BTreeMap<String, usize> = BTreeMap::new();
        let mut by_material: BTreeMap<String, usize> = BTreeMap::new();

        for key in &keys {
            let Some(group) = self.groups.get(key) else {
                continue;
            };
            if let Some(category) = &group.category {
                let entry = by_category
                    .entry(fold(category))
                    .or_insert_with(|| (category.clone(), 0));
                if category.as_str() < entry.0.as_str() {
                    entry.0 = category.clone();
                }
                entry.1 += 1;
            }
            if let Some(level) = &group.level {
                *by_level.entry(level.clone()).or_default() += 1;
            }
            if let Some(element_type) = &group.element_type {
                *by_type.entry(element_type.clone()).or_default() += 1;
            }
            if let Some(material) = &group.material {
                *by_material.entry(material.clone()).or_default() += 1;
            }
        }

        Ok(BimSummary {
            total: keys.len(),
            by_category: by_category
                .into_iter()
                .map(|(key, (name, count))| BimFacetCount { key, name, count })
                .collect(),
            by_level: facet_counts(by_level, &self.levels),
            by_type: facet_counts(by_type, &self.types),
            by_material: facet_counts(by_material, &self.materials),
        })
    }

    fn row(&self, key: &BimKey) -> Option<BimRow> {
        let group = self.groups.get(key)?;
        Some(BimRow {
            object: key.clone(),
            entity_ids: group.entities.iter().copied().collect(),
            category: group.category.clone(),
            name: group.name.clone(),
            level_name: group
                .level
                .as_deref()
                .and_then(|id| self.levels.name(id))
                .map(str::to_string),
            type_name: group
                .element_type
                .as_deref()
                .and_then(|id| self.types.name(id))
                .map(str::to_string),
            material_name: group
                .material
                .as_deref()
                .and_then(|id| self.materials.name(id))
                .map(str::to_string),
            source: group.source.clone(),
            evidence: group.evidence,
            property_summary: group
                .psets
                .iter()
                .map(|set| BimPropertyCount {
                    name: set.name.clone(),
                    count: set.properties.len(),
                })
                .collect(),
        })
    }
}
pub(crate) fn apply_facet(matched: &mut Option<BTreeSet<BimKey>>, terms: &[String], facet: &Facet) {
    if terms.is_empty() {
        return;
    }
    let selected = facet.keys_of_ids(&facet.resolve_ids(terms));
    intersect(matched, selected);
}
pub(crate) fn intersect(matched: &mut Option<BTreeSet<BimKey>>, selected: BTreeSet<BimKey>) {
    *matched = Some(match matched.take() {
        Some(current) => current.intersection(&selected).cloned().collect(),
        None => selected,
    });
}
pub(crate) fn facet_counts(counts: BTreeMap<String, usize>, facet: &Facet) -> Vec<BimFacetCount> {
    counts
        .into_iter()
        .map(|(id, count)| BimFacetCount {
            name: facet.name(&id).unwrap_or(&id).to_string(),
            key: id,
            count,
        })
        .collect()
}
pub(crate) fn row_sort_key(row: &BimRow) -> (String, String, String, EntityId, BimKey) {
    let source_id = match &row.object {
        BimKey::Source { id, .. } => id.clone(),
        BimKey::Entity(entity) => entity.0.to_string(),
    };
    (
        row.category.as_deref().map(fold).unwrap_or_default(),
        row.name.clone().unwrap_or_default(),
        source_id,
        row.entity_ids.first().copied().unwrap_or(EntityId(0)),
        row.object.clone(),
    )
}

// ------------------------------------------------------------ query service ---
impl QueryService {
    /// BIM rows for `filter`, paged exactly like [`Self::layers`].
    ///
    /// A document switch is [`CadError::StaleResult`]; the revision is taken
    /// from the database and the index is rebuilt when it does not match the
    /// cached `(DatabaseId, Revision)`.
    pub fn bim_query(
        &self,
        database: &DrawingDatabase,
        filter: &BimFilter,
        mut request: QueryRequest,
    ) -> CadResult<QueryPage<BimRow>> {
        self.check_fresh(&request)?;
        filter.validate()?;
        let rows = self.with_bim_index(database, |index| index.rows(filter))?;
        request.revision = database.revision();
        self.remember(&request.document, request.revision, Some(database.id()));
        crate::emit(request, rows)
    }

    /// Counts for `filter`.
    ///
    /// The summary is a single logical row, so it travels in the same paged
    /// envelope as [`Self::bim_query`] (`total == 1`, `rows[0]` is the summary).
    pub fn bim_summary(
        &self,
        database: &DrawingDatabase,
        filter: &BimFilter,
        mut request: QueryRequest,
    ) -> CadResult<QueryPage<BimSummary>> {
        self.check_fresh(&request)?;
        filter.validate()?;
        let summary = self.with_bim_index(database, |index| index.summary(filter))?;
        request.revision = database.revision();
        self.remember(&request.document, request.revision, Some(database.id()));
        crate::emit(request, vec![summary])
    }

    fn with_bim_index<T>(
        &self,
        database: &DrawingDatabase,
        evaluate: impl FnOnce(&BimIndex) -> T,
    ) -> T {
        let mut cache = self.bim_index.borrow_mut();
        let stale = match cache.as_ref() {
            Some((database_id, revision, _)) => {
                *database_id != database.id() || *revision != database.revision()
            }
            None => true,
        };
        if stale {
            *cache = Some((
                database.id(),
                database.revision(),
                BimIndex::build(database),
            ));
        }
        let (_, _, index) = cache.as_ref().expect("the index was built just above");
        evaluate(index)
    }
}
