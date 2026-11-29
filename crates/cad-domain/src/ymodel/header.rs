//! The `document.json` entry: units, document identity, resource keys and the
//! persisted identifier high-water marks (ADR-0037 D5, D9, D10).
//!
//! The format rules this module enforces:
//!
//! 1. **The identifier counters are the allocator.** They are the next sequence
//!    number of every per-document family, persisted and restored verbatim.
//!    They are never rebuilt from `max(id) + 1`: deleting the largest id and
//!    reopening would hand that id to a new object, which the "never reuse"
//!    rule forbids. A counter is therefore `1 ..= MAX_SEQ + 1`, and
//!    [`DocumentHeader::mint`] fails at the ceiling instead of wrapping.
//! 2. **Counters are JSON numbers.** [`MAX_SEQ`] is 2^45 - 1 and the ceiling
//!    `MAX_SEQ + 1` is 2^45, far below 2^53, so a counter is exactly
//!    representable by every `f64`-backed JSON reader (`jq`, browser
//!    `JSON.parse`) — ADR-0037 D5's reason for keeping identifiers under 2^53.
//! 3. **A `u128` identity is a decimal string.** `DocumentIdentity::Temporary`
//!    and `DatabaseId` have no such bound, so they cross the format as decimal
//!    strings rather than as numbers a reader could round.
//! 4. **Units are named tokens**, never numbers: `"drawing"`, `"mm"`, `"m"`,
//!    `"in"`, `"ft"`. An unknown token refuses the document; there is no
//!    "assume millimetres" fallback (that assumption is the bug ADR-0037 D9
//!    pins as B31).
//!
//! # `DocumentIdentity`
//!
//! The type itself already lives at [`crate::DocumentIdentity`] and is the one
//! `cad_app::Document` holds. This module **re-exports** it instead of defining
//! a second copy: two `DocumentIdentity` types that can diverge would be a
//! format bug waiting to happen. What this module adds is the JSON codec; a
//! later slice that moves `cad_app::Document` onto `DocumentHeader` re-exports
//! the same type from here.

#![allow(unused_imports, unused_macros)]
use std::fmt;

use serde_json::{Map, Number, Value};

use crate::ymodel::id::{IdKind, MAX_SEQ};
use crate::ymodel::json::{JsonError, ObjectReader};
use crate::{ApplicationDomain, DatabaseId, Unit, UnitContext};

pub use crate::DocumentIdentity;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ymodel::id::MAX_SEQ;

    fn drawing_units() -> UnitContext {
        UnitContext::drawing_units()
    }

    fn header() -> DocumentHeader {
        DocumentHeader {
            database: DatabaseId(1),
            units: UnitContext {
                source: Unit::Millimeter,
                display: Unit::Meter,
                display_per_source: Some(0.001),
                decimal_places: 4,
            },
            identity: DocumentIdentity::Temporary(u128::MAX),
            resource_keys: Vec::new(),
            embed_resources: false,
            application_domain: None,
            next: IdCounters::default(),
            variables: Value::Object(Map::new()),
        }
    }

    fn round_trip(header: &DocumentHeader) -> DocumentHeader {
        let text = serde_json::to_string(&header.to_json_value()).expect("serialize");
        let parsed: Value = serde_json::from_str(&text).expect("parse");
        DocumentHeader::from_json_value(&parsed).expect("decode")
    }

    #[test]
    fn header_variables_round_trip_verbatim() {
        // The values are owned by `cad-db`; this crate only guarantees the shape
        // is an object and that it survives unchanged, nested values included.
        let mut header = header();
        header.variables = serde_json::json!({
            "linetype_scale": 2.5,
            "point_display_mode": 3,
            "insertion_base": null,
            "limits": { "min": [0.0, 0.0], "max": [420.0, 297.0] },
            "code_page": "ANSI_936"
        });
        assert_eq!(round_trip(&header), header);

        // A non-object is refused: a reader must not have to guess the shape.
        let mut value = header.to_json_value();
        value["variables"] = serde_json::json!([1, 2, 3]);
        let error = DocumentHeader::from_json_value(&value).expect_err("array variables");
        assert!(
            matches!(
                error,
                HeaderError::InvalidField {
                    field: "variables",
                    ..
                }
            ),
            "{error:?}"
        );
    }

    #[test]
    fn header_round_trips_with_drawing_units_and_no_conversion() {
        let header = DocumentHeader {
            database: DatabaseId(7),
            units: drawing_units(),
            identity: DocumentIdentity::Temporary(1),
            resource_keys: Vec::new(),
            embed_resources: false,
            application_domain: None,
            next: IdCounters::default(),
            variables: Value::Object(Map::new()),
        };
        assert_eq!(round_trip(&header), header);
        assert_eq!(header.units.display_per_source, None);

        // The default context is what "unknown units stay drawing units" means.
        let decoded = round_trip(&DocumentHeader {
            units: UnitContext::default(),
            ..header
        });
        assert_eq!(decoded.units.source, Unit::DrawingUnits);
        assert_eq!(decoded.units.display, Unit::DrawingUnits);
        assert_eq!(decoded.units.display_per_source, None);
    }

    #[test]
    fn header_round_trips_both_identity_kinds_and_a_populated_resource_list() {
        let mut header = header();
        header.resource_keys = vec!["arial.ttf".to_string(), "logo.png".to_string()];
        assert_eq!(round_trip(&header), header);

        let sha = DocumentIdentity::Sha256([0xab; 32]);
        let mut hashed = header.clone();
        hashed.identity = sha.clone();
        assert_eq!(round_trip(&hashed), hashed);
        // 64 lowercase hex characters, not 32 bytes as an array of numbers.
        let encoded = sha.to_json_value();
        let value = encoded
            .get("value")
            .and_then(Value::as_str)
            .expect("string");
        assert_eq!(value.len(), 64);
        assert_eq!(value, "ab".repeat(32));

        // A temporary identity above 2^53 crosses as a decimal string.
        let encoded = DocumentIdentity::Temporary(u128::MAX).to_json_value();
        assert_eq!(
            encoded.get("value").and_then(Value::as_str),
            Some("340282366920938463463374607431768211455")
        );
    }

    #[test]
    fn embed_resources_round_trips_and_defaults_to_false_when_absent() {
        let mut embedded = header();
        embedded.embed_resources = true;
        assert_eq!(round_trip(&embedded), embedded);
        assert_eq!(
            embedded.to_json_value()["embed_resources"],
            Value::Bool(true)
        );
        // `false` is not written at all: a minor ≤ 4 document and a
        // pack-nothing document must have the same bytes (D3).
        let plain = header();
        assert!(!plain.embed_resources);
        let value = plain.to_json_value();
        assert!(
            value.get("embed_resources").is_none(),
            "the default must not be written: {value}"
        );
        assert_eq!(round_trip(&plain), plain);

        // A minor ≤ 4 header has no key at all: that decodes to `false`.
        let mut value = embedded.to_json_value();
        value
            .as_object_mut()
            .expect("object")
            .remove("embed_resources");
        let decoded = DocumentHeader::from_json_value(&value).expect("minor-4 header");
        assert!(!decoded.embed_resources);

        // A present non-boolean is refused, never coerced.
        for bad in [Value::String("true".into()), Value::from(1)] {
            let mut value = embedded.to_json_value();
            value["embed_resources"] = bad;
            let error = DocumentHeader::from_json_value(&value).expect_err("wrong type");
            assert!(
                matches!(
                    error,
                    HeaderError::InvalidField {
                        field: "embed_resources",
                        ..
                    }
                ),
                "{error:?}"
            );
        }
    }

    #[test]
    fn units_use_tokens_and_refuse_unknown_ones() {
        for (unit, token) in [
            (Unit::DrawingUnits, "drawing"),
            (Unit::Millimeter, "mm"),
            (Unit::Centimeter, "cm"),
            (Unit::Meter, "m"),
            (Unit::Inch, "in"),
            (Unit::Foot, "ft"),
        ] {
            assert_eq!(unit_token(&unit), token);
            assert_eq!(unit_from_token(token).expect("known"), unit);
        }
        let context = UnitContext {
            source: Unit::Foot,
            display: Unit::Inch,
            display_per_source: Some(12.0),
            decimal_places: 2,
        };
        assert_eq!(
            context.to_json_value()["source"],
            Value::String("ft".into())
        );
        let error = UnitContext::from_json_value(&serde_json::json!({
            "source": "cubits",
            "display": "mm",
            "display_per_source": null,
            "decimal_places": 3
        }))
        .expect_err("unknown unit");
        assert_eq!(error, HeaderError::UnknownUnit("cubits".to_string()));
    }

    #[test]
    fn counters_round_trip_at_both_ends_of_the_range() {
        let low = IdCounters::default();
        assert_eq!(IdCounters::from_json_value(&low.to_json_value()), Ok(low));

        let high = IdCounters {
            entity: COUNTER_CEILING,
            block: COUNTER_CEILING,
            layer: MAX_SEQ,
            layout: 1,
            style: 1000,
            dim_style: 2,
            mleader_style: 3,
            linetype: 4,
            scale: 5,
        };
        assert_eq!(IdCounters::from_json_value(&high.to_json_value()), Ok(high));
        assert!(high.validate().is_ok());

        // Numbers, not strings: the ceiling is 2^45, exact in f64.
        let encoded = high.to_json_value();
        assert!(encoded["entity"].is_u64());
        assert_eq!(encoded["entity"].as_u64(), Some(COUNTER_CEILING as u64));
    }

    #[test]
    fn validate_refuses_zero_and_above_the_ceiling() {
        let mut counters = IdCounters {
            entity: 0,
            ..IdCounters::default()
        };
        assert_eq!(
            counters.validate(),
            Err(HeaderError::CounterOutOfRange {
                counter: "entity",
                value: 0
            })
        );
        counters.entity = COUNTER_CEILING + 1;
        assert_eq!(
            counters.validate(),
            Err(HeaderError::CounterOutOfRange {
                counter: "entity",
                value: COUNTER_CEILING + 1
            })
        );
        // The decoder refuses the same value instead of storing it.
        let value = IdCounters {
            layer: COUNTER_CEILING + 1,
            ..IdCounters::default()
        };
        assert!(IdCounters::from_json_value(&value.to_json_value()).is_err());
        // A header whose next counters are malformed is refused on read.
        let mut header = self::header();
        header.next.scale = 0;
        let text = serde_json::to_string(&header.to_json_value()).expect("serialize");
        let parsed: Value = serde_json::from_str(&text).expect("parse");
        assert!(DocumentHeader::from_json_value(&parsed).is_err());
    }

    #[test]
    fn mint_returns_the_counter_then_advances_and_fails_at_the_ceiling() {
        let mut header = self::header();
        assert_eq!(header.next_id(IdKind::Entity), Some(1));
        assert_eq!(header.mint(IdKind::Entity), Ok(1));
        assert_eq!(header.next_id(IdKind::Entity), Some(2));
        assert_eq!(header.mint(IdKind::Entity), Ok(2));
        assert_eq!(header.next.entity, 3);

        header.next.entity = MAX_SEQ;
        assert_eq!(header.mint(IdKind::Entity), Ok(MAX_SEQ));
        assert_eq!(header.next.entity, COUNTER_CEILING);
        assert_eq!(
            header.mint(IdKind::Entity),
            Err(HeaderError::CannotMint {
                kind: IdKind::Entity,
                counter: COUNTER_CEILING
            })
        );
        // A failed mint does not move the counter or wrap it.
        assert_eq!(header.next.entity, COUNTER_CEILING);

        // A derived family has no counter, so it cannot be minted.
        assert_eq!(header.next_id(IdKind::ModelSpace), None);
        assert_eq!(
            header.mint(IdKind::ModelSpace),
            Err(HeaderError::NotAllocated(IdKind::ModelSpace))
        );
    }

    #[test]
    fn identity_and_header_refuse_malformed_values() {
        let error = DocumentIdentity::from_json_value(&serde_json::json!({
            "kind": "sha256",
            "value": "AB".repeat(32)
        }))
        .expect_err("uppercase hex");
        assert!(matches!(error, HeaderError::BadSha256(_)), "{error:?}");

        let error = DocumentIdentity::from_json_value(&serde_json::json!({
            "kind": "sha256",
            "value": "ab"
        }))
        .expect_err("short hex");
        assert!(matches!(error, HeaderError::BadSha256(_)), "{error:?}");

        let error = DocumentIdentity::from_json_value(&serde_json::json!({
            "kind": "uuid",
            "value": "1"
        }))
        .expect_err("unknown kind");
        assert_eq!(error, HeaderError::UnknownIdentityKind("uuid".into()));

        // An unknown field is refused: the writer could not preserve it.
        let value = serde_json::json!({
            "database": "1",
            "units": {
                "source": "mm",
                "display": "mm",
                "display_per_source": null,
                "decimal_places": 3
            },
            "identity": { "kind": "temporary", "value": "1" },
            "resource_keys": [],
            "next": IdCounters::default().to_json_value(),
            "variables": {},
            "future_field": true
        });
        let error = DocumentHeader::from_json_value(&value).expect_err("unknown field");
        assert!(
            matches!(error, HeaderError::Json(JsonError::UnknownField { .. })),
            "{error:?}"
        );
    }
}
mod counter_ceiling;
mod unit_token;
pub use counter_ceiling::{DocumentHeader, IdCounters, COUNTER_CEILING};
pub(crate) use unit_token::{
    counter_value, database_from_value, hex_lower, parse_hex, parse_u128, strings_from_value,
    unit_from_value, unit_to_value,
};
pub use unit_token::{unit_from_token, unit_token, HeaderError};
