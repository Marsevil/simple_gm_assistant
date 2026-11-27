use freya::{
    prelude::*,
    radio::{RadioReducer, use_radio},
};

use crate::{
    state::{AppStateAction, AppStateChannel, Pages, ViewStateAction, ViewStateChannel},
    view::{
        components::{Area, EntityList, FloatingElement, TurnControl},
        constants::icons,
        windows::forms::{AddEffectForm, EditHealthForm, EntityEffectList},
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
        let mut popup_key = use_state(|| Option::<Element>::None);

        // TODO: Find a better way to expose those features.
        let on_entity_clicked = move |(area, key)| match area {
            Area::Health => popup_key.set(Some(EditHealthForm::new(key).into_element())),
            Area::Label => popup_key.set(Some(AddEffectForm::new(key).into_element())),
            Area::Initiative => popup_key.set(Some(EntityEffectList::new(key).into_element())),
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
                    .child(Controls::new())
                    .child(TurnControl::new()),
            )
            .map(popup_key.read().cloned(), |e, c| {
                e.child(
                    FloatingElement::new()
                        .on_close_request(move |_| on_close_popup())
                        .child(c),
                )
            })
    }
}

#[derive(PartialEq, Clone, Default)]
pub struct Controls {}

impl Component for Controls {
    fn render(&self) -> impl IntoElement {
        const BTN_ICON_SIZE: f32 = 30.;

        let mut view_radio = use_radio(ViewStateChannel::Page);
        let mut state_radio = use_radio(AppStateChannel::Entities);

        let mut goto_add_page = move || {
            view_radio.apply(ViewStateAction::GoTo(Pages::AddEntity));
        };

        let mut sort_entities = move || {
            state_radio.apply(AppStateAction::SortEntities);
        };

        rect()
            .horizontal()
            .child(
                Button::new()
                    .child(
                        SvgViewer::new(icons::add_entity_icon())
                            .width(Size::px(BTN_ICON_SIZE))
                            .height(Size::px(BTN_ICON_SIZE)),
                    )
                    .on_press(move |_| goto_add_page()),
            )
            .child(
                Button::new()
                    .child(
                        SvgViewer::new(icons::sort_entities_icon())
                            .width(Size::px(BTN_ICON_SIZE))
                            .height(Size::px(BTN_ICON_SIZE)),
                    )
                    .on_press(move |_| sort_entities()),
            )
    }
}

impl Controls {
    pub fn new() -> Self {
        Self::default()
    }
}
