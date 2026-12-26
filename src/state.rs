//! Dock state: items, edit sheet, metrics, and persistence.

use std::path::PathBuf;
use std::time::Duration;

use rune::{FileDialogOptions, Key, KeyEvent, TextEdit, Tx};
use serde::{Deserialize, Serialize};

use crate::config;
use crate::launch;
use crate::metrics::{MetricsSample, SAMPLE_SECS, Sampler};
use crate::place;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MetricKind {
    Cpu,
    Gpu,
    Ram,
    Network,
}

impl MetricKind {
    pub const ALL: [Self; 4] = [Self::Cpu, Self::Ram, Self::Gpu, Self::Network];

    pub fn label(self) -> &'static str {
        match self {
            Self::Cpu => "CPU",
            Self::Gpu => "GPU",
            Self::Ram => "RAM",
            Self::Network => "NET",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Cpu => "metric-cpu",
            Self::Gpu => "metric-gpu",
            Self::Ram => "metric-ram",
            Self::Network => "metric-network",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum DockItem {
    Metric {
        id: u64,
        metric: MetricKind,
    },
    App {
        id: u64,
        label: String,
        path: String,
    },
    Url {
        id: u64,
        label: String,
        url: String,
    },
    Separator {
        id: u64,
    },
}

impl DockItem {
    pub fn id(&self) -> u64 {
        match self {
            Self::Metric { id, .. }
            | Self::App { id, .. }
            | Self::Url { id, .. }
            | Self::Separator { id } => *id,
        }
    }

    pub fn defaults() -> Vec<Self> {
        vec![
            Self::Metric {
                id: 1,
                metric: MetricKind::Cpu,
            },
            Self::Metric {
                id: 2,
                metric: MetricKind::Ram,
            },
            Self::Metric {
                id: 3,
                metric: MetricKind::Gpu,
            },
            Self::Metric {
                id: 4,
                metric: MetricKind::Network,
            },
            Self::Separator { id: 5 },
        ]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sheet {
    Menu,
    AddUrl,
    AddMetric,
    ConfirmRemove(u64),
}

pub struct State {
    pub items: Vec<DockItem>,
    pub sheet: Option<Sheet>,
    pub sample: MetricsSample,
    pub sampler: Sampler,
    pub persist: bool,
    pub config_path: Option<PathBuf>,
    pub toast: Option<String>,
    pub toast_until: Option<f64>,
    pub last_frame: Option<[f32; 4]>,
    pub last_place_check: f64,
    pub last_sample_at: f64,
    pub url_label: TextEdit,
    pub url_value: TextEdit,
    pub next_id: u64,
}

impl Default for State {
    fn default() -> Self {
        Self::headless()
    }
}

impl State {
    pub fn headless() -> Self {
        let items = DockItem::defaults();
        let next_id = next_id_after(&items);
        Self {
            items,
            sheet: None,
            sample: MetricsSample::mock(),
            sampler: Sampler::mock(),
            persist: false,
            config_path: None,
            toast: None,
            toast_until: None,
            last_frame: None,
            last_place_check: 0.0,
            last_sample_at: 0.0,
            url_label: TextEdit::new(""),
            url_value: TextEdit::new("https://"),
            next_id,
        }
    }

    pub fn desktop() -> Self {
        let mut state = Self::headless();
        state.sampler = Sampler::live();
        state.persist = true;
        let path = config::config_path();
        if let Some(items) = config::load_items(&path) {
            state.next_id = next_id_after(&items);
            state.items = items;
        }
        state.config_path = Some(path);
        state
    }

    pub fn has_metric(&self, kind: MetricKind) -> bool {
        self.items
            .iter()
            .any(|item| matches!(item, DockItem::Metric { metric, .. } if *metric == kind))
    }

    pub fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn persist_items(&mut self) {
        if !self.persist {
            return;
        }
        if let Some(path) = self.config_path.clone()
            && let Err(err) = config::save_items(&path, &self.items)
        {
            self.toast = Some(err);
        }
    }

    pub fn apply_frame(&mut self, tx: &mut Tx) {
        let displays = rune::displays();
        let Some(display) = place::primary_display(&displays) else {
            return;
        };
        let frame = place::logical_frame(display, &self.items, self.sheet, self.toast.is_some());
        if self.last_frame != Some(frame) {
            tx.set_window_frame(frame);
            self.last_frame = Some(frame);
        }
    }

    pub fn open_menu(&mut self, tx: &mut Tx) {
        self.sheet = Some(Sheet::Menu);
        self.apply_frame(tx);
    }

    pub fn close_sheet(&mut self, tx: &mut Tx) {
        self.sheet = None;
        self.apply_frame(tx);
    }

    pub fn add_separator(&mut self, tx: &mut Tx) {
        let id = self.alloc_id();
        self.items.push(DockItem::Separator { id });
        self.sheet = None;
        self.persist_items();
        self.apply_frame(tx);
    }

    pub fn add_metric(&mut self, kind: MetricKind, tx: &mut Tx) {
        if self.has_metric(kind) {
            self.toast = Some(format!("{} is already on the dock.", kind.label()));
            return;
        }
        let id = self.alloc_id();
        self.items.push(DockItem::Metric { id, metric: kind });
        self.sheet = None;
        self.persist_items();
        self.apply_frame(tx);
    }

    pub fn add_url(&mut self, tx: &mut Tx) {
        let url = match launch::normalize_url(&self.url_value.text) {
            Ok(url) => url,
            Err(err) => {
                self.toast = Some(err);
                self.apply_frame(tx);
                return;
            }
        };
        let label = {
            let typed = self.url_label.text.trim();
            if typed.is_empty() {
                url.trim_start_matches("https://")
                    .trim_start_matches("http://")
                    .to_string()
            } else {
                typed.to_string()
            }
        };
        let id = self.alloc_id();
        self.items.push(DockItem::Url { id, label, url });
        self.url_label = TextEdit::new("");
        self.url_value = TextEdit::new("https://");
        self.sheet = None;
        self.persist_items();
        self.apply_frame(tx);
    }

    pub fn pick_app(&mut self, tx: &mut Tx) {
        let options = FileDialogOptions::new()
            .filter("Apps", &["exe", "lnk", "bat", "cmd", "msi"])
            .confirm_label("Add");
        tx.open_file(options, |s: &mut State, result, tx| match result {
            Ok(Some(path)) => {
                let label = launch::label_from_path(&path);
                let id = s.alloc_id();
                s.items.push(DockItem::App {
                    id,
                    label,
                    path: path.to_string_lossy().into_owned(),
                });
                s.sheet = None;
                s.persist_items();
                s.apply_frame(tx);
            }
            Ok(None) => {}
            Err(err) => {
                s.toast = Some(err.to_string());
                s.apply_frame(tx);
            }
        });
    }

    pub fn activate(&mut self, id: u64, tx: &mut Tx) {
        let Some(item) = self.items.iter().find(|item| item.id() == id).cloned() else {
            return;
        };
        match item {
            DockItem::Metric { .. } | DockItem::Separator { .. } => {}
            DockItem::Url { url, .. } => {
                if let Err(err) = tx.open_url(&url) {
                    self.toast = Some(err.to_string());
                    self.apply_frame(tx);
                }
            }
            DockItem::App { path, .. } => {
                if let Err(err) = launch::launch_app(&path) {
                    self.toast = Some(err);
                    self.apply_frame(tx);
                }
            }
        }
    }

    pub fn ask_remove(&mut self, id: u64, tx: &mut Tx) {
        self.sheet = Some(Sheet::ConfirmRemove(id));
        self.apply_frame(tx);
    }

    pub fn remove_item(&mut self, id: u64, tx: &mut Tx) {
        self.items.retain(|item| item.id() != id);
        self.sheet = None;
        self.persist_items();
        self.apply_frame(tx);
    }
}

pub fn poll(s: &mut State, t: f64, tx: &mut Tx) -> bool {
    tx.wake_after(Duration::from_secs_f64(SAMPLE_SECS));
    let mut changed = false;
    if t - s.last_sample_at >= SAMPLE_SECS || s.last_sample_at == 0.0 {
        let dt = if s.last_sample_at == 0.0 {
            SAMPLE_SECS as f32
        } else {
            (t - s.last_sample_at) as f32
        };
        s.last_sample_at = t;
        changed |= s.sampler.sample(&mut s.sample, dt.max(0.05));
    }
    if let Some(until) = s.toast_until
        && t >= until
    {
        s.toast = None;
        s.toast_until = None;
        changed = true;
        s.apply_frame(tx);
    } else if s.toast.is_some() && s.toast_until.is_none() {
        s.toast_until = Some(t + 4.0);
    }
    if s.last_frame.is_none() || t - s.last_place_check >= 2.0 {
        s.last_place_check = t;
        if rune::is_headless() {
            tx.instant();
        }
        s.apply_frame(tx);
    }
    changed
}

pub fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if matches!(ev.key, Key::Escape) && s.sheet.is_some() {
        s.close_sheet(tx);
        return true;
    }
    if matches!(ev.key, Key::Enter) && matches!(s.sheet, Some(Sheet::AddUrl)) {
        s.add_url(tx);
        return true;
    }
    false
}

fn next_id_after(items: &[DockItem]) -> u64 {
    items.iter().map(DockItem::id).max().unwrap_or(0) + 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    #[test]
    fn default_layout_has_four_metrics_and_a_separator() {
        let state = State::default();
        assert_eq!(state.items.len(), 5);
        assert!(state.has_metric(MetricKind::Cpu));
        assert!(state.has_metric(MetricKind::Gpu));
        assert!(state.has_metric(MetricKind::Ram));
        assert!(state.has_metric(MetricKind::Network));
        assert!(matches!(
            state.items.last(),
            Some(DockItem::Separator { .. })
        ));
        assert!(!state.persist);
    }

    #[test]
    fn add_and_remove_url_updates_items() {
        let mut rt = Runtime::new(
            State::default(),
            crate::view::view,
            (520.0, 64.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        rt.update(|s, tx| {
            s.url_label = TextEdit::new("Example");
            s.url_value = TextEdit::new("example.com");
            s.add_url(tx);
        });
        assert!(
            rt.state.items.iter().any(
                |item| matches!(item, DockItem::Url { url, .. } if url == "https://example.com")
            )
        );
        let id = rt.state.items.last().unwrap().id();
        rt.update(|s, tx| s.remove_item(id, tx));
        assert!(!rt.state.items.iter().any(|item| item.id() == id));
    }
}
