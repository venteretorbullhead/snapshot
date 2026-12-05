use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Default)]
pub struct Snapshot {
    pub taken: String,
    pub files: BTreeMap<String, FileEntry>,
    pub registry: BTreeMap<String, String>,
    pub services: BTreeMap<String, String>,
    pub tasks: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize)]
pub struct FileEntry {
    pub size: u64,
    pub hidden: bool,
}

pub fn now() -> String {
    // No chrono. Seconds since epoch is enough to tell two snapshots apart.
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{}", secs)
}
