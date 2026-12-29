
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_file_limit_is_eight_gibibytes_on_64_bit_targets() {
        #[cfg(target_pointer_width = "64")]
        assert_eq!(
            ImportLimits::default().max_file_bytes,
            8 * 1024 * 1024 * 1024
        );
        #[cfg(not(target_pointer_width = "64"))]
        assert_eq!(ImportLimits::default().max_file_bytes, u32::MAX as usize);
        assert_eq!(
            ImportLimits::default().max_file_bytes,
            DEFAULT_MAX_FILE_BYTES
        );
    }
}
