//! Late `nativeAssetsReady` asset-directory refresh for the Android tick.

use super::{CAD, CAD_ENV};

/// Re-read the announced asset directories while no session exists yet.
///
/// `nativeAssetsReady` is posted from the Android UI thread and may land after
/// `setup` built the composition. A session's `HostOptions` are fixed once it is
/// built, and a missing font/image package would then be an explicit resource gap
/// in the session's own state, never a silent success.
pub(super) fn refresh_option_dirs() {
    if CAD.with(|cell| cell.borrow().is_none()) {
        let (fonts_dir, images_dir) = crate::platform::option_dirs();
        CAD_ENV.with(|cell| {
            if let Some(env) = cell.borrow_mut().as_mut() {
                env.options.fonts_dir = fonts_dir;
                env.options.images_dir = images_dir;
            }
        });
    }
}
