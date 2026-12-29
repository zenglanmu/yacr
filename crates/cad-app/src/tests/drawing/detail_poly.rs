//! `DETAILVIEW POLY x1 y1 x2 y2 ...`: a simple closed polygon detail boundary
//! clips the top model geometry (a concave polygon may split one segment into
//! several copies), writes one boundary LINE per polygon edge on the detail
//! layer, closes the same polygon on the parent marker layer, and adds the same
//! paper viewport / `DETAIL A` label as the circle and rectangle forms.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("poly_detail.rs");
include!("poly_detail_after.rs");
