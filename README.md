# rune-dock

A centered Windows pill that sits just above the taskbar. It stays always-on-top, shows live CPU, RAM, GPU, and network chips, and can hold app shortcuts and URLs.

## Develop

```sh
rune dev
```

Hot-patchable views live in `src/view.rs` and `src/ui/**/*.rs`. Struct, state, or signature changes rebuild and relaunch.

The dock config is `%LOCALAPPDATA%\rune-dock\dock.json`. Headless runs and tests keep an in-memory default layout.

Use `+` to add an app, URL, metric, or separator. Right-click or long-press an item to remove it. Escape closes the sheet.

## Verify

```sh
rune check
cargo test
cargo run -- --snap preview.png --scene default
```

## Rune pin

Pinned to Rune `dev` revision `fe9b5cfd5409`. Update `rune` and every `[patch.crates-io]` entry together, then run `rune check --pins-only`.
