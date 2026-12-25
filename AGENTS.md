# Repository Guidelines

## Design Goal

Make common game UI easy to write in a few lines and easy to restyle later. Start API changes by sketching the caller’s code. For example, a menu entry in `examples/1_game_menu.rs` needs just one line inside a BSN list.

```rust
@scenes::button("Audio") Variant::Secondary @scenes::go_to(Menu::Audio)
```

Give widgets usable defaults. Reuse Bevy’s interaction and focus behavior, resolve styling through theme tokens, and allow local overrides through BSN patches.

## Project Structure & Module Organization

Start with `src/lib.rs` and the README. Add widgets to the BSN scene API in `src/scenes/`. The bundle functions and imperative `UIBuilder` are frozen for compatibility. Compare `examples/bsn_layout.rs` with `examples/basic_layout.rs` to see the migration.

Runnable demos live in `examples/`. They use images from `assets/`, including icons, avatars, and UI frames. See `docs/screenshots/` for visual references.

## Build, Test, and Development Commands

Run these commands from the repository root.

- `cargo build` builds the library.
- `cargo check --lib` checks the library with its own Bevy feature set. Run this after dependency changes because examples enable Bevy’s default features.
- `cargo run --example 1_game_menu` opens the game menu demo. Substitute another file stem from `examples/` to exercise a different interface.
- `cargo fmt --check` checks formatting.
- `cargo clippy --all-targets --all-features` checks all targets against the pedantic lint configuration in `Cargo.toml`.

## Coding Style & Naming Conventions

Use Rust 2024 and rustfmt with four-space indentation. Use `snake_case` for files, modules, and functions, `UpperCamelCase` for types and traits, and `SCREAMING_SNAKE_CASE` for constants.

## Testing Guidelines

Use Rust’s built-in `#[test]` harness. Add integration tests to `tests/widgets.rs`, `tests/scenes.rs`, or `tests/crawl.rs`. Reuse the suite’s Bevy app setup and name tests after observable behavior, such as `changing_the_theme_repaints_existing_entities`.

Run `cargo test --test widgets` for a focused check and `cargo test --all-features` for the full suite, including optional Serde support. The first run can take time because Cargo links the examples against Bevy.

## Commits & Pull Requests

Recent commits often lead with the feature and summarize the change, as in `Crawl choices: options under a typewriter's last page`. Follow that pattern for focused commits.

In pull requests, describe the behavior change, link related issues, and list the checks you ran. For visible UI changes, include a screenshot and the command to reproduce the result.
