//! Dock item tiles: metric chips, app/url monograms, and separators.

use rune::tok::{self, motion};
use rune::{Color, El, TextStyle, col, el, row, text};

use crate::metrics::{self, HISTORY_LEN};
use crate::place;
use crate::state::{DockItem, MetricKind, State};

const LABEL: TextStyle = TextStyle::new(10.0, 600.0).lh(12.0).tracking(0.4);
const VALUE: TextStyle = TextStyle::new(13.0, 600.0)
    .lh(16.0)
    .mono()
    .features("'tnum' 1");
const MONOGRAM: TextStyle = TextStyle::new(16.0, 650.0).lh(18.0);

pub fn item_view(s: &State, item: &DockItem, dark: bool) -> El {
    match item {
        DockItem::Metric { metric, .. } => metric_chip(s, *metric, dark),
        DockItem::App { id, label, .. } => shortcut_tile(*id, label, tok::accent(0, dark), dark),
        DockItem::Url { id, label, .. } => shortcut_tile(*id, label, tok::accent(4, dark), dark),
        DockItem::Separator { id } => separator(*id, dark),
    }
}

fn metric_chip(s: &State, kind: MetricKind, dark: bool) -> El {
    let t = tok::theme(dark);
    let (value, history, accent, scale_max) = match kind {
        MetricKind::Cpu => (
            metrics::format_pct(s.sample.cpu),
            &s.sample.cpu_history,
            tok::accent(0, dark),
            Some(100.0),
        ),
        MetricKind::Ram => (
            metrics::format_ram(s.sample.ram_used, s.sample.ram_total),
            &s.sample.ram_history,
            tok::accent(1, dark),
            Some(100.0),
        ),
        MetricKind::Gpu => (
            s.sample
                .gpu
                .map(metrics::format_pct)
                .unwrap_or_else(|| "—".into()),
            &s.sample.gpu_history,
            tok::accent(4, dark),
            Some(100.0),
        ),
        MetricKind::Network => (
            metrics::format_rate(s.sample.net_down_bps),
            &s.sample.net_history,
            tok::accent(3, dark),
            None,
        ),
    };
    let id = s
        .items
        .iter()
        .find_map(|item| match item {
            DockItem::Metric { id, metric } if *metric == kind => Some(*id),
            _ => None,
        })
        .unwrap_or(0);

    col()
        .key(kind.key())
        .role("button")
        .label(kind.label())
        .focusable(true)
        .w(place::METRIC_W)
        .h(48.0)
        .px(8.0)
        .py(4.0)
        .gap(2.0)
        .radius(14.0)
        .fill(t.hover)
        .hover_fill(t.press)
        .hover_scale(1.04)
        .motion(motion::SNAPPY)
        .on_secondary_press(move |s: &mut State, _, tx| s.ask_remove(id, tx))
        .on_long_press(move |s: &mut State, _, tx| s.ask_remove(id, tx))
        .child(text(kind.label()).font(LABEL).color(t.text_secondary))
        .child(text(value).font(VALUE).color(t.text).truncate_fade())
        .child(sparkline(history, accent, t.separator, scale_max))
}

fn sparkline(
    history: &[f32; HISTORY_LEN],
    fill: Color,
    track: Color,
    scale_max: Option<f32>,
) -> El {
    let max = scale_max.unwrap_or_else(|| history.iter().copied().fold(0.01_f32, f32::max));
    let mut bars = row().w_full().h(10.0).gap(1.0).items_end();
    for (i, v) in history.iter().enumerate() {
        let h = ((*v / max).clamp(0.0, 1.0) * 10.0).max(2.0);
        bars = bars.child(
            el().key(format!("spark-{i}"))
                .grow(1.0)
                .h(h)
                .radius(1.0)
                .fill(if *v > 0.0 { fill } else { track }),
        );
    }
    bars
}

fn shortcut_tile(id: u64, label: &str, accent: Color, dark: bool) -> El {
    let t = tok::theme(dark);
    let letter = label
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();
    col()
        .key(format!("item-{id}"))
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .size(place::TILE, place::TILE)
        .center()
        .radius(14.0)
        .fill(accent.alpha(if dark { 0.22 } else { 0.16 }))
        .border(1.0, accent.alpha(0.35))
        .hover_scale(1.06)
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut State, tx: &mut rune::Tx| s.activate(id, tx))
        .on_secondary_press(move |s: &mut State, _, tx| s.ask_remove(id, tx))
        .on_long_press(move |s: &mut State, _, tx| s.ask_remove(id, tx))
        .child(text(letter).font(MONOGRAM).color(t.text))
}

fn separator(id: u64, dark: bool) -> El {
    let t = tok::theme(dark);
    el().key(format!("item-{id}"))
        .w(place::SEP_W)
        .h(28.0)
        .center()
        .on_secondary_press(move |s: &mut State, _, tx| s.ask_remove(id, tx))
        .on_long_press(move |s: &mut State, _, tx| s.ask_remove(id, tx))
        .child(el().w(1.0).h(28.0).fill(t.separator))
}

pub fn plus_button(dark: bool) -> El {
    let t = tok::theme(dark);
    el().key("dock-add")
        .role("button")
        .label("Add")
        .focusable(true)
        .size(place::PLUS, place::PLUS)
        .center()
        .radius(20.0)
        .fill(t.control_off)
        .hover_fill(t.press)
        .hover_scale(1.06)
        .motion(motion::SNAPPY)
        .on_press(|s: &mut State, tx: &mut rune::Tx| {
            if s.sheet.is_some() {
                s.close_sheet(tx);
            } else {
                s.open_menu(tx);
            }
        })
        .child(text("+").font(TextStyle::new(22.0, 500.0)).color(t.text))
}
