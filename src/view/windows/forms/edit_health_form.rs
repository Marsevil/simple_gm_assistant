use freya::{
    i18n::t,
    prelude::*,
    radio::{RadioReducer, use_radio},
};
use log::error;

use crate::{
    collections::EntityKey,
    state::{AppStateAction, AppStateChannel, ViewStateAction, ViewStateChannel},
    view::components::{Operation, OperationInput},
};

#[derive(PartialEq)]
pub struct EditHealthForm {
    entity_key: EntityKey,
}

impl EditHealthForm {
    pub fn new(entity_key: EntityKey) -> Self {
        Self { entity_key }
    }
}

impl Component for EditHealthForm {
    fn render(&self) -> impl IntoElement {
        let mut entity_radio = use_radio(AppStateChannel::Entity(self.entity_key));
        let mut view_radio = use_radio(ViewStateChannel::Popup);
        let entities = entity_radio.slice_current(|s| s.entities());

        let placeholder = use_memo({
            let entity_key = self.entity_key;
            let entities = entities.clone();
            move || {
                let entities = entities.read();
                let entity_health = entities
                    .get(entity_key)
                    .map(|e| e.health())
                    .unwrap_or_default();
                Operation::from(entity_health)
            }
        });

        let mut operation = use_state(|| Option::<Operation>::None);

        let mut close = move || {
            view_radio.apply(ViewStateAction::ClosePopup);
        };

        let mut on_validate = {
            let entity_key = self.entity_key;
            let entities = entities.clone();
            move || {
                let Some(operation) = operation.take() else {
                    // no-op if no operation available.
                    return;
                };

                let Some(entity_health) = entities.peek().get(entity_key).map(|e| e.health())
                else {
                    error!("[BUG] Entity should be defined");
                    return;
                };

                let new_health = operation.result(entity_health);
                entity_radio.apply(AppStateAction::UpdateEntityHealth(entity_key, new_health));

                close();
            }
        };

        let entity_info = entities
            .read()
            .get(self.entity_key)
            .map(|val| {
                format!(
                    "{} → {} : {} / {}",
                    val.score(),
                    val.label(),
                    val.health(),
                    val.max_health()
                )
            })
            .unwrap_or_else(|| String::from("No entity selected"));

        rect()
            .horizontal()
            .content(Content::flex())
            .theme_background()
            .child(
                rect()
                    .vertical()
                    .content(Content::flex())
                    .spacing(16.0)
                    .children([
                        entity_info.into_element(),
                        OperationInput::new(operation)
                            .placeholder(placeholder())
                            .auto_focus(true)
                            .on_submit({
                                let mut on_validate = on_validate.clone();
                                move |_| on_validate()
                            })
                            .into_element(),
                        rect()
                            .width(Size::fill())
                            .horizontal()
                            .main_align(Alignment::End)
                            .child(
                                Button::new()
                                    .child(t!("validate"))
                                    .on_press(move |_| on_validate())
                                    .into_element(),
                            )
                            .into_element(),
                    ]),
            )
    }
}
