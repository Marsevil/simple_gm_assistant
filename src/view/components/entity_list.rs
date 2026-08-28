use freya::{prelude::*, radio::use_radio};

use crate::{state::AppStateChannel, view::components::EntityElement};

#[derive(PartialEq)]
pub struct EntityList;

impl Component for EntityList {
    fn render(&self) -> impl IntoElement {
        let entities = use_radio(AppStateChannel::Entities).slice_current(|radio| radio.entities());
        let current_entity_idx = use_radio(AppStateChannel::CurrentEntity)
            .read()
            .current_entity();

        rect().height(Size::flex(1.)).child(
            Table::new()
                .child(
                    TableHead::new().child(
                        TableRow::new().children(
                            ["Init", "Name", "Health"]
                                .map(|title| TableCell::new().child(title).into_element()),
                        ),
                    ),
                )
                .children(entities.read().iter_keys().map(Clone::clone).map(|key| {
                    EntityElement::new(key)
                        .selected(key == entities.read().get_key(current_entity_idx).unwrap())
                        .into_element()
                })),
        )
    }
}
