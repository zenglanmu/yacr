//! Host-target contract tests for the browser platform adapters and the
//! bytes-based session entry.
//!
//! No GPU, no browser, no DOM: the session is built from the compiled-in
//! synthetic fixture's bytes with a `RenderSessionHandle` that has **no device
//! attached** (`RenderSessionHandle::new` only creates the owner-thread state; a
//! renderer is constructed on `attach_device`, which these tests never call). That
//! is enough to exercise the whole CAD half of the session — import, document,
//! command router, status, tick — which is exactly what phase 1 has to prove.

#![allow(unused_imports, unused_macros)]
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer, Style};
use cad_domain::{
    CadError, DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
    StyleId, TextAlignH, TextAlignV,
};
use cad_engine::render::{BackendPreference, RenderSessionHandle};
use cad_host::{HostCore, HostOptions, RequestClock, StartDocument};
use cad_platform::{
    ConfigLoad, ConfigStore, FileEvent, FileTarget, HostCapabilities, PlatformFiles, SavePurpose,
    SurfaceSource,
};
use cad_ui_core::session::{BytesDocument, CadSession};

use super::*;
use crate::download::{BrowserFiles, DownloadRecord, RecordingSink};

mod resources_refuse_only_when_the_drawing_asks_for;
mod save_without_an_archive_still_refuses_by_name_an;
mod synthetic;
pub(crate) use resources_refuse_only_when_the_drawing_asks_for::{
    a_drawing_without_text_is_still_a_real_no_op_with_a_package_installed,
    an_advertised_open_is_reported_as_can_open,
    an_installed_package_resolves_the_text_drawing_and_retires_stale_failure,
    an_unknown_command_is_refused_by_name_and_changes_nothing,
    an_unparseable_document_fails_the_bytes_entry_explicitly, committed_font_package,
    core_with_text_drawing, image_edit_commands_are_refused_by_the_no_decoder_carrier,
    line_reaches_the_command_router, p, resources_refuse_only_when_the_drawing_asks_for_something,
    text_drawing, the_bytes_entry_opens_the_fixture_and_reports_truthful_status,
    the_bytes_entry_refuses_a_contradictory_or_unnamed_document,
    the_direct_wire_sink_refuses_imageattach_with_the_stable_reason,
    tick_and_canvas_metrics_are_callable_once_a_surface_is_reported,
    without_a_package_a_text_drawing_is_refused_explicitly,
};
pub(crate) use save_without_an_archive_still_refuses_by_name_an::{
    open_ymodel, save_with_the_archive_downloads_a_reopenable_ymodel,
    save_without_an_archive_still_refuses_by_name_and_writes_nothing,
};
pub(crate) use synthetic::{
    a_real_export_command_publishes_one_dxf_download,
    a_real_new_command_installs_a_blank_untitled_document,
    a_real_plot_command_publishes_one_svg_download,
    begin_save_refuses_a_blank_name_instead_of_inventing_one,
    begin_save_synthesizes_a_download_target_for_the_purpose, browser_files, download_target,
    monotonic_clock, open, open_operations_still_refuse_with_the_filesystem_prefix,
    open_with_archive, options, poll_drains_each_event_exactly_once,
    set_source_round_trips_but_never_gates_a_write,
    the_browser_capabilities_advertise_save_plot_and_new,
    the_config_store_is_in_memory_and_never_persistent,
    the_platform_exposes_the_downloads_it_published, the_surface_is_none_before_the_first_report,
    write_atomic_publishes_the_exact_bytes_and_records_the_download, SYNTHETIC, SYNTHETIC_LABEL,
};
