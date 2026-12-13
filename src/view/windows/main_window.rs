use freya::{
    i18n::{I18nConfig, Locale, langid, use_init_i18n},
    prelude::*,
    radio::{RadioReducer, RadioStation, use_init_radio_station, use_radio},
};

use crate::{
    state::{AppState, AppStateChannel, Pages, ViewState, ViewStateAction, ViewStateChannel},
    view::{
        components::FloatingElement,
        windows::pages::{AddEntityPage, MainPage},
    },
};

#[derive(Clone)]
pub struct MainWindow {
    state: RadioStation<AppState, AppStateChannel>,
}

impl MainWindow {
    pub fn new(state: RadioStation<AppState, AppStateChannel>) -> Self {
        Self { state }
    }
}

impl App for MainWindow {
    fn render(&self) -> impl IntoElement {
        use_provide_context(move || self.state);

        use_init_i18n(|| {
            I18nConfig::new(langid!("en_EN")).with_locale(Locale::new_static(
                langid!("en_EN"),
                include_str!("../../../i18n/en_EN.ftl"),
            ))
        });

        use_init_radio_station::<ViewState, ViewStateChannel>(ViewState::new);
        use_init_theme(dark_theme);

        let page = use_radio(ViewStateChannel::Page).read().page();

        // Declare the *UI*
        rect()
            .theme_color()
            .theme_background()
            .padding(Gaps::new_all(12.))
            .content(Content::flex())
            .child(match page {
                Pages::Main => MainPage::new().into_element(),
                Pages::AddEntity => AddEntityPage::new().into_element(),
            })
            .child(Popup::new())
    }
}

/// Control the popup spawning when state updated.
#[derive(Debug, PartialEq, Default)]
struct Popup {}

impl Popup {
    fn new() -> Self {
        Self::default()
    }
}

impl Component for Popup {
    fn render(&self) -> impl IntoElement {
        let mut view_radio = use_radio(ViewStateChannel::Popup);

        let mut close_popup = move || {
            view_radio.apply(ViewStateAction::ClosePopup);
        };

        let popup_element = view_radio.read().popup().cloned();

        match popup_element {
            Some(pop_element) => FloatingElement::new()
                .child(pop_element)
                .on_click_outside(move |_| close_popup())
                .into_element(),
            None => rect().into_element(),
        }
    }
}
