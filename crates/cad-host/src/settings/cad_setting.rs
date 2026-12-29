
/// A typed setting value: the wire surface carries one boolean, one string, one
/// non-negative integer (a percentage or a pixel count), one real, or one list
/// of strings (the Support File Search Path folders; whole-list atomic writes).
#[derive(Debug, Clone, PartialEq)]
pub enum CadSettingValue {
    Bool(bool),
    Text(String),
    Number(u32),
    /// A real quantity: the [`CadSettingKey::SnapSpacing`] `SNAPUNIT` spacing in
    /// drawing units. Deliberately a separate shape from [`Self::Number`] so an
    /// integer-only leaf can never receive `90.5` and the spacing can carry
    /// `2.5`; the key table decides which of the two a key accepts.
    Real(f64),
    /// A string list, currently the ordered Support File Search Path folders.
    /// A distinct shape so no scalar-only key can receive an array and the list
    /// key cannot receive a scalar; the key table decides which keys accept it.
    TextList(Vec<String>),
}
