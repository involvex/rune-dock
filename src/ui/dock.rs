//! Transparent root with the floating dock pill, optional sheet, and toast.

use rune::tok::{self};
use rune::{Cx, El, col, row};

use crate::place;
use crate::state::State;
use crate::ui::{item, sheet};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = cx.system_dark();
    let t = tok::theme(dark);
    let mut root = col()
        .key("dock-root")
        .w_full()
        .h_full()
        .justify_end()
        .items_center()
        .gap(place::SHEET_GAP);

    if let Some(message) = s.toast.as_deref() {
        root = root.child(sheet::toast_view(message, dark));
    }
    if let Some(panel) = sheet::sheet_view(s, dark) {
        root = root.child(panel);
    }

    let mut pill = row()
        .key("dock")
        .h(place::PILL_H)
        .px(place::PAD_X)
        .gap(place::ITEM_GAP)
        .center()
        .radius(28.0)
        .fill(glass_fill(dark))
        .border(1.0, t.card_border)
        .backdrop_blur(18.0)
        .shadow(12.0, 32.0, t.shadow);

    for dock_item in &s.items {
        pill = pill.child(item::item_view(s, dock_item, dark));
    }
    pill = pill.child(item::plus_button(dark));
    root.child(pill)
}

fn glass_fill(dark: bool) -> rune::Color {
    if dark {
        rune::oklcha(0.20, 0.012, 265.0, 0.82)
    } else {
        rune::oklcha(0.985, 0.004, 265.0, 0.88)
    }
}
