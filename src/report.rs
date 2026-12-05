use crate::diff::{Change, Kind};

pub fn print(changes: &[Change]) {
    if changes.is_empty() {
        println!("\n  nothing changed.\n");
        return;
    }

    let mut flagged = 0;

    for group in ["FILE", "REG", "SERVICE", "TASK"] {
        let items: Vec<&Change> = changes.iter().filter(|c| c.kind == group).collect();
        if items.is_empty() {
            continue;
        }
        println!("\n{} ({})", title(group), items.len());
        for c in items {
            if c.note.is_some() {
                flagged += 1;
            }
            println!("  {:<2} {}", mark(c), c.key);
            if let Some(note) = c.note {
                println!("     {}", note);
            }
            if !c.detail.is_empty() {
                println!("     {}", c.detail);
            }
        }
    }

    println!();
    if flagged > 0 {
        println!("  {} item(s) worth a second look.", flagged);
    }
    println!("  {} change(s) total.\n", changes.len());
}

fn title(kind: &str) -> &'static str {
    match kind {
        "FILE" => "Files",
        "REG" => "Registry",
        "SERVICE" => "Services",
        "TASK" => "Scheduled tasks",
        _ => "Other",
    }
}

fn mark(c: &Change) -> &'static str {
    match c.change {
        Kind::Added => "+",
        Kind::Removed => "-",
        Kind::Modified => "~",
    }
}
