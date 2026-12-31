#![allow(unused_imports, unused_macros)]
use super::*;

impl ProxyPlayer {
    pub fn new(limits: DecodeLimits) -> Self {
        ProxyPlayer {
            limits,
            decoders: vec![Box::new(KnownOpcodeDecoder)],
        }
    }

    /// Register an additional decoder; higher priority wins ties.
    pub fn with_decoder(mut self, decoder: Box<dyn ProxyRecordDecoder>) -> Self {
        self.decoders.push(decoder);
        self
    }

    fn decode_record(
        &self,
        record: &ProxyRecord<'_>,
        state: &mut ReplayState,
    ) -> CadResult<Vec<SemanticGeometry>> {
        // The decoder chain is caller-extensible (`with_decoder`), so it is the
        // one genuinely unbounded dispatch path in this crate. Bound it by
        // `max_stack_depth` and fail closed rather than consulting an
        // arbitrarily deep chain.
        if self.decoders.len() > self.limits.max_stack_depth {
            return Err(CadError::Unsupported(format!(
                "decoder chain of {} exceeds the stack-depth limit of {}",
                self.decoders.len(),
                self.limits.max_stack_depth
            )));
        }
        let mut ordered: Vec<&Box<dyn ProxyRecordDecoder>> = self.decoders.iter().collect();
        ordered.sort_by_key(|d| std::cmp::Reverse(d.registration().priority));
        let mut last: Option<CadError> = None;
        for decoder in ordered {
            match decoder.decode(record, state, &self.limits) {
                Ok(g) => return Ok(g),
                Err(e @ CadError::Unsupported(_)) => last = Some(e),
                Err(e) => return Err(e),
            }
        }
        Err(last.unwrap_or(CadError::Unsupported(format!(
            "no decoder handles record type {}",
            record.record_type
        ))))
    }

    /// Replay a `graphic_data` metafile.
    pub fn replay(&self, source: &ProxySource, graphic_data: &[u8]) -> CadResult<ProxyOutput> {
        if graphic_data.is_empty() {
            return Ok(ProxyOutput::empty_missing(
                "proxy entity has no cached graphic data",
            ));
        }
        if graphic_data.len() > self.limits.max_bytes {
            return Err(CadError::CorruptData(format!(
                "proxy cache is {} bytes, over the {} byte limit",
                graphic_data.len(),
                self.limits.max_bytes
            )));
        }
        let records = metafile::decode(graphic_data, self.limits)?;
        let mut state = ReplayState::default();
        let mut geometry = Vec::new();
        let mut diagnostics = vec![Diagnostic {
            object: None,
            code: "proxy.capture".into(),
            message: format!(
                "{} {} cached {} bytes from {}",
                source.class_name,
                source.handle,
                graphic_data.len(),
                source.dwg_version
            ),
        }];
        let mut unsupported: Vec<UnsupportedRecord> = Vec::new();
        let mut stop_reason: Option<String> = None;
        let mut vertices = 0usize;
        let mut decoded_records = 0usize;

        for (index, raw) in records.iter().enumerate() {
            if index >= self.limits.max_records {
                if stop_reason.is_none() {
                    stop_reason = Some(format!(
                        "record limit of {} reached",
                        self.limits.max_records
                    ));
                    diagnostics.push(Diagnostic {
                        object: None,
                        code: "proxy.limit".into(),
                        message: format!(
                            "stopped after {} records (limit)",
                            self.limits.max_records
                        ),
                    });
                }
                break;
            }
            if !state.state_reliable {
                // Replay already stopped on an undecodable record; later
                // records are untrusted, so we neither decode nor report them
                // again. The remaining framing is still bounded by max_records.
                continue;
            }
            // Transform push/pop nesting is bounded like acadrust 0.7.0's
            // `MAX_PROXY_TRANSFORM_DEPTH`: a stream that nests deeper is
            // rejected before the over-deep push is decoded, with the raw
            // payload retained for evidence.
            if matches!(raw.record_type, 29 | 30) {
                if state.transform_depth >= self.limits.max_transform_depth {
                    let reason = format!(
                        "transform push (record type {}) exceeds the nesting limit of {}",
                        raw.record_type, self.limits.max_transform_depth
                    );
                    unsupported.push(UnsupportedRecord {
                        record_type: raw.record_type,
                        reason: reason.clone(),
                        data: raw.data.to_vec(),
                    });
                    state.state_reliable = false;
                    stop_reason = Some(reason);
                    diagnostics.push(Diagnostic {
                        object: None,
                        code: "proxy.limit".into(),
                        message: format!(
                            "record type {} would nest transforms deeper than {}",
                            raw.record_type, self.limits.max_transform_depth
                        ),
                    });
                    continue;
                }
                state.transform_depth += 1;
            } else if raw.record_type == 31 {
                state.transform_depth = state.transform_depth.saturating_sub(1);
            }
            let record = ProxyRecord {
                record_type: raw.record_type,
                data: raw.data,
            };
            match self.decode_record(&record, &mut state) {
                Ok(g) => {
                    let record_vertices = g.iter().map(vertex_count).sum::<usize>();
                    // Enforce the vertex budget *before* emitting: appending the
                    // over-budget primitive would hand callers geometry the
                    // limit was meant to reject (audit B/F11).
                    if vertices + record_vertices > self.limits.max_vertices {
                        stop_reason = Some("vertex limit reached".into());
                        state.state_reliable = false;
                        diagnostics.push(Diagnostic {
                            object: None,
                            code: "proxy.limit".into(),
                            message: format!(
                                "record {} would exceed the vertex limit of {}",
                                raw.record_type, self.limits.max_vertices
                            ),
                        });
                        continue;
                    }
                    vertices += record_vertices;
                    geometry.extend(g);
                    decoded_records += 1;
                }
                Err(CadError::Unsupported(msg)) => {
                    // Unknown opcode: an unrecognised opcode may be a state
                    // instruction affecting everything after it, so replay stops
                    // and the raw payload is retained for evidence.
                    unsupported.push(UnsupportedRecord {
                        record_type: raw.record_type,
                        reason: msg.clone(),
                        data: raw.data.to_vec(),
                    });
                    state.state_reliable = false;
                    stop_reason = Some(format!("unrecognised opcode(s): [{}]", raw.record_type));
                    diagnostics.push(Diagnostic {
                        object: None,
                        code: "proxy.unknown_opcode".into(),
                        message: format!("record type {}: {msg}", raw.record_type),
                    });
                }
                Err(CadError::CorruptData(msg)) => {
                    // A malformed payload inside a framed record: retain the
                    // exact bytes, emit nothing for this record, and stop.
                    unsupported.push(UnsupportedRecord {
                        record_type: raw.record_type,
                        reason: msg.clone(),
                        data: raw.data.to_vec(),
                    });
                    state.state_reliable = false;
                    stop_reason = Some(format!("malformed record type {}", raw.record_type));
                    diagnostics.push(Diagnostic {
                        object: None,
                        code: "proxy.corrupt".into(),
                        message: format!("record type {}: {msg}", raw.record_type),
                    });
                }
                Err(other) => return Err(other),
            }
        }

        // A decoded record retained as data only (no render target) makes the
        // stream `Partial` even when every record decoded: it must never be
        // silently reported as `Complete`.
        let partial = state.partial;
        let retained = state.retained;
        let completeness = match &stop_reason {
            None if partial.is_empty() => Completeness::Complete,
            None => Completeness::Partial(partial),
            Some(reason) if geometry.is_empty() => {
                let mut reasons = vec![reason.clone()];
                reasons.extend(partial);
                Completeness::Missing(reasons)
            }
            Some(reason) => {
                let mut reasons = vec![format!(
                    "{decoded_records} of {} records decoded before {reason}",
                    records.len()
                )];
                reasons.extend(partial);
                Completeness::Partial(reasons)
            }
        };
        Ok(ProxyOutput {
            geometry,
            completeness,
            diagnostics,
            unsupported,
            retained,
        })
    }

    /// Raw DWG object bytes are *not* a playable metafile (spec §7.2 item 4).
    ///
    /// This entry point exists to make that explicit: it reports the data as
    /// unsupported rather than attempting to misinterpret it as `graphic_data`.
    pub fn inspect_raw_dwg(&self, raw: &[u8]) -> CadResult<ProxyOutput> {
        Ok(ProxyOutput {
            geometry: Vec::new(),
            completeness: Completeness::Unverified,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "proxy.raw_dwg".into(),
                message: format!(
                    "{} raw DWG bytes require a separate, sample-verified record parser; not decoded as graphic_data",
                    raw.len()
                ),
            }],
            unsupported: Vec::new(),
            retained: Vec::new(),
        })
    }
}
pub(crate) fn vertex_count(g: &SemanticGeometry) -> usize {
    match g {
        SemanticGeometry::Polyline { points, .. } => points.len(),
        SemanticGeometry::Mesh(m) => m.vertices.len(),
        SemanticGeometry::Line { .. }
        | SemanticGeometry::Point(_)
        | SemanticGeometry::Text { .. } => 2,
        // A dimension is a rough estimate of its display children (appearance
        // level only; ADR 0017 A.8).
        SemanticGeometry::Dimension(dimension) => dimension
            .display()
            .iter()
            .map(vertex_count)
            .sum::<usize>()
            .max(1),
        // A hatch estimates its display children (boundary plus fill/pattern).
        SemanticGeometry::Hatch(hatch) => hatch
            .display()
            .iter()
            .map(vertex_count)
            .sum::<usize>()
            .max(1),
        // A multileader estimates its display children, exactly like the compound
        // it used to be (ADR 0019 decision G).
        SemanticGeometry::MultiLeader(multileader) => multileader
            .display()
            .iter()
            .map(vertex_count)
            .sum::<usize>()
            .max(1),
        // A table estimates its display children (grid lines and cell text),
        // exactly like the compound it used to be.
        SemanticGeometry::Table(table) => table
            .display()
            .iter()
            .map(vertex_count)
            .sum::<usize>()
            .max(1),
        _ => 4,
    }
}
