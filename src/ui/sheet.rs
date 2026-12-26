//! In-window add/remove sheet that sits above the dock pill.

use rune::tok::{self, motion};
use rune::{El, TextStyle, col, row, text, text_input};

use crate::place;
use crate::state::{MetricKind, Sheet, State};

const TITLE: TextStyle = TextStyle::new(13.0, 600.0).lh(16.0);
const BODY: TextStyle = TextStyle::new(12.0, 500.0).lh(16.0);
const FIELD: TextStyle = TextStyle::new(13.0, 400.0).lh(18.0);

pub fn sheet_view(s: &State, dark: bool) -> Option<El> {
    let sheet = s.sheet?;
    let t = tok::theme(dark);
    let glass = glass_fill(dark);
    let body = match sheet {
        Sheet::Menu => menu(dark),
        Sheet::AddUrl => add_url(s, dark),
        Sheet::AddMetric => add_metric(s, dark),
        Sheet::ConfirmRemove(id) => confirm_remove(id, dark),
    };
    Some(
        col()
            .key("dock-sheet")
            .w(place::pill_width(&s.items).max(280.0))
            .h(place::sheet_h(Some(sheet)))
            .padding(12.0)
            .gap(8.0)
            .radius(20.0)
            .fill(glass)
            .border(1.0, t.card_border)
            .backdrop_blur(18.0)
            .shadow(10.0, 28.0, t.shadow)
            .child(body),
    )
}

pub fn toast_view(message: &str, dark: bool) -> El {
    let t = tok::theme(dark);
    row()
        .key("dock-toast")
        .h(place::TOAST_H)
        .px(12.0)
        .center()
        .radius(14.0)
        .fill(glass_fill(dark))
        .border(1.0, t.card_border)
        .child(
            text(message.to_string())
                .font(BODY)
                .color(t.text)
                .truncate_fade(),
        )
}

fn menu(dark: bool) -> El {
    let t = tok::theme(dark);
    col()
        .gap(8.0)
        .child(text("Add to dock").font(TITLE).color(t.text))
        .child(
            row()
                .gap(8.0)
                .child(action("add-app", "App", dark, |s, tx| s.pick_app(tx)))
                .child(action("add-url", "URL", dark, |s, tx| {
                    s.sheet = Some(Sheet::AddUrl);
                    s.apply_frame(tx);
                }))
                .child(action("add-metric", "Metric", dark, |s, tx| {
                    s.sheet = Some(Sheet::AddMetric);
                    s.apply_frame(tx);
                }))
                .child(action("add-separator", "Split", dark, |s, tx| {
                    s.add_separator(tx)
                })),
        )
        .child(action("sheet-cancel", "Cancel", dark, |s, tx| {
            s.close_sheet(tx)
        }))
}

fn add_url(s: &State, dark: bool) -> El {
    let t = tok::theme(dark);
    col()
        .gap(8.0)
        .child(text("Add URL").font(TITLE).color(t.text))
        .child(
            text_input(&s.url_label, FIELD)
                .key("url-label")
                .h(32.0)
                .px(8.0)
                .radius(10.0)
                .fill(t.control_track)
                .on_edit(|s: &mut State| &mut s.url_label),
        )
        .child(
            text_input(&s.url_value, FIELD)
                .key("url-value")
                .h(32.0)
                .px(8.0)
                .radius(10.0)
                .fill(t.control_track)
                .on_edit(|s: &mut State| &mut s.url_value),
        )
        .child(
            row()
                .gap(8.0)
                .child(action("url-cancel", "Back", dark, |s, tx| {
                    s.sheet = Some(Sheet::Menu);
                    s.apply_frame(tx);
                }))
                .child(action("url-save", "Add", dark, |s, tx| s.add_url(tx))),
        )
}

fn add_metric(s: &State, dark: bool) -> El {
    let t = tok::theme(dark);
    let mut chips = row().gap(8.0);
    for kind in MetricKind::ALL {
        let present = s.has_metric(kind);
        chips = chips.child(metric_choice(kind, present, dark));
    }
    col()
        .gap(8.0)
        .child(text("Add metric").font(TITLE).color(t.text))
        .child(chips)
        .child(action("metric-cancel", "Back", dark, |s, tx| {
            s.sheet = Some(Sheet::Menu);
            s.apply_frame(tx);
        }))
}

fn metric_choice(kind: MetricKind, present: bool, dark: bool) -> El {
    let t = tok::theme(dark);
    let key = match kind {
        MetricKind::Cpu => "pick-cpu",
        MetricKind::Ram => "pick-ram",
        MetricKind::Gpu => "pick-gpu",
        MetricKind::Network => "pick-network",
    };
    row()
        .key(key)
        .role("button")
        .label(kind.label())
        .h(32.0)
        .px(10.0)
        .center()
        .radius(10.0)
        .fill(if present { t.control_track } else { t.hover })
        .hover_fill(t.press)
        .opacity(if present { 0.45 } else { 1.0 })
        .on_press(move |s: &mut State, tx: &mut rune::Tx| {
            if !present {
                s.add_metric(kind, tx);
            }
        })
        .child(text(kind.label()).font(BODY).color(t.text))
}

fn confirm_remove(id: u64, dark: bool) -> El {
    let t = tok::theme(dark);
    col()
        .gap(8.0)
        .child(text("Remove this item?").font(TITLE).color(t.text))
        .child(
            row()
                .gap(8.0)
                .child(action("remove-cancel", "Keep", dark, |s, tx| {
                    s.close_sheet(tx)
                }))
                .child(action("remove-confirm", "Remove", dark, move |s, tx| {
                    s.remove_item(id, tx)
                })),
        )
}

fn action(
    key: &'static str,
    label: &'static str,
    dark: bool,
    f: impl Fn(&mut State, &mut rune::Tx) + 'static,
) -> El {
    let t = tok::theme(dark);
    row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .h(32.0)
        .px(12.0)
        .center()
        .radius(10.0)
        .fill(t.hover)
        .hover_fill(t.press)
        .hover_scale(1.03)
        .motion(motion::SNAPPY)
        .on_press(f)
        .child(text(label).font(BODY).color(t.text))
}

fn glass_fill(dark: bool) -> rune::Color {
    if dark {
        rune::oklcha(0.22, 0.012, 265.0, 0.86)
    } else {
        rune::oklcha(0.98, 0.006, 265.0, 0.90)
    }
}
