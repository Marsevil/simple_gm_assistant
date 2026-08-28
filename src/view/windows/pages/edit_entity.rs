use freya::prelude::*;

use crate::collections::EntityKey;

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
        rect()
            .expanded()
            .main_align(Alignment::Center)
            .cross_align(Alignment::Center)
            .child("Edit entity page")
    }
}
