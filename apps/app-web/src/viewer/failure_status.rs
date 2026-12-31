
pub(crate) fn failure_status_value(failure: &Failure) -> Value {
    let mut value = json!({
        "ok": false,
        "backend": null,
        "adapter_name": null,
        "format": null,
        "target": null,
        "isolation": null,
        "physical": null,
        "label": null,
        "bytes": 0,
        "batches": 0,
        "images": 0,
        "draws": 0,
        "presented": 0,
        "upload_chunks": 0,
        "peak_batches_per_chunk": 0,
        "heap_after_open": null,
        "db_retained": false,
        "step": failure.step,
        "error": failure.message,
    });
    if failure.step == STEP_WEBGL2 {
        value["marker"] = json!(WEBGL2_MARKER);
    }
    if let Some(refusal) = &failure.budget {
        value["budget"] = json!({
            "name": refusal.name,
            "limit_bytes": refusal.limit_bytes,
            "measured_bytes": refusal.measured_bytes,
        });
    }
    value
}
