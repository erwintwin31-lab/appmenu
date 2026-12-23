//! Clean up: Flatpak runtimes no app uses any more and orphaned packages.
//! Always shows the list first; packages are only removed when asked for.
use crate::{confirm, linux_pkg, linux_store, Context, Result};
use serde_json::{json, Value};

pub fn cleanup(packages: bool, dry_run: bool, yes: bool, ctx: &Context) -> Result<Value> {
    linux_store::refuse_root()?;
    let mut notes = Vec::new();
    let runtimes = linux_store::unused_runtimes(ctx).unwrap_or_else(|e| {
        notes.push(format!("Flatpak: {}", e.message));
        Vec::new()
    });
    ctx.check()?;
    let orphans = linux_pkg::orphans(ctx).unwrap_or_else(|e| {
        notes.push(format!("Pakete: {}", e.message));
        Vec::new()
    });
    ctx.check()?;
    let report = |removed: &[String], message: String| {
        json!({
            "kind": "cleanup", "dry_run": dry_run, "runtimes": runtimes, "orphans": orphans,
            "removed": removed, "notes": notes, "message": message,
        })
    };
    eprint!(
        "{}",
        crate::terminal_text(&text(&runtimes, &orphans, &notes, packages))
    );
    if dry_run {
        return Ok(report(&[], "Nur Vorschau; nichts wurde geändert.".into()));
    }
    let mut removed = Vec::new();
    if !runtimes.is_empty() {
        confirm(
            "Diese ungenutzten Flatpak-Laufzeiten aus deinem Benutzerkonto entfernen?",
            yes,
            ctx,
        )?;
        linux_store::remove_unused(ctx)?;
        removed.extend(names(&runtimes));
    }
    if packages && !orphans.is_empty() {
        let list = names(&orphans);
        linux_pkg::remove_orphans(&list, yes, ctx)?;
        removed.extend(list);
    }
    let message = match (removed.len(), orphans.is_empty() || packages) {
        (0, true) if notes.is_empty() => "Nichts aufzuräumen.".to_string(),
        (0, _) => "Nichts entfernt.".to_string(),
        (n, _) => format!("Aufgeräumt: {n} entfernt."),
    };
    Ok(report(&removed, message))
}

fn names(items: &[Value]) -> Vec<String> {
    items
        .iter()
        .filter_map(|v| v["id"].as_str().map(str::to_string))
        .collect()
}

fn text(runtimes: &[Value], orphans: &[Value], notes: &[String], packages: bool) -> String {
    let mut out = String::new();
    let line = |v: &Value| {
        let s = |k: &str| v[k].as_str().unwrap_or_default();
        format!("  {} {}  {}\n", s("id"), s("ver"), s("size"))
    };
    if !runtimes.is_empty() {
        out.push_str(&format!(
            "Ungenutzte Flatpak-Laufzeiten ({}):\n",
            runtimes.len()
        ));
        out.extend(runtimes.iter().map(line));
    }
    if !orphans.is_empty() {
        out.push_str(&format!(
            "Verwaiste Pakete ({}), als Abhängigkeit installiert und von nichts mehr gebraucht:\n",
            orphans.len()
        ));
        out.extend(orphans.iter().map(line));
        out.push_str("  Darunter können Bauwerkzeuge sein, die du noch nutzt. Eines behalten: sudo pacman -D --asexplicit <Name>\n");
        if !packages {
            out.push_str("  Mit --packages werden sie nach Bestätigung entfernt.\n");
        }
    }
    for n in notes {
        out.push_str(&format!("Hinweis: {n}\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_overview_names_everything_and_explains_packages() {
        let r = [json!({"id": "org.kde.Platform", "ver": "6.8", "size": "1.1 GB"})];
        let o = [json!({"id": "vulkan-headers", "ver": "1:1.4-1", "size": "28.00 MiB"})];
        let t = text(&r, &o, &["Hinweis".into()], false);
        assert!(t.contains("org.kde.Platform 6.8  1.1 GB"));
        assert!(t.contains("vulkan-headers") && t.contains("--packages"));
        assert!(!text(&r, &o, &[], true).contains("--packages"));
        assert_eq!(text(&[], &[], &[], false), "");
        assert_eq!(names(&r), ["org.kde.Platform"]);
    }
}
