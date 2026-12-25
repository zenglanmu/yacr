#![allow(unused_imports, unused_macros)]
use super::*;

impl Reader {
    pub(crate) fn new(value: &Value, context: impl Into<String>) -> Result<Reader, SnapshotError> {
        let context = context.into();
        match value {
            Value::Object(map) => Ok(Reader {
                map: map.clone(),
                context,
            }),
            _ => Err(SnapshotError::invalid(format!(
                "{context}: expected a JSON object"
            ))),
        }
    }

    /// The path this reader names its refusals after.
    pub(crate) fn context(&self) -> &str {
        &self.context
    }

    pub(crate) fn error(&self, detail: impl std::fmt::Display) -> SnapshotError {
        SnapshotError::invalid(format!("{}: {detail}", self.context))
    }

    fn unknown_kind(&self, found: &str, expected: &str) -> SnapshotError {
        self.error(format!("unknown kind {found:?} (expected {expected})"))
    }

    /// The `class` discriminator, without consuming it.
    pub(crate) fn class(&self) -> Result<&str, SnapshotError> {
        match self.map.get("class") {
            Some(Value::String(class)) => Ok(class),
            Some(_) => Err(self.error("class: expected a string")),
            None => Err(self.error("missing required field \"class\"")),
        }
    }

    /// Take a field that must be present.
    pub(crate) fn take(&mut self, field: &'static str) -> Result<Value, SnapshotError> {
        let value = self.map.remove(field);
        value.ok_or_else(|| self.error(format!("missing required field {field:?}")))
    }

    /// Take a field that may be absent: `None` means the key was not there.
    ///
    /// This is the only optional read in an element payload (ADR-0042 D2's
    /// `bim` block). It does **not** treat `null` as absent — a caller that
    /// accepts null checks the value itself — so an existing key is always
    /// returned and the caller decides whether its shape is acceptable.
    pub(crate) fn opt_take(&mut self, field: &'static str) -> Option<Value> {
        self.map.remove(field)
    }

    pub(crate) fn finish(self) -> Result<(), SnapshotError> {
        // `Map` is a `BTreeMap`, so this is the first key in sorted order.
        match self.map.keys().next() {
            Some(key) => Err(SnapshotError::invalid(format!(
                "{}: unknown field {key:?}",
                self.context
            ))),
            None => Ok(()),
        }
    }

    pub(crate) fn string(&mut self, field: &'static str) -> Result<String, SnapshotError> {
        match self.take(field)? {
            Value::String(text) => Ok(text),
            _ => Err(self.error(format!("{field}: expected a string"))),
        }
    }

    pub(crate) fn opt_string(
        &mut self,
        field: &'static str,
    ) -> Result<Option<String>, SnapshotError> {
        match self.take(field)? {
            Value::Null => Ok(None),
            Value::String(text) => Ok(Some(text)),
            _ => Err(self.error(format!("{field}: expected a string or null"))),
        }
    }

    pub(crate) fn bool(&mut self, field: &'static str) -> Result<bool, SnapshotError> {
        match self.take(field)? {
            Value::Bool(value) => Ok(value),
            _ => Err(self.error(format!("{field}: expected a boolean"))),
        }
    }

    /// A JSON integer (`i64`, the range the format's property values use).
    pub(crate) fn integer(&mut self, field: &'static str) -> Result<i64, SnapshotError> {
        match self.take(field)? {
            Value::Number(value) => value
                .as_i64()
                .ok_or_else(|| self.error(format!("{field}: expected a JSON integer"))),
            _ => Err(self.error(format!("{field}: expected a JSON integer"))),
        }
    }

    pub(crate) fn f64(&mut self, field: &'static str) -> Result<f64, SnapshotError> {
        let value = self.take(field)?;
        json::decode_f64(&value).map_err(|error| self.error(format!("{field}: {error}")))
    }

    pub(crate) fn opt_f64(&mut self, field: &'static str) -> Result<Option<f64>, SnapshotError> {
        let value = self.take(field)?;
        json::decode_opt_f64(&value).map_err(|error| self.error(format!("{field}: {error}")))
    }

    /// An `f32` written by the encoder, which stores the exact `f64` widening.
    /// A value that no `f32` could have produced is refused.
    pub(crate) fn f32(&mut self, field: &'static str) -> Result<f32, SnapshotError> {
        let value = self.f64(field)?;
        if value.is_finite() {
            let narrowed = value as f32;
            if (narrowed as f64).to_bits() == value.to_bits() {
                return Ok(narrowed);
            }
            return Err(self.error(format!("{field}: not exactly representable as an f32")));
        }
        Ok(value as f32)
    }

    pub(crate) fn point3(&mut self, field: &'static str) -> Result<Point3, SnapshotError> {
        let value = self.take(field)?;
        json::decode_point3(&value).map_err(|error| self.error(format!("{field}: {error}")))
    }

    pub(crate) fn array(&mut self, field: &'static str) -> Result<Vec<Value>, SnapshotError> {
        match self.take(field)? {
            Value::Array(items) => Ok(items),
            _ => Err(self.error(format!("{field}: expected an array"))),
        }
    }

    fn u8_triple(&mut self, field: &'static str) -> Result<[u8; 3], SnapshotError> {
        let items = self.array(field)?;
        if items.len() != 3 {
            return Err(self.error(format!("{field}: expected an array of three bytes")));
        }
        let mut bytes = [0u8; 3];
        for (slot, item) in bytes.iter_mut().zip(&items) {
            let byte = item
                .as_u64()
                .and_then(|raw| u8::try_from(raw).ok())
                .ok_or_else(|| self.error(format!("{field}: expected a byte (0..=255)")))?;
            *slot = byte;
        }
        Ok(bytes)
    }

    fn f64_array(&mut self, field: &'static str) -> Result<Vec<f64>, SnapshotError> {
        self.array(field)?
            .iter()
            .map(|item| {
                json::decode_f64(item).map_err(|error| self.error(format!("{field}: {error}")))
            })
            .collect()
    }

    fn f64x2_array(&mut self, field: &'static str) -> Result<Vec<[f64; 2]>, SnapshotError> {
        self.array(field)?
            .iter()
            .map(|item| {
                json::decode_f64x2(item).map_err(|error| self.error(format!("{field}: {error}")))
            })
            .collect()
    }

    /// A required persistent identifier of the given family.
    ///
    /// The JSON number is decoded as a composite and its kind is checked, so an
    /// `EntityId` written into `layer` is an error instead of a silent `LayerId`.
    pub(crate) fn id(&mut self, field: &'static str, kind: IdKind) -> Result<u128, SnapshotError> {
        let value = self.take(field)?;
        let raw = value
            .as_i64()
            .ok_or_else(|| self.error(format!("{field}: expected a JSON integer identifier")))?;
        let id = PersistentId::from_raw(raw).ok_or_else(|| {
            self.error(format!(
                "{field}: {raw} is not a persistent identifier this format knows"
            ))
        })?;
        if id.kind() != kind {
            return Err(self.error(format!(
                "{field}: identifier {raw} is a {:?}, not a {kind:?}",
                id.kind()
            )));
        }
        Ok(id.seq())
    }

    pub(crate) fn take_space(&mut self, field: &'static str) -> Result<SpaceId, SnapshotError> {
        let value = self.take(field)?;
        let mut reader = Reader::new(&value, format!("{}.{field}", self.context))?;
        let kind = reader.string("kind")?;
        let space = match kind.as_str() {
            "model" => SpaceId::Model,
            "paper" => SpaceId::Paper(LayoutId::from_seq(reader.id("id", IdKind::Layout)?)),
            "block" => SpaceId::Block(BlockId::from_seq(reader.id("id", IdKind::Block)?)),
            _ => return Err(reader.unknown_kind(&kind, "model, paper or block")),
        };
        // `finish` is what refuses an `id` on a model space: it is a leftover.
        reader.finish()?;
        Ok(space)
    }

    pub(crate) fn take_render_attributes(
        &mut self,
        field: &'static str,
    ) -> Result<Option<EntityRenderAttributes>, SnapshotError> {
        let value = self.take(field)?;
        if value.is_null() {
            return Ok(None);
        }
        let mut reader = Reader::new(&value, format!("{}.{field}", self.context))?;
        let attributes = EntityRenderAttributes {
            transparency: reader.take_transparency("transparency")?,
            color: reader.take_color("color")?,
            lineweight: reader.take_lineweight("lineweight")?,
            linetype: reader.take_linetype("linetype")?,
            linetype_scale: reader.f64("linetype_scale")?,
            geometry_source: reader.take_geometry_source("geometry_source")?,
            annotative: reader.take_annotative("annotative")?,
            clip: reader.take_clip("clip")?,
            soften: match reader.opt_take("soften") {
                Some(value) => Some(
                    json::decode_f64(&value)
                        .map_err(|error| reader.error(format!("soften: {error}")))?,
                ),
                None => None,
            },
            construction: match reader.opt_take("construction") {
                Some(Value::Bool(value)) => value,
                Some(_) => return Err(reader.error("construction: expected a boolean")),
                None => false,
            },
        };
        if let Some(angle) = attributes.soften {
            if !angle.is_finite() || !(0.0..=180.0).contains(&angle) {
                return Err(reader.error(format!(
                    "soften: {angle} is outside the accepted 0..=180 degree range"
                )));
            }
        }
        reader.finish()?;
        Ok(Some(attributes))
    }

    fn take_transparency(
        &mut self,
        field: &'static str,
    ) -> Result<EntityTransparency, SnapshotError> {
        let value = self.take(field)?;
        variant_object(value, format!("{}.{field}", self.context), |reader| {
            let kind = reader.string("kind")?;
            match kind.as_str() {
                "explicit" => Ok(EntityTransparency::Explicit(reader.f32("value")?)),
                "byblock" => Ok(EntityTransparency::ByBlock),
                "bylayer" => Ok(EntityTransparency::ByLayer),
                _ => Err(reader.unknown_kind(&kind, "explicit, byblock or bylayer")),
            }
        })
    }

    fn take_color(&mut self, field: &'static str) -> Result<EntityColor, SnapshotError> {
        let value = self.take(field)?;
        variant_object(value, format!("{}.{field}", self.context), |reader| {
            let kind = reader.string("kind")?;
            match kind.as_str() {
                "explicit" => Ok(EntityColor::Explicit(reader.u8_triple("value")?)),
                "byblock" => Ok(EntityColor::ByBlock),
                "bylayer" => Ok(EntityColor::ByLayer),
                _ => Err(reader.unknown_kind(&kind, "explicit, byblock or bylayer")),
            }
        })
    }

    fn take_lineweight(&mut self, field: &'static str) -> Result<EntityLineWeight, SnapshotError> {
        let value = self.take(field)?;
        variant_object(value, format!("{}.{field}", self.context), |reader| {
            let kind = reader.string("kind")?;
            match kind.as_str() {
                "explicit" => Ok(EntityLineWeight::Explicit(reader.f32("value")?)),
                "default" => Ok(EntityLineWeight::Default),
                "byblock" => Ok(EntityLineWeight::ByBlock),
                "bylayer" => Ok(EntityLineWeight::ByLayer),
                _ => Err(reader.unknown_kind(&kind, "explicit, default, byblock or bylayer")),
            }
        })
    }

    fn take_linetype(&mut self, field: &'static str) -> Result<EntityLineType, SnapshotError> {
        let value = self.take(field)?;
        variant_object(value, format!("{}.{field}", self.context), |reader| {
            let kind = reader.string("kind")?;
            match kind.as_str() {
                "explicit" => {
                    let name = reader.string("name")?;
                    let pattern_value = reader.take("pattern")?;
                    let pattern = {
                        let mut pattern_reader = reader.child(&pattern_value, "pattern")?;
                        let elements = pattern_reader.f64_array("elements")?;
                        let cycle = pattern_reader.f64("cycle")?;
                        pattern_reader.finish()?;
                        LinetypePattern { elements, cycle }
                    };
                    let scale = reader.f64("scale")?;
                    Ok(EntityLineType::Explicit {
                        name,
                        pattern,
                        scale,
                    })
                }
                "byblock" => Ok(EntityLineType::ByBlock),
                "bylayer" => Ok(EntityLineType::ByLayer),
                _ => Err(reader.unknown_kind(&kind, "explicit, byblock or bylayer")),
            }
        })
    }

    fn take_geometry_source(
        &mut self,
        field: &'static str,
    ) -> Result<GeometrySource, SnapshotError> {
        let value = self.take(field)?;
        variant_object(value, format!("{}.{field}", self.context), |reader| {
            let kind = reader.string("kind")?;
            match kind.as_str() {
                "analytic" => Ok(GeometrySource::Analytic),
                "direct_mesh" => Ok(GeometrySource::DirectMesh),
                "proxy_cache" => Ok(GeometrySource::ProxyCache),
                "kernel_mesh" => Ok(GeometrySource::KernelMesh),
                "user_points" => Ok(GeometrySource::UserPoints),
                _ => Err(reader.unknown_kind(
                    &kind,
                    "analytic, direct_mesh, proxy_cache, kernel_mesh or user_points",
                )),
            }
        })
    }

    fn take_annotative(
        &mut self,
        field: &'static str,
    ) -> Result<AnnotativeAttributes, SnapshotError> {
        let value = self.take(field)?;
        let path = format!("{}.{field}", self.context);
        let mut reader = Reader::new(&value, path.clone())?;
        let annotative = reader.bool("annotative")?;
        let overrides = reader
            .array("overrides")?
            .into_iter()
            .enumerate()
            .map(|(index, value)| {
                decode_annotative_override(value, format!("{path}.overrides[{index}]"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        reader.finish()?;
        Ok(AnnotativeAttributes {
            annotative,
            overrides,
        })
    }

    fn take_clip(&mut self, field: &'static str) -> Result<Option<BlockClip>, SnapshotError> {
        let value = self.take(field)?;
        if value.is_null() {
            return Ok(None);
        }
        let mut reader = Reader::new(&value, format!("{}.{field}", self.context))?;
        let clip = BlockClip {
            vertices: reader.f64x2_array("vertices")?,
            inside: reader.bool("inside")?,
            visible: reader.bool("visible")?,
            front_clip: reader.opt_f64("front_clip")?,
            back_clip: reader.opt_f64("back_clip")?,
        };
        reader.finish()?;
        Ok(Some(clip))
    }

    /// A nested object, with its path joined onto this reader's context.
    pub(crate) fn child(
        &self,
        value: &Value,
        field: &'static str,
    ) -> Result<Reader, SnapshotError> {
        Reader::new(value, format!("{}.{field}", self.context))
    }
}
/// Read one tagged variant object, then refuse leftovers.
pub(crate) fn variant_object<T>(
    value: Value,
    path: String,
    read: impl FnOnce(&mut Reader) -> Result<T, SnapshotError>,
) -> Result<T, SnapshotError> {
    let mut reader = Reader::new(&value, path)?;
    let decoded = read(&mut reader)?;
    reader.finish()?;
    Ok(decoded)
}
