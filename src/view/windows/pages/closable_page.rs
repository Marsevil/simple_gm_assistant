use freya::{
    prelude::*,
    radio::{RadioReducer, use_radio},
};

use crate::{
    state::{Pages, ViewStateAction, ViewStateChannel},
    view::constants::icons,
};

#[derive(PartialEq, Default)]
pub struct ClosablePage {
    children: Vec<Element>,
}

impl ClosablePage {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Component for ClosablePage {
    fn render(&self) -> impl IntoElement {
        let mut view_radio = use_radio(ViewStateChannel::Page);

        let on_close = move |_| {
            view_radio.apply(ViewStateAction::GoTo(Pages::Main));
        };

        rect()
            .vertical()
            .content(Content::flex())
            .child(
                rect()
                    .width(Size::fill())
                    .horizontal()
                    .main_align(Alignment::end())
                    .theme_background()
                    .theme_color()
                    .child(
                        Button::new()
                            .child(
                                SvgViewer::new(icons::close_icon())
                                    .width(Size::px(30.))
                                    .height(Size::px(30.)),
                            )
                            .on_press(on_close),
                    ),
            )
            .child(
                rect()
                    .width(Size::flex(1.))
                    .height(Size::flex(1.))
                    .content(Content::flex())
                    .children(self.children.clone()),
            )
    }
}

impl ChildrenExt for ClosablePage {
    fn children_mut(&mut self) -> &mut Vec<Element> {
        &mut self.children
    }
}
