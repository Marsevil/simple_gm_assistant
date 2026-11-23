use freya::{prelude::*, radio::use_radio};

use crate::{
    collections::EntityKey,
    state::AppStateChannel,
    view::components::{Area, EntityElement},
};

#[derive(Debug, PartialEq)]
pub struct EntityList {
    on_entity_clicked: EventHandler<(Area, EntityKey)>,
}

impl EntityList {
    pub fn on_entity_clicked(self, value: impl Into<EventHandler<(Area, EntityKey)>>) -> Self {
        Self {
            on_entity_clicked: value.into(),
        }
    }
}

impl Default for EntityList {
    fn default() -> Self {
        Self {
            on_entity_clicked: EventHandler::new(move |_| {}),
        }
    }
}

impl Component for EntityList {
    fn render(&self) -> impl IntoElement {
        let entities = use_radio(AppStateChannel::Entities).slice_current(|radio| radio.entities());
        let current_entity_idx = use_radio(AppStateChannel::CurrentEntity)
            .read()
            .current_entity();

        rect().height(Size::flex(1.)).child(
            Table::new()
                .child(
                    TableRow::new()
                        .children(["Init", "Name", "Health"].map(|title| title.into_element())),
                )
                .children(entities.read().iter_keys().map(Clone::clone).map(|key| {
                    EntityElement::new(key)
                        .key(key)
                        .selected(key == entities.read().get_key(current_entity_idx).unwrap())
                        .on_click({
                            let on_click = self.on_entity_clicked.clone();
                            move |area: Area| on_click.call((area, key))
                        })
                        .into_element()
                })),
        )
    }
}
