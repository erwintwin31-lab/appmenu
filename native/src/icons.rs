//! Icons, 1:1 from the web frontend (src/app.js, src/store-linux.js). Stroke icons, 24x24.
// Generated from the JS sources; edit there and regenerate.

pub fn path(name: &str) -> &'static str {
    match name {
        "home" => r##"<path d="M3 11l9-8 9 8v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z"/>"##,
        "grid" => {
            r##"<rect x="3" y="3" width="18" height="18" rx="3"/><path d="M3 12h18M12 3v18"/>"##
        }
        "star" => {
            r##"<path d="M12 3l2.7 5.6 6.1.8-4.5 4.2 1.1 6.1L12 16.8 6.6 19.7l1.1-6.1L3.2 9.4l6.1-.8z"/>"##
        }
        "search" => r##"<circle cx="11" cy="11" r="7"/><path d="M21 21l-4.3-4.3"/>"##,
        "file" => {
            r##"<path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z"/><path d="M14 3v5h5"/>"##
        }
        "folder" => {
            r##"<path d="M3 6a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"##
        }
        "box" => r##"<path d="M21 8l-9-5-9 5v8l9 5 9-5z"/><path d="M3 8l9 5 9-5M12 13v8"/>"##,
        "shield" => r##"<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/>"##,
        "gear" => {
            r##"<circle cx="12" cy="12" r="3"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M19 5l-2 2M7 17l-2 2"/>"##
        }
        "check" => r##"<path d="M5 12l5 5 9-10"/>"##,
        "plus" => r##"<path d="M12 5v14M5 12h14"/>"##,
        "chev" => r##"<path d="M9 6l6 6-6 6"/>"##,
        // Wie `.ls-back svg { transform: rotate(180deg) }` im Web-Store.
        "chevl" => r##"<path d="M15 6l-6 6 6 6"/>"##,
        "chevd" => r##"<path d="M6 9l6 6 6-6"/>"##,
        "ext" => r##"<path d="M7 17L17 7M8 7h9v9"/>"##,
        "sun" => {
            r##"<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M2 12h2M20 12h2M5 5l1.5 1.5M17.5 17.5L19 19M19 5l-1.5 1.5M6.5 17.5L5 19"/>"##
        }
        "sl" => {
            r##"<path d="M4 7h10M18 7h2M4 17h2M10 17h10"/><circle cx="16" cy="7" r="2"/><circle cx="8" cy="17" r="2"/>"##
        }
        "kb" => {
            r##"<rect x="2" y="6" width="20" height="12" rx="2"/><path d="M6 10h.01M10 10h.01M14 10h.01M18 10h.01M7 14h10"/>"##
        }
        "lap" => r##"<rect x="4" y="5" width="16" height="11" rx="1.5"/><path d="M2 19h20"/>"##,
        "list" => r##"<path d="M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01"/>"##,
        "lock" => {
            r##"<rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/>"##
        }
        "hash" => r##"<path d="M5 9h14M5 15h14M10 4L8 20M16 4l-2 16"/>"##,
        "circ" => r##"<circle cx="12" cy="12" r="9"/>"##,
        "win" => {
            r##"<rect x="3" y="3" width="8" height="8" rx="1"/><rect x="13" y="3" width="8" height="8" rx="1"/><rect x="3" y="13" width="8" height="8" rx="1"/><rect x="13" y="13" width="8" height="8" rx="1"/>"##
        }
        "store" => {
            r##"<path d="M4 7h16l-1.2 11.2A2 2 0 0 1 16.8 20H7.2a2 2 0 0 1-2-1.8z"/><path d="M9 7V6a3 3 0 0 1 6 0v1"/>"##
        }
        "up" => r##"<path d="M12 20V9M7 14l5-5 5 5M5 4h14"/>"##,
        "down" => r##"<path d="M12 4v11M7 10l5 5 5-5M5 20h14"/>"##,
        "spark" => r##"<path d="M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z"/>"##,
        "play" => r##"<path d="M8 5l11 7-11 7z"/>"##,
        "trash" => r##"<path d="M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3"/>"##,
        "tag" => r##"<path d="M3 12V4h8l10 10-8 8z"/><circle cx="7.5" cy="7.5" r="1.5"/>"##,
        "dl" => r##"<path d="M12 4v11M7 10l5 5 5-5M5 20h14"/>"##,
        _ => r##"<circle cx="12" cy="12" r="8"/>"##,
    }
}
