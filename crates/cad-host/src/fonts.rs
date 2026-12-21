//! Host resource installation: shaping fonts and raster images.
//!
//! The shared open funnel is platform-general, but *how* a drawing's resources
//! are resolved is not: the desktop reads a sibling `fonts/`/`images/` package
//! plus a system default face, Android reads APK assets, the browser fetches over
//! the network. [`HostResources`] is that platform strategy; the core never
//! imports a platform type.
#![allow(unused_imports, unused_macros)]
use super::*;

use cad_platform::NamedFileError;
use std::path::Path;

#[cfg(test)]
mod tests {
    use super::*;
    use cad_resources::image_resource_key;

    fn keys(references: &[&str]) -> std::collections::BTreeSet<cad_resources::ResourceKey> {
        references
            .iter()
            .map(|reference| image_resource_key(reference).unwrap())
            .collect()
    }

    #[test]
    fn image_keys_changed_only_when_the_reference_set_differs() {
        let empty = keys(&[]);
        let one = keys(&["textures/logo.png"]);
        assert!(!image_keys_changed(&empty, &keys(&[])));
        assert!(!image_keys_changed(&one, &keys(&["textures/LOGO.PNG"])));
        assert!(image_keys_changed(&empty, &one));
        assert!(image_keys_changed(&one, &empty));
        assert!(image_keys_changed(&one, &keys(&["textures/other.png"])));
    }
}
mod host_resources;
mod load_font_engine;
#[cfg(not(target_arch = "wasm32"))]
pub use host_resources::DesktopResources;
pub(crate) use host_resources::{image_keys_changed, requested_image_keys, RESOURCE_FAILED_STATUS};
pub use host_resources::{HostDrawingFileError, HostResources, UnsupportedResources};
