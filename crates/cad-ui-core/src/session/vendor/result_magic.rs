#![allow(unused_imports, unused_macros)]
use super::*;

/// Result frame magic (`"YANR"`, little-endian).
pub const RESULT_MAGIC: u32 = 0x5941_4e52;
/// Upper bound of entity groups in one result frame.
pub const MAX_ENTITY_GROUPS: usize = 200_000;
/// Upper bound of primitives in one result frame.
pub const MAX_PRIMITIVE_COUNT: usize = 2_000_000;
/// Upper bound of points in one primitive.
pub const MAX_PRIMITIVE_POINTS: usize = 1_000_000;
/// Upper bound of UTF-8 bytes in one text primitive.
pub const MAX_TEXT_BYTES: usize = 4096;
/// Upper bound of one block-insert scale factor.
///
/// A malicious or corrupt frame must not be able to request an expansion that
/// overflows the scene float range; real symbol blocks scale by a wall width.
pub const MAX_BLOCK_SCALE: f64 = 1.0e6;
/// Upper bound of one result payload (base64-decoded bytes).
///
/// Full-drawing spatial results for large drawings can exceed 4 MiB; 32 MiB
/// matches the semantics-frame bound while the per-frame count limits
/// ([`MAX_ENTITY_GROUPS`], [`MAX_PRIMITIVE_COUNT`], [`MAX_PRIMITIVE_POINTS`])
/// still bound parsing and memory.
pub const MAX_RESULT_BYTES: usize = 32 * 1024 * 1024;
/// Plugin → host semantics frame magic (`"YANE"`, ADR-0030 D8).
pub const SEMANTICS_RESULT_MAGIC: u32 = 0x5941_4e45;
/// Upper bound of one semantics frame (base64-decoded bytes).
pub const MAX_SEMANTICS_BYTES: usize = 32 * 1024 * 1024;
/// Upper bound of one semantics row's JSON.
pub const MAX_SEMANTICS_ROW_BYTES: usize = 1024 * 1024;
/// Upper bound of rows in one semantics frame.
pub const MAX_SEMANTICS_ROWS: usize = 200_000;
/// Highest vendor semantics schema this build accepts.
pub const MAX_SEMANTICS_SCHEMA: u64 = 1;
/// Upper bound of diagnostics carried by one result frame.
pub const MAX_DIAGNOSTICS: usize = 16;
/// Upper bound of one diagnostic string, in bytes.
pub const MAX_DIAGNOSTIC_BYTES: usize = 512;
/// Upper bound of the `applied` count a plugin may claim.
pub const MAX_APPLIED: u32 = 2_000_000;
/// The current pass descriptor, served to a chrome that connected late.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VendorStatus {
    /// The active pass token, or `None` when no pass is armed.
    pub token: Option<u64>,
    /// The pass generation (echoed by the result frame).
    pub generation: Option<u64>,
    /// Vendor records in the active frame.
    pub entities: u32,
}
/// The acknowledgement returned to the frontend after `cad_vendor_apply`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VendorAck {
    /// Whether the pass settled without a protocol rejection.
    pub accepted: bool,
    /// Primitives the host accepted into the derived-representation store.
    pub applied: u32,
    /// Stable diagnostics from the plugin or the host.
    pub diagnostics: Vec<String>,
}
/// One settled result plus the derived primitives it carried.
///
/// `ack` is what the frontend sees; `primitives` is what the carrier hands to its
/// derived-representation store. Both come from the same parse, so a frame cannot
/// report an `applied` count the primitive list does not support.
#[derive(Debug, Clone, PartialEq)]
pub struct VendorSettlement {
    pub ack: VendorAck,
    pub primitives: Vec<VendorEntityPrimitives>,
}
/// One armed pass: the only token/generation pair the host will accept.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct VendorPass {
    token: u64,
    generation: u64,
    records_frame: Vec<u8>,
    entities: u32,
    announced: bool,
    /// The first valid settlement, retained so a repeated apply returns the same
    /// primitives instead of overwriting the derived snapshot with an empty one.
    settled: Option<VendorSettlement>,
}
/// The host's vendor pass state.
///
/// One pass at a time: a new document replaces the previous pass, and a stale
/// token can never settle into the new document.
#[derive(Debug, Default)]
pub struct VendorStore {
    next_token: u64,
    /// Whether this carrier registered/serves the vendor commands. A carrier that
    /// does not stays false, so no `vendor-pending` event can point at a command
    /// that is not there; every native host and the `dom-canvas` wasm session
    /// enable it.
    enabled: bool,
    active: Option<VendorPass>,
    /// A settled result the owner tick has not emitted yet.
    unreported: Option<(u64, VendorAck)>,
}
impl VendorStore {
    /// Enable the pass on a host that registered the three vendor commands.
    pub fn enable(&mut self) {
        self.enabled = true;
    }

    /// Whether the pass is enabled on this host.
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Stage the records copied by the last import.
    ///
    /// Returns `(token, generation)`. A host that never enabled the pass refuses
    /// explicitly instead of building a frame nothing can fetch.
    pub fn stage(&mut self, records: Vec<cad_app::VendorRecord>) -> Result<(u64, u64), String> {
        if !self.enabled {
            return Err("vendor.disabled".to_string());
        }
        self.next_token = self.next_token.saturating_add(1);
        let token = self.next_token;
        let generation = token;
        let frame = encode_records_frame(token, generation, &records)?;
        self.active = Some(VendorPass {
            token,
            generation,
            records_frame: frame,
            entities: records.len().min(u32::MAX as usize) as u32,
            announced: false,
            settled: None,
        });
        self.unreported = None;
        Ok((token, generation))
    }

    /// Stage the `tables/vendor.json` rows of an opened `.ymodel` as one `YANS`
    /// pass (ADR-0030 D8).
    ///
    /// The rows are host-owned JSON; this only frames them with a fresh
    /// token/generation. A row without a valid `source.handle` is refused before
    /// any pass is armed (`vendor.semantics.source_handle`), never silently
    /// dropped.
    pub fn stage_semantics(&mut self, rows: Vec<serde_json::Value>) -> Result<(u64, u64), String> {
        if !self.enabled {
            return Err("vendor.disabled".to_string());
        }
        self.next_token = self.next_token.saturating_add(1);
        let token = self.next_token;
        let generation = token;
        let frame = cad_app::vendor::encode_semantics_frame(token, generation, &rows)?;
        self.active = Some(VendorPass {
            token,
            generation,
            records_frame: frame,
            entities: rows.len().min(u32::MAX as usize) as u32,
            announced: false,
            settled: None,
        });
        self.unreported = None;
        Ok((token, generation))
    }

    /// Whether a pass is armed and has not settled yet.
    pub fn is_pending(&self) -> bool {
        self.active
            .as_ref()
            .is_some_and(|pass| pass.settled.is_none())
    }

    /// Vendor items in the active pass (`0` when none is armed).
    pub fn entities(&self) -> u32 {
        self.active.as_ref().map_or(0, |pass| pass.entities)
    }

    /// Report a staging failure through the next `vendor-settled` event.
    pub fn report_failure(&mut self, reason: impl Into<String>) {
        self.unreported = Some((
            self.next_token,
            VendorAck {
                accepted: false,
                applied: 0,
                diagnostics: vec![reason.into()],
            },
        ));
    }

    /// Forget the active pass (document closed / replaced).
    pub fn clear(&mut self) {
        self.active = None;
        self.unreported = None;
    }

    /// The active `(token, generation)`, if any.
    pub fn active(&self) -> Option<(u64, u64)> {
        self.active
            .as_ref()
            .map(|pass| (pass.token, pass.generation))
    }

    /// The pass descriptor a late-connecting chrome can recover from.
    pub fn status(&self) -> VendorStatus {
        match self.active.as_ref() {
            Some(pass) => VendorStatus {
                token: Some(pass.token),
                generation: Some(pass.generation),
                entities: pass.entities,
            },
            None => VendorStatus {
                token: None,
                generation: None,
                entities: 0,
            },
        }
    }

    /// Take the pending announcement, at most once per pass.
    pub fn announce_pending(&mut self) -> Option<(u64, u64, u32)> {
        let pass = self.active.as_mut()?;
        if pass.announced {
            return None;
        }
        pass.announced = true;
        Some((pass.token, pass.generation, pass.entities))
    }

    /// Take the settled result the owner tick has not emitted yet.
    pub fn take_unreported(&mut self) -> Option<(u64, VendorAck)> {
        self.unreported.take()
    }

    /// The records frame for `token`.
    pub fn records_frame(&self, token: u64) -> Result<Vec<u8>, String> {
        let pass = self
            .active
            .as_ref()
            .ok_or_else(|| "vendor.no_pending_pass".to_string())?;
        if pass.token != token {
            return Err("vendor.stale_token".to_string());
        }
        if pass.settled.is_some() {
            return Err("vendor.already_settled".to_string());
        }
        Ok(pass.records_frame.clone())
    }

    /// Settle the pass from a base64-encoded result frame, discarding primitives.
    ///
    /// Kept for callers that only need the acknowledgement; carriers that render
    /// the derived geometry call [`Self::settle_base64_full`].
    pub fn settle_base64(
        &mut self,
        token: u64,
        generation: u64,
        payload: &str,
    ) -> Result<VendorAck, String> {
        self.settle_base64_full(token, generation, payload)
            .map(|settlement| settlement.ack)
    }

    /// Settle the pass from an ABI v1 result frame, returning its primitives.
    pub fn settle_base64_full(
        &mut self,
        token: u64,
        generation: u64,
        payload: &str,
    ) -> Result<VendorSettlement, String> {
        if payload.len() > MAX_RESULT_BYTES.saturating_mul(4).saturating_div(3) + 8 {
            return Err("vendor.payload_too_large".to_string());
        }
        let bytes = decode_base64(payload).map_err(|error| format!("vendor.base64: {error}"))?;
        self.settle_bytes_full(token, generation, &bytes)
    }

    /// Settle the pass from a result frame, discarding primitives.
    pub fn settle_bytes(
        &mut self,
        token: u64,
        generation: u64,
        bytes: &[u8],
    ) -> Result<VendorAck, String> {
        self.settle_bytes_full(token, generation, bytes)
            .map(|settlement| settlement.ack)
    }

    /// Settle the pass from an ABI v1 result frame.
    ///
    /// The frame is validated against the active token/generation and the frozen
    /// ABI. A protocol rejection does **not** settle the pass, so the frontend can
    /// retry with a corrected frame; a valid frame settles it exactly once.
    ///
    /// `applied` must equal the number of parsed primitives, and a document whose
    /// pass carried records may not settle as an empty success. A non-zero
    /// `applied` is therefore real derived geometry, not an unsupported claim.
    pub fn settle_bytes_full(
        &mut self,
        token: u64,
        generation: u64,
        bytes: &[u8],
    ) -> Result<VendorSettlement, String> {
        let pass = self
            .active
            .as_mut()
            .ok_or_else(|| "vendor.no_pending_pass".to_string())?;
        if pass.token != token {
            return Err("vendor.stale_token".to_string());
        }
        if pass.generation != generation {
            return Err("vendor.stale_generation".to_string());
        }
        if let Some(settlement) = &pass.settled {
            return Ok(settlement.clone());
        }
        let parsed = parse_result_frame(bytes)?;
        let settlement = validate_parsed_result(&parsed, token, generation, pass.entities)?;
        pass.settled = Some(settlement.clone());
        self.unreported = Some((token, settlement.ack.clone()));
        Ok(settlement)
    }

    /// Validate an **additional** result frame for the active pass without
    /// settling the pass again (the spatial/3D view representation).
    ///
    /// The same token/generation, `applied` rule and status rules apply as for
    /// the primary result. The pass is not modified; the caller decides how to
    /// install the returned primitives (or ignore a refusal and keep the plan
    /// representation).
    pub fn validate_extra_base64(
        &self,
        token: u64,
        generation: u64,
        payload: &str,
    ) -> Result<VendorSettlement, String> {
        let pass = self
            .active
            .as_ref()
            .ok_or_else(|| "vendor.no_pending_pass".to_string())?;
        if pass.token != token {
            return Err("vendor.stale_token".to_string());
        }
        if pass.generation != generation {
            return Err("vendor.stale_generation".to_string());
        }
        if payload.len() > MAX_RESULT_BYTES.saturating_mul(4).saturating_div(3) + 8 {
            return Err("vendor.payload_too_large".to_string());
        }
        let bytes = decode_base64(payload).map_err(|error| format!("vendor.base64: {error}"))?;
        if bytes.len() > MAX_RESULT_BYTES {
            return Err("vendor.payload_too_large".to_string());
        }
        let parsed = parse_result_frame(&bytes)?;
        validate_parsed_result(&parsed, token, generation, pass.entities)
    }
}

/// Apply the result-frame contract: token/generation echo, `applied` equal to
/// the parsed primitive count, status-specific empty/unsupported rules.
fn validate_parsed_result(
    parsed: &ParsedResult,
    token: u64,
    generation: u64,
    entities: u32,
) -> Result<VendorSettlement, String> {
    if parsed.token != token {
        return Err("vendor.frame_token_mismatch".to_string());
    }
    if parsed.generation != generation {
        return Err("vendor.frame_generation_mismatch".to_string());
    }
    let total = parsed
        .primitives
        .iter()
        .map(|entity| entity.primitives.len())
        .sum::<usize>();
    if parsed.applied as usize != total {
        return Err("vendor.applied_mismatch".to_string());
    }
    if parsed.applied > MAX_APPLIED {
        return Err("vendor.applied_out_of_range".to_string());
    }
    let ack = match parsed.status {
        0 => {
            if parsed.applied == 0 && entities > 0 {
                // The plugin was given records yet claims a clean empty
                // success. That is a fake result, not "nothing to draw".
                return Err("vendor.empty_success".to_string());
            }
            VendorAck {
                accepted: true,
                applied: parsed.applied,
                diagnostics: parsed.diagnostics.clone(),
            }
        }
        1 => {
            if parsed.applied != 0 || !parsed.primitives.is_empty() {
                return Err("vendor.unsupported_with_primitives".to_string());
            }
            VendorAck {
                accepted: false,
                applied: 0,
                diagnostics: if parsed.diagnostics.is_empty() {
                    vec!["vendor.unsupported".to_string()]
                } else {
                    parsed.diagnostics.clone()
                },
            }
        }
        _ => return Err("vendor.invalid_status".to_string()),
    };
    Ok(VendorSettlement {
        ack,
        primitives: parsed.primitives.clone(),
    })
}
/// One parsed result frame.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ParsedResult {
    pub(crate) token: u64,
    pub(crate) generation: u64,
    pub(crate) status: u32,
    pub(crate) applied: u32,
    pub(crate) diagnostics: Vec<String>,
    pub(crate) primitives: Vec<VendorEntityPrimitives>,
}
pub(crate) fn finite(value: f64) -> bool {
    value.is_finite() && value.abs() <= 1e12
}
pub(crate) fn point(x: f64, y: f64, z: f64) -> Result<Point3, String> {
    if !finite(x) || !finite(y) || !finite(z) {
        return Err("vendor.nonfinite_primitive".to_string());
    }
    Ok(Point3 { x, y, z })
}
