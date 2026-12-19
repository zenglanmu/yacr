//! The grip **square size** (`GRIPSIZE`) and the one derivation that turns it
//! into a world half-extent.
//!
//! `GRIPSIZE` is a single persisted preference: a size in **logical pixels**
//! (device-independent pixels, the unit the whole pointer/overlay contract
//! uses). It has exactly two consumers, and they must never disagree:
//!
//! * the **marker** the renderer draws for each handle
//!   (`crate::render_scene::grip_marker_overlay`), and
//! * the **hit region** a press arms a drag through
//!   (`cad_host::input::grip_drag::HostCore::grip_at`).
//!
//! Both call [`grip_half_extent_world`] with the same two inputs — the
//! configured size and the view's world-units-per-logical-pixel scale — so a
//! square drawn 5 DIP wide is exactly the square a press can grab. Before this
//! module existed the marker was sized from 1 % of the viewport height while the
//! hit test used the pickbox tolerance: two unrelated numbers, so a handle could
//! be drawn at one size and grabbed at another.
//!
//! ## Why a half-extent, and why world units
//!
//! The marker is a hollow square centred on the handle, so half of the
//! configured size is the only geometric quantity either consumer needs. World
//! units are what a hit test compares against (`grip_hit_planar` measures world
//! x/y distance), and the conversion through `world_per_px` is what keeps the
//! square a constant **on-screen** size under any zoom instead of a fixed world
//! size that vanishes or swallows the drawing at extreme scales.
//!
//! ## The documented range
//!
//! `1..=255` DIP, initial value `5` — the size range this build accepts. `0` is
//! deliberately **not** modelled: a zero-size square would draw nothing and be
//! unhittable, so "grips off" (if it ever exists) must be a separate switch, not
//! a magic size. The schema validator is the authority for the persisted
//! preference ([`grip_size_is_valid`] is the same predicate for model callers);
//! out-of-range values are refused, never clamped.
//!
//! ## The hit floor
//!
//! A one-pixel square is drawable but awkward to hit, so the **hit** radius is
//! floored at [`GRIP_HIT_MIN_HALF_EXTENT_DIP`]. The floor is a *hit* concession
//! only: it never changes what is drawn, and at any size whose half-extent
//! already reaches the floor the two are identical. There is no second hit rule
//! beyond that constant.

/// The initial `GRIPSIZE` value in logical pixels.
pub const GRIP_SIZE_DEFAULT: u32 = 5;
/// The smallest accepted `GRIPSIZE` value in logical pixels.
pub const GRIP_SIZE_MIN: u32 = 1;
/// The largest accepted `GRIPSIZE` value in logical pixels.
pub const GRIP_SIZE_MAX: u32 = 255;
/// The smallest half-extent (in logical pixels) a press may hit a handle with.
///
/// A hit-only floor: the marker is always drawn at the configured size, so a
/// sub-pixel square stays visible while still being clickable.
pub const GRIP_HIT_MIN_HALF_EXTENT_DIP: f64 = 1.0;

/// Whether `size` is a legal `GRIPSIZE` value (`1..=255` logical pixels).
///
/// The schema validator is the authority for the persisted preference; this is
/// the same predicate for the model-level callers and its tests.
#[must_use]
pub fn grip_size_is_valid(size: u32) -> bool {
    (GRIP_SIZE_MIN..=GRIP_SIZE_MAX).contains(&size)
}

/// Half the world-space side of the grip square for `size_dip` logical pixels.
///
/// `world_per_px` is the view's world units per logical pixel
/// (`cad_app::Viewport::world_per_px`). The result is `size/2 * world_per_px`:
/// the **single** derivation shared by the drawn marker and the hit radius.
///
/// A degenerate scale (non-finite or `<= 0`) or a zero size has no world size
/// domain and yields `0.0`, which both consumers read as "no grip geometry" —
/// an explicit empty result rather than a fabricated size. Callers must not
/// substitute a default of their own.
#[must_use]
pub fn grip_half_extent_world(size_dip: u32, world_per_px: f64) -> f64 {
    if !world_per_px.is_finite() || world_per_px <= 0.0 || size_dip == 0 {
        return 0.0;
    }
    f64::from(size_dip) * 0.5 * world_per_px
}

/// The world-space **hit** radius for a grip of `size_dip` logical pixels.
///
/// This is [`grip_half_extent_world`] floored at
/// [`GRIP_HIT_MIN_HALF_EXTENT_DIP`], in the same world units: the drawn square
/// and the press region are the same geometry unless the square is smaller than
/// one logical pixel half-side, in which case the floor is what keeps it
/// clickable. A degenerate scale still yields `0.0` (no hit domain at all), so
/// the floor is never applied to an unmeasurable view.
#[must_use]
pub fn grip_hit_half_extent_world(size_dip: u32, world_per_px: f64) -> f64 {
    let half = grip_half_extent_world(size_dip, world_per_px);
    if half <= 0.0 {
        return 0.0;
    }
    half.max(GRIP_HIT_MIN_HALF_EXTENT_DIP * world_per_px)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_range_and_default_value_are_the_documented_ones() {
        assert_eq!(GRIP_SIZE_DEFAULT, 5);
        assert_eq!(GRIP_SIZE_MIN, 1);
        assert_eq!(GRIP_SIZE_MAX, 255);
        assert!(grip_size_is_valid(GRIP_SIZE_DEFAULT));
        for size in [GRIP_SIZE_MIN, 5, 100, GRIP_SIZE_MAX] {
            assert!(grip_size_is_valid(size), "{size} must be legal");
        }
        // `0` is not a size: it would draw nothing and be unhittable.
        for size in [0, GRIP_SIZE_MAX + 1, u32::MAX] {
            assert!(!grip_size_is_valid(size), "{size} must be refused");
        }
    }

    #[test]
    fn the_half_extent_is_half_the_size_in_logical_pixels() {
        // 5 DIP at 0.1 world units per pixel => a 0.25-unit half-extent, i.e. a
        // 0.5-unit (5-pixel) square.
        assert!((grip_half_extent_world(5, 0.1) - 0.25).abs() < 1e-12);
        // The same size at double the scale is exactly twice as large in world
        // units, so the square keeps a constant on-screen size.
        let small = grip_half_extent_world(5, 0.1);
        let large = grip_half_extent_world(5, 0.2);
        assert!((large / small - 2.0).abs() < 1e-12);
        // And doubling the configured size doubles the drawn square.
        assert!((grip_half_extent_world(10, 0.1) / small - 2.0).abs() < 1e-12);
        // The extremes of the documented range stay finite and positive.
        assert!(grip_half_extent_world(GRIP_SIZE_MIN, 1.0) > 0.0);
        assert!((grip_half_extent_world(GRIP_SIZE_MAX, 1.0) - 127.5).abs() < 1e-12);
    }

    #[test]
    fn a_degenerate_scale_or_a_zero_size_has_no_world_extent() {
        for scale in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(
                grip_half_extent_world(5, scale),
                0.0,
                "scale {scale} has no size domain"
            );
            assert_eq!(
                grip_hit_half_extent_world(5, scale),
                0.0,
                "the hit floor is never applied to an unmeasurable view: {scale}"
            );
        }
        assert_eq!(grip_half_extent_world(0, 0.1), 0.0);
        assert_eq!(grip_hit_half_extent_world(0, 0.1), 0.0);
    }

    #[test]
    fn the_hit_radius_is_the_drawn_half_extent_until_the_one_pixel_floor() {
        // At the default size the two consumers read the very same number.
        for scale in [0.001, 0.1, 1.0, 37.5] {
            assert_eq!(
                grip_hit_half_extent_world(GRIP_SIZE_DEFAULT, scale),
                grip_half_extent_world(GRIP_SIZE_DEFAULT, scale),
                "drawn size and hit radius agree at scale {scale}"
            );
        }
        // A 1 DIP grip draws a 0.5-pixel half-side but hits at the 1-pixel floor;
        // 3 DIP (1.5-pixel half) is already above it and stays identical.
        assert_eq!(grip_half_extent_world(1, 1.0), 0.5);
        assert_eq!(grip_hit_half_extent_world(1, 1.0), 1.0);
        assert_eq!(grip_half_extent_world(3, 1.0), 1.5);
        assert_eq!(grip_hit_half_extent_world(3, 1.0), 1.5);
        // The floor is expressed in logical pixels, so it scales with the view
        // exactly like the drawn square does.
        assert!((grip_hit_half_extent_world(1, 0.25) - 0.25).abs() < 1e-12);
    }
}
