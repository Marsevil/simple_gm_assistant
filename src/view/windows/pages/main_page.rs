use freya::{
    icons::lucide,
    prelude::*,
    radio::{RadioReducer, use_radio},
};

use crate::{
    state::{Pages, ViewStateAction, ViewStateChannel},
    view::components::{EntityList, TurnControl},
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
        let mut view_radio = use_radio(ViewStateChannel::Page);

        let mut add_entity = move || {
            view_radio.apply(ViewStateAction::GoTo(Pages::AddEntity));
        };

        rect()
            .content(Content::flex())
            .vertical()
            .spacing(5.)
            .child(
                rect()
                    .content(Content::flex())
                    .width(Size::flex(1.))
                    .height(Size::flex(1.))
                    .child(EntityList),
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
            )
    }
}
