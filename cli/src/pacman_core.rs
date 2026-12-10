//! Shared pacman/AUR core from the desktop app (no Tauri parts).
#[path = "../../src-tauri/src/pacman/aur.rs"]
pub mod aur;
#[path = "../../src-tauri/src/pacman/categories.rs"]
pub mod categories;
#[path = "../../src-tauri/src/pacman/exec.rs"]
pub mod exec;
#[path = "../../src-tauri/src/pacman/parse.rs"]
pub mod parse;
