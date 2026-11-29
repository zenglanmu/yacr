//! Export contracts for the exact ACIS writer: a DXF `3DSOLID` with inline SAT
//! text, a DWG `3DSOLID` whose payload is a binary SAB blob in the AcDs section,
//! the per-body POLYFACE fallback with its named refusal in **both** formats, and
//! the document-global AC1024 rule (DXF only).
//!
//! Writer + our own reader agreement is **internal consistency**, not a
//! third-party compatibility claim. The DWG case is a **DWG round trip** through
//! upstream `acadrust::DwgReader` (the AcDs blob comes back attached to the
//! solid), not an AutoCAD/ODA/vendor verification.

#![allow(unused_imports, unused_macros)]
use super::acis_fixtures::*;
use super::*;

use cad_domain::{BrepFace, BrepShell, BrepSurface};

mod both_formats;
mod refused_bodies_without_a_display_mesh_keep_their;
pub(crate) use both_formats::{
    a_curved_exact_body_exports_the_polyface_and_names_the_refusal,
    a_dwg_export_writes_a_3dsolid_that_reads_back_as_the_same_body,
    an_exact_planar_solid_exports_as_a_3dsolid_with_acis_sat_text,
    every_planar_fixture_reads_back_from_the_dwg_with_its_own_counts, lift_solid,
    multi_shell_mirrored_sheared_and_open_bodies_are_refused_in_both_formats, read_export,
    single_solid, solid_and_polyface_counts, BOTH_FORMATS,
};
pub(crate) use refused_bodies_without_a_display_mesh_keep_their::{
    a_mixed_document_with_a_solid_and_mtext_pins_ac1024,
    a_solid_inside_a_written_block_carries_its_sab_in_the_dwg,
    a_solid_inside_a_written_block_still_switches_the_file_to_ac1024,
    refused_bodies_without_a_display_mesh_keep_their_own_code,
};
