//! RVT source view/sheet/viewport metadata -> the document source table.
//!
//! `rvt::research::views` exposes the project's own view tree. This adapter
//! records the source identity (kind, name, sheet number, parent sheet id,
//! class, 3D flag and whether a camera was readable) in the source table. A 3D
//! view whose camera **and target** are readable becomes a real Yacr named
//! view; its source row carries the name in `restore`, so the project browser
//! can dispatch the ordinary `VIEW RESTORE`.
//!
//! A plan/section/drafting view has no 3D camera but does carry its own
//! `View.plane`. Those rows carry a **derived** 2D camera and work plane in
//! `view` (minor 59), restorable through `VIEWSOURCE`. The derivation uses the
//! active crop when one is read; a crop-less view is deferred to the decoded
//! document bounds (see [`derived_view_without_crop`]). The source camera itself
//! is never stored, and the derived view is not a Revit-authored camera: view
//! range clipping, crop clipping and V/G overrides are not applied. The
//! named-view projection uses a documented 45° FOV default and a fitted plan
//! fallback (`rvt` does not expose the source FOV).

use rvt::research::views::{ViewCatalog, ViewKind};
include!("diag_source.rs");
include!("views_sheets.rs");
