use freya::{
    prelude::*,
    radio::{RadioReducer, use_radio},
};

use crate::{
    collections::EntityKey,
    state::{AppStateChannel, Pages, ViewStateAction, ViewStateChannel},
};

#[derive(PartialEq)]
pub struct EntityElement {
    entity_key: EntityKey,
    selected: bool,
}

impl EntityElement {
    pub fn new(entity_idx: EntityKey) -> Self {
        Self {
            entity_key: entity_idx,
            selected: false,
        }
    }

    pub fn selected(self, selected: bool) -> Self {
        Self { selected, ..self }
    }
}

impl Component for EntityElement {
    fn render(&self) -> impl IntoElement {
        let radio = use_radio(AppStateChannel::Entities);
        let mut view_radio = use_radio(ViewStateChannel::Page);

        let index = self.entity_key;
        let entity = radio.slice_current(move |state| {
            state.entities().get(index).expect("Entity does not exist.")
        });
        let score = entity.read().score();
        let label = entity.read().label().to_owned();
        let health_label = use_memo(move || {
            format!(
                "{} / {}",
                entity.read().health(),
                entity.read().max_health()
            )
        });

        let on_click = move |_| {
            view_radio.apply(ViewStateAction::GoTo(Pages::EditEntity(index)));
        };

        let selected_color = use_theme().read().colors.primary;

        TableBody::new().child(
            TableRow::new()
                .child(
                    TableCell::new().child(
                        rect()
                            .maybe(self.selected, |el| el.color(selected_color))
                            .child(score.to_string()),
                    ),
                )
                .child(
                    TableCell::new().child(
                        rect()
                            .on_press(on_click)
                            .maybe(self.selected, |el| el.color(selected_color))
                            .child(label),
                    ),
                )
                .child(
                    TableCell::new().child(
                        rect()
                            .maybe(self.selected, |el| el.color(selected_color))
                            .child(health_label.read().clone()),
                    ),
                ),
        )
    }
}
