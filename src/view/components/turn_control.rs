use freya::{
    icons::lucide::{arrow_big_left, arrow_big_right},
    prelude::*,
    radio::{RadioReducer, use_radio},
};

use crate::{
    state::{AppStateAction, AppStateChannel},
    view::components::RoundCounter,
};

#[derive(Clone, Default, PartialEq)]
pub struct TurnControl {}

impl TurnControl {
    pub fn new() -> Self {
        Default::default()
    }
}

impl Component for TurnControl {
    fn render(&self) -> impl IntoElement {
        let mut radio = use_radio(AppStateChannel::CurrentEntity);

        let on_prev = move |_| {
            radio.apply(AppStateAction::PrevEntity);
        };

        let on_next = move |_| {
            radio.apply(AppStateAction::NextEntity);
        };

        let theme = use_theme();

        rect()
            .theme_color()
            .theme_background()
            .background(theme.read().colors.surface_secondary)
            .width(Size::fill())
            .direction(Direction::horizontal())
            .main_align(Alignment::space_between())
            .cross_align(Alignment::center())
            .spacing(5.0)
            .child(
                Button::new().on_press(on_prev).child(
                    SvgViewer::new(arrow_big_left())
                        .width(Size::px(30.))
                        .height(Size::px(30.)),
                ),
            )
            .child(RoundCounter::new())
            .child(
                Button::new().on_press(on_next).child(
                    SvgViewer::new(arrow_big_right())
                        .width(Size::px(30.))
                        .height(Size::px(30.)),
                ),
            )
    }
}
