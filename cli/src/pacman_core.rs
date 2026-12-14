//! Shared pacman/AUR core from the desktop app (no Tauri parts).
#[path = "../../core/pacman/aur.rs"]
pub mod aur;
#[path = "../../core/pacman/categories.rs"]
pub mod categories;
#[path = "../../core/pacman/exec.rs"]
pub mod exec;
#[path = "../../core/pacman/parse.rs"]
pub mod parse;
