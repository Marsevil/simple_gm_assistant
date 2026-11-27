use std::rc::Rc;

use freya::{
    prelude::*,
    radio::{RadioReducer, use_radio},
};

use crate::{
    new_types::NonEmpty,
    state::{AppStateAction, AppStateChannel, EntityBuilder},
    view::{components::EntityForm, constants::icons},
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
            let raw_label = entity_name.read();
            // Check emptiness.
            let non_empty_label = NonEmpty::try_from(raw_label.as_ref()).ok()?;

            // Create all fields.
            let label = Rc::<str>::from(non_empty_label.into_inner())
                .try_into()
                .unwrap();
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
                SvgViewer::new(icons::validate_icon())
                    .width(Size::px(30.))
                    .height(Size::px(30.)),
            )
            .on_submit(try_insert_entity)
    }
}
