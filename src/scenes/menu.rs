//! Compose menus from standard controls and arbitrary BSN scenes.
use bevy::ecs::system::IntoObserverSystem;
use bevy::input_focus::AutoFocus;
use bevy::prelude::*;
use bevy::state::state::FreelyMutableState;
use bevy::ui_widgets::Activate;

use super::{
    ResourceField, bound_select, bound_slider, bound_toggle, button, caption, confirm, go_to,
    label, menu_card, tooltip,
};
use crate::{Variant, overlay::DialogResult, screens::Back};

/// Start a menu or settings screen. Finish with [`MenuBuilder::build`].
pub fn menu(title: impl Into<String>) -> MenuBuilder {
    MenuBuilder {
        title: title.into(),
        rows: Vec::new(),
        last_control: None,
    }
}

/// A centered card that gives initial focus to its first built-in control.
#[must_use]
pub struct MenuBuilder {
    title: String,
    rows: Vec<Box<dyn Scene>>,
    last_control: Option<usize>,
}

impl MenuBuilder {
    /// Append custom content without changing focus.
    pub fn custom(mut self, scene: impl Scene) -> Self {
        self.rows.push(Box::new(scene));
        self
    }

    fn control(mut self, scene: impl Scene) -> Self {
        if self.last_control.replace(self.rows.len()).is_some() {
            return self.custom(scene);
        }
        self.custom(bsn! { @scene AutoFocus })
    }

    /// Run a Bevy activation observer.
    pub fn action<M: 'static>(
        self,
        text: impl Into<String>,
        observer: impl IntoObserverSystem<Activate, M> + Clone + Send + Sync + 'static,
    ) -> Self {
        let text = text.into();
        self.control(bsn! { @button(text) on(observer) })
    }

    /// Switch to a registered screen.
    pub fn navigate<S: FreelyMutableState + Default + Unpin>(
        self,
        text: impl Into<String>,
        state: S,
    ) -> Self {
        let text = text.into();
        self.control(bsn! { @button(text) Variant::Secondary @go_to(state) })
    }

    /// Open a danger confirmation dialog and queue the action only on acceptance.
    pub fn confirm(
        self,
        text: impl Into<String>,
        message: impl Into<String>,
        action: impl Fn(&mut Commands) + Clone + Send + Sync + 'static,
    ) -> Self {
        let text = text.into();
        let title = format!("{text}?");
        let message = message.into();
        let button_text = text.clone();
        let open = move |_: On<Activate>, mut commands: Commands| {
            let action = action.clone();
            commands
                .spawn_scene(confirm(title.clone(), message.clone(), text.clone()))
                .observe(move |answer: On<DialogResult>, mut commands: Commands| {
                    if answer.confirmed {
                        action(&mut commands);
                    }
                });
        };
        self.control(bsn! { @button(button_text) Variant::Danger on(open) })
    }

    /// Add a caption, normalized slider and live percentage readout.
    pub fn percentage<R: Resource>(
        self,
        text: impl Into<String>,
        field: ResourceField<R, f32>,
    ) -> Self {
        let readout = percentage_label(field.get);
        self.custom(caption(text))
            .control(bound_slider(0.0, 1.0, field))
            .custom(readout)
    }

    /// Add a two-way boolean control.
    pub fn toggle<R: Resource>(
        self,
        text: impl Into<String>,
        field: ResourceField<R, bool>,
    ) -> Self {
        self.control(bound_toggle(text, field))
    }

    /// Add a labeled dropdown.
    pub fn select<R: Resource>(
        self,
        text: impl Into<String>,
        options: &[&str],
        field: ResourceField<R, usize>,
    ) -> Self {
        self.custom(caption(text))
            .control(bound_select(options, field))
    }

    /// Attach a hint to the last built-in control, e.g. immediately after a dropdown.
    pub fn hint(mut self, text: impl Into<String>) -> Self {
        if let Some(index) = self.last_control {
            let row = self.rows.remove(index);
            let text = text.into();
            self.rows
                .insert(index, Box::new(bsn! { @row @tooltip(text) }));
        }
        self
    }

    /// Return through the app's registered back destination.
    pub fn back(self) -> Self {
        self.control(bsn! { @button("Back") Variant::Ghost Back })
    }

    /// Build a patchable Bevy screen.
    pub fn build(self) -> impl Scene {
        menu_card(self.title, self.rows)
    }
}

fn percentage_label<R: Resource>(get: fn(&R) -> f32) -> impl Scene {
    let binding = crate::bind::BindPercentage { get };
    bsn! { @label("") ~{binding} }
}

/// A standalone column containing a caption, normalized slider and percentage.
pub fn percentage_slider<R: Resource>(
    text: impl Into<String>,
    field: ResourceField<R, f32>,
) -> impl Scene {
    let text = text.into();
    let readout = percentage_label(field.get);
    bsn! {
        @super::column(6.0)
        Children [ @caption(text) -- @bound_slider(0.0, 1.0, field) -- @readout ]
    }
}
