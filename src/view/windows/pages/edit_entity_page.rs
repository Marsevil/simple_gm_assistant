use freya::{
    prelude::*,
    radio::{RadioReducer, use_radio},
};
use log::error;

use crate::{
    collections::EntityKey,
    state::{AppStateAction, AppStateChannel},
    view::{
        components::{Operation, OperationInput},
        windows::pages::ClosablePage,
    },
};

#[derive(PartialEq, Eq, Hash)]
pub struct EditEntityPage {
    entity_key: EntityKey,
}

impl EditEntityPage {
    pub fn new(entity_key: EntityKey) -> Self {
        Self { entity_key }
    }
}

impl Component for EditEntityPage {
    fn render(&self) -> impl IntoElement {
        let mut entity_radio = use_radio(AppStateChannel::Entity(self.entity_key));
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

        let mut on_validate = {
            let entity_key = self.entity_key;
            let entities = entities.clone();

            move || {
                let Some(operation) = operation.take() else {
                    // no-op if no operation available.
                    return;
                };

                let entities = entities.peek();
                let entity = entities.get(entity_key);
                let Some(entity_health) = entity.map(|e| e.health()) else {
                    error!("[BUG] Entity should be defined");
                    return;
                };

                let health = operation.result(entity_health);
                entity_radio.apply(AppStateAction::UpdateEntityHealth(entity_key, health));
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
        ClosablePage::new().child(
            rect()
                .height(Size::flex(1.))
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
                            OperationInput::new(WritableSetter::new(operation, move |new_val| {
                                operation.set_if_modified(new_val)
                            }))
                            .placeholder(placeholder())
                            .auto_focus(true)
                            .into_element(),
                            Button::new()
                                .child("Validate")
                                .on_press(move |_| on_validate())
                                .into_element(),
                        ]),
                ),
        )
    }
}
