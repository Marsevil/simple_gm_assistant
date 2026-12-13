//! A confirm reset form.
//! Display a message for confirmation and display cancel and validate button.
//! On cancel pressed, the action `ViewStateAction::ClosePopup` is dispatched.
//! On validate pressed, the action `AppStateAction::ResetGame` is dispatched.

use freya::{
    i18n::t,
    prelude::*,
    radio::{RadioReducer, use_radio},
};

use crate::state::{AppStateAction, AppStateChannel, ViewStateAction, ViewStateChannel};

#[derive(Debug, Default, PartialEq)]
pub struct ConfirmResetForm {}

impl ConfirmResetForm {
    pub fn new() -> Self {
        Self {}
    }
}

impl Component for ConfirmResetForm {
    fn render(&self) -> impl IntoElement {
        let mut view_radio = use_radio(ViewStateChannel::Popup);
        let mut state_radio = use_radio(AppStateChannel::Entities);

        let mut close = move || {
            view_radio.apply(ViewStateAction::ClosePopup);
        };

        let mut on_validate = {
            move || {
                state_radio.apply(AppStateAction::ResetGame);
                close();
            }
        };

        let theme = use_theme();

        // Destructive action in red.
        let validate_color = theme.read().colors.error;

        rect()
            .theme_background()
            .vertical()
            .content(Content::flex())
            .spacing(16.0)
            .child(t!("confirm_reset"))
            .child(
                rect()
                    .width(Size::fill())
                    .horizontal()
                    .content(Content::flex())
                    .main_align(Alignment::End)
                    .spacing(8.0)
                    .child(Button::new().child(t!("cancel")).on_press(move |_| close()))
                    .child(
                        Button::new()
                            .color(validate_color)
                            .child(t!("validate"))
                            .on_press(move |_| on_validate()),
                    ),
            )
    }
}
