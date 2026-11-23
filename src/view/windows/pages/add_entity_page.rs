use freya::{prelude::*, radio::use_radio};

use crate::{
    state::AppStateChannel,
    view::{components::AddEntity, windows::pages::ClosablePage},
};

#[derive(PartialEq, Default, Eq, Hash)]
pub struct AddEntityPage {}

impl AddEntityPage {
    pub fn new() -> Self {
        Default::default()
    }
}

impl Component for AddEntityPage {
    fn render(&self) -> impl IntoElement {
        ClosablePage::new()
            .child(rect().height(Size::flex(1.)).child(LastEntity::new()))
            .child(AddEntity)
    }
}

#[derive(PartialEq, Default, Eq)]
pub struct LastEntity {}

impl LastEntity {
    pub fn new() -> Self {
        Default::default()
    }
}

impl Component for LastEntity {
    fn render(&self) -> impl IntoElement {
        let theme = use_theme();
        let last_inserted_radio = use_radio(AppStateChannel::LastInsertedEntity);
        let entities_radio = use_radio(AppStateChannel::Entities);

        let last_inserted_key = last_inserted_radio.read().last_inserted_key();
        let entities = entities_radio.slice_current(|radio| radio.entities());
        let entities = entities.peek();

        let last_entity = if let Some(last_inserted_key) = last_inserted_key {
            entities.get(last_inserted_key)
        } else {
            None
        };

        let on_click = move |_| {};

        rect()
            .theme_color()
            .background(theme.read().colors.surface_secondary)
            .child(last_entity.map_or("?? → ?? : ?? / ??".to_string(), |ent| {
                format!(
                    "{} → {} : {} / {}",
                    ent.score(),
                    ent.label(),
                    ent.health(),
                    ent.max_health()
                )
            }))
            .on_press(on_click)
    }
}
