//! Pure-Rust, wasm-safe point-cloud decoding.
//!
//! File-based point clouds (LAS, PLY, PCD, XYZ/ASC, PTS, PTX, CSV) are decoded
//! into a bounded vertex list with optional RGB colours. The decoder is
//! deliberately strict: every unsupported, empty, malformed, oversized or
//! compressed input is a stable named refusal and a truncated payload is never
//! silently accepted or shortened.
//!
//! The maximum vertex count is [`POINT_CLOUD_MAX_POINTS`]. When a container
//! header declares a point count the limit is checked before the output buffer
//! is allocated; streaming decoders check it before every push, so a lying
//! header cannot grow memory without bound.

use cad_domain::{CadError, CadResult, Point3};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Arc;

mod las;
mod pcd;
mod ply;
mod text;

/// A standalone point-cloud encoding this crate can decode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointCloudFormat {
    /// ASPRS LAS 1.0–1.4 uncompressed point data.
    Las,
    /// Stanford PLY vertex data (a PLY with faces belongs to the mesh connector).
    Ply,
    /// Point Cloud Library PCD (`ascii` and `binary`).
    Pcd,
    /// Whitespace-separated XYZ/ASC text points.
    Xyz,
    /// Leica PTS text points (optional leading count).
    Pts,
    /// Leica PTX text points (leading count and 4×4 matrix).
    Ptx,
    /// Comma/semicolon-separated point rows.
    Csv,
}

impl PointCloudFormat {
    /// Canonical lowercase file extension for this format.
    pub fn extension(self) -> &'static str {
        match self {
            PointCloudFormat::Las => "las",
            PointCloudFormat::Ply => "ply",
            PointCloudFormat::Pcd => "pcd",
            PointCloudFormat::Xyz => "xyz",
            PointCloudFormat::Pts => "pts",
            PointCloudFormat::Ptx => "ptx",
            PointCloudFormat::Csv => "csv",
        }
    }

    /// Human-readable format label.
    pub fn label(self) -> &'static str {
        match self {
            PointCloudFormat::Las => "LAS point cloud",
            PointCloudFormat::Ply => "PLY point cloud",
            PointCloudFormat::Pcd => "PCD point cloud",
            PointCloudFormat::Xyz => "XYZ/ASC point cloud",
            PointCloudFormat::Pts => "PTS point cloud",
            PointCloudFormat::Ptx => "PTX point cloud",
            PointCloudFormat::Csv => "CSV point cloud",
        }
    }
}

/// A decoded point cloud with incrementally computed bounds.
#[derive(Debug, Clone, PartialEq)]
pub struct DecodedPointCloud {
    pub format: PointCloudFormat,
    pub points: Vec<Point3>,
    /// RGB from the source; a grayscale fallback when only intensity/scalar
    /// exists; `None` when the source carried neither colour nor intensity.
    pub colors: Option<Vec<[u8; 3]>>,
    pub bounds: (Point3, Point3),
    pub point_count: usize,
    pub notes: Vec<String>,
}

/// Hard upper bound on decoded points; headers exceeding it are refused up
/// front and streaming decoders refuse before pushing point number N+1.
pub const POINT_CLOUD_MAX_POINTS: usize = 5_000_000;

/// Stable named refusal helpers. Every error message starts with one of the
/// documented `pointcloud.*` markers.
pub(crate) fn err_unsupported_format(detail: impl Into<String>) -> CadError {
    CadError::Unsupported(format!("pointcloud.unsupported_format: {}", detail.into()))
}

pub(crate) fn err_unsupported_compression(detail: impl Into<String>) -> CadError {
    CadError::Unsupported(format!(
        "pointcloud.unsupported_compression: {}",
        detail.into()
    ))
}

pub(crate) fn err_empty(detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("pointcloud.empty: {}", detail.into()))
}

pub(crate) fn err_corrupt(detail: impl Into<String>) -> CadError {
    CadError::CorruptData(format!("pointcloud.corrupt: {}", detail.into()))
}

pub(crate) fn err_limit(detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("pointcloud.limit: {}", detail.into()))
}

/// Accumulates points, optional colours, bounds and notes while enforcing the
/// point limit and finite-coordinate invariant on every push.
pub(crate) struct PointCloudBuilder {
    format: PointCloudFormat,
    points: Vec<Point3>,
    colors: Option<Vec<[u8; 3]>>,
    min: Point3,
    max: Point3,
    notes: Vec<String>,
}

impl PointCloudBuilder {
    pub(crate) fn new(format: PointCloudFormat, declared: Option<usize>) -> CadResult<Self> {
        if let Some(count) = declared {
            if count > POINT_CLOUD_MAX_POINTS {
                return Err(err_limit(format!(
                    "header declares {count} points, limit is {POINT_CLOUD_MAX_POINTS}"
                )));
            }
        }
        let capacity = declared.unwrap_or(0).min(POINT_CLOUD_MAX_POINTS);
        Ok(Self {
            format,
            points: Vec::with_capacity(capacity),
            colors: None,
            min: Point3::default(),
            max: Point3::default(),
            notes: Vec::new(),
        })
    }

    pub(crate) fn note(&mut self, note: impl Into<String>) {
        self.notes.push(note.into());
    }

    pub(crate) fn push(&mut self, point: Point3, color: Option<[u8; 3]>) -> CadResult<()> {
        if !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite() {
            return Err(err_corrupt(format!(
                "non-finite coordinate at point {}",
                self.points.len()
            )));
        }
        if self.points.len() >= POINT_CLOUD_MAX_POINTS {
            return Err(err_limit(format!(
                "point count exceeds limit {POINT_CLOUD_MAX_POINTS}"
            )));
        }
        match color {
            Some(rgb) => {
                if self.colors.is_none() {
                    self.colors = Some(vec![[0, 0, 0]; self.points.len()]);
                }
                // Safe: just initialised above when it was `None`.
                if let Some(colors) = self.colors.as_mut() {
                    colors.push(rgb);
                }
            }
            None => {
                if let Some(colors) = self.colors.as_mut() {
                    colors.push([0, 0, 0]);
                }
            }
        }
        if self.points.is_empty() {
            self.min = point;
            self.max = point;
        } else {
            self.min.x = self.min.x.min(point.x);
            self.min.y = self.min.y.min(point.y);
            self.min.z = self.min.z.min(point.z);
            self.max.x = self.max.x.max(point.x);
            self.max.y = self.max.y.max(point.y);
            self.max.z = self.max.z.max(point.z);
        }
        self.points.push(point);
        Ok(())
    }

    pub(crate) fn finish(self) -> CadResult<DecodedPointCloud> {
        if self.points.is_empty() {
            return Err(err_empty(format!(
                "{} contains no points",
                self.format.label()
            )));
        }
        let point_count = self.points.len();
        Ok(DecodedPointCloud {
            format: self.format,
            points: self.points,
            colors: self.colors,
            bounds: (self.min, self.max),
            point_count,
            notes: self.notes,
        })
    }
}

/// True for a standalone point-cloud byte stream. PLY is claimed only when the
/// header declares no non-zero face element (a PLY with faces stays with the
/// existing mesh connector).
pub fn detect_point_cloud(bytes: &[u8]) -> Option<PointCloudFormat> {
    if bytes.is_empty() {
        return None;
    }
    if bytes.starts_with(b"LASF") {
        return Some(PointCloudFormat::Las);
    }
    if bytes.starts_with(b"ply") {
        return ply::detect_ply(bytes);
    }
    if pcd::looks_like_pcd(bytes) {
        return Some(PointCloudFormat::Pcd);
    }
    text::detect_text(bytes)
}

/// Decode bytes. `format_hint` wins when present (e.g. an explicit .pts/.xyz
/// attachment); otherwise detect from bytes.
pub fn decode_point_cloud(
    bytes: &[u8],
    format_hint: Option<PointCloudFormat>,
) -> CadResult<DecodedPointCloud> {
    if bytes.is_empty() {
        return Err(err_empty("empty byte stream"));
    }
    let format = match format_hint {
        Some(format) => format,
        None => detect_point_cloud(bytes)
            .ok_or_else(|| err_unsupported_format("unrecognized point-cloud byte stream"))?,
    };
    match format {
        PointCloudFormat::Las => las::decode_las(bytes),
        PointCloudFormat::Ply => ply::decode_ply(bytes),
        PointCloudFormat::Pcd => pcd::decode_pcd(bytes),
        PointCloudFormat::Xyz | PointCloudFormat::Pts | PointCloudFormat::Ptx => {
            text::decode_text(bytes, format)
        }
        PointCloudFormat::Csv => text::decode_csv(bytes),
    }
}

/// Content-addressed resource key `<sha256 first 32 lowercase hex>.<ext>` for
/// the point cloud bytes.
pub fn point_cloud_resource_key(bytes: &[u8], format: PointCloudFormat) -> String {
    let digest = Sha256::digest(bytes);
    let mut key = String::with_capacity(33 + format.extension().len());
    for byte in digest.iter().take(16) {
        use std::fmt::Write as _;
        // Writing to a String cannot fail.
        let _ = write!(key, "{byte:02x}");
    }
    key.push('.');
    key.push_str(format.extension());
    key
}

/// In-memory cache of decoded point clouds, keyed by the logical content-addressed
/// resource key. Mirrors [`crate::DecodedImageCache`]: no global state, shared
/// handles via `Arc`, and the representation layer reads it without touching raw
/// file bytes or re-decoding on every edit that does not change the resource.
#[derive(Default)]
pub struct DecodedPointCloudCache {
    entries: HashMap<crate::ResourceKey, Arc<DecodedPointCloud>>,
}

impl DecodedPointCloudCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, key: crate::ResourceKey, cloud: DecodedPointCloud) {
        self.entries.insert(key, Arc::new(cloud));
    }

    pub fn get(&self, key: &crate::ResourceKey) -> Option<Arc<DecodedPointCloud>> {
        self.entries.get(key).cloned()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests;
