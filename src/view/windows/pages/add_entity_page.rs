use freya::{
    icons::lucide,
    prelude::*,
    radio::{RadioReducer, use_radio},
};
use log::{debug, info};

use crate::{
    state::{AppStateChannel, Pages, ViewStateAction, ViewStateChannel},
    view::{components::AddEntity, windows::pages::ClosablePage},
};

#[derive(PartialEq, Eq, Hash)]
pub struct AddEntityPage {}

impl AddEntityPage {
    pub fn new() -> Self {
        Self {}
    }
}

impl Component for AddEntityPage {
    fn render(&self) -> impl IntoElement {
        ClosablePage::new()
            .child(rect().height(Size::flex(1.)).child(LastEntity::new()))
            .child(AddEntity)
    }
}

#[derive(PartialEq, Eq)]
pub struct LastEntity {}

impl LastEntity {
    pub fn new() -> Self {
        Self {}
    }
}

impl Component for LastEntity {
    fn render(&self) -> impl IntoElement {
        let theme = use_theme();
        let mut view_state = use_radio(ViewStateChannel::Page);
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

        let on_click = move |_| {
            let Some(entity_key) = last_inserted_key else {
                return;
            };

            view_state.apply(ViewStateAction::GoTo(Pages::EditEntity(entity_key)));
        };

        rect()
            .theme_color()
            .background(theme.read().colors.surface_secondary)
            .child(last_entity.map_or("?? → ?? : ?? / ??".to_string(), |ent| {
                format!(
                    "{} → {} : {} / {}",
                    ent.score(),
                    ent.label().to_string(),
                    ent.health(),
                    ent.max_health()
                )
            }))
            .on_press(on_click)
    }
}
