//! Challenge 1: a game menu with audio and graphics sub-menus.
//!
//! - Screens are `States`: `add_screen` spawns each on enter and despawns it on exit;
//!   `go_to` buttons switch, Escape / gamepad B / the Back button go back.
//! - The slider, toggle and dropdown are bound to the `Audio` / `Graphics` resources in
//!   both directions, so no system copies values between UI and game.
//! - Mouse: hover and press styles. Keyboard (Tab, arrows, Enter) and controller (D-pad /
//!   stick, A, B): a focus ring on the focused widget.
//!
//! Run with: `cargo run --example 1_game_menu`

use bevy::prelude::*;
use lava_ui_builder::prelude::*;

#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Menu {
    #[default]
    Main,
    Audio,
    Graphics,
}

#[derive(Resource)]
struct Audio {
    volume: f32,
    muted: bool,
}

#[derive(Resource, Default)]
struct Graphics {
    quality: usize,
}

const QUALITIES: [&str; 3] = ["Low", "Medium", "High"];

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, LavaUiPlugin))
        .insert_resource(LavaTheme::default())
        .insert_resource(Audio {
            volume: 0.7,
            muted: false,
        })
        .insert_resource(Graphics { quality: 1 })
        .bind_resource::<Audio>()
        .bind_resource::<Graphics>()
        .init_state::<Menu>()
        .add_screen(Menu::Main, main_menu)
        .add_screen(Menu::Audio, audio_menu)
        .add_screen(Menu::Graphics, graphics_menu)
        .screen_back(Menu::Audio, Menu::Main)
        .screen_back(Menu::Graphics, Menu::Main)
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Camera2d);
        })
        .run();
}

fn main_menu() -> impl Scene {
    menu("My Game")
        .action("Play", |_: On<Activate>, mut commands: Commands| {
            commands.trigger(Toast::info("Starting..."));
        })
        .navigate("Audio", Menu::Audio)
        .navigate("Graphics", Menu::Graphics)
        .confirm("Quit", "Unsaved progress will be lost.", |commands| {
            commands.write_message(AppExit::Success);
        })
        .build()
}

fn audio_menu() -> impl Scene {
    menu("Audio")
        .percentage("Volume", field!(Audio.volume))
        .toggle("Mute", field!(Audio.muted))
        .back()
        .build()
}

fn graphics_menu() -> impl Scene {
    menu("Graphics")
        .select("Quality", &QUALITIES, field!(Graphics.quality))
        .hint("Higher looks better, runs slower")
        .back()
        .build()
}
