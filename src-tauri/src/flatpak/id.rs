pub(super) fn valid_app_id(id: &str) -> bool {
    if id.len() > 255 {
        return false;
    }
    let parts: Vec<_> = id.split('.').collect();
    parts.len() >= 3
        && parts.iter().enumerate().all(|(index, part)| {
            part.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
                && part.bytes().all(|b| {
                    b.is_ascii_alphanumeric()
                        || b == b'_'
                        || (index + 1 == parts.len() && b == b'-')
                })
        })
}

#[cfg(test)]
mod tests {
    use super::valid_app_id;

    #[test]
    fn accepts_catalog_ids() {
        for id in ["org.videolan.VLC", "org.kde.krita"] {
            assert!(valid_app_id(id));
        }
    }

    #[test]
    fn rejects_options_refs_and_invalid_ids() {
        for id in [
            "--user",
            "org.kde..krita",
            "org.kde.krita/stable",
            "org.kde.krita;",
            "org.kde.krita\n",
        ] {
            assert!(!valid_app_id(id));
        }
    }
}
