
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_freehand_sampler_keeps_the_step_and_decimates_at_the_cap() {
        // The FREEHAND gesture and the lasso share this sampler, so the policy
        // pinned here is the one both use: sub-2px jitter is dropped, a finite
        // sample at or past the step is kept, a non-finite position never
        // poisons the path, and reaching the cap halves the resolution instead
        // of truncating the tail.
        let mut gesture = LassoGesture::new([0.0, 0.0]);
        gesture.push_sample([1.0, 0.0]);
        assert_eq!(gesture.path.len(), 1, "a sub-2px move is the same position");
        gesture.push_sample([2.0, 0.0]);
        assert_eq!(gesture.path.len(), 2, "a 2px move is a new sample");
        gesture.push_sample([f64::NAN, 0.0]);
        assert_eq!(gesture.path.len(), 2, "a non-finite sample is ignored");

        while gesture.path.len() < LASSO_MAX_SAMPLES {
            let last = *gesture.path.last().expect("the path is never empty");
            gesture.push_sample([last[0] + 2.0, last[1]]);
        }
        assert_eq!(gesture.path.len(), LASSO_MAX_SAMPLES);
        let tail = *gesture.path.last().expect("the path is never empty");
        let next = [tail[0] + 2.0, tail[1]];
        gesture.push_sample(next);
        assert!(
            gesture.path.len() <= LASSO_MAX_SAMPLES / 2 + 2,
            "the cap halves the path, got {}",
            gesture.path.len()
        );
        assert_eq!(
            *gesture.path.last().expect("the path is never empty"),
            next,
            "the newest sample survives the decimation"
        );
        assert_eq!(gesture.path[0], [0.0, 0.0], "the press is kept");
    }
}
