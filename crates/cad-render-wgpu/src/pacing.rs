//! Time-driven adaptive page-budget controller (pure; no wgpu types).
//!
//! The page budget used to be a static [`FrameBudget`] (8M vertices / 2M
//! triangles). Measured on `fixtures/complex-test.dwg` a progressive page spent
//! `cpu_ms + wait_ms = 27.7` per frame, which is not a frame anymore, and the
//! settled frame was reached only after many pages. The product accepted
//! incomplete frames during camera motion, so the page size may adapt; the
//! settled frame must not change (the cursor still walks the whole ordered
//! scene, see [`crate::Renderer`]).
//!
//! This module is the whole decision surface:
//!
//! * the signal is the **renderer-measured** `cpu_ms + wait_ms` of an observed
//!   frame, never tick-to-tick wall intervals (those are vsync-quantised and
//!   drive a limit cycle);
//! * an EWMA (`0.25 * new + 0.75 * old`) smooths the signal; the first
//!   observation seeds it, so there is no shrink before the third observed
//!   frame;
//! * a ±5% deadband ignores noise around the target;
//! * `cost > target * 1.05` for **2** consecutive frames multiplies the scale
//!   by `0.75` (fast down);
//! * `cost < target * 0.95` for **8** consecutive frames multiplies it by
//!   `1.08` (slow up);
//! * a direction change resets the opposite streak;
//! * `scale ∈ [0.05, 4.0]` and applies to `max_vertices` *and* `max_triangles`
//!   (keeping their ratio); `max_bytes` is left untouched.
//!
//! [`step`] is a pure function of `(state, sample)`, so the adaptation is unit
//! tested without a GPU.

#![allow(unused_imports, unused_macros)]
use cad_scene::FrameBudget;

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(cost_ms: f64) -> Sample {
        Sample {
            cpu_ms: cost_ms,
            wait_ms: 0.0,
            accepted: 1,
            restart: false,
        }
    }

    #[test]
    fn canonical_budget_matches_the_product_ceiling() {
        let budget = canonical_budget(1.0);
        assert_eq!(budget.max_vertices, 32_000_000);
        assert_eq!(budget.max_triangles, 8_000_000);
        assert_eq!(budget.max_bytes, usize::MAX);
    }

    #[test]
    fn apply_scale_preserves_the_ratio_and_the_byte_limit() {
        let ceiling = FrameBudget {
            max_vertices: 32_000_000,
            max_triangles: 8_000_000,
            max_bytes: 4_000_000,
        };
        let half = apply_scale(&ceiling, 0.5);
        assert_eq!(half.max_vertices, 16_000_000);
        assert_eq!(half.max_triangles, 4_000_000);
        assert_eq!(
            half.max_bytes, 4_000_000,
            "byte semantics must not be scaled"
        );
        // The 4:1 vertex/triangle ratio is preserved.
        assert_eq!(
            half.max_vertices / half.max_triangles,
            ceiling.max_vertices / ceiling.max_triangles
        );
        // Over-large scale saturates instead of overflowing.
        let huge = apply_scale(
            &FrameBudget {
                max_vertices: usize::MAX,
                max_triangles: usize::MAX,
                max_bytes: usize::MAX,
            },
            4.0,
        );
        assert_eq!(huge.max_vertices, usize::MAX);
        assert_eq!(huge.max_triangles, usize::MAX);
    }

    #[test]
    fn first_observation_seeds_without_shrinking() {
        let (state, budget) = step(PacingState::default(), sample(100.0));
        assert!(state.seeded);
        assert_eq!(state.cost_ema_ms, 100.0);
        assert_eq!(state.scale, 1.0, "seeding must not adapt the scale");
        assert_eq!(budget.max_vertices, 32_000_000);
    }

    #[test]
    fn no_shrink_before_the_third_observed_frame() {
        let mut state = PacingState::default();
        // Observation 1 seeds.
        (state, _) = step(state, sample(50.0));
        // Observation 2 is a single over-target sample: one streak, no shrink.
        (state, _) = step(state, sample(50.0));
        assert_eq!(state.scale, 1.0, "one over-target frame must not shrink");
        assert_eq!(state.over_streak, 1);
        // Observation 3 is the second consecutive over-target sample: shrink.
        (state, _) = step(state, sample(50.0));
        assert_eq!(state.over_streak, 0);
        assert!((state.scale - DOWN_GAIN).abs() < f64::EPSILON);
    }

    /// A seeded state with a chosen cost EMA, so a sample of the same cost holds
    /// the EMA exactly (the EWMA-lag-free way to test the classification).
    fn seeded_with(ema: f64, over: u32, under: u32) -> PacingState {
        PacingState {
            scale: 1.0,
            cost_ema_ms: ema,
            target_ms: 10.0,
            over_streak: over,
            under_streak: under,
            seeded: true,
        }
    }

    #[test]
    fn two_over_frames_shrink_and_eight_under_frames_grow() {
        let mut state = seeded_with(20.0, 0, 0);
        (state, _) = step(state, sample(20.0)); // over streak 1
        assert_eq!(state.over_streak, 1);
        assert_eq!(state.scale, 1.0, "one over frame must not shrink");
        (state, _) = step(state, sample(20.0)); // over streak 2 -> fast down
        assert!((state.scale - 0.75).abs() < 1e-12, "scale {}", state.scale);
        assert_eq!(state.over_streak, 0);
        // Under-target: seven consecutive frames must not grow; the eighth does.
        let mut state = seeded_with(5.0, 0, 0);
        for _ in 0..7 {
            (state, _) = step(state, sample(5.0));
        }
        assert_eq!(state.under_streak, 7);
        assert_eq!(state.scale, 1.0, "seven under frames must not grow");
        (state, _) = step(state, sample(5.0));
        assert!(
            (state.scale - UP_GAIN).abs() < 1e-12,
            "scale {}",
            state.scale
        );
        assert_eq!(state.under_streak, 0);
    }

    #[test]
    fn deadband_neither_shrinks_nor_grows() {
        let mut state = PacingState::new(10.0);
        (state, _) = step(state, sample(10.0)); // seed
        for _ in 0..50 {
            (state, _) = step(state, sample(10.4)); // inside [9.5, 10.5]
        }
        assert_eq!(state.scale, 1.0);
        assert_eq!(state.over_streak, 0);
        assert_eq!(state.under_streak, 0);
    }

    #[test]
    fn settle_boost_raises_the_scale_and_keeps_the_cost_model() {
        let shrunken = PacingState {
            scale: 0.05,
            cost_ema_ms: 7.0,
            target_ms: 13.0,
            over_streak: 2,
            under_streak: 3,
            seeded: true,
        };
        let boosted = boost_scale(shrunken);
        assert_eq!(boosted.scale, 1.0, "a shrunk settle uses the ceiling");
        assert_eq!(boosted.cost_ema_ms, 7.0, "cost knowledge is retained");
        assert!(boosted.seeded, "the EMA stays seeded");
        assert_eq!(boosted.target_ms, 13.0);
        assert_eq!(boosted.over_streak, 0, "stale streaks must not carry over");
        assert_eq!(boosted.under_streak, 0);
        // An already-larger scale is never lowered by the boost.
        assert_eq!(
            boost_scale(PacingState {
                scale: 1.5,
                ..shrunken
            })
            .scale,
            1.5
        );
        assert_eq!(
            boost_scale(PacingState {
                scale: 4.0,
                ..shrunken
            })
            .scale,
            4.0
        );
    }

    #[test]
    fn direction_change_resets_the_opposite_streak() {
        // An under-target observation after over-streak frames clears the over
        // streak (and starts the under streak).
        let (state, _) = step(seeded_with(5.0, 1, 0), sample(5.0));
        assert_eq!(state.over_streak, 0, "over streak must reset");
        assert_eq!(state.under_streak, 1);
        // An over-target observation after under-streak frames clears the under
        // streak (and starts the over streak).
        let (state, _) = step(seeded_with(20.0, 0, 3), sample(20.0));
        assert_eq!(state.under_streak, 0, "under streak must reset");
        assert_eq!(state.over_streak, 1);
    }

    #[test]
    fn zero_accepted_is_not_an_observation() {
        let mut state = PacingState::default();
        (state, _) = step(state, sample(10.0)); // seed
        let before = state;
        let (state, _) = step(
            state,
            Sample {
                cpu_ms: 1_000.0,
                wait_ms: 1_000.0,
                accepted: 0,
                restart: false,
            },
        );
        assert_eq!(
            state, before,
            "a page that drew nothing is not a cost sample"
        );
    }

    #[test]
    fn restart_seeds_from_the_current_frame_and_does_not_adapt() {
        let mut state = PacingState::default();
        (state, _) = step(state, sample(100.0));
        (state, _) = step(state, sample(100.0));
        assert_eq!(state.scale, 1.0);
        assert_eq!(state.over_streak, 1);
        let (state, _) = step(
            state,
            Sample {
                cpu_ms: 4.0,
                wait_ms: 0.0,
                accepted: 3,
                restart: true,
            },
        );
        assert_eq!(state.cost_ema_ms, 4.0, "a restart reseeds the cost EMA");
        assert_eq!(state.over_streak, 0, "a restart clears stale streaks");
        assert_eq!(state.scale, 1.0);
    }

    #[test]
    fn scale_clamps_to_the_documented_range() {
        let mut state = PacingState::new(1.0);
        (state, _) = step(state, sample(1_000.0)); // seed
        for _ in 0..1_000 {
            let (next, _) = step(state, sample(1_000.0));
            state = next;
        }
        assert!((state.scale - MIN_SCALE).abs() < f64::EPSILON);
        for _ in 0..1_000 {
            let (next, _) = step(state, sample(0.0));
            state = next;
        }
        assert!((state.scale - MAX_SCALE).abs() < f64::EPSILON);
    }

    #[test]
    fn apply_scale_clamps_out_of_range_and_non_finite_scales() {
        let ceiling = FrameBudget {
            max_vertices: 32_000_000,
            max_triangles: 8_000_000,
            max_bytes: usize::MAX,
        };
        assert_eq!(apply_scale(&ceiling, 0.0001).max_vertices, 1_600_000);
        assert_eq!(apply_scale(&ceiling, 100.0).max_vertices, 128_000_000);
        assert_eq!(apply_scale(&ceiling, f64::NAN), apply_scale(&ceiling, 1.0));
        // A tiny injectable ceiling never collapses to zero (which would make
        // no batch fit even at the floor).
        let tiny = FrameBudget {
            max_vertices: 1,
            max_triangles: 1,
            max_bytes: usize::MAX,
        };
        assert_eq!(apply_scale(&tiny, MIN_SCALE).max_vertices, 1);
    }

    /// Deterministic pseudo-random jitter in `[-3, 3]` (an LCG, no dependency).
    fn jitter(seed: &mut u64) -> f64 {
        *seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((*seed >> 33) % 7) as f64 - 3.0
    }

    /// On a repeated, vsync-quantised cost trace (cost proportional to the
    /// current page scale, ±3 ms jitter folded to 0.5 ms), the controller must
    /// settle instead of oscillating unboundedly.
    #[test]
    fn quantised_cost_trace_has_bounded_scale_oscillation() {
        let mut state = PacingState::default();
        let mut seed = 0x1234_5678_u64;
        let mut previous = state.scale;
        let mut directions: Vec<i32> = Vec::new();
        let mut settled: Vec<f64> = Vec::new();
        for frame in 0..200 {
            // A page under a larger budget costs proportionally more: this closes
            // the loop the way a real renderer's page cost does.
            let raw = (20.0 * state.scale + jitter(&mut seed)).max(1.0);
            let quantised = (raw * 2.0).round() / 2.0;
            let (next, _) = step(state, sample(quantised));
            state = next;
            let direction = if state.scale > previous + 1e-12 {
                1
            } else if state.scale < previous - 1e-12 {
                -1
            } else {
                0
            };
            if direction != 0 {
                directions.push(direction);
            }
            previous = state.scale;
            if frame >= 50 {
                settled.push(state.scale);
            }
        }
        let flips = directions
            .windows(2)
            .filter(|pair| pair[0] != pair[1])
            .count();
        // 100 settled frames (frames 100..200) must not flap more than 8 times.
        let flips_per_100 = flips as f64 / 2.0;
        assert!(
            flips_per_100 <= 8.0,
            "controller oscillates: {flips_per_100} direction changes per 100 frames"
        );
        let min = settled.iter().copied().fold(f64::INFINITY, f64::min);
        let max = settled.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        assert!(
            min >= 0.4 && max <= 0.8,
            "steady-state scale escaped its band: [{min}, {max}]"
        );
        assert!(
            state.seeded && state.cost_ema_ms.is_finite(),
            "controller must stay in a valid state"
        );
    }
}
mod default_max_vertices;
pub use default_max_vertices::{
    apply_scale, boost_scale, canonical_budget, sanitize_target_ms, step, PacingMode, PacingState,
    Sample, DEFAULT_MAX_BYTES, DEFAULT_MAX_TRIANGLES, DEFAULT_MAX_VERTICES, DEFAULT_TARGET_MS,
    DOWN_GAIN, EWMA_NEW_WEIGHT, MAX_SCALE, MIN_SCALE, OVER_STREAK_LIMIT, OVER_THRESHOLD,
    PACING_FLOOR_REASON, UNDER_STREAK_LIMIT, UNDER_THRESHOLD, UP_GAIN,
};
pub(crate) use default_max_vertices::{sanitize_ms, scaled_limit};
