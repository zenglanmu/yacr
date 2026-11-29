#![allow(unused_imports, unused_macros)]
use super::*;

/// Submit the annotation text through the real `cad_set_tool_text` IPC,
/// skipped once the phase has aborted.
///
/// `__TEXT__` is the terminal annotation string and `__LABEL__` the report slot
/// for the admission ack. The ack only means "queued on the shared
/// `cad_tool_texts` queue"; the completion and any refusal come back through
/// `cad_status`.
pub(crate) const ML_TEXT_TEMPLATE: &str = r#"
(function () {
  var d = window.__yacr_draw = window.__yacr_draw || {};
  var label = '__LABEL__';
  if (d.mleader_abort) { d[label + '_skipped'] = d.mleader_abort; return 'aborted'; }
  d.mleader_text_submitted = '__TEXT__';
  try {
    var internals = window.__TAURI_INTERNALS__;
    if (!internals || typeof internals.invoke !== 'function') {
      d[label + '_failed'] = 'no-tauri-internals';
      return 'no-tauri-internals';
    }
    internals.invoke('cad_set_tool_text', { text: '__TEXT__' }).then(function (ack) {
      d[label + '_ack'] = (ack && typeof ack.accepted !== 'undefined')
        ? 'accepted=' + ack.accepted
        : String(JSON.stringify(ack));
    }).catch(function (err) { d[label + '_failed'] = String(err); });
    return label + '-dispatched';
  } catch (err) {
    try { d[label + '_failed'] = 'fatal:' + err; } catch (_) {}
    return 'error:' + err;
  }
})()
"#;
/// One expectation gate over the recorded reads; the first mismatch aborts the
/// phase and logs the reason at once.
pub(crate) const ML_EXPECT_TEMPLATE: &str = r#"
(function () {
  var d = window.__yacr_draw = window.__yacr_draw || {};
  var label = '__LABEL__';
  if (d.mleader_abort) { d[label + '_skipped'] = d.mleader_abort; return 'aborted'; }
  var checks = [__CHECKS__];
  for (var i = 0; i < checks.length; i++) {
    if (d[checks[i][0]] !== checks[i][1]) {
      d.mleader_abort = label + ':' + checks[i][0] + '=' + String(d[checks[i][0]]) +
        '_expected_' + String(checks[i][1]);
      try {
        console.log('[probe] draw evidence mleader abort: ' + d.mleader_abort);
      } catch (err) {}
      return 'aborted';
    }
  }
  d[label + '_ok'] = true;
  return 'ok';
})()
"#;
/// The `MLEADER` report fragment: one single-line, whitespace-free field list
/// built from the **real** `cad_status` reads the phase recorded in
/// `window.__yacr_draw`, stored in `window.__yacr_mleader_summary` so the
/// combined report in [`super::super::draw_edit`] can append it without duplicating the
/// reads (the P6b `hatch_*` precedent).
///
/// `-` means "absent / never read"; `-1` a delta that could not be computed
/// because one side of the read is missing. `mleader_pass` is derived from the
/// reads — completed (tool `null` ⇒ `awaiting_text` false), the real
/// `entityCount` delta of exactly one, no `error`, and no earlier abort — and is
/// `0` whenever any part is missing. `mleader_select_isolation` restates the
/// authored layout reason the select click can only resolve to the new leader
/// (the point, and its clearance from the measured furniture); it is a layout
/// note, not a status read. The trailing channel lines are the honest statement
/// that `cad_status` exposes neither per-entity geometry nor the created
/// annotation string.
pub(crate) const ML_SUMMARY_TEMPLATE: &str = r#"
(function () {
  var d = window.__yacr_draw || {};
  function v(x) {
    if (x === null || typeof x === 'undefined') { return '-'; }
    try { return String(x).replace(/\s+/g, '_'); } catch (err) { return '?'; }
  }
  function n(x) { return (typeof x === 'number') ? x : -1; }
  function flat(x) {
    try { return String(x).replace(/\s+/g, '_'); } catch (err) { return '?'; }
  }
  function arr(x) {
    if (!x || !x.length) { return '-'; }
    try { return x.map(function (k) { return flat(k); }).join(','); } catch (err) { return '?'; }
  }
  var reads = ['s_ml_start', 's_ml_arrow', 's_ml_landing', 's_ml_text', 's_ml_select'];
  var missing = [];
  for (var i = 0; i < reads.length; i++) {
    if (!d[reads[i] + '_done']) { missing.push(reads[i]); }
  }
  var gates = ['ml_gate_start', 'ml_gate_arrow', 'ml_gate_landing', 'ml_gate_text',
    'ml_gate_select'];
  var gates_missing = [];
  for (var g = 0; g < gates.length; g++) {
    if (!d[gates[g] + '_ok']) { gates_missing.push(gates[g]); }
  }
  var failed = [];
  for (var key in d) {
    if (/_failed$/.test(key) && d[key] && /^(ml_|s_ml_|mleader_)/.test(key)) {
      failed.push(key + '=' + d[key]);
    }
  }
  var before = n(d.s_ml_start_count);
  var after = n(d.s_ml_text_count);
  var delta = (before >= 0 && after >= 0) ? (after - before) : -1;
  var delta_ok = (delta === 1) ? 1 : 0;
  var completed = (d.s_ml_text_tool === null && d.s_ml_text_awaiting === false) ? 1 : 0;
  var error_clear = (d.s_ml_text_error === null) ? 1 : 0;
  var abort = (typeof d.mleader_abort === 'undefined') ? null : d.mleader_abort;
  var pass = (abort === null && gates_missing.length === 0 && completed === 1 &&
    delta_ok === 1 && error_clear === 1) ? 1 : 0;
  var text = 'mleader_synthetic=1_synthetic_dom_pointer_events_not_a_real_mouse' +
    ' mleader_input=synthetic_dom_pointer_events_not_a_real_mouse' +
    ' mleader_text_admission=cad_set_tool_text_ipc_admit_tool_text_shared_cad_tool_texts_queue' +
    ' mleader_awaiting_text_channel=tool.awaiting_text' +
    ' mleader_status_missing=' + (missing.length ? missing.join(',') : '-') +
    ' mleader_gate_missing=' + (gates_missing.length ? gates_missing.join(',') : '-') +
    ' mleader_step_failed=' + (failed.length ? failed.join(',') : '-') +
    ' mleader_aborted_at=' + v(abort) +
    ' mleader_camera=' + arr(d.s_ml_start_camera) +
    ' mleader_start_ack=' + v(d.ml_start_ack) +
    ' mleader_start_tool=' + v(d.s_ml_start_tool) +
    ' mleader_start_points=' + v(d.s_ml_start_points) +
    ' mleader_start_awaiting=' + v(d.s_ml_start_awaiting) +
    ' mleader_arrow_px=' + arr(d.ml_arrow_px) +
    ' mleader_arrow_frac=' + arr(d.ml_arrow_frac) +
    ' mleader_arrow_tool=' + v(d.s_ml_arrow_tool) +
    ' mleader_arrow_points=' + v(d.s_ml_arrow_points) +
    ' mleader_arrow_awaiting=' + v(d.s_ml_arrow_awaiting) +
    ' mleader_landing_px=' + arr(d.ml_landing_px) +
    ' mleader_landing_frac=' + arr(d.ml_landing_frac) +
    ' mleader_landing_tool=' + v(d.s_ml_landing_tool) +
    ' mleader_landing_points=' + v(d.s_ml_landing_points) +
    ' mleader_landing_awaiting=' + v(d.s_ml_landing_awaiting) +
    ' mleader_landing_ready=' + v(d.s_ml_landing_ready) +
    ' mleader_text_value=' + v(d.mleader_text_submitted) +
    ' mleader_text_ack=' + v(d.ml_text_ack) +
    ' mleader_before_count=' + v(d.s_ml_start_count) +
    ' mleader_after_count=' + v(d.s_ml_text_count) +
    ' mleader_delta=' + delta +
    ' mleader_delta_ok=' + delta_ok +
    ' mleader_after_tool=' + v(d.s_ml_text_tool) +
    ' mleader_after_awaiting=' + v(d.s_ml_text_awaiting) +
    ' mleader_after_error=' + v(d.s_ml_text_error) +
    ' mleader_completed=' + completed +
    ' mleader_error_clear=' + error_clear +
    ' mleader_select_px=' + arr(d.ml_select_px) +
    ' mleader_select_count=' + v(d.s_ml_select_selection) +
    ' mleader_select_rows=' + arr(d.s_ml_select_rows) +
    ' mleader_select_isolation=px_298_165_is_the_displayed_segment_midpoint_41px_from_the_hatch_border_78px_from_the_ring_no_coincident_stroke' +
    ' mleader_park_px=' + arr(d.ml_park_px) +
    ' mleader_pass=' + pass +
    ' mleader_geometry_channel=none_cad_status_has_no_per_entity_geometry_multileader_rows_are_style_roots_lines_display' +
    ' mleader_text_value_channel=none_the_created_string_is_not_in_selection_rows_pinned_by_crate_tests';
  try { window.__yacr_mleader_summary = ' ' + text; } catch (err) {}
  try { console.log('[probe] draw evidence mleader summary: ' + text); } catch (err) {}
  return text;
})()
"#;
