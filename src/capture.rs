use crate::model::{now, FileEntry, Snapshot};
use std::collections::BTreeMap;
use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const HIDDEN: u32 = 0x2;

const RUN_KEYS: &[&str] = &[
    r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
    r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce",
    r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
    r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce",
    r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
];

pub fn take(max_files: usize) -> Snapshot {
    let mut snap = Snapshot {
        taken: now(),
        ..Default::default()
    };

    let roots = roots();
    let budget = (max_files / roots.len().max(1)).max(5_000);
    for root in roots {
        let mut count = 0;
        walk(&root, 0, budget, &mut count, &mut snap.files);
    }

    for key in RUN_KEYS {
        reg_query(key, &mut snap.registry);
    }
    reg_query(r"HKLM\SYSTEM\CurrentControlSet\Services", &mut snap.services);

    for (name, cmd) in tasks() {
        snap.tasks.insert(name, cmd);
    }

    snap
}

fn roots() -> Vec<PathBuf> {
    // SNAPSHOT_ROOTS lets you watch one folder instead of the whole system, which
    // is what you want when you are checking a single installer in a clean VM.
    if let Ok(custom) = std::env::var("SNAPSHOT_ROOTS") {
        let list: Vec<PathBuf> = custom
            .split(';')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .collect();
        if !list.is_empty() {
            return list;
        }
    }

    // User-writable locations first: that is where an installer does its damage,
    // and a file cap should never starve the interesting half of the scan.
    let mut out: Vec<PathBuf> = Vec::new();
    for var in ["TEMP", "APPDATA", "LOCALAPPDATA"] {
        if let Ok(v) = std::env::var(var) {
            out.push(PathBuf::from(v));
        }
    }
    out.push(PathBuf::from(r"C:\Users\Public"));
    out.push(PathBuf::from(r"C:\Windows\Temp"));
    out.push(PathBuf::from(r"C:\ProgramData"));
    out.push(PathBuf::from(r"C:\Program Files"));
    out.push(PathBuf::from(r"C:\Program Files (x86)"));
    out
}

fn noisy(path: &str, size: u64) -> bool {
    let p = path.to_ascii_lowercase();
    if p.ends_with(".log") {
        return true;
    }
    if p.ends_with(".tmp") && size == 0 {
        return true;
    }
    // Browser and crash-reporter state churns constantly and buries the signal.
    [r"\leveldb\", r"\sentry\", r"\crashpad\", r"\gpucache\", r"\code cache\"]
        .iter()
        .any(|needle| p.contains(needle))
}

fn walk(dir: &Path, depth: usize, budget: usize, count: &mut usize, out: &mut BTreeMap<String, FileEntry>) {
    if *count >= budget || depth > 6 {
        return;
    }
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.is_dir() {
            walk(&path, depth + 1, budget, count, out);
            continue;
        }
        let shown = path.to_string_lossy();
        if noisy(&shown, meta.len()) {
            continue;
        }
        let attrs = meta.file_attributes();
        out.insert(
            shown.into_owned(),
            FileEntry {
                size: meta.len(),
                hidden: attrs & HIDDEN != 0,
            },
        );
        *count += 1;
        if *count >= budget {
            return;
        }
    }
}

// reg query keeps the type token in ASCII on every locale, which makes the
// output parseable without the windows crate.
fn reg_query(key: &str, out: &mut BTreeMap<String, String>) {
    let text = match run("reg", &["query", key, "/s"]) {
        Some(t) => t,
        None => return,
    };

    let mut current = key.to_string();

    for line in text.lines() {
        if line.starts_with("HKEY_") {
            current = line.trim().to_string();
            continue;
        }
        if !line.starts_with("    ") {
            continue;
        }
        let (name, data) = match split_value(line) {
            Some(v) => v,
            None => continue,
        };

        // Services: keep the executable path, not the whole value dump.
        if current.ends_with("\\Services") || current.contains("\\Services\\") {
            if name == "ImagePath" {
                out.insert(current.clone(), data);
            }
            continue;
        }

        let full = format!("{}\\{}", current, name);
        if name == "ImagePath" {
            out.insert(current.clone(), data.clone());
        }
        out.insert(full, data);
    }
}

fn split_value(line: &str) -> Option<(String, String)> {
    let pos = line.find("REG_")?;
    let name = line[..pos].trim();
    if name.is_empty() {
        return None;
    }
    let after_type = line[pos..].find("    ")? + pos + 4;
    let data = line[after_type..].trim().to_string();
    Some((name.to_string(), data))
}

fn tasks() -> Vec<(String, String)> {
    let text = match run("schtasks", &["/query", "/fo", "csv", "/v"]) {
        Some(t) => t,
        None => return Vec::new(),
    };

    let mut lines = text.lines();
    let header = match lines.next() {
        Some(h) => csv(h),
        None => return Vec::new(),
    };
    let name_at = match header.iter().position(|c| c == "TaskName") {
        Some(i) => i,
        None => return Vec::new(),
    };
    let cmd_at = match header.iter().position(|c| c == "Task To Run") {
        Some(i) => i,
        None => return Vec::new(),
    };

    let mut out = Vec::new();
    for line in lines {
        let fields = csv(line);
        if fields.len() <= name_at.max(cmd_at) {
            continue;
        }
        let name = fields[name_at].clone();
        // Windows ships dozens of tasks with N/A as the command; they never move.
        if name.is_empty() || fields[cmd_at] == "N/A" {
            continue;
        }
        out.push((name, fields[cmd_at].clone()));
    }
    out
}

fn csv(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    out.push(cur);
    out
}

fn run(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}
