# Making Bevy UI easier to use

Start with the code a game developer would like to write. Use
`examples/1_game_menu.rs` as the first benchmark. The sketches below describe
the target experience. Check the README for the current API.

## Implemented in the game menu

[The runnable example](examples/1_game_menu.rs) uses one `menu()` builder for
both navigation and settings. Finish with `.build()` to get an ordinary scene.
The first built-in control receives focus. Use `.custom(scene)` for extra rows.
The percentage slider, toggle and dropdown use `field!` with registered
resources. The percentage slider also works as a standalone BSN scene.
The sketches below preserve the original design targets.

## Target game menu

```rust
menu("My Game")
    .action("Play", start_game)
    .navigate("Audio", Menu::Audio)
    .navigate("Graphics", Menu::Graphics)
    .confirm("Quit", "Are you sure?", quit_game)

settings("Audio")
    .percentage("Volume", field!(Audio.volume))
    .toggle("Mute", field!(Audio.muted))
    .back()

settings("Graphics")
    .select("Quality", &QUALITIES, field!(Graphics.quality))
    .back()
```

Keep state registration and game actions in the application. Let the kit handle
layout, styling, focus and synchronization. Preserve the existing example’s
keyboard, controller and pointer behavior.

## Implementation priorities

1. **Field bindings** (very high impact, medium effort). Generate typed getters
   and setters from one field path. Read initial values from the registered
   resource. Keep closures for computed values. Aim for
   `@scenes::percentage_slider("Volume", field!(Audio.volume))` with a caption,
   slider and live percentage. Test external updates and user edits.
2. **Menu composition** (very high impact, low to medium effort). Extract the
   example’s centered card and heading. Support actions, navigation, back
   buttons and confirmation dialogs. Allow custom BSN children.
3. **Settings panels** (very high impact, medium effort). Compose labeled
   sliders, toggles and selections. Share layout, value formatting and focus
   handling. Verify that reopening a screen preserves settings.
4. **Semantic layouts** (high impact, low effort). Build common patterns on
   existing anchors, rows and columns. Try toolbars, form rows, button groups
   and dividers where examples repeat layout patches.
5. **Theme presets** (high impact, low to medium effort). Extend existing
   presets with distinctive styles such as retro and fantasy. Allow accent,
   corner radius, density and font overrides. Check live theme switching in
   `9_dark_light_theme`.
6. **Dynamic collections** (very high impact, high effort). Simplify
   `8_scoreboard` with typed columns and sorting. Track additions, edits and
   removals while preserving unaffected rows and focus. Reuse the approach
   for inventories and server browsers.

   ```rust
   table::<Player>()
       .column("Player", |p| &p.name)
       .column("Kills", |p| p.kills)
       .sort_by_key(|p| Reverse(p.kills))
   ```

7. **Screen lifecycle** (high impact, medium effort). Extend existing navigation
   with history, modal stacking, focus restoration, background input blocking
   and optional transitions. Test nested dialogs and Escape handling.
8. **Game UI compositions** (high impact, high effort). Build on meters,
   dragging, overlays and crawl dialogue. Candidates include animated health
   bars, hotbars with cooldowns, inventory grids, portrait dialogue, pause menus,
   loading screens, notification feeds and keybinding editors.
9. **Settings derives** (high impact, high effort). Once the explicit API
   stabilizes, explore generating a panel from a resource.

   ```rust
   #[derive(Resource, LavaSettings)]
   struct Audio {
       #[ui(slider, min = 0.0, max = 1.0, percent)]
       volume: f32,
       #[ui(toggle)]
       muted: bool,
   }
   ```

## Architecture

Offer three interoperable layers. Presets cover complete tasks like menus.
Components provide individual controls and layout helpers. Primitives expose
BSN patches, Bevy components and theme tokens. Keep new compositions compatible
with scenes and leave the legacy imperative builder frozen.

## Ergonomics benchmarks

Compare each change with a working example. Count application UI code, excluding
imports, initialization and game logic. These targets are suggestions. Preserve
readability, accessibility and customization even when they cost extra lines.

| Task | Target lines |
| --- | ---: |
| Button | 1 |
| Bound health bar | 1–2 |
| Confirmation dialog | 1–3 |
| Main menu | 5–10 |
| Audio settings | 5–10 |
| Dynamic scoreboard | 10–15 |
| Inventory grid | 10–20 |
