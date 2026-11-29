//! The numeric codec shared by every ymodel JSON entry (ADR-0037 D9).
//!
//! The format rule this module enforces: **JSON has no NaN and no infinity**,
//! and a document must never turn a stored non-finite value into a different
//! number. So:
//!
//! * every finite `f64` is written as a JSON number, using the shortest
//!   representation that parses back to the same bits;
//! * `NaN`, `+inf` and `-inf` are written as the documented escape
//!   `{"$f64": "nan"}`, `{"$f64": "inf"}`, `{"$f64": "-inf"}`;
//! * reading accepts a JSON number or exactly that escape. Any other object,
//!   any other key and any other escape string is an explicit error — there is
//!   no default value and no silent `0.0`. This is what lets a legacy row (see
//!   `RestoreStored` in `cad-db`) keep its stored `NaN` verbatim instead of
//!   failing to save, while an unknown escape still refuses the document.
//!
//! # Canonical key order
//!
//! `serde_json` is built here **without** the `preserve_order` feature, so its
//! `Map` serializes keys in whatever order the map holds them, which is **not**
//! part of this format: JSON objects are unordered and every reader here matches
//! by name. Do not write a test that pins key order, and do not assume sorted
//! output — see the note below on why it is build-dependent.
//!
//! Historically this module claimed `Map` was a `BTreeMap` and therefore sorted.
//! format's canonical key order: two writers given the same fields produce the
//! same bytes, and a re-encoding of a decoded payload is byte-stable. Do not
//! enable `preserve_order`; it would make the file's bytes depend on insertion
//! order and break that fixed point.
//!
//! # Why not strings everywhere
//!
//! ADR-0037 D5 keeps every identifier ≤ 2^53 so JSON numbers stay exact in
//! `f64`-based tooling (`jq`, browser `JSON.parse`). The same reasoning applies
//! to ordinary geometry scalars; only values that genuinely exceed 2^53 (a
//! `u128` identity) are written as decimal strings by their owning codec.

#![allow(unused_imports, unused_macros)]
use std::fmt;

use serde_json::{Map, Number, Value};

use crate::Point3;

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trip_bits(value: f64) {
        let encoded = encode_f64(value);
        let text = serde_json::to_string(&encoded).expect("serialize");
        let parsed: Value = serde_json::from_str(&text).expect("parse");
        let decoded = decode_f64(&parsed).expect("decode");
        assert_eq!(
            decoded.to_bits(),
            value.to_bits(),
            "{value:?} -> {text} -> {decoded:?}"
        );
    }

    #[test]
    fn finite_values_are_bit_exact_through_a_json_string() {
        for value in [
            0.0,
            -0.0,
            0.1,
            1.0 / 3.0,
            f64::MAX,
            f64::MIN,
            f64::MIN_POSITIVE,
            5e-324,
            1e308,
            -1e-308,
            2.2250738585072014e-308,
        ] {
            round_trip_bits(value);
        }
        assert_eq!((-0.0f64).to_bits(), 0x8000_0000_0000_0000);
    }

    #[test]
    fn non_finite_values_use_the_documented_escape() {
        for (value, tag) in [
            (f64::NAN, "nan"),
            (f64::INFINITY, "inf"),
            (f64::NEG_INFINITY, "-inf"),
        ] {
            let encoded = encode_f64(value);
            assert_eq!(
                encoded,
                serde_json::json!({ "$f64": tag }),
                "{value:?} must use the {tag} escape"
            );
            let text = serde_json::to_string(&encoded).expect("serialize");
            let parsed: Value = serde_json::from_str(&text).expect("parse");
            let decoded = decode_f64(&parsed).expect("decode");
            if value.is_nan() {
                assert!(decoded.is_nan());
            } else {
                assert_eq!(decoded, value);
            }
        }
    }

    #[test]
    fn unknown_escapes_are_refused_not_defaulted() {
        let error = decode_f64(&serde_json::json!({ "$f64": "snan" })).expect_err("unknown escape");
        assert_eq!(error, JsonError::UnknownEscape("snan".to_string()));
        let error = decode_f64(&serde_json::json!({ "$f64": 1 })).expect_err("not a string");
        assert_eq!(error, JsonError::EscapeNotAString);
        // A different key is not a number escape.
        let error = decode_f64(&serde_json::json!({ "$float": "nan" })).expect_err("wrong key");
        assert!(matches!(error, JsonError::UnknownEscapeKey(_)), "{error:?}");
        // Two keys.
        let error =
            decode_f64(&serde_json::json!({ "$f64": "nan", "x": 1 })).expect_err("two keys");
        assert!(matches!(error, JsonError::UnknownEscapeKey(_)), "{error:?}");
        // A string is not a number either.
        assert_eq!(
            decode_f64(&Value::String("1.5".into())).expect_err("string"),
            JsonError::NotANumber
        );
    }

    #[test]
    fn points_round_trip_and_reject_extra_keys() {
        let point = Point3 {
            x: 1.5,
            y: f64::INFINITY,
            z: -0.0,
        };
        let text = serde_json::to_string(&encode_point3(point)).expect("serialize");
        assert!(text.contains("\"$f64\":\"inf\""), "{text}");
        // Key order follows the map's backing store, which is build-dependent; the
        // format does not depend on it (see the module docs).
        assert!(text.starts_with("{\"x\":"), "{text}");
        let parsed: Value = serde_json::from_str(&text).expect("parse");
        let decoded = decode_point3(&parsed).expect("decode");
        assert_eq!(decoded.x, point.x);
        assert!(decoded.y.is_infinite());
        assert_eq!(decoded.z.to_bits(), point.z.to_bits());

        let error = decode_point3(&serde_json::json!({ "x": 0.0, "y": 0.0, "z": 0.0, "w": 1.0 }))
            .expect_err("extra key");
        assert_eq!(
            error,
            JsonError::UnknownField {
                field: "point3",
                found: "w".to_string()
            }
        );
        let error = decode_point3(&serde_json::json!({ "x": 0.0, "y": 0.0 })).expect_err("missing");
        assert_eq!(error, JsonError::MissingField { field: "point3.z" });
    }

    #[test]
    fn optional_scalars_and_pairs_round_trip() {
        assert!(encode_opt_f64(None).is_null());
        assert_eq!(decode_opt_f64(&Value::Null).expect("null"), None);
        let value = decode_opt_f64(&encode_opt_f64(Some(f64::NAN))).expect("nan");
        assert!(value.expect("some").is_nan());

        assert!(encode_opt_point3(None).is_null());
        assert_eq!(decode_opt_point3(&Value::Null).expect("null"), None);

        let pair = [f64::MIN_POSITIVE, -1.5];
        let encoded = encode_f64x2(pair);
        let text = serde_json::to_string(&encoded).expect("serialize");
        let parsed: Value = serde_json::from_str(&text).expect("parse");
        assert_eq!(decode_f64x2(&parsed).expect("decode"), pair);
        assert!(decode_f64x2(&serde_json::json!([1.0, 2.0, 3.0])).is_err());
    }
}
mod json_error;
pub use json_error::{
    decode_f64, decode_f64x2, decode_opt_f64, decode_opt_point3, decode_point3, encode_f64,
    encode_f64x2, encode_opt_f64, encode_opt_point3, encode_point3, JsonError,
};
pub(crate) use json_error::{finish_map, joined_keys, take, ObjectReader};
