use freya::{
    icons::lucide,
    prelude::*,
    radio::{RadioReducer, use_radio},
};

use crate::{
    state::{AppStateAction, AppStateChannel, EntityBuilder},
    view::components::{EntityForm, NumberInput},
};

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct AddEntity;

impl Component for AddEntity {
    fn render(&self) -> impl IntoElement {
        let mut radio = use_radio(AppStateChannel::Entities);

        let mut entity_name = use_state(String::new);
        let mut entity_score = use_state(|| None);
        let mut entity_max_health = use_state(|| None);
        let mut entity_health = use_state(|| None);

        let mut clear = move || {
            entity_name.write().clear();
            entity_score.set(None);
            entity_max_health.set(None);
            entity_health.set(None);
        };

        let get_entity = move || {
            let Ok(label) = entity_name.read().cloned().try_into() else {
                return None;
            };
            let score = entity_score()?;
            let max_health = entity_max_health()?;
            let health = entity_health();

            let entity = EntityBuilder::default()
                .label(label)
                .score(score)
                .max_health(max_health)
                .health(health)
                .build();

            Some(entity)
        };

        let try_insert_entity = move |_| {
            let Some(entity) = get_entity() else {
                return;
            };

            radio.apply(AppStateAction::AddEntity(entity));

            clear();
        };

        EntityForm::new(entity_score, entity_max_health, entity_health, entity_name)
            .btn_label(
                SvgViewer::new(lucide::plus())
                    .width(Size::px(30.))
                    .height(Size::px(30.)),
            )
            .on_submit(try_insert_entity)
    }
}
