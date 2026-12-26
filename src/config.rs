//! Dock layout persistence. Headless `State::default()` never reads or writes this file.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::state::DockItem;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct DockFile {
    items: Vec<DockItem>,
}

pub fn config_path() -> PathBuf {
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(local).join("rune-dock").join("dock.json");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("rune-dock")
            .join("dock.json");
    }
    PathBuf::from("dock.json")
}

pub fn load_items(path: &Path) -> Option<Vec<DockItem>> {
    let bytes = fs::read(path).ok()?;
    let file: DockFile = serde_json::from_slice(&bytes).ok()?;
    if file.items.is_empty() {
        None
    } else {
        Some(file.items)
    }
}

pub fn save_items(path: &Path, items: &[DockItem]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_vec_pretty(&DockFile {
        items: items.to_vec(),
    })
    .map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::MetricKind;

    #[test]
    fn roundtrip_keeps_metric_and_url_items() {
        let dir = std::env::temp_dir().join(format!("rune-dock-config-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("dock.json");
        let items = vec![
            DockItem::Metric {
                id: 1,
                metric: MetricKind::Cpu,
            },
            DockItem::Url {
                id: 2,
                label: "Docs".into(),
                url: "https://example.com".into(),
            },
        ];
        save_items(&path, &items).unwrap();
        let loaded = load_items(&path).unwrap();
        assert_eq!(loaded, items);
        let _ = fs::remove_dir_all(&dir);
    }
}
