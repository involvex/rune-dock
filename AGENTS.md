# AGENTS.md

## Commands

- `rune dev` — desktop hot reload / watch-and-restart
- `rune check` — verify pins and `cargo check`
- `cargo test` — headless placement, config, launch, and dock tests
- `cargo run -- --snap preview.png --scene default` — headless PNG of the default pill

## Layout

- `src/main.rs` — `run_windows`, window chrome, headless vs desktop state
- `.cargo/config.toml` — Windows main-thread stack for debug transparent windows
- `src/place.rs` — pill size and work-area placement above the taskbar
- `src/state.rs` — dock items, add/remove sheet, poll, launch
- `src/config.rs` — `%LOCALAPPDATA%\rune-dock\dock.json`
- `src/metrics.rs` — `sysinfo` sampler and mock values
- `src/launch.rs` — app spawn and URL normalize
- `src/view.rs` and `src/ui/**/*.rs` — hot-patchable glass pill UI

## Conventions

- Keep `#![forbid(unsafe_code)]`.
- Headless `State::default()` stays in-memory with mock metrics.
- Desktop `State::desktop()` loads config and samples live host metrics.
- Pin `rune` to one git URL and rev.

## Gotchas

- `AppSpec.min_size` defaults to 420×400; the dock overrides it to `(0.0, 0.0)`.
- Placement uses `Display::work_area()` so the pill sits above the taskbar.
- Two-arg press handlers need `|s: &mut State, tx: &mut Tx|`.
- Bare hosts become `https://`; other schemes are refused.
- `sysinfo` 0.40 `System::new_with_specifics` and `Networks::new_with_refreshed_list` return `Result`. GPU labels come from `model()` / `vendor()`.
- Windows debug transparent windows need the 8 MiB stack in `.cargo/config.toml`; the default 1 MiB main stack overflows on launch.
- Live metrics start on the first `poll`, so window setup stays off the sample path.
- A focused Windows 11 borderless window draws the system accent outline. This Rune pin has no public DWM border-color option.

## Current work

- First Windows overlay dock is in place. Out of scope: work-area reservation, taskbar replacement, plugin SDK, real `.exe` icons, tray, and global hotkey.

## Learned preferences

## Learned workspace facts

- Default layout is CPU, RAM, GPU, Network, separator, then `+`.
- Right-click or long-press an item to open the remove sheet.
- Config writes go through a `.json.tmp` file then rename.
- Headless `--snap` uses `State::default()` so it does not read the user's dock file.
- Headless `--snap` keeps the launch canvas size; `--scene sheet` sizes that canvas from `--scene` before the window opens.
