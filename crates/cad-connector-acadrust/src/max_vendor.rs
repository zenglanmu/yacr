
/// Upper bound of records copied into one pass.
pub const MAX_VENDOR_RECORDS: usize = 200_000;

/// Upper bound of the sum of copied stream bytes.
pub const MAX_VENDOR_BYTES: usize = 256 * 1024 * 1024;

/// Upper bound of one stream (main/text/handle) copied from a record.
pub const MAX_VENDOR_STREAM_BYTES: usize = 16 * 1024 * 1024;
