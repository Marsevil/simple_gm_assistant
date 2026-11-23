use freya::{
    icons::lucide,
    prelude::*,
    radio::{RadioReducer, use_radio},
};

use crate::{
    collections::EntityKey,
    state::{Pages, ViewState, ViewStateAction, ViewStateChannel},
    view::{
        components::{Area, EntityList, FloatingElement, TurnControl},
        windows::forms::EditHealthForm,
    },
};

#[derive(PartialEq, Default, Eq, Hash)]
pub struct MainPage {}

impl MainPage {
    pub fn new() -> Self {
        Default::default()
    }
}

impl Component for MainPage {
    fn render(&self) -> impl IntoElement {
        let mut view_radio = use_radio::<ViewState, ViewStateChannel>(ViewStateChannel::Page);
        let mut popup_key = use_state(|| Option::<EntityKey>::None);

        let mut add_entity = move || {
            view_radio.apply(ViewStateAction::GoTo(Pages::AddEntity));
        };

        let on_entity_clicked = move |(area, key)| match area {
            Area::Health => {
                popup_key.set(Some(key));
            }
            _ => {}
        };

        let mut on_close_popup = move || {
            popup_key.set(None);
        };

        rect()
            .expanded()
            .child(
                rect()
                    .content(Content::flex())
                    .vertical()
                    .spacing(5.)
                    .child(
                        rect()
                            .content(Content::flex())
                            .width(Size::flex(1.))
                            .height(Size::flex(1.))
                            .child(EntityList::default().on_entity_clicked(on_entity_clicked)),
                    )
                    .child(
                        rect()
                            .vertical()
                            .child(
                                Button::new()
                                    .child(
                                        SvgViewer::new(lucide::user_plus())
                                            .width(Size::px(30.))
                                            .height(Size::px(30.)),
                                    )
                                    .on_press(move |_| add_entity()),
                            )
                            .child(TurnControl::new()),
                    ),
            )
            .map(popup_key(), |e, entity_key| {
                e.child(
                    FloatingElement::new()
                        .on_close_request(move |_| on_close_popup())
                        .child(EditHealthForm::new(entity_key)),
                )
            })
    }
}
