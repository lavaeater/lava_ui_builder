//! Controls initialized and updated by the existing resource binding systems.

use bevy::prelude::*;

use super::{bind_checked, bind_choice, bind_slider, select, slider, toggle};

/// Accessors for one resource field. Construct with [`crate::field!`].
pub struct ResourceField<R, T> {
    /// Read the current value.
    pub get: fn(&R) -> T,
    /// Apply a widget edit.
    pub set: fn(&mut R, T),
}

/// Bind a copyable field of a registered resource, e.g. `field!(Audio.volume)`.
/// Register the source with `app.bind_resource::<Audio>()` once.
#[macro_export]
macro_rules! field {
    ($resource:ident.$($member:ident).+) => {
        $crate::scenes::ResourceField {
            get: |source: &$resource| source.$($member).+,
            set: |source: &mut $resource, value| source.$($member).+ = value,
        }
    };
}

/// A slider whose value comes from a registered resource on the first binding update.
pub fn bound_slider<R: Resource>(min: f32, max: f32, field: ResourceField<R, f32>) -> impl Scene {
    bsn! { @slider(min, max, min) @bind_slider(field.get, field.set) }
}

/// A toggle that reads and writes a registered boolean field.
pub fn bound_toggle<R: Resource>(
    label: impl Into<String>,
    field: ResourceField<R, bool>,
) -> impl Scene {
    let label = label.into();
    bsn! { @toggle(label, false) @bind_checked(field.get, field.set) }
}

/// A dropdown that reads and writes a zero-based option index.
pub fn bound_select<R: Resource>(options: &[&str], field: ResourceField<R, usize>) -> impl Scene {
    bsn! { @select(options, 0) @bind_choice(field.get, field.set) }
}
