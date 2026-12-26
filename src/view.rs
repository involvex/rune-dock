//! View function for the app.
//! Under `rune dev`, edits to function bodies in this file and `src/ui/**` patch live without restarting.

use rune::{Cx, El};

use crate::State;

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    crate::ui::dock::view(s, cx)
}
