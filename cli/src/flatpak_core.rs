//! Shared Flatpak core from the desktop app. Only the Tauri-free modules are included.
#[path = "../../src-tauri/src/flatpak/catalog.rs"]
pub mod catalog;
#[path = "../../src-tauri/src/flatpak/id.rs"]
pub mod id;
#[path = "../../src-tauri/src/flatpak/parse.rs"]
pub mod parse;
#[path = "../../src-tauri/src/flatpak/policy.rs"]
pub mod policy;
#[path = "../../src-tauri/src/flatpak/runner.rs"]
pub mod runner;
