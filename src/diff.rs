use crate::model::{FileEntry, Snapshot};
use std::collections::BTreeMap;

pub enum Kind {
    Added,
    Removed,
    Modified,
}

pub struct Change {
    pub kind: &'static str,
    pub change: Kind,
    pub key: String,
    pub detail: String,
    pub note: Option<&'static str>,
}

pub fn compare(a: &Snapshot, b: &Snapshot) -> Vec<Change> {
    let mut out = Vec::new();

    for (k, v) in &b.files {
        match a.files.get(k) {
            None => out.push(Change {
                kind: "FILE",
                change: Kind::Added,
                key: k.clone(),
                detail: format!("{} bytes", v.size),
                note: file_note(k, v),
            }),
            Some(old) if old.size != v.size => out.push(Change {
                kind: "FILE",
                change: Kind::Modified,
                key: k.clone(),
                detail: format!("{} -> {} bytes", old.size, v.size),
                note: file_note(k, v),
            }),
            _ => {}
        }
    }
    for k in a.files.keys() {
        if !b.files.contains_key(k) {
            out.push(Change {
                kind: "FILE",
                change: Kind::Removed,
                key: k.clone(),
                detail: String::new(),
                note: None,
            });
        }
    }

    diff_map("REG", &a.registry, &b.registry, &mut out, reg_note);
    diff_map("SERVICE", &a.services, &b.services, &mut out, reg_note);
    diff_map("TASK", &a.tasks, &b.tasks, &mut out, reg_note);

    out
}

fn diff_map(
    kind: &'static str,
    a: &BTreeMap<String, String>,
    b: &BTreeMap<String, String>,
    out: &mut Vec<Change>,
    note: fn(&str) -> Option<&'static str>,
) {
    for (k, v) in b {
        match a.get(k) {
            None => out.push(Change {
                kind,
                change: Kind::Added,
                key: k.clone(),
                detail: shorten(v),
                note: note(v),
            }),
            Some(old) if old != v => out.push(Change {
                kind,
                change: Kind::Modified,
                key: k.clone(),
                detail: shorten(v),
                note: note(v),
            }),
            _ => {}
        }
    }
    for k in a.keys() {
        if !b.contains_key(k) {
            out.push(Change {
                kind,
                change: Kind::Removed,
                key: k.clone(),
                detail: String::new(),
                note: None,
            });
        }
    }
}

fn shorten(s: &str) -> String {
    if s.len() <= 110 {
        s.to_string()
    } else {
        format!("{}...", &s[..107])
    }
}

fn file_note(path: &str, entry: &FileEntry) -> Option<&'static str> {
    let lower = path.to_ascii_lowercase();
    if entry.hidden {
        return Some("hidden file");
    }
    if lower.ends_with(".exe") || lower.ends_with(".dll") {
        if tempish(&lower) {
            return Some("executable outside Program Files");
        }
    }
    None
}

fn reg_note(value: &str) -> Option<&'static str> {
    let lower = value.to_ascii_lowercase();
    if tempish(&lower) && (lower.contains(".exe") || lower.contains(".dll")) {
        return Some("points at a temporary location");
    }
    if lower.contains("defender") || lower.contains("mppreference") {
        return Some("touches Defender settings");
    }
    if lower.contains("powershell") || lower.contains("cmd.exe /c") {
        return Some("runs a shell");
    }
    None
}

fn tempish(lower: &str) -> bool {
    lower.contains("\\temp\\")
        || lower.contains("\\appdata\\")
        || lower.contains("\\programdata\\")
        || lower.contains("\\users\\public\\")
        || lower.contains("\\downloads\\")
}
