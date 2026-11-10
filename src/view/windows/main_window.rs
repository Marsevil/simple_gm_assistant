use freya::{
    prelude::*,
    radio::{RadioStation, use_init_radio_station, use_radio},
};

use crate::{
    state::{AppState, AppStateChannel, Pages, ViewState, ViewStateChannel},
    view::windows::pages::{AddEntityPage, EditEntityPage, MainPage},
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
        use_provide_context(move || self.state.clone());
        use_init_radio_station::<ViewState, ViewStateChannel>(move || ViewState::new());
        use_init_theme(dark_theme);

        let page = use_radio(ViewStateChannel::Page).read().popup();

        // Declare the *UI*
        rect()
            .theme_color()
            .theme_background()
            .padding(Gaps::new_all(12.))
            .content(Content::flex())
            .child(match page {
                Pages::Main => MainPage::new().into_element(),
                Pages::AddEntity => AddEntityPage::new().into_element(),
                Pages::EditEntity(entity_key) => EditEntityPage::new(entity_key).into_element(),
            })
    }
}
