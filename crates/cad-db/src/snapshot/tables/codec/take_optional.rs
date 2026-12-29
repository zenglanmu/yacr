    impl Reader {
        pub(crate) fn new(value: &Value, context: &'static str) -> Result<Self, String> {
            match value { Value::Object(map) => Ok(Reader { map: map.clone(), context }),
                          _ => Err(format!("{context}: expected a JSON object")) }
        }
        pub(crate) fn take(&mut self, field: &str) -> Result<Value, String> {
            self.map.remove(field).ok_or_else(|| format!(
                "{}: required field `{field}` is missing", self.context)) }
        /// An optional field added after the row's first shape: absent and
        /// `null` both decode to `None`; a present value must decode cleanly.
        pub(crate) fn optional<T>(
            &mut self,
            field: &str,
            decode: impl FnOnce(&Value) -> Result<T, String>,
        ) -> Result<Option<T>, String> {
            match self.map.remove(field) {
                None | Some(Value::Null) => Ok(None),
                Some(value) => decode(&value).map(Some),
            }
        }
        pub(crate) fn finish(self) -> Result<(), String> {
            match self.map.keys().next() {
                Some(key) => Err(format!("{}: unknown field `{key}`", self.context)),
                None => Ok(()) }
        }
        pub(crate) fn string(&mut self, field: &str) -> Result<String, String> {
            let v = self.take(field)?; value_of_str(&v, field) }
        pub(crate) fn i16(&mut self, field: &str) -> Result<i16, String> {
            let v = self.take(field)?; value_of_i16(&v, field) }
        fn u32(&mut self, field: &str) -> Result<u32, String> {
            let v = self.take(field)?; value_of_u32(&v, field) }
        pub(crate) fn f64(&mut self, field: &str) -> Result<f64, String> {
            let v = self.take(field)?; value_of_f64(&v, field) }
        pub(crate) fn f32(&mut self, field: &str) -> Result<f32, String> {
            Ok(self.f64(field)? as f32) }
        pub(crate) fn boolean(&mut self, field: &str) -> Result<bool, String> {
            let v = self.take(field)?;
            v.as_bool().ok_or_else(|| format!("{field}: expected a boolean")) }
        pub(crate) fn opt_string(&mut self, field: &str) -> Result<Option<String>, String> {
            match self.take(field)? { Value::Null => Ok(None),
                v => Ok(Some(value_of_str(&v, field)?)) }
        }
        /// An optional text field: absent means "the caller's default", present
        /// means it must be a string.
        pub(crate) fn opt_text(&mut self, field: &str) -> Result<Option<String>, String> {
            match self.map.remove(field) { None => Ok(None),
                Some(v) => Ok(Some(value_of_str(&v, field)?)) }
        }
        /// An optional `f64` field with the same absent-means-default rule.
        pub(crate) fn opt_num(&mut self, field: &str) -> Result<Option<f64>, String> {
            match self.map.remove(field) { None => Ok(None),
                Some(v) => Ok(Some(value_of_f64(&v, field)?)) }
        }
        /// An optional `i16` field with the same absent-means-default rule.
        pub(crate) fn opt_int(&mut self, field: &str) -> Result<Option<i16>, String> {
            match self.map.remove(field) { None => Ok(None),
                Some(v) => Ok(Some(value_of_i16(&v, field)?)) }
        }
        /// An optional boolean field with the same absent-means-default rule.
        pub(crate) fn opt_flag(&mut self, field: &str) -> Result<Option<bool>, String> {
            match self.map.remove(field) { None => Ok(None),
                Some(Value::Bool(flag)) => Ok(Some(flag)),
                Some(_) => Err(format!("{field}: expected a boolean")) }
        }
        fn opt_u64(&mut self, field: &str) -> Result<Option<u64>, String> {
            match self.take(field)? { Value::Null => Ok(None),
                v => Ok(Some(value_of_uint(&v, field)?)) }
        }
        pub(crate) fn opt_point3(&mut self, field: &str) -> Result<Option<Point3>, String> {
            match self.take(field)? { Value::Null => Ok(None),
                value => decode_point3(&value).map(Some)
                    .map_err(|error| format!("{field}: {error}")) }
        }
        pub(crate) fn id<T: PersistentIdOf>(&mut self, field: &str) -> Result<T, String> {
            let v = self.take(field)?; value_of_id(&v, field) }
        fn opt_id<T: PersistentIdOf>(&mut self, field: &str) -> Result<Option<T>, String> {
            match self.take(field)? { Value::Null => Ok(None),
                v => Ok(Some(value_of_id(&v, field)?)) } }
        pub(crate) fn strings(&mut self, field: &str) -> Result<Vec<String>, String> {
            self.array(field, |value| value_of_str(value, field)) }
        fn array<T>(&mut self, field: &str,
                    each: impl Fn(&Value) -> Result<T, String>) -> Result<Vec<T>, String> {
            let value = self.take(field)?;
            let items = value.as_array()
                .ok_or_else(|| format!("{field}: expected an array"))?;
            items.iter().map(each).collect()
        }
    }
    pub(crate) fn value_of_str(value: &Value, field: &str) -> Result<String, String> {
        value.as_str().map(str::to_string)
            .ok_or_else(|| format!("{field}: expected a string"))
    }
    pub(crate) fn value_of_i16(value: &Value, field: &str) -> Result<i16, String> {
        let raw = value.as_i64().ok_or_else(|| format!("{field}: expected an integer"))?;
        i16::try_from(raw).map_err(|_| format!("{field}: {raw} is out of range"))
    }
    pub(crate) fn value_of_i32(value: &Value, field: &str) -> Result<i32, String> {
        let raw = value.as_i64().ok_or_else(|| format!("{field}: expected an integer"))?;
        i32::try_from(raw).map_err(|_| format!("{field}: {raw} is out of range"))
    }
    pub(crate) fn value_of_u32(value: &Value, field: &str) -> Result<u32, String> {
        value_of_uint(value, field) }
    /// Any unsigned scalar small enough for its target type.
    pub(crate) fn value_of_uint<T: TryFrom<u64>>(value: &Value, field: &str) -> Result<T, String> {
        let raw = value.as_u64()
            .ok_or_else(|| format!("{field}: expected an unsigned integer"))?;
        T::try_from(raw).map_err(|_| format!("{field}: {raw} is out of range"))
    }
    pub(crate) fn value_of_f64(value: &Value, field: &str) -> Result<f64, String> {
        decode_f64(value).map_err(|error| format!("{field}: {error}"))
    }
    /// Decode a persistent id and check it belongs to `T`'s family. A bare
    /// sequence cannot be built by [`PersistentId::from_raw`], and a kind
    /// mismatch would alias another table's row.
    pub(crate) fn value_of_id<T: PersistentIdOf>(value: &Value, field: &str) -> Result<T, String> {
        let raw = value.as_i64()
            .ok_or_else(|| format!("{field}: expected a persistent id (a JSON integer)"))?;
        let id = PersistentId::from_raw(raw)
            .ok_or_else(|| format!("{field}: {raw} is not a persistent id"))?;
        if id.kind() != T::KIND {
            return Err(format!("{field}: id {raw} is a {:?} id, expected a {:?} id",
                               id.kind(), T::KIND));
        }
        Ok(T::from_seq(id.seq()))
    }
