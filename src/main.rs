#![forbid(unsafe_code)]

mod config;
mod launch;
mod metrics;
mod place;
mod state;
mod ui;
mod view;

use rune::{AppSpec, WindowOptions, WindowSpec};

pub use state::State;

fn spec() -> AppSpec<State> {
    AppSpec {
        min_size: Some((0.0, 0.0)),
        scenes: &[
            ("default", |_| {}),
            ("sheet", |s| s.sheet = Some(state::Sheet::Menu)),
        ],
        poll: Some(state::poll),
        on_key: Some(state::on_key),
        ..AppSpec::new(
            "Rune Dock",
            (520.0, place::PILL_H),
            State::default,
            view::view,
        )
    }
}

fn dock_options(display: &rune::Display, state: &State) -> WindowOptions {
    let (position, physical_size) =
        place::physical_placement(display, &state.items, state.sheet, state.toast.is_some());
    WindowOptions::default()
        .transparent(true)
        .borderless(true)
        .always_on_top(true)
        .resizable(false)
        .min_size((0.0, 0.0))
        .position(position)
        .physical_size(physical_size)
        .windows(|w| {
            w.tool_window(true)
                .skip_taskbar(true)
                .undecorated_shadow(true)
        })
}

fn headless_sheet() -> Option<state::Sheet> {
    let mut args = std::env::args();
    while let Some(arg) = args.next() {
        let scene = if arg == "--scene" {
            args.next()
        } else {
            arg.strip_prefix("--scene=").map(str::to_string)
        };
        if scene.as_deref() == Some("sheet") {
            return Some(state::Sheet::Menu);
        }
    }
    None
}

fn main() {
    rune::run_windows(|displays| {
        let display = place::primary_display(displays);
        let mut state = if rune::is_headless() {
            State::default()
        } else {
            State::desktop()
        };
        if rune::is_headless() {
            state.sheet = headless_sheet();
        }
        let options = if let Some(display) = display {
            dock_options(display, &state)
        } else {
            WindowOptions::default()
                .transparent(true)
                .borderless(true)
                .always_on_top(true)
                .resizable(false)
                .min_size((0.0, 0.0))
                .windows(|w| {
                    w.tool_window(true)
                        .skip_taskbar(true)
                        .undecorated_shadow(true)
                })
        };
        vec![
            WindowSpec::new("dock", spec())
                .state(state)
                .options(options),
        ]
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Key, KeyEvent, Mods, Runtime};
    use state::{MetricKind, Sheet};

    fn runtime(size: (f32, f32)) -> Runtime<State> {
        Runtime::new(
            State::default(),
            view::view,
            size,
            Env {
                system_dark: true,
                scale: 1.0,
            },
        )
    }

    #[test]
    fn default_scene_mounts_metric_chips_and_add() {
        let size = place::window_size(&State::default().items, None, false, 1600.0);
        let mut rt = runtime(size);
        rt.frame(0.0);
        assert!(rt.find("dock").is_some());
        assert!(rt.find(MetricKind::Cpu.key()).is_some());
        assert!(rt.find(MetricKind::Ram.key()).is_some());
        assert!(rt.find(MetricKind::Gpu.key()).is_some());
        assert!(rt.find(MetricKind::Network.key()).is_some());
        assert!(rt.find("dock-add").is_some());
    }

    #[test]
    fn tapping_add_opens_the_sheet() {
        let size = place::window_size(&State::default().items, None, false, 1600.0);
        let mut rt = runtime(size);
        rt.frame(0.0);
        let (x, y) = rt.find("dock-add").expect("add button");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.sheet, Some(Sheet::Menu));
    }

    #[test]
    fn escape_closes_the_sheet() {
        let mut state = State::default();
        state.sheet = Some(Sheet::Menu);
        let size = place::window_size(&state.items, state.sheet, false, 1600.0);
        let mut rt = Runtime::new(
            state,
            view::view,
            size,
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        rt.frame(0.0);
        assert!(rt.find("dock-sheet").is_some());
        rt.update(|s, tx| {
            assert!(state::on_key(
                s,
                &KeyEvent {
                    key: Key::Escape,
                    mods: Mods::default(),
                },
                tx,
            ));
        });
        rt.frame(1.0 / 60.0);
        assert!(rt.state.sheet.is_none());
    }

    #[test]
    fn long_pressing_a_metric_opens_remove_confirm() {
        let size = place::window_size(&State::default().items, None, false, 1600.0);
        let mut rt = runtime(size);
        rt.frame(0.0);
        let (x, y) = rt.find(MetricKind::Cpu.key()).expect("cpu chip");
        rt.pointer_down(x, y);
        rt.frame(0.6);
        assert_eq!(rt.state.sheet, Some(Sheet::ConfirmRemove(1)));
    }
}
