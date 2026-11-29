#![allow(unused_imports, unused_macros)]
use super::*;

/// How many chords one arc/bulged boundary segment is approximated with.
///
/// 32 chords per arc is the same angular resolution the HATCH ellipse sampling
/// uses (64 chords for a full turn, i.e. 5.6 degrees per chord), so a curved clip
/// boundary and a sampled hatch edge agree about what "curved" means here. The
/// approximation is declared in the `clipit.boundary` diagnostic, never hidden.
pub(crate) const CLIP_ARC_CHORDS: usize = 32;
