#![allow(unused_imports, unused_macros)]
use super::*;

/// One past the largest sequence number a persisted identifier can carry.
pub const COUNTER_CEILING: u128 = MAX_SEQ + 1;
/// The nine per-document identifier high-water marks (ADR-0037 D5).
///
/// Each value is the sequence number the allocator will hand out **next**, so a
/// freshly created document starts every counter at `1` (sequence `0` is
/// reserved: model space is `ModelKey::ModelSpace`, and `LayoutId(0)`/
/// `BlockId(0)` are never allocated). The ceiling is [`COUNTER_CEILING`]: after
/// the last mint the counter holds `MAX_SEQ + 1` and further mints fail.
///
/// The order of the fields mirrors the adr's list; the JSON object is keyed by
/// name, and `serde_json`'s `BTreeMap` map sorts those keys, so the bytes do not
/// depend on this declaration order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdCounters {
    pub entity: u128,
    pub block: u128,
    pub layer: u128,
    pub layout: u128,
    pub style: u128,
    pub dim_style: u128,
    pub mleader_style: u128,
    pub linetype: u128,
    pub scale: u128,
}
impl Default for IdCounters {
    /// The state of a brand-new document: every family starts at sequence 1.
    fn default() -> Self {
        IdCounters {
            entity: 1,
            block: 1,
            layer: 1,
            layout: 1,
            style: 1,
            dim_style: 1,
            mleader_style: 1,
            linetype: 1,
            scale: 1,
        }
    }
}
impl IdCounters {
    /// The counter behind a per-document identifier family.
    ///
    /// `None` for the families that are **not** allocated per document: a Model
    /// id is derived from its layout/block, and SubCategory/Relationship/Aspect
    /// sequences are structural. Those have no high-water mark to persist.
    fn slot_mut(&mut self, kind: IdKind) -> Option<&mut u128> {
        match kind {
            IdKind::Entity => Some(&mut self.entity),
            IdKind::Block => Some(&mut self.block),
            IdKind::Layer => Some(&mut self.layer),
            IdKind::Layout => Some(&mut self.layout),
            IdKind::Style => Some(&mut self.style),
            IdKind::DimStyle => Some(&mut self.dim_style),
            IdKind::MLeaderStyle => Some(&mut self.mleader_style),
            IdKind::Linetype => Some(&mut self.linetype),
            IdKind::Scale => Some(&mut self.scale),
            IdKind::ModelSpace
            | IdKind::PaperModel
            | IdKind::BlockModel
            | IdKind::DefinitionModel
            | IdKind::SubCategory
            | IdKind::Relationship
            | IdKind::Aspect => None,
        }
    }

    /// The counter value behind a per-document family (see
    /// [`DocumentHeader::next_id`]).
    pub fn counter(&self, kind: IdKind) -> Option<u128> {
        let mut copy = *self;
        copy.slot_mut(kind).map(|slot| *slot)
    }

    /// Refuse a counter that is outside `1 ..= MAX_SEQ + 1`.
    ///
    /// This is the load-time check: a document claiming `0` would hand out a
    /// reserved sequence, and one above the ceiling would produce an identifier
    /// this format cannot store. Neither is clamped — the document is refused.
    pub fn validate(&self) -> Result<(), HeaderError> {
        for (counter, value) in self.named() {
            if !(1..=COUNTER_CEILING).contains(&value) {
                return Err(HeaderError::CounterOutOfRange { counter, value });
            }
        }
        Ok(())
    }

    /// The counters with their format names, for validation and diagnostics.
    fn named(&self) -> [(&'static str, u128); 9] {
        [
            ("entity", self.entity),
            ("block", self.block),
            ("layer", self.layer),
            ("layout", self.layout),
            ("style", self.style),
            ("dim_style", self.dim_style),
            ("mleader_style", self.mleader_style),
            ("linetype", self.linetype),
            ("scale", self.scale),
        ]
    }

    /// The `document.json` form: a JSON number per counter.
    ///
    /// Numbers, not strings: see [`COUNTER_CEILING`] and the module docs (ADR
    /// D5 — every value stays exactly representable in an `f64`-backed reader).
    pub fn to_json_value(&self) -> Value {
        let mut map = Map::new();
        for (counter, value) in self.named() {
            map.insert(counter.to_string(), counter_value(value));
        }
        Value::Object(map)
    }

    /// Read the counters, refusing an unknown key or a non-integer value.
    pub fn from_json_value(value: &Value) -> Result<Self, HeaderError> {
        let mut reader = ObjectReader::new(value, "counters")?;
        let mut counters = IdCounters::default();
        for (counter, _) in counters.named() {
            let raw = reader.take(counter)?;
            let parsed =
                raw.as_u64()
                    .ok_or(HeaderError::NotAnInteger { field: counter })? as u128;
            counters.apply(counter, parsed)?;
        }
        reader.finish()?;
        Ok(counters)
    }

    fn apply(&mut self, counter: &'static str, value: u128) -> Result<(), HeaderError> {
        if value > COUNTER_CEILING {
            return Err(HeaderError::CounterOutOfRange { counter, value });
        }
        *self.slot_by_name(counter) = value;
        Ok(())
    }

    fn slot_by_name(&mut self, counter: &'static str) -> &mut u128 {
        match counter {
            "entity" => &mut self.entity,
            "block" => &mut self.block,
            "layer" => &mut self.layer,
            "layout" => &mut self.layout,
            "style" => &mut self.style,
            "dim_style" => &mut self.dim_style,
            "mleader_style" => &mut self.mleader_style,
            "linetype" => &mut self.linetype,
            "scale" => &mut self.scale,
            other => unreachable!("unknown counter {other}"),
        }
    }
}
/// The `document.json` header: everything about a document that is not an
/// element row.
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentHeader {
    /// The in-memory database identity. Written as a decimal string because a
    /// `u128` has no 2^53 bound.
    pub database: DatabaseId,
    /// The source/display unit context and its exact conversion.
    pub units: UnitContext,
    /// The document's content identity (temporary serial or source `sha256`).
    pub identity: DocumentIdentity,
    /// The logical resource keys this document references (fonts, images),
    /// sorted or not — the header preserves the caller's order verbatim.
    pub resource_keys: Vec<String>,
    /// Whether this document embeds external resources (fonts, xref sources and
    /// `IMAGE` rasters) in its own archive (ADR-0040 D3, simplified to one
    /// toggle). `false` is the default and is **not written at all**, so a document that
    /// packs nothing stays byte-compatible with a minor ≤ 4 archive; absent
    /// decodes to `false`. One boolean is enough because the collector decides
    /// *what* to pack (and reports what it skipped) — the document only records
    /// whether it is meant to be self-contained.
    pub embed_resources: bool,
    /// The interface domain this document is edited in (ADR-0053 D2), or `None`; written only when present, and an unknown token is refused.
    pub application_domain: Option<ApplicationDomain>,
    /// The next sequence number of every allocated family.
    pub next: IdCounters,
    /// Drawing header variables (`$LTSCALE`, `$PDMODE`, `$PDSIZE`, `$INSBASE`,
    /// `$LIMMIN`/`$LIMMAX`, `$DWGCODEPAGE`, `CANNOSCALE`).
    ///
    /// Opaque here on purpose: the values are owned and encoded by `cad-db`
    /// (one of them is a `cad-db` row type), so this crate only guarantees that
    /// it is a JSON object and round-trips it. Keeping them in the header rather
    /// than in a table is what makes `document.json` the single place a reader
    /// looks for document-level scalars. Empty for a document that has none.
    pub variables: serde_json::Value,
}
impl DocumentHeader {
    /// The current high-water mark of a per-document family.
    ///
    /// `None` for a family that is not allocated per document (Model,
    /// SubCategory, Relationship, Aspect); those derive their sequence from the
    /// row that owns them, so they have no counter to advance.
    pub fn next_id(&self, kind: IdKind) -> Option<u128> {
        self.next.counter(kind)
    }

    /// Allocate one sequence number of `kind`, then advance its counter.
    ///
    /// The returned value is the one the counter held; the counter saturates at
    /// [`COUNTER_CEILING`]. Once it is there — i.e. the last call returned
    /// `MAX_SEQ` — every further call fails with
    /// [`HeaderError::CannotMint`]. Wrapping or reusing a sequence would break
    /// both "ids are never reused" and the shard rule.
    pub fn mint(&mut self, kind: IdKind) -> Result<u128, HeaderError> {
        let counter = match self.next.slot_mut(kind) {
            Some(slot) => *slot,
            None => {
                return Err(HeaderError::NotAllocated(kind));
            }
        };
        if !(1..=MAX_SEQ).contains(&counter) {
            return Err(HeaderError::CannotMint { kind, counter });
        }
        if let Some(slot) = self.next.slot_mut(kind) {
            *slot = counter + 1;
        }
        Ok(counter)
    }

    /// The `document.json` object.
    pub fn to_json_value(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "database".to_string(),
            Value::String(self.database.0.to_string()),
        );
        map.insert("units".to_string(), self.units.to_json_value());
        map.insert("identity".to_string(), self.identity.to_json_value());
        map.insert(
            "resource_keys".to_string(),
            Value::Array(
                self.resource_keys
                    .iter()
                    .map(|key| Value::String(key.clone()))
                    .collect(),
            ),
        );
        // ADR-0040 D3: only `true` is written. `false` is the default for every
        // document this format has produced, so a pack-nothing document stays
        // byte-compatible with a minor ≤ 4 archive.
        if self.embed_resources {
            map.insert("embed_resources".to_string(), Value::Bool(true));
        }
        // ADR-0053 D2: written only when the document names a domain.
        if let Some(value) = super::super::header_domain::encode(self.application_domain) {
            map.insert("application_domain".to_string(), value);
        }
        map.insert("next".to_string(), self.next.to_json_value());
        map.insert("variables".to_string(), self.variables.clone());
        Value::Object(map)
    }

    /// Read a `document.json` object. Unknown keys, missing keys and malformed
    /// values are all refused.
    pub fn from_json_value(value: &Value) -> Result<Self, HeaderError> {
        let mut reader = ObjectReader::new(value, "document")?;
        let database = database_from_value(&reader.take("database")?)?;
        let units = UnitContext::from_json_value(&reader.take("units")?)?;
        let identity = DocumentIdentity::from_json_value(&reader.take("identity")?)?;
        let resource_keys = strings_from_value(&reader.take("resource_keys")?)?;
        // ADR-0040 D3: a minor ≤ 4 header has no `embed_resources` key, and the
        // only accepted default is `false` (self containment is opt-in). A
        // present non-boolean is refused instead of defaulting.
        let embed_resources = match reader.raw_if_present("embed_resources") {
            None => false,
            Some(Value::Bool(value)) => value,
            Some(_) => {
                return Err(HeaderError::InvalidField {
                    field: "embed_resources",
                    detail: "expected a boolean".into(),
                });
            }
        };
        let application_domain = super::super::header_domain::decode(&mut reader)?;
        let next = IdCounters::from_json_value(&reader.take("next")?)?;
        let variables = reader.take("variables")?;
        if !variables.is_object() {
            return Err(HeaderError::InvalidField {
                field: "variables",
                detail: "document header variables must be a JSON object".into(),
            });
        }
        reader.finish()?;
        let header = DocumentHeader {
            database,
            units,
            identity,
            resource_keys,
            embed_resources,
            application_domain,
            next,
            variables,
        };
        header.next.validate()?;
        Ok(header)
    }
}
impl UnitContext {
    /// The unit context as a `document.json` object.
    pub fn to_json_value(&self) -> Value {
        let mut map = Map::new();
        map.insert("source".to_string(), unit_to_value(&self.source));
        map.insert("display".to_string(), unit_to_value(&self.display));
        map.insert(
            "display_per_source".to_string(),
            crate::ymodel::json::encode_opt_f64(self.display_per_source),
        );
        map.insert(
            "decimal_places".to_string(),
            Value::Number(Number::from(self.decimal_places)),
        );
        Value::Object(map)
    }

    /// Read a unit context written by [`Self::to_json_value`].
    pub fn from_json_value(value: &Value) -> Result<Self, HeaderError> {
        let mut reader = ObjectReader::new(value, "units")?;
        let source = unit_from_value(&reader.take("source")?)?;
        let display = unit_from_value(&reader.take("display")?)?;
        let display_per_source = reader.opt_f64("display_per_source")?;
        let decimal_places =
            reader
                .take("decimal_places")?
                .as_u64()
                .ok_or(HeaderError::NotAnInteger {
                    field: "decimal_places",
                })?;
        reader.finish()?;
        let decimal_places =
            u8::try_from(decimal_places).map_err(|_| HeaderError::NotAnInteger {
                field: "decimal_places",
            })?;
        Ok(UnitContext {
            source,
            display,
            display_per_source,
            decimal_places,
        })
    }
}
impl DocumentIdentity {
    /// The identity as a tagged object:
    /// `{"kind":"temporary","value":"<decimal>"}` or
    /// `{"kind":"sha256","value":"<64 lowercase hex>"}`.
    pub fn to_json_value(&self) -> Value {
        let mut map = Map::new();
        match self {
            DocumentIdentity::Temporary(serial) => {
                map.insert("kind".to_string(), Value::String("temporary".to_string()));
                // A `u128` exceeds 2^53, so it crosses as a decimal string.
                map.insert("value".to_string(), Value::String(serial.to_string()));
            }
            DocumentIdentity::Sha256(bytes) => {
                map.insert("kind".to_string(), Value::String("sha256".to_string()));
                map.insert("value".to_string(), Value::String(hex_lower(bytes)));
            }
        }
        Value::Object(map)
    }

    /// Read an identity written by [`Self::to_json_value`].
    pub fn from_json_value(value: &Value) -> Result<Self, HeaderError> {
        let mut reader = ObjectReader::new(value, "identity")?;
        let kind = match reader.take("kind")? {
            Value::String(kind) => kind,
            _ => {
                return Err(HeaderError::Json(JsonError::WrongType {
                    field: "identity.kind",
                    expected: "a string",
                }));
            }
        };
        let raw = reader.take("value")?;
        reader.finish()?;
        let text = match raw {
            Value::String(text) => text,
            _ => {
                return Err(HeaderError::Json(JsonError::WrongType {
                    field: "identity.value",
                    expected: "a string",
                }));
            }
        };
        match kind.as_str() {
            "temporary" => Ok(DocumentIdentity::Temporary(parse_u128(
                "identity.value",
                &text,
            )?)),
            "sha256" => Ok(DocumentIdentity::Sha256(parse_hex(&text)?)),
            other => Err(HeaderError::UnknownIdentityKind(other.to_string())),
        }
    }
}
