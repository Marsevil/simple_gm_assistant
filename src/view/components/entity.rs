use freya::{prelude::*, radio::use_radio};

use crate::{collections::EntityKey, state::AppStateChannel};

#[derive(PartialEq)]
pub struct EntityElement {
    render_key: DiffKey,
    entity_key: EntityKey,
    selected: bool,
    on_click: EventHandler<Area>,
}

impl EntityElement {
    pub fn new(entity_idx: EntityKey) -> Self {
        Self {
            render_key: DiffKey::None,
            entity_key: entity_idx,
            selected: false,
            on_click: EventHandler::new(|_| {}),
        }
    }

    pub fn selected(self, selected: bool) -> Self {
        Self { selected, ..self }
    }

    pub fn on_click(self, on_click: impl Into<EventHandler<Area>>) -> Self {
        Self {
            on_click: on_click.into(),
            ..self
        }
    }
}

impl KeyExt for EntityElement {
    fn key_mut(&mut self) -> &mut DiffKey {
        &mut self.render_key
    }
}

impl Component for EntityElement {
    fn render(&self) -> impl IntoElement {
        let radio = use_radio(AppStateChannel::Entity(self.entity_key));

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

        let selected_color = use_theme().read().colors.primary;

        Table::new().child(
            TableRow::new()
                .child(
                    rect()
                        .on_press({
                            let on_click = self.on_click.clone();
                            move |_| on_click.call(Area::Initiative)
                        })
                        .maybe(self.selected, |el| el.color(selected_color))
                        .child(score.to_string()),
                )
                .child(
                    rect()
                        .on_press({
                            let on_click = self.on_click.clone();
                            move |_| on_click.call(Area::Label)
                        })
                        .maybe(self.selected, |el| el.color(selected_color))
                        .child(label),
                )
                .child(
                    rect()
                        .on_press({
                            let on_click = self.on_click.clone();
                            move |_| on_click.call(Area::Health)
                        })
                        .maybe(self.selected, |el| el.color(selected_color))
                        .child(health_label.read().clone()),
                ),
        )
    }
}

pub enum Area {
    Initiative,
    Health,
    Label,
}
