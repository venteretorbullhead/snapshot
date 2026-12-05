mod capture;
mod diff;
mod model;
mod report;

use std::fs;
use std::io::{self, Write};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        Some("before") => save(&args, "before.json"),
        Some("after") => save(&args, "after.json"),
        Some("diff") => {
            if args.len() < 3 {
                eprintln!("usage: snapshot diff <before.json> <after.json>");
                std::process::exit(2);
            }
            compare_files(&args[1], &args[2]);
        }
        Some("--help") | Some("-h") | Some("help") => help(),
        _ => run(),
    }
}

fn help() {
    println!(
        "
snapshot — see what an installer did

  snapshot                 take a picture, run the installer, press Enter
  snapshot before          save a baseline
  snapshot after           save the state after
  snapshot diff a.json b.json

The picture covers %TEMP%, %APPDATA%, %LOCALAPPDATA%, ProgramData,
Program Files, Users\\Public, the Run keys, services and scheduled tasks.
"
    );
}

fn run() {
    println!("Taking a baseline...");
    let before = capture::take(max_files());
    println!("  {}", counts(&before));

    println!("\nRun the installer now. Press Enter when it has finished.");
    let mut line = String::new();
    let _ = io::stdout().flush();
    let _ = io::stdin().read_line(&mut line);

    println!("Taking a second picture...");
    let after = capture::take(max_files());

    report::print(&diff::compare(&before, &after));
}

fn save(args: &[String], default: &str) {
    let path = args.get(1).cloned().unwrap_or_else(|| default.to_string());
    let snap = capture::take(max_files());
    let json = serde_json::to_string(&snap).expect("snapshot to json");
    fs::write(&path, json).expect("write snapshot");
    println!("saved {} — {}", path, counts(&snap));
}

fn counts(snap: &model::Snapshot) -> String {
    format!(
        "{} files, {} registry values, {} services, {} tasks",
        snap.files.len(),
        snap.registry.len(),
        snap.services.len(),
        snap.tasks.len()
    )
}

fn compare_files(a: &str, b: &str) {
    let read = |p: &str| -> model::Snapshot {
        let text = fs::read_to_string(p).unwrap_or_else(|e| {
            eprintln!("cannot read {}: {}", p, e);
            std::process::exit(2);
        });
        serde_json::from_str(&text).unwrap_or_else(|e| {
            eprintln!("{} is not a snapshot: {}", p, e);
            std::process::exit(2);
        })
    };
    report::print(&diff::compare(&read(a), &read(b)));
}

fn max_files() -> usize {
    std::env::var("SNAPSHOT_MAX_FILES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(150_000)
}
