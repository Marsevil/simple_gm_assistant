use freya::{prelude::*, radio::use_radio};

use crate::{
    collections::EntityKey,
    state::AppStateChannel,
    view::{
        components::{Area, EntityElement},
        constants::icons,
    },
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
        const TITLE_ICON_SIZE: f32 = 16.;

        let entities = use_radio(AppStateChannel::Entities).slice_current(|radio| radio.entities());
        let current_entity_idx = use_radio(AppStateChannel::CurrentEntity)
            .read()
            .current_entity_idx();

        rect().height(Size::flex(1.)).child(
            Table::new()
                .child(
                    TableRow::new().children(
                        [
                            icons::init_icon(),
                            icons::label_icon(),
                            icons::health_icon(),
                        ]
                        .map(|icon| {
                            SvgViewer::new(icon)
                                .width(Size::px(TITLE_ICON_SIZE))
                                .height(Size::px(TITLE_ICON_SIZE))
                                .into_element()
                        }),
                    ),
                )
                .children(
                    entities
                        .read()
                        .iter_keys()
                        .enumerate()
                        .map(|(idx, key)| (*key, idx == current_entity_idx))
                        .map(|(key, selected)| {
                            EntityElement::new(key)
                                .key(key)
                                .selected(selected)
                                .on_click({
                                    let on_click = self.on_entity_clicked.clone();
                                    move |area: Area| on_click.call((area, key))
                                })
                                .into_element()
                        }),
                ),
        )
    }
}
