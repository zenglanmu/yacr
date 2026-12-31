/// One Batch A3 extension-line linetype from its `DIMLTEX1`/`DIMLTEX2` handle.
///
/// A null handle is the `ByBlock` default with no diagnostic. A non-null
/// handle that resolves in the LTYPE table stores the linetype's name; a
/// dangling handle stores `ByBlock` and reports it by name instead of silently
/// dropping the reference.
fn imported_ext_linetype(
    style_name: &str,
    handle: acadrust::Handle,
    variable: &str,
    group: &str,
    linetype_name: &dyn Fn(acadrust::Handle) -> Option<String>,
    diagnostics: &mut Vec<(&'static str, String)>,
) -> String {
    if handle.is_null() {
        return "ByBlock".to_string();
    }
    match linetype_name(handle) {
        Some(name)
            if !name.is_empty()
                && name.trim() == name
                && name.chars().count() <= 255
                && !name.chars().any(char::is_control) =>
        {
            name
        }
        Some(name) => {
            diagnostics.push((
                "import.dimstyle_invalid_linetype_name",
                format!(
                    "dimension style '{style_name}': {variable} ({group}) resolves to the \
                     unstorable linetype name {name:?}; 'ByBlock' is stored"
                ),
            ));
            "ByBlock".to_string()
        }
        None => {
            diagnostics.push((
                "import.dimstyle_unknown_linetype_handle",
                format!(
                    "dimension style '{style_name}': {variable} ({group}) handle 0x{:X} does not \
                     resolve in this drawing's linetype table; 'ByBlock' is stored",
                    handle.value()
                ),
            ));
            "ByBlock".to_string()
        }
    }
}

/// Range-check one Batch A2 integer source value: keep it when inside
/// `range`, otherwise store the pinned `default` and report a diagnostic.
#[allow(clippy::too_many_arguments)]
fn a2_ranged_i16(
    style_name: &str,
    value: i16,
    range: std::ops::RangeInclusive<i16>,
    default: i16,
    code: &'static str,
    variable: &str,
    group: &str,
    diagnostics: &mut Vec<(&'static str, String)>,
) -> i16 {
    if range.contains(&value) {
        value
    } else {
        diagnostics.push((
            code,
            format!(
                "dimension style '{style_name}': {variable} {group} is {value}, outside {}..={}; the pinned {default} default is stored",
                range.start(),
                range.end()
            ),
        ));
        default
    }
}

/// A DXF lineweight code as the token the `DIMSTYLE` grammar stores.
///
/// `-3` is `Default`, `-2` `ByBlock`, `-1` `ByLayer`; a non-negative code is
/// hundredths of a millimetre and is printed with the two decimals the canonical
/// millimetre list uses. An unknown negative code falls back to the pinned
/// `ByBlock` default rather than inventing a token.
fn lineweight_token(code: i16) -> String {
    match code {
        -3 => "Default".to_string(),
        -2 => "ByBlock".to_string(),
        -1 => "ByLayer".to_string(),
        value if value >= 0 => format!("{:.2}", f64::from(value) / 100.0),
        _ => "ByBlock".to_string(),
    }
}

impl ImporterBuilder<'_> {
    /// Read the drawing's DIMSTYLE table into the database (ADR 0017 B.1),
    /// carrying the full B.2(a) + B.2(b) variable set. The pinned metric
    /// `Standard` is added by the builder at `finish` when the source carried
    /// none.
    pub(crate) fn read_dim_styles(&mut self) -> CadResult<()> {
        let mut rows = Vec::new();
        let mut all_diagnostics: Vec<(&'static str, String)> = Vec::new();
        for (index, style) in self.acad.dim_styles.iter().enumerate() {
            let id = DimStyleId(index as u128);
            let mut diagnostics: Vec<(&'static str, String)> = Vec::new();
            let row = db_dim_style(style, id, &mut diagnostics, &|handle: acadrust::Handle| {
                self.dimension_linetype_name_for_handle(handle)
            });
            rows.push(row);
            all_diagnostics.extend(diagnostics);
        }
        for row in rows {
            self.builder.insert_dim_style(row)?;
        }
        for (code, message) in all_diagnostics {
            self.diagnostics.push(Diagnostic {
                object: None,
                code: code.into(),
                message,
            });
        }
        Ok(())
    }

    /// The LTYPE table name a `DIMLTEX1`/`DIMLTEX2` handle points at, if any.
    fn dimension_linetype_name_for_handle(&self, handle: acadrust::Handle) -> Option<String> {
        if handle.is_null() {
            return None;
        }
        self.acad
            .line_types
            .iter()
            .find(|linetype| linetype.handle.value() == handle.value())
            .map(|linetype| linetype.name.clone())
    }

    /// Resolve the DIMSTYLE for a dimension, falling back to the pinned metric
    /// `Standard` when the table entry is missing. The text style identity is
    /// resolved here so the domain synthesis never reaches back into the
    /// builder.
    pub(super) fn dim_style_values(
        &self,
        name: &str,
        xdata: Option<&acadrust::xdata::ExtendedData>,
    ) -> DimensionStyleValues {
        // acadrust 0.7.0 applies the entity's DSTYLE extended data
        // (DimStyle::with_overrides) and resolves DIMTXSTY's text style handle;
        // before it, an entity-level override was invisible here.
        let effective = match (self.acad.dim_styles.get(name), xdata) {
            (Some(style), Some(xdata)) => Some(self.acad.dim_style_in_effect(style, xdata)),
            (Some(style), None) => Some(style.clone()),
            (None, _) => None,
        };
        match effective.as_ref() {
            Some(style) => self.resolved_dim_style_values(style),
            None => {
                let entry = cad_db::DimStyle::standard_metric(DimStyleId(0));
                let text_style = self.style_id("Standard");
                let text_font = self.style_font("Standard");
                entry.resolved("Standard".to_string(), text_style, text_font)
            }
        }
    }

    /// A TOLERANCE's DIMSTYLE, or `None` when the drawing has no table entry
    /// of that name. The entity's DSTYLE overrides are applied through
    /// `CadDocument::dim_style_in_effect`, so the frame follows the same
    /// resolved style a dimension or leader uses. Unlike
    /// [`Self::dim_style_values`], a missing row is not replaced by the pinned
    /// metric `Standard`: the tolerance reports the 0.18/0.09 fallback instead
    /// of drawing sizes the drawing never named.
    pub(crate) fn tolerance_dim_style(
        &self,
        name: &str,
        xdata: Option<&acadrust::xdata::ExtendedData>,
    ) -> Option<DimensionStyleValues> {
        let style = self.acad.dim_styles.get(name)?;
        let effective = match xdata {
            Some(xdata) => self.acad.dim_style_in_effect(style, xdata),
            None => style.clone(),
        };
        Some(self.resolved_dim_style_values(&effective))
    }

    /// Resolve a DIMSTYLE row into the entity-level snapshot, naming its text
    /// style from the STYLE table. Shared by the dimension/leader path (which
    /// pins metric `Standard` when the table lacks the row) and
    /// [`Self::tolerance_dim_style`] (which keeps that miss visible).
    fn resolved_dim_style_values(&self, style: &DimStyle) -> DimensionStyleValues {
        let text_style_name = if !style.dimtxsty.is_empty() {
            style.dimtxsty.clone()
        } else {
            self.text_style_name_for_handle(style.dimtxsty_handle)
                .unwrap_or_else(|| "Standard".to_string())
        };
        let text_style = self.style_id(&text_style_name);
        let text_font = self.style_font(&text_style_name);
        let entry = db_dim_style(
            style,
            DimStyleId(0),
            &mut Vec::new(),
            &|_: acadrust::Handle| None,
        );
        entry.resolved(text_style_name, text_style, text_font)
    }

    /// The TEXTSTYLE table name a handle points at, if any.
    pub(crate) fn text_style_name_for_handle(&self, handle: acadrust::Handle) -> Option<String> {
        if handle.is_null() {
            return None;
        }
        self.acad
            .text_styles
            .iter()
            .find(|style| style.handle.value() == handle.value())
            .map(|style| style.name.clone())
    }

    /// The text-style name a dimension style points at.
    ///
    /// The DXF reader fills `dimtxsty_handle` (group 340) but may leave the name
    /// at its default; resolve the handle against the TEXTSTYLE table so the
    /// measurement text uses the right font instead of the Standard SHX style.
    pub(crate) fn dim_text_style(&self, name: &str) -> String {
        let Some(style) = self.acad.dim_styles.get(name) else {
            return "Standard".to_string();
        };
        if let Some(resolved) = self.text_style_name_for_handle(style.dimtxsty_handle) {
            return resolved;
        }
        if !style.dimtxsty.is_empty() {
            return style.dimtxsty.clone();
        }
        "Standard".to_string()
    }
}
