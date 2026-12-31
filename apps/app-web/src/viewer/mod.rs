//! The browser **read-only CAD viewer** (the deployed Web bundle).
//!
//! The Web carrier no longer runs the full desktop `CadSession` command router.
//! It opens the supported upload formats (`.ymodel`, DWG, DXF through the
//! existing importer), presents the derived display scene, and supports the
//! read-only subset: pan / zoom / FIT, click selection and the property rows of
//! the selected entity. Every editing path is absent by construction and the
//! wire transport refuses mutating commands by name.
//!
//! Raster images the document owns (bundled `BundledKind::Image` resources such
//! as a `GEOMAPIMAGE` online-map PNG, plus mesh base-colour/PBR textures) decode
//! with the pure-Rust decoder in `cad-resources` and upload to the WebGL2 image
//! pass (`Renderer::upload_images`, `Renderer::upload_mesh_textures`). The
//! carrier has no filesystem: a file-based `Image.file` key the document does
//! not carry stays an explicit `image.unresolved` report entry and the provider
//! draws only its frame, never a placeholder.

pub mod document;
pub mod error;
pub mod input;
pub mod status;

#[cfg(target_arch = "wasm32")]
pub mod session;
#[cfg(target_arch = "wasm32")]
pub mod wasm;
