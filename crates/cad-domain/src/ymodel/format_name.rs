
/// Container name written into `manifest.json`.
pub const FORMAT_NAME: &str = "ymodel";

/// The `Read.Write` version this build understands. Read and write are equal:
/// the gate is an **equality** gate tied to the entry codec (`codec.rs`/`read.rs`
/// in `cad-store-zip`), not a minimum.
///
/// `2` changed the payload of every modelled zip entry from deflated JSON to one
/// RFC 8878 zstd frame in a `Stored` entry, and added the manifest's `codec` /
/// `len_c` fields plus a `sha256_c` this build computes and verifies before
/// decompression. A version-1 archive has a different entry codec this build does
/// not carry, so it is refused with [`markers::UNSUPPORTED_VERSION`] and must be
/// re-imported from its source document. `write` is the version it emits.
pub const FORMAT_READ: u32 = 2;
pub const FORMAT_WRITE: u32 = 2;
