//! Shared Flatpak core from the desktop app. Only the Tauri-free modules are included.
#[path = "../../core/flatpak/catalog.rs"]
pub mod catalog;
#[path = "../../core/flatpak/id.rs"]
pub mod id;
#[path = "../../core/flatpak/parse.rs"]
pub mod parse;
#[path = "../../core/flatpak/policy.rs"]
pub mod policy;
#[path = "../../core/flatpak/runner.rs"]
pub mod runner;
