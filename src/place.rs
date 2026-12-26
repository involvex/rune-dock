//! Dock geometry: pill size from items, then a centered frame just above the taskbar.

use rune::Display;

use crate::state::{DockItem, Sheet};

pub const PILL_H: f32 = 64.0;
pub const SHEET_GAP: f32 = 8.0;
pub const TASKBAR_GAP: f32 = 10.0;
pub const MARGIN: f32 = 16.0;
pub const PAD_X: f32 = 12.0;
pub const ITEM_GAP: f32 = 8.0;
pub const METRIC_W: f32 = 96.0;
pub const TILE: f32 = 46.0;
pub const SEP_W: f32 = 12.0;
pub const PLUS: f32 = 40.0;
pub const TOAST_H: f32 = 28.0;

pub fn sheet_h(sheet: Option<Sheet>) -> f32 {
    match sheet {
        None => 0.0,
        Some(Sheet::Menu) => 132.0,
        Some(Sheet::AddUrl) => 176.0,
        Some(Sheet::AddMetric) => 148.0,
        Some(Sheet::ConfirmRemove(_)) => 108.0,
    }
}

pub fn item_w(item: &DockItem) -> f32 {
    match item {
        DockItem::Metric { .. } => METRIC_W,
        DockItem::App { .. } | DockItem::Url { .. } => TILE,
        DockItem::Separator { .. } => SEP_W,
    }
}

pub fn pill_width(items: &[DockItem]) -> f32 {
    let mut width = PAD_X * 2.0 + PLUS;
    if !items.is_empty() {
        width += ITEM_GAP;
        for (i, item) in items.iter().enumerate() {
            if i > 0 {
                width += ITEM_GAP;
            }
            width += item_w(item);
        }
    }
    width
}

pub fn window_size(
    items: &[DockItem],
    sheet: Option<Sheet>,
    toast: bool,
    max_w: f32,
) -> (f32, f32) {
    let width = pill_width(items).min(max_w.max(PLUS + PAD_X * 2.0));
    let mut height = PILL_H;
    let extra = sheet_h(sheet);
    if extra > 0.0 {
        height += SHEET_GAP + extra;
    }
    if toast {
        height += SHEET_GAP + TOAST_H;
    }
    (width, height)
}

pub fn primary_display(displays: &[Display]) -> Option<&Display> {
    displays.iter().find(|d| d.primary).or(displays.first())
}

/// Logical desktop points: `[x, y, width, height]`.
pub fn logical_frame(
    display: &Display,
    items: &[DockItem],
    sheet: Option<Sheet>,
    toast: bool,
) -> [f32; 4] {
    let scale = display.scale.max(0.01) as f32;
    let ((wx, wy), (ww, wh)) = display.work_area();
    let work_x = wx as f32 / scale;
    let work_y = wy as f32 / scale;
    let work_w = ww as f32 / scale;
    let work_h = wh as f32 / scale;
    let max_w = (work_w - MARGIN * 2.0).max(PLUS + PAD_X * 2.0);
    let (width, height) = window_size(items, sheet, toast, max_w);
    let x = work_x + (work_w - width) * 0.5;
    let y = work_y + work_h - height - TASKBAR_GAP;
    [x, y, width, height]
}

pub fn physical_placement(
    display: &Display,
    items: &[DockItem],
    sheet: Option<Sheet>,
    toast: bool,
) -> ((i32, i32), (u32, u32)) {
    let [x, y, w, h] = logical_frame(display, items, sheet, toast);
    let scale = display.scale.max(0.01);
    let px = (x as f64 * scale).round() as i32;
    let py = (y as f64 * scale).round() as i32;
    let pw = (w as f64 * scale).round().max(1.0) as u32;
    let ph = (h as f64 * scale).round().max(1.0) as u32;
    ((px, py), (pw, ph))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::DockItem;

    fn display() -> Display {
        Display {
            id: None,
            name: None,
            position: (0, 0),
            size: (1920, 1080),
            scale: 1.0,
            primary: true,
        }
    }

    #[test]
    fn default_pill_centers_above_the_work_area() {
        let items = DockItem::defaults();
        let [x, y, w, h] = logical_frame(&display(), &items, None, false);
        assert!((h - PILL_H).abs() < 0.01);
        assert!(
            (x - (1920.0 - w) * 0.5).abs() < 0.51,
            "centered x={x} w={w}"
        );
        assert!(
            (y - (1080.0 - PILL_H - TASKBAR_GAP)).abs() < 0.51,
            "above taskbar y={y}"
        );
    }

    #[test]
    fn opening_the_sheet_grows_the_window_upward() {
        let items = DockItem::defaults();
        let closed = logical_frame(&display(), &items, None, false);
        let open = logical_frame(&display(), &items, Some(Sheet::Menu), false);
        assert!(open[3] > closed[3]);
        assert!(open[1] < closed[1]);
        let closed_bottom = closed[1] + closed[3];
        let open_bottom = open[1] + open[3];
        assert!((closed_bottom - open_bottom).abs() < 0.51);
    }
}
