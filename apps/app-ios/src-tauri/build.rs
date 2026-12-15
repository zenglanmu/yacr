//! Tauri build helper for the iOS host (`apps/app-ios/src-tauri`).
//!
//! For an **iOS target** this generates the Tauri context from
//! `tauri.conf.json` and exports the mobile cfg aliases the entry point macro
//! uses. Build scripts are compiled for the **host**, so `tauri-build` is an
//! ordinary build-dependency; the real work is gated on the **target** os
//! (`CARGO_CFG_TARGET_OS`). A Linux host check or the wasm `--lib` gate never
//! generates a Tauri context for this crate.

fn main() {
    println!("cargo:rerun-if-changed=tauri.conf.json");
    println!("cargo:rerun-if-changed=icons/icon.png");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("ios") {
        // `tauri_build::build()` panics on a real configuration error; there is
        // deliberately no silent fallback to a context-less library.
        tauri_build::build();
    }
}
