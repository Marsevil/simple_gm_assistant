use freya::{
    prelude::*,
    radio::{RadioReducer, use_radio},
};

use crate::{
    state::{AppStateAction, AppStateChannel, Pages, ViewStateAction, ViewStateChannel},
    view::{
        components::{EntityList, FloatingElement, TurnControl},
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
        let nav_mode = use_state(NavMode::default);

        let mut on_close_popup = move || {
            popup_key.set(None);
        };

        let on_entity_clicked = move |(_, key)| match nav_mode() {
            NavMode::Consult => {
                popup_key.set_if_modified(Some(EntityEffectList::new(key).into_element()))
            }
            NavMode::AddEffect => popup_key.set_if_modified(Some(
                AddEffectForm::new(key)
                    .on_submit(move |_| on_close_popup())
                    .into_element(),
            )),
            NavMode::EditHealth => popup_key.set_if_modified(Some(
                EditHealthForm::new(key)
                    .on_submit(move |_| on_close_popup())
                    .into_element(),
            )),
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
                    .child(Controls::new(nav_mode))
                    .child(TurnControl::new()),
            )
            .map(popup_key.read().cloned(), |e, c| {
                e.child(
                    FloatingElement::new()
                        .on_click_outside(move |_| on_close_popup())
                        .child(c),
                )
            })
    }
}

#[derive(PartialEq, Clone)]
pub struct Controls {
    nav_mode: WritableSetter<NavMode>,
}

impl Controls {
    pub fn new(nav_mode: impl Into<WritableSetter<NavMode>>) -> Self {
        Self {
            nav_mode: nav_mode.into(),
        }
    }
}

impl Component for Controls {
    fn render(&self) -> impl IntoElement {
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
            .child(IconButton::new(icons::add_entity_icon()).on_press(move |_| goto_add_page()))
            .child(IconButton::new(icons::sort_entities_icon()).on_press(move |_| sort_entities()))
            .children(
                [
                    (icons::consult_icon(), NavMode::Consult),
                    (icons::any_effect_icon(), NavMode::AddEffect),
                    (icons::edit_health_icon(), NavMode::EditHealth),
                ]
                .into_iter()
                .map(|(icon, mode)| {
                    IconButton::new(icon)
                        .maybe(*self.nav_mode.read() == mode, |e| e.active())
                        .on_press({
                            let mut nav_mode = self.nav_mode.clone();
                            move |_| nav_mode.set_if_modified(mode)
                        })
                }),
            )
    }
}

#[derive(Clone, PartialEq)]
pub struct IconButton {
    icon: ImageSource,
    active: bool,
    on_press: Option<EventHandler<Event<PressEventData>>>,
    diff_key: DiffKey,
}

impl IconButton {
    pub fn new(icon: impl Into<ImageSource>) -> Self {
        Self {
            icon: icon.into(),
            active: false,
            on_press: None,
            diff_key: DiffKey::None,
        }
    }

    pub fn active(mut self) -> Self {
        self.active = true;
        self
    }

    pub fn on_press(mut self, on_press: impl Into<EventHandler<Event<PressEventData>>>) -> Self {
        self.on_press = Some(on_press.into());
        self
    }
}

impl KeyExt for IconButton {
    fn key_mut(&mut self) -> &mut DiffKey {
        &mut self.diff_key
    }
}

impl ComponentOwned for IconButton {
    fn render(self) -> impl IntoElement {
        const BTN_ICON_SIZE: f32 = 30.;

        Button::new()
            .child(
                SvgViewer::new(self.icon)
                    .width(Size::px(BTN_ICON_SIZE))
                    .height(Size::px(BTN_ICON_SIZE)),
            )
            .maybe(self.active, |e| e.filled())
            .map(self.on_press, |e, cb| e.on_press(cb))
    }
}

#[derive(Debug, Default, Clone, Copy, Hash, PartialEq, Eq)]
pub enum NavMode {
    #[default]
    Consult,
    AddEffect,
    EditHealth,
}
